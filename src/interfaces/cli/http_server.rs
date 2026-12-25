use crate::database::store::base_files;

pub fn command_handler_http_server(
  data_path: &str,
  single: Option<&base_files>,
  listeners: Vec<crate::interfaces::http::listener>,
  threads: u8,
) {
  let bases = crate::interfaces::cli::served_bases(data_path, single);
  crate::interfaces::http::serve(listeners, bases, threads);
}

#[cfg(unix)]
pub fn listeners(
  on_tcp: impl FnOnce() -> crate::interfaces::http::listener,
  socket_path: Option<&std::path::Path>,
  no_tcp: bool,
) -> Vec<crate::interfaces::http::listener> {
  let tcp = (!no_tcp).then(on_tcp);
  let unix = socket_path.map(|path| {
    crate::interfaces::http::listener::on_unix(path).unwrap_or_else(|error| {
      eprintln!("\x1b[1;31merror\x1b[0m: {error}");
      std::process::exit(1);
    })
  });
  tcp.into_iter().chain(unix).collect()
}
