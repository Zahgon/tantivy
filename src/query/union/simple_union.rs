use crate::docset::{DocSet, TERMINATED};
use crate::postings::Postings;
use crate::DocId;
/// A `SimpleUnion` is a `DocSet` that is the union of multiple `DocSet`.
/// Unlike `BufferedUnion`, it doesn't do any horizon precomputation.
///
/// For that reason SimpleUnion is a good choice for queries that skip a lot.
pub struct SimpleUnion<TDocSet> {
    docsets: Vec<TDocSet>,
    doc: DocId,
}
impl<TDocSet: DocSet> SimpleUnion<TDocSet> {
    pub(crate) fn build(mut docsets: Vec<TDocSet>) -> SimpleUnion<TDocSet> {
        panic!("STUB: not implemented");
    }
    fn initialize_first_doc_id(&mut self) {
        panic!("STUB: not implemented");
    }
    fn advance_to_next(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: Postings> Postings for SimpleUnion<TDocSet> {
    fn term_freq(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn append_positions_with_offset(&mut self, offset: u32, output: &mut Vec<u32>) {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet> DocSet for SimpleUnion<TDocSet> {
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
    fn cost(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    fn count_including_deleted(&mut self) -> u32 {
        panic!("STUB: not implemented");
    }
}
