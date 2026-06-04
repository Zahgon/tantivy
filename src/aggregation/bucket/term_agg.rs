use std::fmt::Debug;
use std::net::Ipv6Addr;
use columnar::column_values::CompactSpaceU64Accessor;
use columnar::{
    Column, ColumnType, Dictionary, MonotonicallyMappableToU128,
    MonotonicallyMappableToU64, NumericalValue, StrColumn,
};
use common::{BitSet, TinySet};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use super::{CustomOrder, Order, OrderTarget};
use crate::aggregation::agg_data::{
    build_segment_agg_collectors, AggRefNode, AggregationsSegmentCtx,
};
use crate::aggregation::agg_limits::MemoryConsumption;
use crate::aggregation::agg_req::Aggregations;
use crate::aggregation::buffered_sub_aggs::{
    BufferedSubAggs, HighCardSubAggBuffer, LowCardBufferedSubAggs, LowCardSubAggBuffer,
    SubAggBuffer,
};
use crate::aggregation::intermediate_agg_result::{
    IntermediateAggregationResult, IntermediateAggregationResults,
    IntermediateBucketResult, IntermediateKey, IntermediateTermBucketEntry,
    IntermediateTermBucketResult,
};
use crate::aggregation::segment_agg_result::{
    BucketIdProvider, SegmentAggregationCollector,
};
use crate::aggregation::{format_date, BucketId, Key};
use crate::error::DataCorruption;
use crate::TantivyError;
/// Contains all information required by the SegmentTermCollector to perform the
/// terms aggregation on a segment.
#[derive(Debug, Clone)]
pub struct TermsAggReqData {
    /// The column accessor to access the fast field values.
    pub accessor: Column<u64>,
    /// The type of the column.
    pub column_type: ColumnType,
    /// The string dictionary column if the field is of type text.
    pub str_dict_column: Option<StrColumn>,
    /// The missing value as u64 value.
    pub missing_value_for_accessor: Option<u64>,
    /// Used to build the correct nested result when we have an empty result.
    pub sug_aggregations: Aggregations,
    /// The name of the aggregation.
    pub name: String,
    /// The normalized term aggregation request.
    pub req: TermsAggregationInternal,
    /// Preloaded allowed term ords (string columns only). If set, only ords present are collected.
    pub allowed_term_ids: Option<BitSet>,
    /// True if this terms aggregation is at the top level of the aggregation tree (not nested).
    pub is_top_level: bool,
}
impl TermsAggReqData {
    /// Estimate the memory consumption of this struct in bytes.
    pub fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
/// Creates a bucket for every unique term and counts the number of occurrences.
/// Note that doc_count in the response buckets equals term count here.
///
/// If the text is untokenized and single value, that means one term per document and therefore it
/// is in fact doc count.
///
/// ## Prerequisite
/// Term aggregations work only on [fast fields](`crate::fastfield`) of type `u64`, `f64`, `i64` and
/// text.
///
/// ## Document count error
/// To improve performance, results from one segment are cut off at `segment_size`. On a index with
/// a single segment this is fine. When combining results of multiple segments, terms that
/// don't make it in the top n of a shard increase the theoretical upper bound error by lowest
/// term-count.
///
/// Even with a larger `segment_size` value, doc_count values for a terms aggregation may be
/// approximate. As a result, any sub-aggregations on the terms aggregation may also be approximate.
/// `sum_other_doc_count` is the number of documents that didn’t make it into the top size
/// terms. If this is greater than 0, you can be sure that the terms agg had to throw away some
/// buckets, either because they didn’t fit into size on the root node or they didn’t fit into
/// `segment_size` on the segment node.
///
/// ## Per bucket document count error
/// If you set the `show_term_doc_count_error` parameter to true, the terms aggregation will include
/// doc_count_error_upper_bound, which is an upper bound to the error on the doc_count returned by
/// each segment. It’s the sum of the size of the largest bucket on each segment that didn’t fit
/// into segment_size.
///
/// Result type is [`BucketResult`](crate::aggregation::agg_result::BucketResult) with
/// [`BucketEntry`](crate::aggregation::agg_result::BucketEntry) on the
/// `AggregationCollector`.
///
/// Result type is
/// [`IntermediateBucketResult`](crate::aggregation::intermediate_agg_result::IntermediateBucketResult) with
/// [`IntermediateTermBucketEntry`](crate::aggregation::intermediate_agg_result::IntermediateTermBucketEntry) on the
/// `DistributedAggregationCollector`.
///
/// # Limitations/Compatibility
///
/// Each segment returns up to [segment_size](TermsAggregation::segment_size) results. This
/// differences to elasticsearch behaviour.
///
/// # Request JSON Format
/// ```json
/// {
///     "genres": {
///         "terms":{ "field": "genre" }
///     }
/// }
/// ```
///
/// /// # Response JSON Format
/// ```json
/// {
///     ...
///     "aggregations": {
///         "genres": {
///             "doc_count_error_upper_bound": 0,
///             "sum_other_doc_count": 0,
///             "buckets": [
///                 { "key": "drumnbass", "doc_count": 6 },
///                 { "key": "raggae", "doc_count": 4 },
///                 { "key": "jazz", "doc_count": 2 }
///             ]
///         }
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum IncludeExcludeParam {
    /// A single string pattern is treated as regex.
    Regex(String),
    /// An array of strings is treated as exact values.
    Values(Vec<String>),
}
impl Serialize for IncludeExcludeParam {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        panic!("STUB: not implemented");
    }
}
impl<'de> Deserialize<'de> for IncludeExcludeParam {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        panic!("STUB: not implemented");
    }
}
/// The terms aggregation allows you to group documents by unique values of a field.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TermsAggregation {
    /// The field to aggregate on.
    pub field: String,
    /// By default, the top 10 terms with the most documents are returned.
    /// Larger values for size are more expensive.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub size: Option<u32>,
    /// To get more accurate results, we fetch more than `size` from each segment.
    ///
    /// Increasing this value is will increase the cost for more accuracy.
    ///
    /// Defaults to 10 * size.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    #[serde(alias = "shard_size")]
    #[serde(alias = "split_size")]
    pub segment_size: Option<u32>,
    /// If you set the `show_term_doc_count_error` parameter to true, the terms aggregation will
    /// include doc_count_error_upper_bound, which is an upper bound to the error on the
    /// doc_count returned by each shard. It’s the sum of the size of the largest bucket on
    /// each segment that didn’t fit into `shard_size`.
    ///
    /// Defaults to true when ordering by count desc.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub show_term_doc_count_error: Option<bool>,
    /// Filter all terms that are lower than `min_doc_count`. Defaults to 1.
    ///
    /// **Expensive**: When set to 0, this will return all terms in the field.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub min_doc_count: Option<u64>,
    /// Set the order. `String` is here a target, which is either "_count", "_key", or the name of
    /// a metric sub_aggregation.
    ///
    /// Single value metrics like average can be addressed by its name.
    /// Multi value metrics like stats are required to address their field by name e.g.
    /// "stats.avg"
    ///
    /// Examples in JSON format:
    /// { "_count": "asc" }
    /// { "_key": "asc" }
    /// { "average_price": "asc" }
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub order: Option<CustomOrder>,
    /// The missing parameter defines how documents that are missing a value should be treated.
    /// By default they will be ignored but it is also possible to treat them as if they had a
    /// value. Examples in JSON format:
    /// { "missing": "NO_DATA" }
    ///
    /// # Internal
    ///
    /// Internally, `missing` requires some specialized handling in some scenarios.
    ///
    /// Simple Case:
    /// In the simplest case, we can just put the missing value in the termmap and use that. In
    /// case of text we put a special u64::MAX and replace it at the end with the actual
    /// missing value, when loading the text.
    /// Special Case 1:
    /// If we have multiple columns on one field, we need to have a union on the indices on both
    /// columns, to find docids without a value. That requires a special missing aggregation.
    /// Special Case 2: if the key is of type text and the column is numerical, we also need to use
    /// the special missing aggregation, since there is no mechanism in the numerical column to
    /// add text.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub missing: Option<Key>,
    /// Include terms by either regex (single string) or exact values (array).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub include: Option<IncludeExcludeParam>,
    /// Exclude terms by either regex (single string) or exact values (array).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub exclude: Option<IncludeExcludeParam>,
}
/// Same as TermsAggregation, but with populated defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct TermsAggregationInternal {
    /// The field to aggregate on.
    pub field: String,
    /// By default, the top 10 terms with the most documents are returned.
    /// Larger values for size are more expensive.
    ///
    /// Defaults to 10.
    pub size: u32,
    /// If you set the `show_term_doc_count_error` parameter to true, the terms aggregation will
    /// include doc_count_error_upper_bound, which is an upper bound to the error on the
    /// doc_count returned by each shard. It’s the sum of the size of the largest bucket on
    /// each segment that didn’t fit into `segment_size`.
    pub show_term_doc_count_error: bool,
    /// The get more accurate results, we fetch more than `size` from each segment.
    ///
    /// Increasing this value is will increase the cost for more accuracy.
    pub segment_size: u32,
    /// Filter all terms that are lower than `min_doc_count`. Defaults to 1.
    ///
    /// *Expensive*: When set to 0, this will return all terms in the field.
    pub min_doc_count: u64,
    /// Set the order. `String` is here a target, which is either "_count", "_key", or the name of
    /// a metric sub_aggregation.
    pub order: CustomOrder,
    /// The missing parameter defines how documents that are missing a value should be treated.
    pub missing: Option<Key>,
}
impl TermsAggregationInternal {
    pub(crate) fn from_req(req: &TermsAggregation) -> Self {
        panic!("STUB: not implemented");
    }
}
/// The treshold for maximum number of terms to use a Vec-backed bucket storage.
/// TODO: Benchmark to validate the threshold
pub const MAX_NUM_TERMS_FOR_VEC: u64 = 100;
/// Build a concrete `SegmentTermCollector` with either a Vec- or HashMap-backed
/// bucket storage, depending on the column type and aggregation level.
pub(crate) fn build_segment_term_collector(
    req_data: &mut AggregationsSegmentCtx,
    node: &AggRefNode,
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
#[derive(Debug, Clone, Copy, Default)]
struct Bucket {
    pub count: u32,
    pub bucket_id: BucketId,
}
impl Bucket {
    #[inline(always)]
    fn new(bucket_id: BucketId) -> Self {
        panic!("STUB: not implemented");
    }
}
/// Abstraction over the storage used for term buckets (counts only).
trait TermAggregationMap: Clone + Debug + 'static {
    /// Create a new instance with a strict upper bound on term ids.
    fn new(max_term_id: u64, bucket_id_provider: &mut BucketIdProvider) -> Self;
    /// Estimate the memory consumption of this struct in bytes.
    fn get_memory_consumption(&self) -> usize;
    /// Increments the count and returns the bucket_id associated to a given term_id.
    fn term_entry(
        &mut self,
        term_id: u64,
        bucket_id_provider: &mut BucketIdProvider,
    ) -> BucketId;
    /// Returns the term aggregation as a vector of (term_id, bucket) pairs,
    /// in any order.
    fn into_vec(self) -> Vec<(u64, Bucket)>;
}
#[derive(Clone, Debug)]
struct HashMapTermBuckets {
    bucket_map: FxHashMap<u64, Bucket>,
}
impl Default for HashMapTermBuckets {
    #[inline(always)]
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
const PAGE_SHIFT: usize = 10;
const PAGE_SIZE: usize = 1 << PAGE_SHIFT;
const PAGE_MASK: usize = PAGE_SIZE - 1;
const BITMASK_LEN: usize = PAGE_SIZE / 64;
#[derive(Clone, Debug)]
struct Page {
    /// Bitmask indicating which offsets are present.
    /// It is chunked into TinySet words.
    presence: [TinySet; BITMASK_LEN],
    data: [Bucket; PAGE_SIZE],
}
impl Page {
    fn new() -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn is_set(&self, offset: usize) -> bool {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn set_present(&mut self, offset: usize) {
        panic!("STUB: not implemented");
    }
    fn collect_items(&self, base_term_id: u64, result: &mut Vec<(u64, Bucket)>) {
        panic!("STUB: not implemented");
    }
}
/// A paged term map implementation for moderate sized term id sets.
/// Uses a fixed size vector of pages, each page containing a fixed size array of buckets.
///
/// Each page covers a range of term ids. Pages are allocated on demand.
/// This implementation is more memory efficient than a full Vec for high cardinality term id sets,
///
/// It has a fixed cost of `num_pages * 8 bytes` for the page directory.
/// For 1 million terms, this is 8 * 1024 = 8KB.
///
/// Note that for nested aggregations we create one TermAggregationMap per parent bucket.
/// For example, with 100 parent buckets and 1 million terms, this is 800KB overhead for the page
/// directories only. Therefore, this implementation is only enabled for top-level aggregations
/// TODO: pass expected number of buckets from parent instead of strict is_top_level flag.
#[derive(Clone, Debug, Default)]
struct PagedTermMap {
    pages: Vec<Option<Box<Page>>>,
    mem_usage: usize,
}
impl PagedTermMap {}
impl TermAggregationMap for PagedTermMap {
    #[inline]
    fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn term_entry(
        &mut self,
        term_id: u64,
        bucket_id_provider: &mut BucketIdProvider,
    ) -> BucketId {
        panic!("STUB: not implemented");
    }
    fn into_vec(self) -> Vec<(u64, Bucket)> {
        panic!("STUB: not implemented");
    }
    /// Initialize with a strict upper bound.
    /// Panics if you try to insert a term_id > max_term_id.
    fn new(max_term_id: u64, _bucket_id_provider: &mut BucketIdProvider) -> Self {
        panic!("STUB: not implemented");
    }
}
impl TermAggregationMap for HashMapTermBuckets {
    #[inline]
    fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    fn term_entry(
        &mut self,
        term_id: u64,
        bucket_id_provider: &mut BucketIdProvider,
    ) -> BucketId {
        panic!("STUB: not implemented");
    }
    fn into_vec(self) -> Vec<(u64, Bucket)> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn new(_max_term_id: u64, _bucket_id_provider: &mut BucketIdProvider) -> Self {
        panic!("STUB: not implemented");
    }
}
/// An optimized term map implementation for a compact set of term ordinals.
#[derive(Clone, Debug)]
struct VecTermBucketsNoAgg {
    buckets: Vec<u32>,
}
impl TermAggregationMap for VecTermBucketsNoAgg {
    /// Estimate the memory consumption of this struct in bytes.
    fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
    /// Add an occurrence of the given term id.
    #[inline(always)]
    fn term_entry(
        &mut self,
        term_id: u64,
        _bucket_id_provider: &mut BucketIdProvider,
    ) -> BucketId {
        panic!("STUB: not implemented");
    }
    fn into_vec(self) -> Vec<(u64, Bucket)> {
        panic!("STUB: not implemented");
    }
    fn new(num_terms: u64, _bucket_id_provider: &mut BucketIdProvider) -> Self {
        panic!("STUB: not implemented");
    }
}
/// An optimized term map implementation for a compact set of term ordinals.
#[derive(Clone, Debug)]
struct VecTermBuckets {
    buckets: Vec<Bucket>,
}
impl TermAggregationMap for VecTermBuckets {
    /// Estimate the memory consumption of this struct in bytes.
    fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
    /// Add an occurrence of the given term id.
    #[inline(always)]
    fn term_entry(
        &mut self,
        term_id: u64,
        _bucket_id_provider: &mut BucketIdProvider,
    ) -> BucketId {
        panic!("STUB: not implemented");
    }
    fn into_vec(self) -> Vec<(u64, Bucket)> {
        panic!("STUB: not implemented");
    }
    fn new(num_terms: u64, bucket_id_provider: &mut BucketIdProvider) -> Self {
        panic!("STUB: not implemented");
    }
}
/// The collector puts values from the fast field into the correct buckets and does a conversion to
/// the correct datatype.
#[derive(Debug)]
struct SegmentTermCollector<TermMap: TermAggregationMap, B: SubAggBuffer> {
    /// The buckets containing the aggregation data.
    parent_buckets: Vec<TermMap>,
    sub_agg: Option<BufferedSubAggs<B>>,
    bucket_id_provider: BucketIdProvider,
    max_term_id: u64,
    terms_req_data: TermsAggReqData,
}
pub(crate) fn get_agg_name_and_property(name: &str) -> (&str, &str) {
    panic!("STUB: not implemented");
}
impl<TermMap: TermAggregationMap, B: SubAggBuffer> SegmentAggregationCollector
for SegmentTermCollector<TermMap, B> {
    fn add_intermediate_aggregation_result(
        &mut self,
        agg_data: &AggregationsSegmentCtx,
        results: &mut IntermediateAggregationResults,
        bucket: BucketId,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn collect(
        &mut self,
        parent_bucket_id: BucketId,
        docs: &[crate::DocId],
        agg_data: &mut AggregationsSegmentCtx,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn flush(&mut self, agg_data: &mut AggregationsSegmentCtx) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn prepare_max_bucket(
        &mut self,
        max_bucket: BucketId,
        _agg_data: &AggregationsSegmentCtx,
    ) -> crate::Result<()> {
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
/// Missing value are represented as a sentinel value in the column.
///
/// This function extracts the missing value from the entries vector,
/// computes the intermediate key, and returns it the key and the bucket
/// in an Option.
fn extract_missing_value<T>(
    entries: &mut Vec<(u64, T)>,
    term_req: &TermsAggReqData,
) -> Option<(IntermediateKey, T)> {
    panic!("STUB: not implemented");
}
fn reborrow_opt_collector<'a>(
    opt: &'a mut Option<&mut dyn SegmentAggregationCollector>,
) -> Option<&'a mut dyn SegmentAggregationCollector> {
    panic!("STUB: not implemented");
}
fn into_intermediate_bucket_entry(
    bucket: Bucket,
    sub_agg_collector: Option<&mut dyn SegmentAggregationCollector>,
    agg_data: &AggregationsSegmentCtx,
) -> crate::Result<IntermediateTermBucketEntry> {
    panic!("STUB: not implemented");
}
impl<TermMap, B> SegmentTermCollector<TermMap, B>
where
    TermMap: TermAggregationMap,
    B: SubAggBuffer,
{
    #[inline]
    fn get_memory_consumption(&self, parent_bucket_id: BucketId) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn into_intermediate_bucket_result(
        term_req: &TermsAggReqData,
        mut sub_agg_collector: Option<&mut dyn SegmentAggregationCollector>,
        term_buckets: TermMap,
        agg_data: &AggregationsSegmentCtx,
    ) -> crate::Result<IntermediateBucketResult> {
        panic!("STUB: not implemented");
    }
}
impl<TermMap: TermAggregationMap, B: SubAggBuffer> SegmentTermCollector<TermMap, B> {
    #[inline]
    fn collect_terms_with_docs(
        iter: impl Iterator<Item = (crate::DocId, u64)>,
        term_buckets: &mut TermMap,
        bucket_id_provider: &mut BucketIdProvider,
        sub_agg: &mut BufferedSubAggs<B>,
    ) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn collect_terms(
        iter: impl Iterator<Item = u64>,
        term_buckets: &mut TermMap,
        bucket_id_provider: &mut BucketIdProvider,
    ) {
        panic!("STUB: not implemented");
    }
}
pub(crate) trait GetDocCount {
    fn doc_count(&self) -> u64;
}
impl GetDocCount for (String, IntermediateTermBucketEntry) {
    fn doc_count(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
impl GetDocCount for (u64, Bucket) {
    fn doc_count(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
pub(crate) fn cut_off_buckets<T: GetDocCount + Debug>(
    entries: &mut Vec<T>,
    num_elem: usize,
) -> (u64, u64) {
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use std::net::IpAddr;
    use std::str::FromStr;
    use common::DateTime;
    use time::{Date, Month};
    use super::{PagedTermMap, TermAggregationMap, PAGE_SIZE};
    use crate::aggregation::agg_req::Aggregations;
    use crate::aggregation::intermediate_agg_result::IntermediateAggregationResults;
    use crate::aggregation::segment_agg_result::BucketIdProvider;
    use crate::aggregation::tests::{
        exec_request, exec_request_with_query, exec_request_with_query_and_memory_limit,
        get_test_index_from_terms, get_test_index_from_values_and_terms,
    };
    use crate::aggregation::{AggregationLimitsGuard, DistributedAggregationCollector};
    use crate::indexer::NoMergePolicy;
    use crate::query::AllQuery;
    use crate::schema::{IntoIpv6Addr, Schema, FAST, INDEXED, STRING, TEXT};
    use crate::{Index, IndexWriter};
    #[test]
    fn paged_term_map_reuses_buckets_and_counts() {
        let mut bucket_id_provider = BucketIdProvider::default();
        let mut map = PagedTermMap::new((PAGE_SIZE * 2) as u64, &mut bucket_id_provider);
        let bucket_first = map.term_entry(5, &mut bucket_id_provider);
        let bucket_second_page = map
            .term_entry((PAGE_SIZE + 7) as u64, &mut bucket_id_provider);
        assert_eq!(map.term_entry(5, & mut bucket_id_provider), bucket_first);
        assert_eq!(
            map.term_entry((PAGE_SIZE + 7) as u64, & mut bucket_id_provider),
            bucket_second_page
        );
        let bucket_high_bit = map.term_entry(63, &mut bucket_id_provider);
        let mut entries = map.into_vec();
        entries.sort_by_key(|(term_id, _)| *term_id);
        let expected = vec![
            (5u64, bucket_first, 2u32), (63u64, bucket_high_bit, 1u32), ((PAGE_SIZE + 7)
            as u64, bucket_second_page, 2u32),
        ];
        assert_eq!(entries.len(), expected.len());
        for ((term_id, bucket), (expected_term, expected_bucket_id, expected_count)) in entries
            .into_iter()
            .zip(expected)
        {
            assert_eq!(term_id, expected_term);
            assert_eq!(bucket.bucket_id, expected_bucket_id);
            assert_eq!(bucket.count, expected_count);
        }
    }
    #[test]
    fn terms_aggregation_test_single_segment() -> crate::Result<()> {
        terms_aggregation_test_merge_segment(true)
    }
    #[test]
    fn terms_aggregation_test() -> crate::Result<()> {
        terms_aggregation_test_merge_segment(false)
    }
    fn terms_aggregation_test_merge_segment(merge_segments: bool) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec!["terma"], vec!["termb"], vec!["termc"], vec!["terma"], vec!["terma"],
            vec!["terma"], vec!["termb"], vec!["terma"],
        ];
        let index = get_test_index_from_terms(merge_segments, &segment_and_terms)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_texts" : { "terms" : { "field" : "string_id", }, } }),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 1);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "segment_size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 1);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "include" :
                    ["terma", "termc"], }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "exclude" :
                    ["termc"], }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "include" :
                    "termb", }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "include" :
                    "term.*", "exclude" : "termc", }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "min_doc_count" : 3, }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_test_order_count_single_segment() -> crate::Result<()> {
        terms_aggregation_test_order_count_merge_segment(true)
    }
    #[test]
    fn terms_aggregation_test_count_order() -> crate::Result<()> {
        terms_aggregation_test_order_count_merge_segment(false)
    }
    fn terms_aggregation_test_order_count_merge_segment(
        merge_segments: bool,
    ) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec![(5.0, "terma".to_string())], vec![(2.0, "termb".to_string())],
            vec![(2.0, "terma".to_string())], vec![(1.0, "termc".to_string())],
            vec![(1.0, "termc".to_string())], vec![(1.0, "termc".to_string())],
            vec![(5.0, "terma".to_string())], vec![(5.0, "terma".to_string())],
            vec![(5.0, "terma".to_string())], vec![(8.0, "termb".to_string())],
            vec![(5.0, "terma".to_string())],
        ];
        let index = get_test_index_from_values_and_terms(
            merge_segments,
            &segment_and_terms,
        )?;
        let sub_agg: Aggregations = serde_json::from_value(
                json!(
                    { "avg_score" : { "avg" : { "field" : "score", } }, "stats_score" : {
                    "stats" : { "field" : "score", } } }
                ),
            )
            .unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_count" : "asc", }, }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [0] ["avg_score"] ["value"], 5.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 6);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["avg_score"] ["value"], 4.5);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_scores1" : { "terms" : { "field" : "score", "order" : {
                    "_count" : "asc", }, }, "aggs" : sub_agg, }, "my_scores2" : { "terms"
                    : { "field" : "score_f64", "order" : { "_count" : "asc", }, }, "aggs"
                    : sub_agg, }, "my_scores3" : { "terms" : { "field" : "score_i64",
                    "order" : { "_count" : "asc", }, }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_scores1"] ["buckets"] [0] ["key"], 8.0);
        assert_eq!(res["my_scores1"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_scores1"] ["buckets"] [0] ["avg_score"] ["value"], 8.0);
        assert_eq!(res["my_scores1"] ["buckets"] [1] ["key"], 2.0);
        assert_eq!(res["my_scores1"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_scores1"] ["buckets"] [1] ["avg_score"] ["value"], 2.0);
        assert_eq!(res["my_scores1"] ["buckets"] [2] ["key"], 1.0);
        assert_eq!(res["my_scores1"] ["buckets"] [2] ["doc_count"], 3);
        assert_eq!(res["my_scores1"] ["buckets"] [2] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_scores1"] ["buckets"] [3] ["key"], 5.0);
        assert_eq!(res["my_scores1"] ["buckets"] [3] ["doc_count"], 5);
        assert_eq!(res["my_scores1"] ["buckets"] [3] ["avg_score"] ["value"], 5.0);
        assert_eq!(res["my_scores1"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_scores2"] ["buckets"] [0] ["key"], 8.0);
        assert_eq!(res["my_scores2"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_scores2"] ["buckets"] [0] ["avg_score"] ["value"], 8.0);
        assert_eq!(res["my_scores2"] ["buckets"] [1] ["key"], 2.0);
        assert_eq!(res["my_scores2"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_scores2"] ["buckets"] [1] ["avg_score"] ["value"], 2.0);
        assert_eq!(res["my_scores2"] ["buckets"] [2] ["key"], 1.0);
        assert_eq!(res["my_scores2"] ["buckets"] [2] ["doc_count"], 3);
        assert_eq!(res["my_scores2"] ["buckets"] [2] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_scores2"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_scores3"] ["buckets"] [0] ["key"], 8.0);
        assert_eq!(res["my_scores3"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_scores3"] ["buckets"] [0] ["avg_score"] ["value"], 8.0);
        assert_eq!(res["my_scores3"] ["buckets"] [1] ["key"], 2.0);
        assert_eq!(res["my_scores3"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_scores3"] ["buckets"] [1] ["avg_score"] ["value"], 2.0);
        assert_eq!(res["my_scores3"] ["buckets"] [2] ["key"], 1.0);
        assert_eq!(res["my_scores3"] ["buckets"] [2] ["doc_count"], 3);
        assert_eq!(res["my_scores3"] ["buckets"] [2] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_scores3"] ["sum_other_doc_count"], 0);
        Ok(())
    }
    #[test]
    fn test_simple_agg() {
        let segment_and_terms = vec![vec![(5.0, "terma".to_string())]];
        let index = get_test_index_from_values_and_terms(true, &segment_and_terms)
            .unwrap();
        let sub_agg: Aggregations = serde_json::from_value(
                json!({ "avg_score" : { "avg" : { "field" : "score", } } }),
            )
            .unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_count" : "asc", }, }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index).unwrap();
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_texts"] ["buckets"] [0] ["avg_score"] ["value"], 5.0);
    }
    #[test]
    fn terms_aggregation_test_order_sub_agg_single_segment() -> crate::Result<()> {
        terms_aggregation_test_order_sub_agg_merge_segment(true)
    }
    #[test]
    fn terms_aggregation_test_sub_agg_order() -> crate::Result<()> {
        terms_aggregation_test_order_sub_agg_merge_segment(false)
    }
    fn terms_aggregation_test_order_sub_agg_merge_segment(
        merge_segments: bool,
    ) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec![(5.0, "terma".to_string())], vec![(4.0, "termb".to_string())],
            vec![(1.0, "termc".to_string())], vec![(1.0, "termc".to_string())],
            vec![(1.0, "termc".to_string())], vec![(5.0, "terma".to_string())],
            vec![(5.0, "terma".to_string())], vec![(5.0, "terma".to_string())],
            vec![(8.0, "termb".to_string())], vec![(5.0, "terma".to_string())],
        ];
        let index = get_test_index_from_values_and_terms(
            merge_segments,
            &segment_and_terms,
        )?;
        let sub_agg: Aggregations = serde_json::from_value(
                json!(
                    { "avg_score" : { "avg" : { "field" : "score", } }, "stats_score" : {
                    "stats" : { "field" : "score", } } }
                ),
            )
            .unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "avg_score" : "desc" } }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [0] ["avg_score"] ["value"], 6.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["avg_score"] ["value"], 5.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "avg_score" : "asc" } }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [0] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["avg_score"] ["value"], 5.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["avg_score"] ["value"], 6.0);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "stats_score.avg" : "asc" } }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [0] ["avg_score"] ["value"], 1.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["avg_score"] ["value"], 5.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["avg_score"] ["value"], 6.0);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "doesnotexist" : "asc" } }, "aggs" : sub_agg, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index);
        assert!(res.is_err());
        Ok(())
    }
    #[test]
    fn terms_aggregation_order_by_cardinality_desc_single_segment() -> crate::Result<
        (),
    > {
        terms_aggregation_order_by_cardinality_desc(true)
    }
    #[test]
    fn terms_aggregation_order_by_cardinality_desc_multi_segment() -> crate::Result<()> {
        terms_aggregation_order_by_cardinality_desc(false)
    }
    fn terms_aggregation_order_by_cardinality_desc(
        merge_segments: bool,
    ) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec![(1.0, "A".to_string()), (2.0, "A".to_string()), (3.0, "A".to_string()),
            (4.0, "A".to_string()), (5.0, "A".to_string()), (1.0, "B".to_string()), (1.0,
            "B".to_string()), (1.0, "B".to_string()), (1.0, "C".to_string()), (2.0, "C"
            .to_string()), (3.0, "C".to_string()),]
        ];
        let index = get_test_index_from_values_and_terms(
            merge_segments,
            &segment_and_terms,
        )?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "card" : "desc" } }, "aggs" : { "card" : { "cardinality" : { "field"
                    : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["card"] ["value"], 5.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["card"] ["value"], 3.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["card"] ["value"], 1.0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "card" : "asc" } }, "aggs" : { "card" : { "cardinality" : { "field" :
                    "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "A");
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "order" : { "card" : "desc" } }, "aggs" : { "card" : { "cardinality"
                    : { "field" : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"].as_array().unwrap().len(), 2);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "order" : { "card" : "asc" } }, "aggs" : { "card" : { "cardinality" :
                    { "field" : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"].as_array().unwrap().len(), 2);
        Ok(())
    }
    #[test]
    fn terms_aggregation_order_by_sum_single_segment() -> crate::Result<()> {
        terms_aggregation_order_by_sum(true)
    }
    #[test]
    fn terms_aggregation_order_by_sum_multi_segment() -> crate::Result<()> {
        terms_aggregation_order_by_sum(false)
    }
    fn terms_aggregation_order_by_sum(merge_segments: bool) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec![(1.0, "A".to_string()), (2.0, "A".to_string()), (3.0, "A".to_string()),
            (1.0, "B".to_string()), (1.0, "C".to_string()),], vec![(4.0, "A"
            .to_string()), (5.0, "A".to_string()), (1.0, "B".to_string()), (1.0, "B"
            .to_string()), (2.0, "C".to_string()), (3.0, "C".to_string()),],
        ];
        let index = get_test_index_from_values_and_terms(
            merge_segments,
            &segment_and_terms,
        )?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "total" : "desc" } }, "aggs" : { "total" : { "sum" : { "field" :
                    "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["total"] ["value"], 15.0);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["total"] ["value"], 6.0);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["total"] ["value"], 3.0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "total" : "asc" } }, "aggs" : { "total" : { "sum" : { "field" :
                    "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "A");
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "order" : { "total" : "desc" } }, "aggs" : { "total" : { "sum" : {
                    "field" : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"].as_array().unwrap().len(), 2);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "mystats.sum" : "desc" } }, "aggs" : { "mystats" : { "stats" : {
                    "field" : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "B");
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "total" : "desc" } }, "aggs" : { "total" : { "sum" : { "field" :
                    "score_i64" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "B");
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "ext.max" : "desc" } }, "aggs" : { "ext" : { "extended_stats" : {
                    "field" : "score" } } } } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "C");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "B");
        Ok(())
    }
    #[test]
    fn terms_aggregation_test_order_key_single_segment() -> crate::Result<()> {
        terms_aggregation_test_order_key_merge_segment(true)
    }
    #[test]
    fn terms_aggregation_test_key_order() -> crate::Result<()> {
        terms_aggregation_test_order_key_merge_segment(false)
    }
    fn terms_aggregation_test_order_key_merge_segment(
        merge_segments: bool,
    ) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec![(5.0, "terma".to_string())], vec![(4.0, "termb".to_string())],
            vec![(1.0, "termc".to_string())], vec![(1.0, "termc".to_string())],
            vec![(1.0, "termc".to_string())], vec![(5.0, "terma".to_string())],
            vec![(5.0, "terma".to_string())], vec![(5.0, "terma".to_string())],
            vec![(8.0, "termb".to_string())], vec![(5.0, "terma".to_string())],
        ];
        let index = get_test_index_from_values_and_terms(
            merge_segments,
            &segment_and_terms,
        )?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "asc" } }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "asc" }, "size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(
            res["my_texts"] ["buckets"] [2] ["doc_count"], serde_json::Value::Null
        );
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 3);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "asc" }, "size" : 2, "segment_size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(
            res["my_texts"] ["buckets"] [2] ["doc_count"], serde_json::Value::Null
        );
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "desc" }, }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [2] ["doc_count"], 5);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "desc" }, "size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(
            res["my_texts"] ["buckets"] [2] ["doc_count"], serde_json::Value::Null
        );
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 5);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "order" : {
                    "_key" : "desc" }, "size" : 2, "segment_size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "termc");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(
            res["my_texts"] ["buckets"] [2] ["doc_count"], serde_json::Value::Null
        );
        Ok(())
    }
    #[test]
    fn terms_aggregation_min_doc_count_special_case() -> crate::Result<()> {
        let terms_per_segment = vec![
            vec!["terma", "terma", "termb", "termb", "termb"], vec!["terma", "terma",
            "termb"],
        ];
        let index = get_test_index_from_terms(false, &terms_per_segment)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "min_doc_count" :
                    0, }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(
            agg_req,
            &index,
            Some(("string_id", "terma")),
        )?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 0);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_min_doc_count_special_case_with_sub_agg_empty_merge() -> crate::Result<
        (),
    > {
        let mut schema_builder = Schema::builder();
        let string_field_1 = schema_builder.add_text_field("string1", STRING | FAST);
        let string_field_2 = schema_builder.add_text_field("string2", STRING | FAST);
        let score_fieldtype = crate::schema::NumericOptions::default().set_fast();
        let score_field = schema_builder.add_u64_field("score", score_fieldtype);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer
                .add_document(
                    doc!(
                        string_field_1 => "A".to_string(), string_field_2 => "hit"
                        .to_string(), score_field => 1u64,
                    ),
                )?;
            index_writer
                .add_document(
                    doc!(
                        string_field_1 => "B".to_string(), string_field_2 => "nohit"
                        .to_string(), score_field => 2u64,
                    ),
                )?;
            index_writer.commit()?;
            index_writer
                .add_document(
                    doc!(
                        string_field_1 => "A".to_string(), string_field_2 => "hit"
                        .to_string(), score_field => 2u64,
                    ),
                )?;
            index_writer
                .add_document(
                    doc!(
                        string_field_1 => "B".to_string(), string_field_2 => "hit"
                        .to_string(), score_field => 4u64,
                    ),
                )?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string1", "min_doc_count" :
                    0, }, "aggs" : { "elhistogram" : { "histogram" : { "field" : "score",
                    "interval" : 1 } } } } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, Some(("string2", "hit")))?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "A");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(
            res["my_texts"] ["buckets"] [0] ["elhistogram"] ["buckets"], json!([{
            "doc_count" : 1, "key" : 1.0 }, { "doc_count" : 1, "key" : 2.0 }])
        );
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "B");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(
            res["my_texts"] ["buckets"] [1] ["elhistogram"] ["buckets"], json!([{
            "doc_count" : 1, "key" : 4.0 }])
        );
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_error_count_test() -> crate::Result<()> {
        let terms_per_segment = vec![
            vec!["terma", "terma", "termb", "termb", "termb", "termc"], vec!["terma",
            "terma", "termb", "termc", "termc"],
        ];
        let index = get_test_index_from_terms(false, &terms_per_segment)?;
        assert_eq!(index.searchable_segments().unwrap().len(), 2);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "segment_size" : 2 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "terma");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "termb");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 3);
        assert_eq!(
            res["my_texts"] ["buckets"] [2] ["doc_count"], serde_json::Value::Null
        );
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 4);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 2);
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "size" : 2,
                    "segment_size" : 2, "show_term_doc_count_error" : false }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 4);
        assert_eq!(
            res["my_texts"] ["doc_count_error_upper_bound"], serde_json::Value::Null
        );
        Ok(())
    }
    #[test]
    fn terms_aggregation_term_bucket_limit() -> crate::Result<()> {
        let terms: Vec<String> = (0..20_000).map(|el| el.to_string()).collect();
        let terms_per_segment = vec![terms.iter().map(| el | el.as_str()).collect()];
        let index = get_test_index_from_terms(true, &terms_per_segment)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "string_id", "min_doc_count" :
                    0, }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query_and_memory_limit(
                agg_req,
                &index,
                None,
                AggregationLimitsGuard::new(Some(50_000), None),
            )
            .unwrap_err();
        assert!(
            res.to_string()
            .contains("Aborting aggregation because memory limit was exceeded. Limit: 50.00 KB")
        );
        Ok(())
    }
    #[test]
    fn terms_aggregation_different_tokenizer_on_ff_test() -> crate::Result<()> {
        let terms = vec!["Hello Hello", "Hallo Hallo", "Hallo Hallo"];
        let index = get_test_index_from_terms(true, &[terms])?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "text_id", "min_doc_count" :
                    0, }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None).unwrap();
        println!("{}", serde_json::to_string_pretty(& res).unwrap());
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "Hallo Hallo");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "Hello Hello");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 1);
        Ok(())
    }
    #[test]
    fn test_json_format() -> crate::Result<()> {
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "term_agg_test" : { "terms" : { "field" : "string_id", "size" : 2,
                    "segment_size" : 2, "order" : { "_key" : "desc" } }, } }
                ),
            )
            .unwrap();
        let elasticsearch_compatible_json = json!(
            { "term_agg_test" : { "terms" : { "field" : "string_id", "size" : 2u64,
            "segment_size" : 2u64, "order" : { "_key" : "desc" } } } }
        );
        let agg_req_deser: Aggregations = serde_json::from_str(
                &serde_json::to_string(&elasticsearch_compatible_json).unwrap(),
            )
            .unwrap();
        assert_eq!(agg_req, agg_req_deser);
        let elasticsearch_compatible_json = json!(
            { "term_agg_test" : { "terms" : { "field" : "string_id", "split_size" : 2u64,
            } } }
        );
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "term_agg_test" : { "terms" : { "field" : "string_id", "split_size"
                    : 2, }, } }
                ),
            )
            .unwrap();
        let agg_req_deser: Aggregations = serde_json::from_str(
                &serde_json::to_string(&elasticsearch_compatible_json).unwrap(),
            )
            .unwrap();
        assert_eq!(agg_req, agg_req_deser);
        let elasticsearch_compatible_json = json!(
            { "term_agg_test" : { "terms" : { "field" : "string_id", "shard_size" : 2u64,
            } } }
        );
        let agg_req_deser: Aggregations = serde_json::from_str(
                &serde_json::to_string(&elasticsearch_compatible_json).unwrap(),
            )
            .unwrap();
        assert_eq!(agg_req, agg_req_deser);
        Ok(())
    }
    #[test]
    fn terms_empty_json() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let json = schema_builder.add_json_field("json", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
        index_writer.add_document(doc!()).unwrap();
        index_writer.commit().unwrap();
        index_writer
            .add_document(doc!(json => json!({ "different_field" : "blue" })))
            .unwrap();
        index_writer.commit().unwrap();
        index_writer
            .add_document(doc!(json => json!({ "partially_empty" : "blue" })))
            .unwrap();
        index_writer.add_document(doc!())?;
        index_writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "json.partially_empty" }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "blue");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_texts"] ["buckets"] [1], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_bytes() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let bytes_field = schema_builder.add_bytes_field("bytes", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer.add_document(doc!(bytes_field => vec![1, 2, 3],))?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_texts" : { "terms" : { "field" : "bytes" }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_multi_value() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", FAST);
        let id_field = schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer
                .add_document(
                    doc!(
                        text_field => "Hello Hello", text_field => "Hello Hello",
                        id_field => 1u64, id_field => 1u64,
                    ),
                )?;
            index_writer.add_document(doc!())?;
            index_writer.add_document(doc!(text_field => "Hello Hello",))?;
            index_writer.add_document(doc!(text_field => "Hello Hello",))?;
            index_writer.commit()?;
            index_writer.add_document(doc!())?;
            index_writer.commit()?;
            index_writer
                .add_document(doc!(text_field => "Hello Hello", id_field => 1u64,))?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "text", "missing" : "Empty" },
                    }, "my_texts2" : { "terms" : { "field" : "text", "missing" : 1337 },
                    }, "my_ids" : { "terms" : { "field" : "id", "missing" : 1337 }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "Hello Hello");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "Empty");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["key"], "Hello Hello");
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts2"] ["buckets"] [1] ["key"], 1337.0);
        assert_eq!(res["my_texts2"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts2"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["key"], 1.0);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_ids"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_simple_id() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let id_field = schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer.add_document(doc!(id_field => 1u64,))?;
            index_writer.add_document(doc!())?;
            index_writer.add_document(doc!())?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_ids" : { "terms" : { "field" : "id", "missing" : 1337 }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_ids"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["key"], 1.0);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_ids"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_u64_value() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let id_field = schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer.add_document(doc!(id_field => 9_223_372_036_854_775_807u64,))?;
            index_writer.add_document(doc!(id_field => 1_769_070_189_829_214_202u64,))?;
            index_writer.add_document(doc!(id_field => 1_769_070_189_829_214_202u64,))?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_ids" : { "terms" : { "field" : "id" }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_ids"] ["buckets"] [0] ["key"], 1_769_070_189_829_214_202u64);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["key"], 9_223_372_036_854_775_807u64);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_ids"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing1() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", FAST);
        let id_field = schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer
                .add_document(doc!(text_field => "Hello Hello", id_field => 1u64,))?;
            index_writer.add_document(doc!())?;
            index_writer.add_document(doc!(text_field => "Hello Hello",))?;
            index_writer.add_document(doc!(text_field => "Hello Hello",))?;
            index_writer.commit()?;
            index_writer.add_document(doc!())?;
            index_writer.commit()?;
            index_writer
                .add_document(doc!(text_field => "Hello Hello", id_field => 1u64,))?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "text", "missing" : "Empty" },
                    }, "my_texts2" : { "terms" : { "field" : "text", "missing" : 1337 },
                    }, "my_ids" : { "terms" : { "field" : "id", "missing" : 1337 }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "Hello Hello");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], "Empty");
        assert_eq!(res["my_texts"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["key"], "Hello Hello");
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_texts2"] ["buckets"] [1] ["key"], 1337.0);
        assert_eq!(res["my_texts2"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_texts2"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["doc_count"], 4);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["key"], 1.0);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["doc_count"], 2);
        assert_eq!(res["my_ids"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_missing_empty() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        schema_builder.add_text_field("text", FAST);
        schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut index_writer = index.writer_with_num_threads(1, 20_000_000)?;
            index_writer.set_merge_policy(Box::new(NoMergePolicy));
            index_writer.add_document(doc!())?;
            index_writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_texts" : { "terms" : { "field" : "text", "missing" : "Empty" },
                    }, "my_texts2" : { "terms" : { "field" : "text", "missing" : 1337 },
                    }, "my_ids" : { "terms" : { "field" : "id", "missing" : 1337 }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_texts"] ["buckets"] [0] ["key"], "Empty");
        assert_eq!(res["my_texts"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_texts"] ["buckets"] [1] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["my_texts2"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_texts2"] ["buckets"] [1] ["key"], serde_json::Value::Null);
        assert_eq!(res["my_texts"] ["sum_other_doc_count"], 0);
        assert_eq!(res["my_texts"] ["doc_count_error_upper_bound"], 0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["key"], 1337.0);
        assert_eq!(res["my_ids"] ["buckets"] [0] ["doc_count"], 1);
        assert_eq!(res["my_ids"] ["buckets"] [1] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_date() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let date_field = schema_builder.add_date_field("date_field", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        {
            let mut writer = index.writer_with_num_threads(1, 15_000_000)?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1982,
                        Month::September, 17) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1982,
                        Month::September, 17) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1983,
                        Month::September, 27) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_date" : { "terms" : { "field" : "date_field" }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_date"] ["buckets"] [0] ["key"], "1982-09-17T00:00:00Z");
        assert_eq!(res["my_date"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_date"] ["buckets"] [1] ["key"], "1983-09-27T00:00:00Z");
        assert_eq!(res["my_date"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_date"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_date_missing() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let date_field = schema_builder.add_date_field("date_field", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        {
            let mut writer = index.writer_with_num_threads(1, 15_000_000)?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1982,
                        Month::September, 17) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1982,
                        Month::September, 17) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer
                .add_document(
                    doc!(
                        date_field =>
                        DateTime::from_primitive(Date::from_calendar_date(1983,
                        Month::September, 27) ?.with_hms(0, 0, 0) ?)
                    ),
                )?;
            writer.add_document(doc!())?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_date" : { "terms" : { "field" : "date_field", "missing" :
                    "1982-09-17T00:00:00Z" }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_date"] ["buckets"] [0] ["key"], "1982-09-17T00:00:00Z");
        assert_eq!(res["my_date"] ["buckets"] [0] ["doc_count"], 3);
        assert_eq!(res["my_date"] ["buckets"] [1] ["key"], "1983-09-27T00:00:00Z");
        assert_eq!(res["my_date"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_date"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_bool() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field = schema_builder.add_bool_field("bool_field", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        {
            let mut writer = index.writer_with_num_threads(1, 15_000_000)?;
            writer.add_document(doc!(field => true))?;
            writer.add_document(doc!(field => false))?;
            writer.add_document(doc!(field => true))?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_bool" : { "terms" : { "field" : "bool_field" }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_bool"] ["buckets"] [0] ["key"], 1.0);
        assert_eq!(res["my_bool"] ["buckets"] [0] ["key_as_string"], "true");
        assert_eq!(res["my_bool"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_bool"] ["buckets"] [1] ["key"], 0.0);
        assert_eq!(res["my_bool"] ["buckets"] [1] ["key_as_string"], "false");
        assert_eq!(res["my_bool"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_bool"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggregation_ip_addr() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field = schema_builder.add_ip_addr_field("ip_field", FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        {
            let mut writer = index.writer_with_num_threads(1, 15_000_000)?;
            writer
                .add_document(
                    doc!(field => IpAddr::from_str("::1").unwrap().into_ipv6_addr()),
                )?;
            writer
                .add_document(
                    doc!(field => IpAddr::from_str("::1").unwrap().into_ipv6_addr()),
                )?;
            writer
                .add_document(
                    doc!(
                        field => IpAddr::from_str("127.0.0.1").unwrap().into_ipv6_addr()
                    ),
                )?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "my_bool" : { "terms" : { "field" : "ip_field" }, } }),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["my_bool"] ["buckets"] [0] ["key"], "::1");
        assert_eq!(res["my_bool"] ["buckets"] [0] ["doc_count"], 2);
        assert_eq!(res["my_bool"] ["buckets"] [1] ["key"], "127.0.0.1");
        assert_eq!(res["my_bool"] ["buckets"] [1] ["doc_count"], 1);
        assert_eq!(res["my_bool"] ["buckets"] [2] ["key"], serde_json::Value::Null);
        Ok(())
    }
    #[test]
    fn terms_aggs_hosts_and_tags_merge_on_mixed_order_request() -> crate::Result<()> {
        let build_index = || -> crate::Result<Index> {
            let mut schema_builder = Schema::builder();
            let fielda = schema_builder.add_text_field("fielda", FAST);
            let fieldb = schema_builder.add_text_field("fieldb", FAST);
            let host = schema_builder.add_text_field("host", FAST);
            let tags = schema_builder.add_text_field("tags", FAST);
            let schema = schema_builder.build();
            let index = Index::create_in_ram(schema.clone());
            let mut writer = index.writer(50_000_000).unwrap();
            writer
                .add_document(
                    doc!(
                        host => "192.168.0.10", tags => "nice", fielda => "a", fieldb =>
                        "b",
                    ),
                )?;
            writer.add_document(doc!(host => "192.168.0.1", tags => "nice",))?;
            writer.add_document(doc!(host => "192.168.0.11", tags => "nice",))?;
            writer
                .add_document(
                    doc!(host => "192.168.0.10", tags => "nice", tags => "cool",),
                )?;
            writer
                .add_document(
                    doc!(host => "192.168.0.1", tags => "nice", tags => "cool",),
                )?;
            writer.commit()?;
            writer.add_document(doc!())?;
            writer.add_document(doc!())?;
            writer.add_document(doc!(host => "192.168.0.10",))?;
            writer.add_document(doc!(host => "192.168.0.10",))?;
            writer.add_document(doc!())?;
            writer.commit()?;
            Ok(index)
        };
        let index = build_index()?;
        let index2 = build_index()?;
        let search = |
            idx: &Index,
            agg_req: &Aggregations,
        | -> crate::Result<IntermediateAggregationResults> {
            let collector = DistributedAggregationCollector::from_aggs(
                agg_req.clone(),
                Default::default(),
            );
            let reader = idx.reader()?;
            let searcher = reader.searcher();
            let agg_res = searcher.search(&AllQuery, &collector)?;
            Ok(agg_res)
        };
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "hosts" : { "terms" : { "field" : "host" } }, "tags" : { "terms" :
                    { "field" : "tags" } }, "fielda" : { "terms" : { "field" : "fielda" }
                    }, "fieldb" : { "terms" : { "field" : "fieldb" } }, }
                ),
            )
            .unwrap();
        let mut agg_res = search(&index, &agg_req)?;
        let mut agg_req2: Aggregations = Aggregations::with_capacity_and_hasher(
            20,
            Default::default(),
        );
        agg_req2
            .insert(
                "tags".to_string(),
                serde_json::from_value(json!({ "terms" : { "field" : "tags" } }))?,
            );
        agg_req2
            .insert(
                "fielda".to_string(),
                serde_json::from_value(json!({ "terms" : { "field" : "fielda" } }))?,
            );
        agg_req2
            .insert(
                "hosts".to_string(),
                serde_json::from_value(json!({ "terms" : { "field" : "host" } }))?,
            );
        agg_req2
            .insert(
                "fieldb".to_string(),
                serde_json::from_value(json!({ "terms" : { "field" : "fieldb" } }))?,
            );
        let agg_res2 = search(&index2, &agg_req2)?;
        agg_res.merge_fruits(agg_res2).unwrap();
        let agg_json = serde_json::to_value(
            &agg_res.into_final_result(agg_req2, Default::default())?,
        )?;
        let hosts = &agg_json["hosts"]["buckets"];
        assert_eq!(hosts[0] ["key"], "192.168.0.10");
        assert_eq!(hosts[0] ["doc_count"], 8);
        assert_eq!(hosts[1] ["key"], "192.168.0.1");
        assert_eq!(hosts[1] ["doc_count"], 4);
        assert_eq!(hosts[2] ["key"], "192.168.0.11");
        assert_eq!(hosts[2] ["doc_count"], 2);
        assert_eq!(agg_json["hosts"] ["doc_count_error_upper_bound"], 0);
        assert_eq!(agg_json["hosts"] ["sum_other_doc_count"], 0);
        let tags_buckets = &agg_json["tags"]["buckets"];
        assert_eq!(tags_buckets[0] ["key"], "nice");
        assert_eq!(tags_buckets[0] ["doc_count"], 10);
        assert_eq!(tags_buckets[1] ["key"], "cool");
        assert_eq!(tags_buckets[1] ["doc_count"], 4);
        assert_eq!(agg_json["tags"] ["doc_count_error_upper_bound"], 0);
        assert_eq!(agg_json["tags"] ["sum_other_doc_count"], 0);
        Ok(())
    }
    fn prep_index_with_n_unique_terms_plus_one_null(n: u64) -> crate::Result<Index> {
        let mut schema_builder = Schema::builder();
        let id_field = schema_builder.add_u64_field("id", INDEXED);
        let title_field = schema_builder.add_text_field("title", TEXT | FAST);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema.clone());
        let mut writer = index.writer_with_num_threads(1, 50_000_000)?;
        writer.add_document(doc!(id_field => 0u64,))?;
        for i in 1u64..=n {
            let title = format!("foo{i}");
            writer.add_document(doc!(id_field => i, title_field => title,))?;
        }
        writer.commit()?;
        Ok(index)
    }
    #[test]
    fn null_bitset_bounds_check_regression() -> crate::Result<()> {
        for i in 0..=4 {
            let index = prep_index_with_n_unique_terms_plus_one_null(i * 64)?;
            let normal_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_bool" : { "terms" : { "field" : "title", "missing" :
                    "__NULL__", "size" : 1000, } } }
                ),
            )?;
            let include_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_bool" : { "terms" : { "field" : "title", "include" : "foo(.*)",
                    "missing" : "__NULL__", "size" : 1000, } } }
                ),
            )?;
            let exclude_req: Aggregations = serde_json::from_value(
                json!(
                    { "my_bool" : { "terms" : { "field" : "title", "exclude" : "foo(.*)",
                    "missing" : "__NULL__", "size" : 1000, } } }
                ),
            )?;
            let normal_res = exec_request(normal_req, &index)?;
            let normal_buckets = normal_res["my_bool"]["buckets"].as_array().unwrap();
            assert_eq!(
                normal_buckets.len(), (i * 64) as usize + 1,
                "The normal request should return all 'foo' buckets, plus the missing term bucket",
            );
            let include_res = exec_request(include_req, &index)?;
            eprintln!("include_res: {include_res:?}");
            let include_buckets = include_res["my_bool"]["buckets"].as_array().unwrap();
            assert_eq!(
                include_buckets.len(), (i * 64) as usize,
                "The include request should return all 'foo' buckets, and not the missing term \
                 bucket",
            );
            assert!(
                include_buckets.iter().all(| b | b["key"].as_str().unwrap()
                .starts_with("foo"))
            );
            let exclude_res = exec_request(exclude_req, &index)?;
            let exclude_buckets = exclude_res["my_bool"]["buckets"].as_array().unwrap();
            if i != 0 {
                assert_eq!(
                    exclude_buckets.len(), 1,
                    "The exclude request should exclude all 'foo' buckets, and only the missing \
                     term bucket",
                );
                assert_eq!(exclude_buckets[0] ["key"], "__NULL__");
            }
        }
        Ok(())
    }
}
