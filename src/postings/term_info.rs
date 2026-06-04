use std::io;
use std::ops::Range;
use common::{BinarySerializable, FixedSize};
/// `TermInfo` wraps the metadata associated with a Term.
/// It is segment-local.
#[derive(Debug, Default, Eq, PartialEq, Clone)]
pub struct TermInfo {
    /// Number of documents in the segment containing the term
    pub doc_freq: u32,
    /// Byte range of the posting list within the postings (`.idx`) file.
    pub postings_range: Range<usize>,
    /// Byte range of the positions of this terms in the positions (`.pos`) file.
    pub positions_range: Range<usize>,
}
impl TermInfo {
    pub(crate) fn posting_num_bytes(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    pub(crate) fn positions_num_bytes(&self) -> u32 {
        panic!("STUB: not implemented");
    }
}
impl FixedSize for TermInfo {
    /// Size required for the binary serialization of a `TermInfo` object.
    /// This is large, but in practise, `TermInfo` are encoded in blocks and
    /// only the first `TermInfo` of a block is serialized uncompressed.
    /// The subsequent `TermInfo` are delta encoded and bitpacked.
    const SIZE_IN_BYTES: usize = 3 * u32::SIZE_IN_BYTES + 2 * u64::SIZE_IN_BYTES;
}
impl BinarySerializable for TermInfo {
    fn serialize<W: io::Write + ?Sized>(&self, writer: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn deserialize<R: io::Read>(reader: &mut R) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::TermInfo;
    use crate::tests::fixed_size_test;
    #[test]
    fn test_fixed_size() {
        fixed_size_test::<TermInfo>();
    }
}
