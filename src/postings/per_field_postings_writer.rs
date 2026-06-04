use crate::postings::json_postings_writer::JsonPostingsWriter;
use crate::postings::postings_writer::SpecializedPostingsWriter;
use crate::postings::recorder::{
    DocIdRecorder, TermFrequencyRecorder, TfAndPositionRecorder,
};
use crate::postings::PostingsWriter;
use crate::schema::{Field, FieldEntry, FieldType, IndexRecordOption, Schema};
pub(crate) struct PerFieldPostingsWriter {
    per_field_postings_writers: Vec<Box<dyn PostingsWriter>>,
}
impl PerFieldPostingsWriter {
    pub fn for_schema(schema: &Schema) -> Self {
        panic!("STUB: not implemented");
    }
    pub(crate) fn get_for_field(&self, field: Field) -> &dyn PostingsWriter {
        panic!("STUB: not implemented");
    }
    pub(crate) fn get_for_field_mut(&mut self, field: Field) -> &mut dyn PostingsWriter {
        panic!("STUB: not implemented");
    }
}
fn posting_writer_from_field_entry(field_entry: &FieldEntry) -> Box<dyn PostingsWriter> {
    panic!("STUB: not implemented");
}
