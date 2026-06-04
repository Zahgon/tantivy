use std::io::Write;
use std::mem;
use std::path::Path;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::Arc;
use std::time::Duration;
use super::*;
#[cfg(feature = "mmap")]
mod mmap_directory_tests {
    use crate::directory::MmapDirectory;
    type DirectoryImpl = MmapDirectory;
    fn make_directory() -> DirectoryImpl {
        panic!("STUB: not implemented");
    }
    #[test]
    fn test_simple() -> crate::Result<()> {
        let directory = make_directory();
        super::test_simple(&directory)
    }
    #[test]
    fn test_write_create_the_file() {
        let directory = make_directory();
        super::test_write_create_the_file(&directory);
    }
    #[test]
    fn test_rewrite_forbidden() -> crate::Result<()> {
        let directory = make_directory();
        super::test_rewrite_forbidden(&directory)?;
        Ok(())
    }
    #[test]
    fn test_directory_delete() -> crate::Result<()> {
        let directory = make_directory();
        super::test_directory_delete(&directory)?;
        Ok(())
    }
    #[test]
    fn test_lock_non_blocking() {
        let directory = make_directory();
        super::test_lock_non_blocking(&directory);
    }
    #[test]
    fn test_lock_blocking() {
        let directory = make_directory();
        super::test_lock_blocking(&directory);
    }
    #[test]
    fn test_watch() {
        let directory = make_directory();
        super::test_watch(&directory);
    }
}
mod ram_directory_tests {
    use crate::directory::RamDirectory;
    type DirectoryImpl = RamDirectory;
    fn make_directory() -> DirectoryImpl {
        panic!("STUB: not implemented");
    }
    #[test]
    fn test_simple() -> crate::Result<()> {
        let directory = make_directory();
        super::test_simple(&directory)
    }
    #[test]
    fn test_write_create_the_file() {
        let directory = make_directory();
        super::test_write_create_the_file(&directory);
    }
    #[test]
    fn test_rewrite_forbidden() -> crate::Result<()> {
        let directory = make_directory();
        super::test_rewrite_forbidden(&directory)?;
        Ok(())
    }
    #[test]
    fn test_directory_delete() -> crate::Result<()> {
        let directory = make_directory();
        super::test_directory_delete(&directory)?;
        Ok(())
    }
    #[test]
    fn test_lock_non_blocking() {
        let directory = make_directory();
        super::test_lock_non_blocking(&directory);
    }
    #[test]
    fn test_lock_blocking() {
        let directory = make_directory();
        super::test_lock_blocking(&directory);
    }
    #[test]
    fn test_watch() {
        let directory = make_directory();
        super::test_watch(&directory);
    }
}
fn test_simple(directory: &dyn Directory) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
fn test_rewrite_forbidden(directory: &dyn Directory) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
fn test_write_create_the_file(directory: &dyn Directory) {
    panic!("STUB: not implemented");
}
fn test_directory_delete(directory: &dyn Directory) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
fn test_watch(directory: &dyn Directory) {
    panic!("STUB: not implemented");
}
fn test_lock_non_blocking(directory: &dyn Directory) {
    panic!("STUB: not implemented");
}
fn test_lock_blocking(directory: &dyn Directory) {
    panic!("STUB: not implemented");
}
