use std::path::PathBuf;
use schema::*;
use crate::*;
fn create_index(path: &str) {
    panic!("STUB: not implemented");
}
#[test]
/// Writes an Index for the current INDEX_FORMAT_VERSION to disk.
fn create_format() {
    let version = INDEX_FORMAT_VERSION.to_string();
    let file_path = path_for_version(&version);
    if PathBuf::from(file_path.clone()).exists() {
        return;
    }
    create_index(&file_path);
}
fn path_for_version(version: &str) -> String {
    panic!("STUB: not implemented");
}
/// feature flag quickwit uses a different dictionary type
#[test]
#[cfg(not(feature = "quickwit"))]
fn test_format_6() {
    let path = path_for_version("6");
    let index = Index::open_in_dir(path).expect("Failed to open index");
    assert_date_time_precision(&index, DateTimePrecision::Microseconds);
}
/// feature flag quickwit uses a different dictionary type
#[test]
#[cfg(not(feature = "quickwit"))]
fn test_format_7() {
    let path = path_for_version("7");
    let index = Index::open_in_dir(path).expect("Failed to open index");
    assert_date_time_precision(&index, DateTimePrecision::Nanoseconds);
}
#[cfg(not(feature = "quickwit"))]
fn assert_date_time_precision(index: &Index, doc_store_precision: DateTimePrecision) {
    panic!("STUB: not implemented");
}
