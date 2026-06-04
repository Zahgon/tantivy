use std::cell::RefCell;
use crate::docset::DocSet;
use crate::postings::Postings;
use crate::query::BitSetDocSet;
use crate::DocId;
/// Creates a `Posting` that uses the bitset for hits and the docsets for PostingLists.
///
/// It is used for the regex phrase query, where we need the union of a large amount of
/// terms, but need to keep the docsets for the postings.
pub struct BitSetPostingUnion<TDocSet> {
    /// The docsets are required to load positions
    ///
    /// RefCell because we mutate in term_freq
    docsets: RefCell<Vec<TDocSet>>,
    /// The already unionized BitSet of the docsets
    bitset: BitSetDocSet,
}
impl<TDocSet: DocSet> BitSetPostingUnion<TDocSet> {
    pub(crate) fn build(
        docsets: Vec<TDocSet>,
        bitset: BitSetDocSet,
    ) -> BitSetPostingUnion<TDocSet> {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: Postings> Postings for BitSetPostingUnion<TDocSet> {
    fn term_freq(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn append_positions_with_offset(&mut self, offset: u32, output: &mut Vec<u32>) {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet> DocSet for BitSetPostingUnion<TDocSet> {
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
    fn doc(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn size_hint(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn count_including_deleted(&mut self) -> u32 {
        panic!("STUB: not implemented");
    }
}
