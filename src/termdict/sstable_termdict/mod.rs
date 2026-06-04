use std::io;
mod merger;
use std::iter::ExactSizeIterator;
use common::VInt;
use sstable::value::{ValueReader, ValueWriter};
use sstable::SSTable;
use tantivy_fst::automaton::AlwaysMatch;
pub use self::merger::TermMerger;
use crate::postings::TermInfo;
/// The term dictionary contains all of the terms in
/// `tantivy index` in a sorted manner.
///
/// The `Fst` crate is used to associate terms to their
/// respective `TermOrdinal`. The `TermInfoStore` then makes it
/// possible to fetch the associated `TermInfo`.
pub type TermDictionary = sstable::Dictionary<TermSSTable>;
/// Builder for the new term dictionary.
pub type TermDictionaryBuilder<W> = sstable::Writer<W, TermInfoValueWriter>;
/// `TermStreamer` acts as a cursor over a range of terms of a segment.
/// Terms are guaranteed to be sorted.
pub type TermStreamer<'a, A = AlwaysMatch> = sstable::Streamer<'a, TermSSTable, A>;
/// SSTable used to store TermInfo objects.
#[derive(Clone)]
pub struct TermSSTable;
pub type TermStreamerBuilder<'a, A = AlwaysMatch> = sstable::StreamerBuilder<
    'a,
    TermSSTable,
    A,
>;
impl SSTable for TermSSTable {
    type Value = TermInfo;
    type ValueReader = TermInfoValueReader;
    type ValueWriter = TermInfoValueWriter;
}
#[derive(Default)]
pub struct TermInfoValueReader {
    term_infos: Vec<TermInfo>,
}
impl ValueReader for TermInfoValueReader {
    type Value = TermInfo;
    #[inline(always)]
    fn value(&self, idx: usize) -> &TermInfo {
        panic!("STUB: not implemented");
    }
    fn load(&mut self, mut data: &[u8]) -> io::Result<usize> {
        panic!("STUB: not implemented");
    }
}
#[derive(Default)]
pub struct TermInfoValueWriter {
    term_infos: Vec<TermInfo>,
}
impl ValueWriter for TermInfoValueWriter {
    type Value = TermInfo;
    fn write(&mut self, term_info: &TermInfo) {
        panic!("STUB: not implemented");
    }
    fn serialize_block(&self, buffer: &mut Vec<u8>) {
        panic!("STUB: not implemented");
    }
    fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use sstable::value::{ValueReader, ValueWriter};
    use crate::postings::TermInfo;
    use crate::termdict::sstable_termdict::TermInfoValueReader;
    #[test]
    fn test_block_terminfos() {
        let mut term_info_writer = super::TermInfoValueWriter::default();
        term_info_writer
            .write(
                &TermInfo {
                    doc_freq: 120u32,
                    postings_range: 17..45,
                    positions_range: 10..122,
                },
            );
        term_info_writer
            .write(
                &TermInfo {
                    doc_freq: 10u32,
                    postings_range: 45..450,
                    positions_range: 122..1100,
                },
            );
        term_info_writer
            .write(
                &TermInfo {
                    doc_freq: 17u32,
                    postings_range: 450..462,
                    positions_range: 1100..1302,
                },
            );
        let mut buffer = Vec::new();
        term_info_writer.serialize_block(&mut buffer);
        let mut term_info_reader = TermInfoValueReader::default();
        let num_bytes: usize = term_info_reader.load(&buffer[..]).unwrap();
        assert_eq!(
            term_info_reader.value(0), & TermInfo { doc_freq : 120u32, postings_range :
            17..45, positions_range : 10..122 }
        );
        assert_eq!(buffer.len(), num_bytes);
    }
}
