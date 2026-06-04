use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock, RwLockWriteGuard};
use std::{io, result};
use crc32fast::Hasher;
use crate::core::MANAGED_FILEPATH;
use crate::directory::error::{DeleteError, LockError, OpenReadError, OpenWriteError};
use crate::directory::footer::{Footer, FooterProxy};
use crate::directory::{
    DirectoryLock, FileHandle, FileSlice, GarbageCollectionResult, Lock, WatchCallback,
    WatchHandle, WritePtr, META_LOCK,
};
use crate::error::DataCorruption;
use crate::Directory;
/// Returns true if the file is "managed".
/// Non-managed file are not subject to garbage collection.
///
/// Filenames that starts by a "." -typically locks-
/// are not managed.
fn is_managed(path: &Path) -> bool {
    panic!("STUB: not implemented");
}
/// Wrapper of directories that keeps track of files created by Tantivy.
///
/// A managed directory is just a wrapper of a directory
/// that keeps a (persisted) list of the files that
/// have been created (and not deleted) by tantivy so far.
///
/// Thanks to this list, it implements a `garbage_collect` method
/// that removes the files that were created by tantivy and are not
/// useful anymore.
#[derive(Debug)]
pub struct ManagedDirectory {
    directory: Box<dyn Directory>,
    meta_informations: Arc<RwLock<MetaInformation>>,
}
#[derive(Debug, Default)]
struct MetaInformation {
    managed_paths: HashSet<PathBuf>,
}
/// Saves the file containing the list of existing files
/// that were created by tantivy.
fn save_managed_paths(
    directory: &dyn Directory,
    wlock: &RwLockWriteGuard<'_, MetaInformation>,
) -> io::Result<()> {
    panic!("STUB: not implemented");
}
impl ManagedDirectory {
    /// Wraps a directory as managed directory.
    pub fn wrap(directory: Box<dyn Directory>) -> crate::Result<ManagedDirectory> {
        panic!("STUB: not implemented");
    }
    /// Garbage collect unused files.
    ///
    /// Removes the files that were created by `tantivy` and are not
    /// used by any segment anymore.
    ///
    /// * `living_files` - List of files that are still used by the index.
    ///
    /// The use a callback ensures that the list of living_files is computed
    /// while we hold the lock on meta.
    ///
    /// This method does not panick nor returns errors.
    /// If a file cannot be deleted (for permission reasons for instance)
    /// an error is simply logged, and the file remains in the list of managed
    /// files.
    pub fn garbage_collect<L: FnOnce() -> HashSet<PathBuf>>(
        &mut self,
        get_living_files: L,
    ) -> crate::Result<GarbageCollectionResult> {
        panic!("STUB: not implemented");
    }
    /// Registers a file as managed
    ///
    /// This method must be called before the file is
    /// actually created to ensure that a failure between
    /// registering the filepath and creating the file
    /// will not lead to garbage files that will
    /// never get removed.
    ///
    /// File starting by "." are reserved to locks.
    /// They are not managed and cannot be subjected
    /// to garbage collection.
    fn register_file_as_managed(&self, filepath: &Path) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Verify checksum of a managed file
    pub fn validate_checksum(&self, path: &Path) -> result::Result<bool, OpenReadError> {
        panic!("STUB: not implemented");
    }
    /// List all managed files
    pub fn list_managed_files(&self) -> HashSet<PathBuf> {
        panic!("STUB: not implemented");
    }
}
impl Directory for ManagedDirectory {
    fn get_file_handle(
        &self,
        path: &Path,
    ) -> Result<Arc<dyn FileHandle>, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn open_read(&self, path: &Path) -> result::Result<FileSlice, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn open_write(&self, path: &Path) -> result::Result<WritePtr, OpenWriteError> {
        panic!("STUB: not implemented");
    }
    fn atomic_write(&self, path: &Path, data: &[u8]) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn atomic_read(&self, path: &Path) -> result::Result<Vec<u8>, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn delete(&self, path: &Path) -> result::Result<(), DeleteError> {
        panic!("STUB: not implemented");
    }
    fn exists(&self, path: &Path) -> Result<bool, OpenReadError> {
        panic!("STUB: not implemented");
    }
    fn acquire_lock(&self, lock: &Lock) -> result::Result<DirectoryLock, LockError> {
        panic!("STUB: not implemented");
    }
    fn watch(&self, watch_callback: WatchCallback) -> crate::Result<WatchHandle> {
        panic!("STUB: not implemented");
    }
    fn sync_directory(&self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
impl Clone for ManagedDirectory {
    fn clone(&self) -> ManagedDirectory {
        panic!("STUB: not implemented");
    }
}
#[cfg(feature = "mmap")]
#[cfg(test)]
mod tests_mmap_specific {
    use std::collections::HashSet;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;
    use crate::directory::{Directory, ManagedDirectory, MmapDirectory, TerminatingWrite};
    #[test]
    fn test_managed_directory() {
        let tempdir = TempDir::new().unwrap();
        let tempdir_path = PathBuf::from(tempdir.path());
        let test_path1: &'static Path = Path::new("some_path_for_test");
        let test_path2: &'static Path = Path::new("some_path_for_test_2");
        {
            let mmap_directory = MmapDirectory::open(&tempdir_path).unwrap();
            let mut managed_directory = ManagedDirectory::wrap(Box::new(mmap_directory))
                .unwrap();
            let write_file = managed_directory.open_write(test_path1).unwrap();
            write_file.terminate().unwrap();
            managed_directory.atomic_write(test_path2, &[0u8, 1u8]).unwrap();
            assert!(managed_directory.exists(test_path1).unwrap());
            assert!(managed_directory.exists(test_path2).unwrap());
            let living_files: HashSet<PathBuf> = [test_path1.to_owned()]
                .iter()
                .cloned()
                .collect();
            assert!(managed_directory.garbage_collect(|| living_files).is_ok());
            assert!(managed_directory.exists(test_path1).unwrap());
            assert!(! managed_directory.exists(test_path2).unwrap());
        }
        {
            let mmap_directory = MmapDirectory::open(&tempdir_path).unwrap();
            let mut managed_directory = ManagedDirectory::wrap(Box::new(mmap_directory))
                .unwrap();
            assert!(managed_directory.exists(test_path1).unwrap());
            assert!(! managed_directory.exists(test_path2).unwrap());
            let living_files: HashSet<PathBuf> = HashSet::new();
            assert!(managed_directory.garbage_collect(|| living_files).is_ok());
            assert!(! managed_directory.exists(test_path1).unwrap());
            assert!(! managed_directory.exists(test_path2).unwrap());
        }
    }
    #[test]
    fn test_managed_directory_gc_while_mmapped() {
        let test_path1: &'static Path = Path::new("some_path_for_test");
        let tempdir = TempDir::new().unwrap();
        let tempdir_path = PathBuf::from(tempdir.path());
        let living_files = HashSet::new();
        let mmap_directory = MmapDirectory::open(tempdir_path).unwrap();
        let mut managed_directory = ManagedDirectory::wrap(Box::new(mmap_directory))
            .unwrap();
        let mut write = managed_directory.open_write(test_path1).unwrap();
        write.write_all(&[0u8, 1u8]).unwrap();
        write.terminate().unwrap();
        assert!(managed_directory.exists(test_path1).unwrap());
        let _mmap_read = managed_directory.open_read(test_path1).unwrap();
        assert!(managed_directory.garbage_collect(|| living_files.clone()).is_ok());
        if cfg!(target_os = "windows") {
            assert!(managed_directory.exists(test_path1).unwrap());
            drop(_mmap_read);
            assert!(managed_directory.garbage_collect(|| living_files).is_ok());
        }
        assert!(! managed_directory.exists(test_path1).unwrap());
    }
}
