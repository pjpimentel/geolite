use std::net::TcpListener;
use std::sync::mpsc::SyncSender;

use hyper_util::server::graceful::GracefulShutdown;

#[cfg(unix)]
use super::unix_socket::{bind, socket_file};
use super::{answer_connection, job};

pub enum listener {
  tcp(TcpListener),
  #[cfg(unix)]
  unix(std::os::unix::net::UnixListener, socket_file),
}

pub(super) enum accepting {
  tcp(tokio::net::TcpListener),
  #[cfg(unix)]
  unix(tokio::net::UnixListener, #[allow(dead_code)] socket_file),
}

impl listener {
  pub fn on_tcp(addr: &str) -> Self {
    Self::tcp(TcpListener::bind(addr).expect("failed to start http server"))
  }

  #[cfg(unix)]
  pub fn on_unix(path: &std::path::Path) -> Result<Self, String> {
    bind(path).map(|(socket, file)| Self::unix(socket, file))
  }

  pub(super) fn address(&self) -> String {
    match self {
      Self::tcp(socket) => socket
        .local_addr()
        .expect("the http server listens on a tcp socket")
        .to_string(),
      #[cfg(unix)]
      Self::unix(_, file) => format!("unix:{file}"),
    }
  }

  pub(super) fn accepting(self) -> std::io::Result<accepting> {
    match self {
      Self::tcp(socket) => {
        socket.set_nonblocking(true)?;
        tokio::net::TcpListener::from_std(socket).map(accepting::tcp)
      }
      #[cfg(unix)]
      Self::unix(socket, file) => {
        socket.set_nonblocking(true)?;
        tokio::net::UnixListener::from_std(socket).map(|socket| accepting::unix(socket, file))
      }
    }
  }
}

impl accepting {
  pub(super) async fn accept(
    &self,
    jobs: &SyncSender<job>,
    connections: &GracefulShutdown,
  ) -> std::io::Result<()> {
    match self {
      Self::tcp(socket) => {
        let (stream, _) = socket.accept().await?;
        // without it an answer of more than one write waits 40 ms for the delayed ack of the client
        stream.set_nodelay(true).ok();
        answer_connection(stream, jobs.clone(), connections);
      }
      #[cfg(unix)]
      Self::unix(socket, _) => {
        let (stream, _) = socket.accept().await?;
        answer_connection(stream, jobs.clone(), connections);
      }
    }
    Ok(())
  }
}
