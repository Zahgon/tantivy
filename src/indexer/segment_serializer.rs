use common::TerminatingWrite;
use crate::directory::WritePtr;
use crate::fieldnorm::FieldNormsSerializer;
use crate::index::{Segment, SegmentComponent};
use crate::postings::InvertedIndexSerializer;
use crate::store::StoreWriter;
/// Segment serializer is in charge of laying out on disk
/// the data accumulated and sorted by the `SegmentWriter`.
pub struct SegmentSerializer {
    segment: Segment,
    pub(crate) store_writer: StoreWriter,
    fast_field_write: WritePtr,
    fieldnorms_serializer: Option<FieldNormsSerializer>,
    postings_serializer: InvertedIndexSerializer,
}
impl SegmentSerializer {
    /// Creates a new `SegmentSerializer`.
    pub fn for_segment(mut segment: Segment) -> crate::Result<SegmentSerializer> {
        panic!("STUB: not implemented");
    }
    /// The memory used (inclusive childs)
    pub fn mem_usage(&self) -> usize {
        panic!("STUB: not implemented");
    }
    pub fn segment(&self) -> &Segment {
        panic!("STUB: not implemented");
    }
    /// Accessor to the `PostingsSerializer`.
    pub fn get_postings_serializer(&mut self) -> &mut InvertedIndexSerializer {
        panic!("STUB: not implemented");
    }
    /// Accessor to the `FastFieldSerializer`.
    pub fn get_fast_field_write(&mut self) -> &mut WritePtr {
        panic!("STUB: not implemented");
    }
    /// Extract the field norm serializer.
    ///
    /// Note the fieldnorms serializer can only be extracted once.
    pub fn extract_fieldnorms_serializer(&mut self) -> Option<FieldNormsSerializer> {
        panic!("STUB: not implemented");
    }
    /// Accessor to the `StoreWriter`.
    pub fn get_store_writer(&mut self) -> &mut StoreWriter {
        panic!("STUB: not implemented");
    }
    /// Finalize the segment serialization.
    pub fn close(mut self) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
