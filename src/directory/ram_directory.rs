use std::collections::HashMap;
use std::io::{self, BufWriter, Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::{fmt, result};
use common::HasLen;
use super::FileHandle;
use crate::core::META_FILEPATH;
use crate::directory::error::{DeleteError, OpenReadError, OpenWriteError};
use crate::directory::{
    AntiCallToken, Directory, FileSlice, TerminatingWrite, WatchCallback,
    WatchCallbackList, WatchHandle, WritePtr,
};
/// Writer associated with the [`RamDirectory`].
///
/// The Writer just writes a buffer.
struct VecWriter {
    path: PathBuf,
    shared_directory: RamDirectory,
    data: Cursor<Vec<u8>>,
    is_flushed: bool,
}
impl VecWriter {
    fn new(path_buf: PathBuf, shared_directory: RamDirectory) -> VecWriter {
        panic!("STUB: not implemented");
    }
}
impl Drop for VecWriter {
    fn drop(&mut self) {
        panic!("STUB: not implemented");
    }
}
impl Write for VecWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        panic!("STUB: not implemented");
    }
    fn flush(&mut self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
impl TerminatingWrite for VecWriter {
    fn terminate_ref(&mut self, _: AntiCallToken) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[derive(Default)]
struct InnerDirectory {
    fs: HashMap<PathBuf, FileSlice>,
    watch_router: WatchCallbackList,
}
impl InnerDirectory {
    fn write(&mut self, path: PathBuf, data: &[u8]) -> bool {
        panic!("STUB: not implemented");
    }
    fn open_read(&self, path: &Path) -> Result<FileSlice, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn delete(&mut self, path: &Path) -> result::Result<(), DeleteError> {
        panic!("STUB: not implemented");
    }
    fn exists(&self, path: &Path) -> bool {
        panic!("STUB: not implemented");
    }
    fn watch(&mut self, watch_handle: WatchCallback) -> WatchHandle {
        panic!("STUB: not implemented");
    }
    fn total_mem_usage(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl fmt::Debug for RamDirectory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
/// A Directory storing everything in anonymous memory.
///
/// It is mainly meant for unit testing.
/// Writes are only made visible upon flushing.
#[derive(Clone, Default)]
pub struct RamDirectory {
    fs: Arc<RwLock<InnerDirectory>>,
}
impl RamDirectory {
    /// Constructor
    pub fn create() -> RamDirectory {
        panic!("STUB: not implemented");
    }
    /// Deep clones the directory.
    ///
    /// Ulterior writes on one of the copy
    /// will not affect the other copy.
    pub fn deep_clone(&self) -> RamDirectory {
        panic!("STUB: not implemented");
    }
    /// Returns the sum of the size of the different files
    /// in the [`RamDirectory`].
    pub fn total_mem_usage(&self) -> usize {
        panic!("STUB: not implemented");
    }
    /// Write a copy of all of the files saved in the [`RamDirectory`] in the target [`Directory`].
    ///
    /// Files are all written using the [`Directory::open_write()`] meaning, even if they were
    /// written using the [`Directory::atomic_write()`] api.
    ///
    /// If an error is encountered, files may be persisted partially.
    pub fn persist(&self, dest: &dyn Directory) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
impl Directory for RamDirectory {
    fn get_file_handle(
        &self,
        path: &Path,
    ) -> Result<Arc<dyn FileHandle>, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn open_read(&self, path: &Path) -> result::Result<FileSlice, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn delete(&self, path: &Path) -> result::Result<(), DeleteError> {
        panic!("STUB: not implemented");
    }
    fn exists(&self, path: &Path) -> Result<bool, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn open_write(&self, path: &Path) -> Result<WritePtr, OpenWriteError> {
        panic!("STUB: not implemented");
    }
    fn atomic_read(&self, path: &Path) -> Result<Vec<u8>, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn atomic_write(&self, path: &Path, data: &[u8]) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn watch(&self, watch_callback: WatchCallback) -> crate::Result<WatchHandle> {
        panic!("STUB: not implemented");
    }
    fn sync_directory(&self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::Path;
    use super::RamDirectory;
    use crate::Directory;
    #[test]
    fn test_persist() {
        let msg_atomic: &'static [u8] = b"atomic is the way";
        let msg_seq: &'static [u8] = b"sequential is the way";
        let path_atomic: &'static Path = Path::new("atomic");
        let path_seq: &'static Path = Path::new("seq");
        let directory = RamDirectory::create();
        assert!(directory.atomic_write(path_atomic, msg_atomic).is_ok());
        let mut wrt = directory.open_write(path_seq).unwrap();
        assert!(wrt.write_all(msg_seq).is_ok());
        assert!(wrt.flush().is_ok());
        let directory_copy = RamDirectory::create();
        assert!(directory.persist(& directory_copy).is_ok());
        assert_eq!(directory_copy.atomic_read(path_atomic).unwrap(), msg_atomic);
        assert_eq!(directory_copy.atomic_read(path_seq).unwrap(), msg_seq);
    }
    #[test]
    fn test_ram_directory_deep_clone() {
        let dir = RamDirectory::default();
        let test = Path::new("test");
        let test2 = Path::new("test2");
        dir.atomic_write(test, b"firstwrite").unwrap();
        let dir_clone = dir.deep_clone();
        assert_eq!(dir_clone.atomic_read(test).unwrap(), dir.atomic_read(test).unwrap());
        dir.atomic_write(test, b"original").unwrap();
        dir_clone.atomic_write(test, b"clone").unwrap();
        dir_clone.atomic_write(test2, b"clone2").unwrap();
        assert_eq!(dir.atomic_read(test).unwrap(), b"original");
        assert_eq!(& dir_clone.atomic_read(test).unwrap(), b"clone");
        assert_eq!(& dir_clone.atomic_read(test2).unwrap(), b"clone2");
    }
}
