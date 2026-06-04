use std::io;
use common::{BinarySerializable, FixedSize, HasLen};
use super::{Decompressor, DocStoreVersion, DOC_STORE_VERSION};
use crate::directory::FileSlice;
#[derive(Debug, Clone, PartialEq)]
pub struct DocStoreFooter {
    pub offset: u64,
    pub doc_store_version: DocStoreVersion,
    pub decompressor: Decompressor,
}
/// Serialises the footer to a byte-array
/// - offset : 8 bytes
/// - compressor id: 1 byte
/// - reserved for future use: 15 bytes
impl BinarySerializable for DocStoreFooter {
    fn serialize<W: io::Write + ?Sized>(&self, writer: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn deserialize<R: io::Read>(reader: &mut R) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl FixedSize for DocStoreFooter {
    const SIZE_IN_BYTES: usize = 28;
}
impl DocStoreFooter {
    pub fn new(
        offset: u64,
        decompressor: Decompressor,
        doc_store_version: DocStoreVersion,
    ) -> Self {
        panic!("STUB: not implemented");
    }
    pub fn extract_footer(file: FileSlice) -> io::Result<(DocStoreFooter, FileSlice)> {
        panic!("STUB: not implemented");
    }
}
#[test]
fn doc_store_footer_test() {
    assert_eq!(core::mem::size_of::< DocStoreFooter > (), 16);
}
