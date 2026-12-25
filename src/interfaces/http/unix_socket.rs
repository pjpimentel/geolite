use std::fmt;
use std::io::ErrorKind;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};

pub struct socket_file(PathBuf);

impl Drop for socket_file {
  fn drop(&mut self) {
    std::fs::remove_file(&self.0).ok();
  }
}

impl fmt::Display for socket_file {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.0.display().fmt(f)
  }
}

pub fn bind(path: &Path) -> Result<(UnixListener, socket_file), String> {
  remove_leftover(path)?;
  let socket = UnixListener::bind(path)
    .map_err(|error| format!("failed to listen on {}: {error}", path.display()))?;
  Ok((socket, socket_file(path.to_path_buf())))
}

fn remove_leftover(path: &Path) -> Result<(), String> {
  let shown = path.display();
  let found = match std::fs::symlink_metadata(path) {
    Ok(found) => found,
    Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
    Err(error) => return Err(format!("failed to read {shown}: {error}")),
  };
  if !found.file_type().is_socket() {
    return Err(format!("{shown} exists and is not a socket"));
  }
  match UnixStream::connect(path) {
    Ok(_) => Err(format!("{shown} is in use by another server")),
    Err(error) if error.kind() == ErrorKind::ConnectionRefused => std::fs::remove_file(path)
      .map_err(|error| format!("failed to remove the leftover {shown}: {error}")),
    Err(error) => Err(format!("failed to tell whether {shown} is in use: {error}")),
  }
}
