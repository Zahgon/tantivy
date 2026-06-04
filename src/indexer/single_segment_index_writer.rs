use std::marker::PhantomData;
use crate::indexer::operation::AddOperation;
use crate::indexer::segment_updater::save_metas;
use crate::indexer::SegmentWriter;
use crate::schema::document::Document;
use crate::{Directory, Index, IndexMeta, Opstamp, Segment, TantivyDocument};
#[doc(hidden)]
pub struct SingleSegmentIndexWriter<D: Document = TantivyDocument> {
    segment_writer: SegmentWriter,
    segment: Segment,
    opstamp: Opstamp,
    _phantom: PhantomData<D>,
}
impl<D: Document> SingleSegmentIndexWriter<D> {
    pub fn new(index: Index, mem_budget: usize) -> crate::Result<Self> {
        panic!("STUB: not implemented");
    }
    pub fn mem_usage(&self) -> usize {
        panic!("STUB: not implemented");
    }
    pub fn add_document(&mut self, document: D) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn finalize(self) -> crate::Result<Index> {
        panic!("STUB: not implemented");
    }
}
