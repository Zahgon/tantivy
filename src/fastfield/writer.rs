use std::io;
use columnar::{ColumnarWriter, NumericalValue};
use common::{DateTimePrecision, JsonPathWriter};
use tokenizer_api::Token;
use crate::schema::document::{Document, ReferenceValue, ReferenceValueLeaf, Value};
use crate::schema::{value_type_to_column_type, Field, FieldType, Schema, Type};
use crate::tokenizer::{TextAnalyzer, TokenizerManager};
use crate::{DocId, TantivyError};
/// Only index JSON down to a depth of 20.
/// This is mostly to guard us from a stack overflow triggered by malicious input.
const JSON_DEPTH_LIMIT: usize = 20;
/// The `FastFieldsWriter` groups all of the fast field writers.
pub struct FastFieldsWriter {
    columnar_writer: ColumnarWriter,
    fast_field_names: Vec<Option<String>>,
    per_field_tokenizer: Vec<Option<TextAnalyzer>>,
    date_precisions: Vec<DateTimePrecision>,
    expand_dots: Vec<bool>,
    num_docs: DocId,
    json_path_buffer: JsonPathWriter,
}
impl FastFieldsWriter {
    /// Create all `FastFieldWriter` required by the schema.
    #[cfg(test)]
    pub fn from_schema(schema: &Schema) -> crate::Result<FastFieldsWriter> {
        FastFieldsWriter::from_schema_and_tokenizer_manager(
            schema,
            TokenizerManager::new(),
        )
    }
    /// Create all `FastFieldWriter` required by the schema.
    pub fn from_schema_and_tokenizer_manager(
        schema: &Schema,
        tokenizer_manager: TokenizerManager,
    ) -> crate::Result<FastFieldsWriter> {
        panic!("STUB: not implemented");
    }
    /// The memory used (inclusive childs)
    pub fn mem_usage(&self) -> usize {
        panic!("STUB: not implemented");
    }
    /// Indexes all of the fastfields of a new document.
    pub fn add_document<D: Document>(&mut self, doc: &D) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn add_doc_value<'a, V: Value<'a>>(
        &mut self,
        doc_id: DocId,
        field: Field,
        value: V,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Serializes all of the `FastFieldWriter`s by pushing them in
    /// order to the fast field serializer.
    pub fn serialize(mut self, wrt: &mut dyn io::Write) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
fn record_json_obj_to_columnar_writer<'a, V: Value<'a>>(
    doc: DocId,
    json_visitor: V::ObjectIter,
    remaining_depth_limit: usize,
    json_path_buffer: &mut JsonPathWriter,
    columnar_writer: &mut columnar::ColumnarWriter,
    tokenizer: &mut Option<TextAnalyzer>,
) {
    panic!("STUB: not implemented");
}
fn record_json_value_to_columnar_writer<'a, V: Value<'a>>(
    doc: DocId,
    json_val: V,
    mut remaining_depth_limit: usize,
    json_path_writer: &mut JsonPathWriter,
    columnar_writer: &mut columnar::ColumnarWriter,
    tokenizer: &mut Option<TextAnalyzer>,
) {
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use columnar::{Column, ColumnarReader, ColumnarWriter, StrColumn};
    use common::JsonPathWriter;
    use super::record_json_value_to_columnar_writer;
    use crate::fastfield::writer::JSON_DEPTH_LIMIT;
    use crate::DocId;
    fn test_columnar_from_jsons_aux(
        json_docs: &[serde_json::Value],
        expand_dots: bool,
    ) -> ColumnarReader {
        let mut columnar_writer = ColumnarWriter::default();
        let mut json_path = JsonPathWriter::default();
        json_path.set_expand_dots(expand_dots);
        for (doc, json_doc) in json_docs.iter().enumerate() {
            record_json_value_to_columnar_writer(
                doc as u32,
                json_doc,
                JSON_DEPTH_LIMIT,
                &mut json_path,
                &mut columnar_writer,
                &mut None,
            );
        }
        let mut buffer = Vec::new();
        columnar_writer.serialize(json_docs.len() as DocId, &mut buffer).unwrap();
        ColumnarReader::open(buffer).unwrap()
    }
    #[test]
    fn test_json_fastfield_record_simple() {
        let json_doc = serde_json::json!(
            { "float" : 1.02, "text" : "hello happy tax payer", "nested" : { "child" : 3,
            "child2" : 5 }, "arr" : ["hello", "happy", "tax", "payer"] }
        );
        let columnar_reader = test_columnar_from_jsons_aux(&[json_doc], false);
        let columns = columnar_reader.list_columns().unwrap();
        {
            assert_eq!(columns[0].0, "arr");
            let column_arr_opt: Option<StrColumn> = columns[0].1.open().unwrap().into();
            assert!(column_arr_opt.unwrap().term_ords(0).eq([1, 0, 3, 2].into_iter()));
        }
        {
            assert_eq!(columns[1].0, "float");
            let column_float_opt: Option<Column<f64>> = columns[1]
                .1
                .open()
                .unwrap()
                .into();
            assert!(
                column_float_opt.unwrap().values_for_doc(0).eq([1.02f64].into_iter())
            );
        }
        {
            assert_eq!(columns[2].0, "nested\u{1}child");
            let column_nest_child_opt: Option<Column<i64>> = columns[2]
                .1
                .open()
                .unwrap()
                .into();
            assert!(
                column_nest_child_opt.unwrap().values_for_doc(0).eq([3].into_iter())
            );
        }
        {
            assert_eq!(columns[3].0, "nested\u{1}child2");
            let column_nest_child2_opt: Option<Column<i64>> = columns[3]
                .1
                .open()
                .unwrap()
                .into();
            assert!(
                column_nest_child2_opt.unwrap().values_for_doc(0).eq([5].into_iter())
            );
        }
        {
            assert_eq!(columns[4].0, "text");
            let column_text_opt: Option<StrColumn> = columns[4].1.open().unwrap().into();
            assert!(column_text_opt.unwrap().term_ords(0).eq([0].into_iter()));
        }
    }
    #[test]
    fn test_json_fastfield_deep_obj() {
        let json_doc = serde_json::json!(
            { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a"
            : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : { "a" : {
            "depth_accepted" : 19, "a" : { "depth_truncated" : 20 } } } } } } } } } } } }
            } } } } } } } }
        );
        let columnar_reader = test_columnar_from_jsons_aux(&[json_doc], false);
        let columns = columnar_reader.list_columns().unwrap();
        assert_eq!(columns.len(), 1);
        assert!(columns[0].0.ends_with("a\u{1}a\u{1}a\u{1}depth_accepted"));
    }
    #[test]
    fn test_json_fastfield_deep_arr() {
        let json_doc = json!(
            { "obj" : [[[[[, [[[[[, [[[[[, [[18, [19, [20]]]]]]]]]]]]]]]]]]] }
        );
        let columnar_reader = test_columnar_from_jsons_aux(&[json_doc], false);
        let columns = columnar_reader.list_columns().unwrap();
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].0, "obj");
        let dynamic_column = columns[0].1.open().unwrap();
        let col: Option<Column<i64>> = dynamic_column.into();
        let vals: Vec<i64> = col.unwrap().values_for_doc(0).collect();
        assert_eq!(& vals, & [18, 19])
    }
    #[test]
    fn test_json_fast_field_do_not_expand_dots() {
        let json_doc = json!({ "field.with.dots" : { "child.with.dot" : "hello" } });
        let columnar_reader = test_columnar_from_jsons_aux(&[json_doc], false);
        let columns = columnar_reader.list_columns().unwrap();
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].0, "field.with.dots\u{1}child.with.dot");
    }
    #[test]
    fn test_json_fast_field_expand_dots() {
        let json_doc = json!({ "field.with.dots" : { "child.with.dot" : "hello" } });
        let columnar_reader = test_columnar_from_jsons_aux(&[json_doc], true);
        let columns = columnar_reader.list_columns().unwrap();
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].0, "field\u{1}with\u{1}dots\u{1}child\u{1}with\u{1}dot");
    }
}
