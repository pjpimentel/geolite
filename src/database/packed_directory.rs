use std::fmt;
use std::io;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use tantivy::HasLen;
use tantivy::directory::error::{DeleteError, LockError, OpenReadError, OpenWriteError};
use tantivy::directory::{
  Directory, DirectoryLock, FileHandle, Lock, OwnedBytes, WatchCallback, WatchHandle, WritePtr,
};

use super::pack::{packed_base, packed_bytes};

#[derive(Clone)]
pub struct packed_directory(Arc<packed_base>);

impl packed_directory {
  pub fn new(base: packed_base) -> packed_directory {
    packed_directory(Arc::new(base))
  }

  fn entry(&self, path: &Path) -> Result<Range<usize>, OpenReadError> {
    path
      .to_str()
      .and_then(|name| self.0.entry(name))
      .ok_or_else(|| OpenReadError::FileDoesNotExist(path.to_path_buf()))
  }
}

impl fmt::Debug for packed_directory {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "packed_directory")
  }
}

fn read_only() -> Arc<io::Error> {
  Arc::new(io::Error::new(io::ErrorKind::Unsupported, "a packed base is read-only"))
}

struct entry_handle(packed_bytes);

impl fmt::Debug for entry_handle {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "entry_handle({} bytes)", self.0.len())
  }
}

impl HasLen for entry_handle {
  fn len(&self) -> usize {
    self.0.len()
  }
}

impl FileHandle for entry_handle {
  fn read_bytes(&self, range: Range<usize>) -> io::Result<OwnedBytes> {
    Ok(OwnedBytes::new(self.0.slice(range)))
  }
}

impl Directory for packed_directory {
  fn get_file_handle(&self, path: &Path) -> Result<Arc<dyn FileHandle>, OpenReadError> {
    let range = self.entry(path)?;
    Ok(Arc::new(entry_handle(self.0.bytes(range))))
  }

  fn delete(&self, path: &Path) -> Result<(), DeleteError> {
    Err(DeleteError::IoError {
      io_error: read_only(),
      filepath: path.to_path_buf(),
    })
  }

  fn exists(&self, path: &Path) -> Result<bool, OpenReadError> {
    Ok(self.entry(path).is_ok())
  }

  fn open_write(&self, path: &Path) -> Result<WritePtr, OpenWriteError> {
    Err(OpenWriteError::IoError {
      io_error: read_only(),
      filepath: path.to_path_buf(),
    })
  }

  fn atomic_read(&self, path: &Path) -> Result<Vec<u8>, OpenReadError> {
    let range = self.entry(path)?;
    Ok(self.0.bytes(range).to_vec())
  }

  fn atomic_write(&self, _path: &Path, _data: &[u8]) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "a packed base is read-only"))
  }

  fn sync_directory(&self) -> io::Result<()> {
    Ok(())
  }

  // tantivy takes its meta lock by creating a lock file, to keep a merge from deleting the
  // segments under a reader: nothing ever deletes a segment of a packed base, so the lock is held
  // without a file
  fn acquire_lock(&self, _lock: &Lock) -> Result<DirectoryLock, LockError> {
    Ok(DirectoryLock::from(Box::new(())))
  }

  fn watch(&self, _watch_callback: WatchCallback) -> tantivy::Result<WatchHandle> {
    Ok(WatchHandle::empty())
  }
}
