use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::header::{
  ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
  ACCESS_CONTROL_EXPOSE_HEADERS, CACHE_CONTROL, CONTENT_TYPE, ETAG,
};
use hyper::http::request::Parts;
use hyper::http::response::Builder;
use hyper::service::service_fn;
use hyper::{HeaderMap, Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use hyper_util::server::graceful::GracefulShutdown;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::oneshot;

use crate::admin_level::{level, level_error};
use crate::admin_level_hierarchy::tantivy_index;
use crate::database::store::base_files;
use crate::admin_level::admin_levels_by_location;
use crate::house_number::house_numbers;

mod etag;
mod listeners;
mod openapi;
mod status;
#[cfg(unix)]
mod unix_socket;

pub use listeners::listener;

const INDEX_HTML: &str = include_str!("static/index.html");

const SHUTDOWN_POLL: Duration = Duration::from_millis(250);
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);
const ACCEPT_RETRY: Duration = Duration::from_millis(100);
const ACCEPT_ATTEMPTS: u32 = 100;
const WAITING_REQUESTS: usize = 1024;

type answer = Response<Full<Bytes>>;

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

// SIGINT (ctrl-c) and SIGTERM (`docker stop`); these posix values are stable across linux/macos.
const SIGINT: std::os::raw::c_int = 2;
const SIGTERM: std::os::raw::c_int = 15;

// libc's signal(2), declared directly so no extra crate is pulled in for a one-flag handler.
unsafe extern "C" {
  fn signal(signum: std::os::raw::c_int, handler: extern "C" fn(std::os::raw::c_int)) -> usize;
}

extern "C" fn on_shutdown_signal(_signum: std::os::raw::c_int) {
  SHUTDOWN.store(true, Ordering::Relaxed);
}

struct job {
  request: Parts,
  answer: oneshot::Sender<answer>,
}

pub struct served_base {
  files: base_files,
  house_numbers: house_numbers,
  admin_levels_by_location: admin_levels_by_location,
  index: Option<Arc<tantivy_index>>,
}

struct worker_base<'a> {
  files: &'a base_files,
  label: String,
  conn: rusqlite::Connection,
  house_numbers: &'a house_numbers,
  admin_levels_by_location: &'a admin_levels_by_location,
  index: Option<&'a tantivy_index>,
}

pub fn serve(listeners: Vec<listener>, bases: Vec<base_files>, threads: u8) {
  // degraded boot: a base without its index answers coordinates only (reported via /status)
  // instead of refusing to start
  let boosts = crate::presets::DEFAULT.index_addresses.boosts;
  let served: Vec<served_base> = bases
    .into_iter()
    .map(|files| {
      let index = crate::admin_level_hierarchy::search_index::load(
        Path::new(&files.index),
        boosts,
        &crate::presets::for_country(Some(&files.iso)),
      )
      .map(Arc::new);
      if index.is_none() {
        eprintln!(
          "\x1b[1;33mwarn\x1b[0m: tantivy index not found at {} — text_to_address disabled for {}; run `geolite exec index-addresses {}` to enable",
          files.index,
          files.label(),
          files.iso
        );
      }
      let house_numbers = house_numbers::of_base(&files.sqlite);
      let admin_levels_by_location = admin_levels_by_location::of_base(&files.sqlite);
      served_base {
        files,
        house_numbers,
        admin_levels_by_location,
        index,
      }
    })
    .collect();
  let served = Arc::new(served);
  crate::admin_level::country_index::country_index::shared();

  // SAFETY: on_shutdown_signal only performs an atomic store, which is async-signal-safe.
  unsafe {
    signal(SIGINT, on_shutdown_signal);
    signal(SIGTERM, on_shutdown_signal);
  }

  // the e2e harness reads this line to learn the port a `--port 0` server took: keep its shape
  let bases = served
    .iter()
    .map(|base| base.files.sqlite.as_str())
    .collect::<Vec<_>>()
    .join(", ");
  for listener in &listeners {
    println!(
      "\x1b[1;32mlistening\x1b[0m on {}  bases: {bases}",
      listener.address()
    );
  }

  let (jobs, waiting) = sync_channel::<job>(WAITING_REQUESTS);
  let waiting = Arc::new(Mutex::new(waiting));
  let workers: Vec<_> = (0..threads.max(1))
    .map(|_| {
      let served = served.clone();
      let waiting = waiting.clone();
      std::thread::spawn(move || work(&served, &waiting))
    })
    .collect();

  tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()
    .expect("failed to start the http runtime")
    .block_on(async {
      let listening: Vec<_> = listeners
        .into_iter()
        .map(|listener| tokio::spawn(listen_or_exit(listener, jobs.clone())))
        .collect();
      for listener in listening {
        listener.await.ok();
      }
    });
  drop(jobs);

  for worker in workers {
    worker.join().ok();
  }
  println!("\x1b[1;33mshutdown\x1b[0m: http server stopped");
}

fn work(served: &[served_base], waiting: &Mutex<Receiver<job>>) {
  let mut bases: Vec<worker_base> = served
    .iter()
    .map(|base| worker_base {
      files: &base.files,
      label: base.files.label(),
      conn: crate::database::store::open_base_immutable(&base.files.sqlite),
      house_numbers: &base.house_numbers,
      admin_levels_by_location: &base.admin_levels_by_location,
      index: base.index.as_deref(),
    })
    .collect();
  loop {
    let next = waiting.lock().expect("a worker panicked").recv();
    let Ok(job { request, answer }) = next else {
      return;
    };
    if !answer.is_closed() {
      answer.send(handle(&request, &mut bases)).ok();
    }
  }
}

async fn listen_or_exit(listener: listener, jobs: SyncSender<job>) {
  let address = listener.address();
  if let Err(error) = listen(listener, jobs).await {
    eprintln!("\x1b[1;31merror\x1b[0m: the http server stopped listening on {address}: {error}");
    std::process::exit(1);
  }
}

async fn listen(listener: listener, jobs: SyncSender<job>) -> std::io::Result<()> {
  let listener = listener.accepting()?;
  let connections = GracefulShutdown::new();
  let mut failures = 0;
  while !SHUTDOWN.load(Ordering::Relaxed) {
    match tokio::time::timeout(SHUTDOWN_POLL, listener.accept(&jobs, &connections)).await {
      Ok(Ok(())) => failures = 0,
      Ok(Err(error)) => {
        failures += 1;
        if failures == ACCEPT_ATTEMPTS {
          return Err(error);
        }
        tokio::time::sleep(ACCEPT_RETRY).await;
      }
      Err(_) => {}
    }
  }
  drop(listener);
  tokio::time::timeout(SHUTDOWN_GRACE, connections.shutdown())
    .await
    .ok();
  Ok(())
}

fn answer_connection(
  stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
  jobs: SyncSender<job>,
  connections: &GracefulShutdown,
) {
  let connection = hyper::server::conn::http1::Builder::new()
    // hyper counts the idle time between two requests as header time: its default would close
    // the connections a client keeps to reuse
    .header_read_timeout(None)
    .serve_connection(
      TokioIo::new(stream),
      service_fn(move |request| ask_worker(jobs.clone(), request)),
    );
  let connection = connections.watch(connection);
  tokio::spawn(async move { connection.await.ok() });
}

async fn ask_worker(
  jobs: SyncSender<job>,
  request: Request<Incoming>,
) -> Result<answer, oneshot::error::RecvError> {
  let (request, _) = request.into_parts();
  let (answer, answered) = oneshot::channel();
  if jobs.try_send(job { request, answer }).is_err() {
    return Ok(respond_json(
      StatusCode::SERVICE_UNAVAILABLE,
      r#"{"error":"too many requests waiting"}"#,
    ));
  }
  answered.await
}

fn parse_countries(raw: &str) -> Result<Vec<String>, String> {
  let isos: Vec<String> = raw
    .split(',')
    .map(str::trim)
    .filter(|iso| !iso.is_empty())
    .map(str::to_string)
    .collect();
  if isos.is_empty() {
    return Err("countries must be a comma-separated list of iso 3166-1 alpha-2 codes".to_string());
  }
  Ok(isos)
}

// the bases named, in the order named, a country named twice asked once: a base is held alone
// while a question runs
fn select<'a, 'b>(
  bases: &'b mut [worker_base<'a>],
  countries: Option<&[String]>,
) -> Result<Vec<&'b mut worker_base<'a>>, String> {
  let Some(countries) = countries else {
    return Ok(bases.iter_mut().collect());
  };
  let mut wanted: Vec<usize> = Vec::with_capacity(countries.len());
  for iso in countries {
    let found = bases
      .iter()
      .position(|base| base.files.iso.eq_ignore_ascii_case(iso))
      .ok_or_else(|| format!("countries: no base for '{iso}'"))?;
    if !wanted.contains(&found) {
      wanted.push(found);
    }
  }
  let mut picked: Vec<(usize, &'b mut worker_base<'a>)> = bases
    .iter_mut()
    .enumerate()
    .filter_map(|(i, base)| wanted.iter().position(|&w| w == i).map(|rank| (rank, base)))
    .collect();
  picked.sort_by_key(|(rank, _)| *rank);
  Ok(picked.into_iter().map(|(_, base)| base).collect())
}

fn handle(request: &Parts, bases: &mut [worker_base]) -> answer {
  let start = Instant::now();
  let answer = route(request, bases);
  log_access(
    &request.method,
    &request.uri.to_string(),
    answer.status().as_u16(),
    start.elapsed().as_millis(),
  );
  answer
}

fn route(request: &Parts, bases: &mut [worker_base]) -> answer {
  let path = request.uri.path();
  let query_string = request.uri.query().unwrap_or_default();
  let headers = &request.headers;

  let known_route = matches!(
    path,
    "/" | "/geocode" | "/address" | "/status" | "/openapi.json" | "/docs"
  );

  if known_route && request.method == Method::OPTIONS {
    return respond(
      with_cors(StatusCode::NO_CONTENT)
        .header(ACCESS_CONTROL_ALLOW_METHODS, "GET, OPTIONS")
        .header(ACCESS_CONTROL_ALLOW_HEADERS, "Content-Type, If-None-Match"),
      Bytes::new(),
    );
  }

  if known_route && request.method != Method::GET {
    return respond_json(
      StatusCode::METHOD_NOT_ALLOWED,
      r#"{"error":"method not allowed"}"#,
    );
  }

  match path {
    "/" => respond_html(INDEX_HTML),
    "/status" => status(headers, bases),
    "/openapi.json" => respond_ok(headers, openapi::spec_json().to_owned()),
    "/address" => address(headers, bases, query_string),
    "/docs" => respond_html(openapi::SWAGGER_HTML),
    "/geocode" => geocode(headers, bases, query_string),
    _ => respond_json(StatusCode::NOT_FOUND, r#"{"error":"not found"}"#),
  }
}

fn status(headers: &HeaderMap, bases: &[worker_base]) -> answer {
  let report = status::build(
    bases
      .iter()
      .map(|base| (base.label.clone(), base.admin_levels_by_location, base.index)),
  );
  match serde_json::to_string(&report) {
    Ok(body) if report.is_ok => respond_ok(headers, body),
    Ok(body) => respond_json(StatusCode::SERVICE_UNAVAILABLE, body),
    Err(_) => respond_serialization_error(),
  }
}

fn address(headers: &HeaderMap, bases: &[worker_base], query_string: &str) -> answer {
  let Some(raw) = query_param(query_string, "id") else {
    return respond_json(
      StatusCode::BAD_REQUEST,
      r#"{"error":"missing query param: id"}"#,
    );
  };
  let Some(id) = crate::address::address_id::parse(&raw) else {
    return respond_json(
      StatusCode::BAD_REQUEST,
      r#"{"error":"id must be a country code and the osm elements of a path, e.g. br.r59470.r2931354.w255710390"}"#,
    );
  };
  let located = bases
    .iter()
    .find(|base| base.files.iso.eq_ignore_ascii_case(&id.iso))
    .and_then(|base| {
      crate::address::record(&base.conn, base.house_numbers, &id).map(|found| (base, found))
    });
  let Some((base, mut found)) = located else {
    return respond_json(
      StatusCode::NOT_FOUND,
      r#"{"error":"address not found"}"#,
    );
  };
  let etag = etag::of_address(&id);
  if etag::none_match(headers, &etag) {
    return respond_not_modified(&etag);
  }
  crate::address::with_shapes(&base.conn, &mut found);
  respond_serialized_with_etag(&found, &etag)
}

struct geocode_options {
  friendly_name_format: Option<String>,
  min_quality: Option<f64>,
  bounding: Option<crate::admin_level::geometry::bounding_geometry>,
  last_admin_levels: Option<Vec<level>>,
  countries: Option<Vec<String>>,
}

fn parse_geocode_options(query_string: &str) -> Result<geocode_options, String> {
  Ok(geocode_options {
    friendly_name_format: query_param(query_string, "friendly_name_format")
      .map(|s| crate::address::validate_friendly_name_format(&s))
      .transpose()?,
    min_quality: query_param(query_string, "quality")
      .map(|s| crate::address::parse_min_quality(&s))
      .transpose()?,
    bounding: query_param(query_string, "bounding_wkt")
      .map(|s| crate::admin_level::geometry::parse_bounding_wkt(&s))
      .transpose()?,
    last_admin_levels: query_param(query_string, "last_admin_levels")
      .map(|s| parse_last_admin_levels(&s))
      .transpose()?,
    countries: query_param(query_string, "countries")
      .map(|s| parse_countries(&s))
      .transpose()?,
  })
}

fn geocode(headers: &HeaderMap, bases: &mut [worker_base], query_string: &str) -> answer {
  let Some(raw) = query_param(query_string, "query") else {
    return respond_json(
      StatusCode::BAD_REQUEST,
      r#"{"error":"missing query param: query"}"#,
    );
  };
  let options = match parse_geocode_options(query_string) {
    Ok(options) => options,
    Err(msg) => return respond_bad_request(&msg),
  };
  let selected = match select(bases, options.countries.as_deref()) {
    Ok(selected) => selected,
    Err(msg) => return respond_bad_request(&msg),
  };
  let input = crate::address::query_input::parse(&raw);
  let no_index = selected.iter().all(|base| base.index.is_none());
  if no_index && input == crate::address::query_input::text {
    // degraded boot: text search needs the tantivy index; coordinate queries still work.
    return respond_json(
      StatusCode::SERVICE_UNAVAILABLE,
      r#"{"error":"text_to_address service unavailable"}"#,
    );
  }
  let opts = crate::address::query_opts {
    friendly_name_format: options.friendly_name_format.as_deref(),
    min_quality: options.min_quality,
    bounding: options.bounding,
    last_admin_levels: options.last_admin_levels,
  };
  let etag = etag::of_question(&raw, &opts, options.countries.as_deref());
  if etag::none_match(headers, &etag) {
    return respond_not_modified(&etag);
  }
  let mut asked: Vec<crate::address::base> = selected
    .into_iter()
    .map(|base| crate::address::base {
      file: &base.label,
      iso: &base.files.iso,
      conn: &mut base.conn,
      house_numbers: base.house_numbers,
      admin_levels_by_location: base.admin_levels_by_location,
      index: base.index,
    })
    .collect();
  let result = match input {
    crate::address::query_input::coordinates {
      latitude,
      longitude,
    } => crate::address::query_by_coordinates_across(&mut asked, latitude, longitude, &opts),
    crate::address::query_input::text => {
      crate::address::query_by_text_across(&mut asked, &raw, &opts)
    }
  };
  respond_serialized_with_etag(&result, &etag)
}

fn log_access(method: &Method, url: &str, status: u16, ms: u128) {
  let color = match status {
    200..=299 => "1;32",
    300..=399 => "1;36",
    400..=499 => "1;33",
    _ => "1;31",
  };
  println!("\x1b[{color}m{status}\x1b[0m {method} {url} in {ms}ms");
}

fn query_param(query_string: &str, key: &str) -> Option<String> {
  for pair in query_string.split('&') {
    if let Some((k, v)) = pair.split_once('=')
      && url_decode(k) == key
    {
      return Some(url_decode(v));
    }
  }
  None
}

fn hex_digit(b: u8) -> Option<u8> {
  match b {
    b'0'..=b'9' => Some(b - b'0'),
    b'a'..=b'f' => Some(b - b'a' + 10),
    b'A'..=b'F' => Some(b - b'A' + 10),
    _ => None,
  }
}

fn url_decode(s: &str) -> String {
  let bytes = s.as_bytes();
  let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
  let mut i = 0;
  while i < bytes.len() {
    match bytes[i] {
      b'%' if i + 2 < bytes.len() => match (hex_digit(bytes[i + 1]), hex_digit(bytes[i + 2])) {
        (Some(h), Some(l)) => {
          out.push((h << 4) | l);
          i += 3;
        }
        _ => {
          out.push(b'%');
          i += 1;
        }
      },
      b'+' => {
        out.push(b' ');
        i += 1;
      }
      b => {
        out.push(b);
        i += 1;
      }
    }
  }
  String::from_utf8_lossy(&out).into_owned()
}

fn parse_last_admin_levels(s: &str) -> Result<Vec<level>, String> {
  let parts: Vec<&str> = s.split(',').map(str::trim).collect();
  if parts.iter().all(|p| p.is_empty()) {
    return Err("last_admin_levels must be a comma-separated list of levels".to_string());
  }
  parts
    .iter()
    .map(|p| {
      level::parse(p).map_err(|error| match error {
        level_error::not_a_level_number(_) => format!("last_admin_levels: invalid level '{p}'"),
        level_error::outside_the_scale(value) => {
          format!("last_admin_levels: level {value} is not supported")
        }
      })
    })
    .collect()
}

fn with_cors(status: StatusCode) -> Builder {
  Response::builder()
    .status(status)
    .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
}

fn with_etag(status: StatusCode, etag: &str) -> Builder {
  with_cors(status)
    .header(ETAG, etag)
    .header(ACCESS_CONTROL_EXPOSE_HEADERS, "ETag")
}

fn respond(head: Builder, body: impl Into<Bytes>) -> answer {
  head
    .body(Full::new(body.into()))
    .expect("the headers of an answer are valid")
}

fn respond_json(status: StatusCode, body: impl Into<Bytes>) -> answer {
  respond(
    with_cors(status).header(CONTENT_TYPE, "application/json"),
    body,
  )
}

fn respond_bad_request(msg: &str) -> answer {
  let body = serde_json::json!({ "error": msg }).to_string();
  respond_json(StatusCode::BAD_REQUEST, body)
}

fn respond_serialization_error() -> answer {
  respond_json(
    StatusCode::INTERNAL_SERVER_ERROR,
    r#"{"error":"serialization error"}"#,
  )
}

fn respond_serialized_with_etag(answer: &impl serde::Serialize, etag: &str) -> answer {
  match serde_json::to_string(answer) {
    Ok(body) => respond_ok_with_etag(body, etag),
    Err(_) => respond_serialization_error(),
  }
}

fn respond_ok(headers: &HeaderMap, body: String) -> answer {
  let etag = etag::of_body(&body);
  if etag::none_match(headers, &etag) {
    respond_not_modified(&etag)
  } else {
    respond_ok_with_etag(body, &etag)
  }
}

fn respond_ok_with_etag(body: String, etag: &str) -> answer {
  respond(
    with_etag(StatusCode::OK, etag).header(CONTENT_TYPE, "application/json"),
    body,
  )
}

fn respond_not_modified(etag: &str) -> answer {
  respond(with_etag(StatusCode::NOT_MODIFIED, etag), Bytes::new())
}

fn respond_html(body: &'static str) -> answer {
  respond(
    with_cors(StatusCode::OK)
      .header(CONTENT_TYPE, "text/html; charset=utf-8")
      .header(CACHE_CONTROL, "public, max-age=3600"),
    body,
  )
}
