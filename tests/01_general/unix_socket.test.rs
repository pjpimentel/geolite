use std::os::unix::net::UnixListener;
use std::path::PathBuf;

use crate::common::harness::{encode, plain, request_with, response, socket_request};
use crate::common::query::{first, id_of};
use crate::general::world;

type ask<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], u16);

const ANY_TEXT: &str = "/geocode?query=rua+castro+alves";

// under the temp dir and not the world: the path of a unix socket holds 104 bytes on macos
fn socket_at(name: &str) -> PathBuf {
  let path = std::env::temp_dir().join(format!("geolite-{}-{name}", std::process::id()));
  std::fs::remove_file(&path).ok();
  path
}

fn headers_but_date(answer: &response) -> Vec<(String, String)> {
  let mut headers: Vec<(String, String)> = answer
    .headers
    .iter()
    .filter(|(name, _)| !name.eq_ignore_ascii_case("date"))
    .cloned()
    .collect();
  headers.sort();
  headers
}

// 00.00. unix socket: every route answers the same status, headers and body on the socket and on
// tcp, a 304 included
#[test]
#[ignore]
fn _00_00_the_socket_answers_what_tcp_answers() {
  let socket = socket_at("same");
  let s = world()
    .start_server_on_socket(&socket, false)
    .expect("the server must start");
  let etag = socket_request(&socket, "GET", ANY_TEXT, &[])
    .header("etag")
    .expect("a geocode answer carries an etag")
    .to_string();
  let held = [("If-None-Match", etag.as_str())];
  let asks: [ask; 9] = [
    ("GET", "/", &[], 200),
    ("GET", "/status", &[], 200),
    ("GET", "/openapi.json", &[], 200),
    ("GET", ANY_TEXT, &[], 200),
    ("GET", ANY_TEXT, &held, 304),
    ("GET", "/geocode", &[], 400),
    ("GET", "/nope", &[], 404),
    ("OPTIONS", "/geocode", &[], 204),
    ("POST", "/geocode", &[], 405),
  ];
  for (method, path, headers, status) in asks {
    let on_socket = socket_request(&socket, method, path, headers);
    let on_tcp = request_with(s.port, method, path, headers);
    assert_eq!(on_socket.status, status, "{method} {path}");
    assert_eq!(on_tcp.status, status, "{method} {path}");
    assert_eq!(
      headers_but_date(&on_socket),
      headers_but_date(&on_tcp),
      "{method} {path}"
    );
    assert!(on_socket.body == on_tcp.body, "{method} {path}");
  }
}

// 00.01. unix socket: a record of more than a megabyte arrives whole
#[test]
#[ignore]
fn _00_01_a_record_of_megabytes_arrives_whole_on_the_socket() {
  let socket = socket_at("large");
  let s = world()
    .start_server_on_socket(&socket, false)
    .expect("the server must start");
  let answer = socket_request(&socket, "GET", ANY_TEXT, &[]).json();
  let path = format!("/address?id={}", encode(id_of(first(&answer))));
  let on_socket = socket_request(&socket, "GET", &path, &[]);
  assert_eq!(on_socket.status, 200);
  assert!(
    on_socket.body.len() > 1024 * 1024,
    "expected more than a megabyte, got {} bytes",
    on_socket.body.len()
  );
  assert!(on_socket.body == request_with(s.port, "GET", &path, &[]).body);
}

// 00.02. unix socket: `--no-tcp` listens on the socket alone, and is refused without one
#[test]
#[ignore]
fn _00_02_no_tcp_listens_on_the_socket_alone() {
  let socket = socket_at("alone");
  let s = world()
    .start_server_on_socket(&socket, true)
    .expect("the server must start");
  assert_eq!(socket_request(&socket, "GET", ANY_TEXT, &[]).status, 200);
  let stdout = plain(&s.stdout());
  let listening: Vec<&str> = stdout
    .lines()
    .filter(|line| line.starts_with("listening on "))
    .collect();
  assert_eq!(listening.len(), 1, "{stdout}");

  let refused = world().geolite(&["http-server", "--no-tcp"]);
  assert_eq!(refused.status, 2);
  assert!(
    refused.stderr.contains("--socket-path"),
    "{}",
    refused.stderr
  );
}

// 00.03. unix socket: the file is gone once the server stops
#[test]
#[ignore]
fn _00_03_a_stopped_server_removes_its_socket() {
  let socket = socket_at("stopped");
  let s = world()
    .start_server_on_socket(&socket, false)
    .expect("the server must start");
  assert!(socket.exists());
  drop(s);
  assert!(!socket.exists());
}

// 00.04. unix socket: the socket a crashed server left behind is replaced
#[test]
#[ignore]
fn _00_04_a_leftover_socket_is_replaced() {
  let socket = socket_at("leftover");
  drop(UnixListener::bind(&socket).expect("failed to leave a socket behind"));
  assert!(socket.exists());
  let _s = world()
    .start_server_on_socket(&socket, false)
    .expect("the server must start over a leftover socket");
  assert_eq!(socket_request(&socket, "GET", ANY_TEXT, &[]).status, 200);
}

// 00.05. unix socket: a socket another server answers on is refused, and the other goes on
#[test]
#[ignore]
fn _00_05_a_socket_in_use_is_refused() {
  let socket = socket_at("in-use");
  let _s = world()
    .start_server_on_socket(&socket, false)
    .expect("the server must start");
  let refused = world()
    .start_server_on_socket(&socket, false)
    .err()
    .expect("a second server must not take the socket");
  assert!(refused.contains("is in use by another server"), "{refused}");
  assert_eq!(socket_request(&socket, "GET", ANY_TEXT, &[]).status, 200);
}

// 00.06. unix socket: a file that is no socket is refused and left as it was
#[test]
#[ignore]
fn _00_06_a_file_that_is_no_socket_is_refused_and_kept() {
  let path = socket_at("file");
  std::fs::write(&path, "kept").expect("failed to write the file");
  let refused = world()
    .start_server_on_socket(&path, false)
    .err()
    .expect("a server must not replace a file");
  assert!(refused.contains("exists and is not a socket"), "{refused}");
  let content = std::fs::read_to_string(&path).expect("the file must still be there");
  std::fs::remove_file(&path).ok();
  assert_eq!(content, "kept");
}
