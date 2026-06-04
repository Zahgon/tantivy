use std::io::BufRead;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, io, thread};
use crc32fast::Hasher;
use crate::directory::{WatchCallback, WatchCallbackList, WatchHandle};
const POLLING_INTERVAL: Duration = Duration::from_millis(
    if cfg!(test) { 1 } else { 500 },
);
pub struct FileWatcher {
    path: Arc<Path>,
    callbacks: Arc<WatchCallbackList>,
    state: Arc<AtomicUsize>,
}
impl FileWatcher {
    pub fn new(path: &Path) -> FileWatcher {
        panic!("STUB: not implemented");
    }
    pub fn spawn(&self) {
        panic!("STUB: not implemented");
    }
    pub fn watch(&self, callback: WatchCallback) -> WatchHandle {
        panic!("STUB: not implemented");
    }
    fn compute_checksum(path: &Path) -> Result<u32, io::Error> {
        panic!("STUB: not implemented");
    }
}
impl Drop for FileWatcher {
    fn drop(&mut self) {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::mem;
    use super::*;
    use crate::directory::mmap_directory::atomic_write;
    #[test]
    fn test_file_watcher_drop_watcher() -> crate::Result<()> {
        let tmp_dir = tempfile::TempDir::new()?;
        let tmp_file = tmp_dir.path().join("watched.txt");
        let counter: Arc<AtomicUsize> = Default::default();
        let (tx, rx) = crossbeam_channel::unbounded();
        let timeout = Duration::from_millis(100);
        let watcher = FileWatcher::new(&tmp_file);
        let state = watcher.state.clone();
        assert_eq!(state.load(Ordering::SeqCst), 0);
        let counter_clone = counter.clone();
        let _handle = watcher
            .watch(
                WatchCallback::new(move || {
                    let val = counter_clone.fetch_add(1, Ordering::SeqCst);
                    tx.send(val + 1).unwrap();
                }),
            );
        assert_eq!(counter.load(Ordering::SeqCst), 0);
        assert_eq!(state.load(Ordering::SeqCst), 1);
        atomic_write(&tmp_file, b"foo")?;
        assert_eq!(rx.recv_timeout(timeout), Ok(1));
        atomic_write(&tmp_file, b"foo")?;
        assert!(rx.recv_timeout(timeout).is_err());
        atomic_write(&tmp_file, b"bar")?;
        assert_eq!(rx.recv_timeout(timeout), Ok(2));
        mem::drop(watcher);
        atomic_write(&tmp_file, b"qux")?;
        thread::sleep(Duration::from_millis(10));
        assert_eq!(counter.load(Ordering::SeqCst), 2);
        assert_eq!(state.load(Ordering::SeqCst), 2);
        Ok(())
    }
    #[test]
    fn test_file_watcher_drop_handle() -> crate::Result<()> {
        let tmp_dir = tempfile::TempDir::new()?;
        let tmp_file = tmp_dir.path().join("watched.txt");
        let counter: Arc<AtomicUsize> = Default::default();
        let (tx, rx) = crossbeam_channel::unbounded();
        let timeout = Duration::from_millis(100);
        let watcher = FileWatcher::new(&tmp_file);
        let state = watcher.state.clone();
        assert_eq!(state.load(Ordering::SeqCst), 0);
        let counter_clone = counter.clone();
        let handle = watcher
            .watch(
                WatchCallback::new(move || {
                    let val = counter_clone.fetch_add(1, Ordering::SeqCst);
                    tx.send(val + 1).unwrap();
                }),
            );
        assert_eq!(counter.load(Ordering::SeqCst), 0);
        assert_eq!(state.load(Ordering::SeqCst), 1);
        atomic_write(&tmp_file, b"foo")?;
        assert_eq!(rx.recv_timeout(timeout), Ok(1));
        mem::drop(handle);
        atomic_write(&tmp_file, b"qux")?;
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        assert_eq!(state.load(Ordering::SeqCst), 1);
        Ok(())
    }
}
