use columnar::{Column, ColumnType};
use rustc_hash::FxHashMap;
use crate::aggregation::agg_data::{
    build_segment_agg_collectors, AggRefNode, AggregationsSegmentCtx,
};
use crate::aggregation::bucket::term_agg::TermsAggregation;
use crate::aggregation::buffered_sub_aggs::{BufferedSubAggs, HighCardBufferedSubAggs};
use crate::aggregation::intermediate_agg_result::{
    IntermediateAggregationResult, IntermediateAggregationResults,
    IntermediateBucketResult, IntermediateKey, IntermediateTermBucketEntry,
    IntermediateTermBucketResult,
};
use crate::aggregation::segment_agg_result::{
    BucketIdProvider, SegmentAggregationCollector,
};
use crate::aggregation::BucketId;
/// Special aggregation to handle missing values for term aggregations.
/// This missing aggregation will check multiple columns for existence.
///
/// This is needed when:
/// - The field is multi-valued and we therefore have multiple columns
/// - The field is not text and missing is provided as string (we cannot use the numeric missing
///   value optimization)
#[derive(Default)]
pub struct MissingTermAggReqData {
    /// The accessors to check for existence of a value.
    pub accessors: Vec<(Column<u64>, ColumnType)>,
    /// The name of the aggregation.
    pub name: String,
    /// The original terms aggregation request.
    pub req: TermsAggregation,
}
impl MissingTermAggReqData {
    /// Estimate the memory consumption of this struct in bytes.
    pub fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
#[derive(Default, Debug, Clone)]
struct MissingCount {
    missing_count: u32,
    bucket_id: BucketId,
}
/// The specialized missing term aggregation.
#[derive(Default, Debug)]
pub struct TermMissingAgg {
    accessor_idx: usize,
    sub_agg: Option<HighCardBufferedSubAggs>,
    /// Idx = parent bucket id, Value = missing count for that bucket
    missing_count_per_bucket: Vec<MissingCount>,
    bucket_id_provider: BucketIdProvider,
}
impl TermMissingAgg {
    pub(crate) fn new(
        agg_data: &mut AggregationsSegmentCtx,
        node: &AggRefNode,
    ) -> crate::Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl SegmentAggregationCollector for TermMissingAgg {
    fn add_intermediate_aggregation_result(
        &mut self,
        agg_data: &AggregationsSegmentCtx,
        results: &mut IntermediateAggregationResults,
        parent_bucket_id: BucketId,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn collect(
        &mut self,
        parent_bucket_id: BucketId,
        docs: &[crate::DocId],
        agg_data: &mut AggregationsSegmentCtx,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn prepare_max_bucket(
        &mut self,
        max_bucket: BucketId,
        _agg_data: &AggregationsSegmentCtx,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn flush(&mut self, agg_data: &mut AggregationsSegmentCtx) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn compute_metric_value(
        &self,
        _bucket_id: BucketId,
        _sub_agg_name: &str,
        _sub_agg_property: &str,
        _agg_data: &AggregationsSegmentCtx,
    ) -> Option<f64> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use crate::aggregation::agg_req::Aggregations;
    use crate::aggregation::tests::exec_request_with_query;
    use crate::schema::{Schema, FAST};
    use crate::{Index, IndexWriter};
    #[test]
    fn terms_aggregation_missing_mixed_type_mult_seg_sub_agg() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let score = schema_builder.add_f64_field("score", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer
            .add_document(doc!(score => 1.0, json => json!({ "mixed_type" : 10.0 })))
            .unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer
            .add_document(doc!(score => 1.0, json => json!({ "mixed_type" : "blue" })))
            .unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.add_document(doc!(json => json!({ "mixed_type" : "red" })))?;
        index_writer.add_document(doc!(json => json!({ "mixed_type" : - 20.5 })))?;
        index_writer.add_document(doc!(json => json!({ "mixed_type" : true })))?;
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, "aggs" : { "sum_score" : { "sum" : { "field" :
                    "score" } } } }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["buckets"] [0] ["sum_score"] ["value"], 15.0);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_mixed_type_sub_agg_reg1() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let score = schema_builder.add_f64_field("score", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer
            .add_document(doc!(score => 1.0, json => json!({ "mixed_type" : 10.0 })))?;
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, "aggs" : { "sum_score" : { "sum" : { "field" :
                    "score" } } } }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["replace_null"] ["buckets"] [0] ["sum_score"] ["value"], 10.0);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_mult_seg_empty() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let score = schema_builder.add_f64_field("score", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, "aggs" : { "sum_score" : { "sum" : { "field" :
                    "score" } } } }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["buckets"] [0] ["sum_score"] ["value"], 15.0);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_single_seg_empty() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let score = schema_builder.add_f64_field("score", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.add_document(doc!(score => 5.0))?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, "aggs" : { "sum_score" : { "sum" : { "field" :
                    "score" } } } }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["buckets"] [0] ["sum_score"] ["value"], 15.0);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_mixed_type_mult_seg() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!(json => json!({ "mixed_type" : 10.0 }))).unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : "blue" })))
            .unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : "red" })))
            .unwrap();
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : - 20.5 })))
            .unwrap();
        index_writer.add_document(doc!(json => json!({ "mixed_type" : true }))).unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, }, "replace_num" : { "terms" : { "field" :
                    "json.mixed_type", "missing" : 1337 }, }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_num"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["replace_num"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_str_on_numeric_field() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!(json => json!({ "mixed_type" : 10.0 }))).unwrap();
        index_writer.add_document(doc!())?;
        index_writer.add_document(doc!())?;
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : - 20.5 })))
            .unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_mixed_type_one_seg() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!(json => json!({ "mixed_type" : 10.0 }))).unwrap();
        index_writer.add_document(doc!())?;
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : "blue" })))
            .unwrap();
        index_writer.add_document(doc!())?;
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : "red" })))
            .unwrap();
        index_writer
            .add_document(doc!(json => json!({ "mixed_type" : - 20.5 })))
            .unwrap();
        index_writer.add_document(doc!(json => json!({ "mixed_type" : true }))).unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "replace_null" : { "terms" : { "field" : "json.mixed_type",
                    "missing" : "NULL" }, }, }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["replace_null"] ["buckets"] [0] ["key"], "NULL");
        assert_eq!(res["replace_null"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["replace_null"] ["sum_other_doc_count"], 0);
        assert_eq!(res["replace_null"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
}
