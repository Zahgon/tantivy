use std::fmt::Debug;
use std::ops::Range;
use columnar::{Column, ColumnType};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use crate::aggregation::agg_data::{
    build_segment_agg_collectors, AggRefNode, AggregationsSegmentCtx,
};
use crate::aggregation::agg_limits::AggregationLimitsGuard;
use crate::aggregation::buffered_sub_aggs::{
    BufferedSubAggs, HighCardSubAggBuffer, LowCardBufferedSubAggs, LowCardSubAggBuffer,
    SubAggBuffer,
};
use crate::aggregation::intermediate_agg_result::{
    IntermediateAggregationResult, IntermediateAggregationResults,
    IntermediateBucketResult, IntermediateRangeBucketEntry, IntermediateRangeBucketResult,
};
use crate::aggregation::segment_agg_result::{
    BucketIdProvider, SegmentAggregationCollector,
};
use crate::aggregation::*;
use crate::TantivyError;
/// Contains all information required by the SegmentRangeCollector to perform the
/// range aggregation on a segment.
pub struct RangeAggReqData {
    /// The column accessor to access the fast field values.
    pub accessor: Column<u64>,
    /// The type of the fast field.
    pub field_type: ColumnType,
    /// The range aggregation request.
    pub req: RangeAggregation,
    /// The name of the aggregation.
    pub name: String,
    /// Whether this is a top-level aggregation.
    pub is_top_level: bool,
}
impl RangeAggReqData {
    /// Estimate the memory consumption of this struct in bytes.
    pub fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
/// Provide user-defined buckets to aggregate on.
///
/// Two special buckets will automatically be created to cover the whole range of values.
/// The provided buckets have to be continuous.
/// During the aggregation, the values extracted from the fast_field `field` will be checked
/// against each bucket range. Note that this aggregation includes the from value and excludes the
/// to value for each range.
///
/// Result type is [`BucketResult`](crate::aggregation::agg_result::BucketResult) with
/// [`RangeBucketEntry`](crate::aggregation::agg_result::RangeBucketEntry) on the
/// `AggregationCollector`.
///
/// Result type is
/// [`IntermediateBucketResult`](crate::aggregation::intermediate_agg_result::IntermediateBucketResult) with
/// [`IntermediateRangeBucketEntry`](crate::aggregation::intermediate_agg_result::IntermediateRangeBucketEntry) on the
/// `DistributedAggregationCollector`.
///
/// # Limitations/Compatibility
/// Overlapping ranges are not yet supported.
///
/// # Request JSON Format
/// ```json
/// {
///     "my_ranges": {
///         "field": "score",
///         "ranges": [
///             { "to": 3.0 },
///             { "from": 3.0, "to": 7.0 },
///             { "from": 7.0, "to": 20.0 },
///             { "from": 20.0 }
///         ]
///     }
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RangeAggregation {
    /// The field to aggregate on.
    pub field: String,
    /// Note that this aggregation includes the from value and excludes the to value for each
    /// range. Extra buckets will be created until the first to, and last from, if necessary.
    pub ranges: Vec<RangeAggregationRange>,
    /// Whether to return the buckets as a hash map
    #[serde(default)]
    pub keyed: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
/// The range for one range bucket.
pub struct RangeAggregationRange {
    /// Custom key for the range bucket
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub key: Option<String>,
    /// The from range value, which is inclusive in the range.
    /// `None` equals to an open ended interval.
    #[serde(
        skip_serializing_if = "Option::is_none",
        default,
        deserialize_with = "deserialize_option_f64"
    )]
    pub from: Option<f64>,
    /// The to range value, which is not inclusive in the range.
    /// `None` equals to an open ended interval.
    #[serde(
        skip_serializing_if = "Option::is_none",
        default,
        deserialize_with = "deserialize_option_f64"
    )]
    pub to: Option<f64>,
}
impl From<Range<f64>> for RangeAggregationRange {
    fn from(range: Range<f64>) -> Self {
        panic!("STUB: not implemented");
    }
}
#[derive(Clone, Debug, PartialEq)]
/// Internally used u64 range for one range bucket.
pub(crate) struct InternalRangeAggregationRange {
    /// Custom key for the range bucket
    key: Option<String>,
    /// `u64` range value
    range: Range<u64>,
}
impl From<Range<u64>> for InternalRangeAggregationRange {
    fn from(range: Range<u64>) -> Self {
        panic!("STUB: not implemented");
    }
}
#[derive(Clone, Debug)]
pub(crate) struct SegmentRangeAndBucketEntry {
    range: Range<u64>,
    bucket: SegmentRangeBucketEntry,
}
/// The collector puts values from the fast field into the correct buckets and does a conversion to
/// the correct datatype.
pub struct SegmentRangeCollector<B: SubAggBuffer> {
    /// The buckets containing the aggregation data.
    /// One for each ParentBucketId
    parent_buckets: Vec<Vec<SegmentRangeAndBucketEntry>>,
    column_type: ColumnType,
    pub(crate) accessor_idx: usize,
    sub_agg: Option<BufferedSubAggs<B>>,
    /// Here things get a bit weird. We need to assign unique bucket ids across all
    /// parent buckets. So we keep track of the next available bucket id here.
    /// This allows a kind of flattening of the bucket ids across all parent buckets.
    /// E.g. in nested aggregations:
    /// Term Agg -> Range aggregation -> Stats aggregation
    /// E.g. the Term Agg creates 3 buckets ["INFO", "ERROR", "WARN"], each of these has a Range
    /// aggregation with 4 buckets. The Range aggregation will create buckets with ids:
    /// - INFO: 0,1,2,3
    /// - ERROR: 4,5,6,7
    /// - WARN: 8,9,10,11
    ///
    /// This allows the Stats aggregation to have unique bucket ids to refer to.
    bucket_id_provider: BucketIdProvider,
    limits: AggregationLimitsGuard,
}
impl<B: SubAggBuffer> Debug for SegmentRangeCollector<B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("STUB: not implemented");
    }
}
/// TODO: Bad naming, there's also SegmentRangeAndBucketEntry
#[derive(Clone)]
pub(crate) struct SegmentRangeBucketEntry {
    pub key: Key,
    pub doc_count: u64,
    pub bucket_id: BucketId,
    /// The from range of the bucket. Equals `f64::MIN` when `None`.
    pub from: Option<f64>,
    /// The to range of the bucket. Equals `f64::MAX` when `None`. Open interval, `to` is not
    /// inclusive.
    pub to: Option<f64>,
}
impl Debug for SegmentRangeBucketEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl SegmentRangeBucketEntry {
    pub(crate) fn into_intermediate_bucket_entry(
        self,
    ) -> crate::Result<IntermediateRangeBucketEntry> {
        panic!("STUB: not implemented");
    }
}
impl<B: SubAggBuffer> SegmentAggregationCollector for SegmentRangeCollector<B> {
    fn add_intermediate_aggregation_result(
        &mut self,
        agg_data: &AggregationsSegmentCtx,
        results: &mut IntermediateAggregationResults,
        parent_bucket_id: BucketId,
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
    fn flush(&mut self, agg_data: &mut AggregationsSegmentCtx) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn prepare_max_bucket(
        &mut self,
        max_bucket: BucketId,
        agg_data: &AggregationsSegmentCtx,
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
/// Build a concrete `SegmentRangeCollector` with either a Vec- or HashMap-backed
/// bucket storage, depending on the column type and aggregation level.
pub(crate) fn build_segment_range_collector(
    agg_data: &mut AggregationsSegmentCtx,
    node: &AggRefNode,
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
impl<B: SubAggBuffer> SegmentRangeCollector<B> {
    pub(crate) fn create_new_buckets(
        &mut self,
        agg_data: &AggregationsSegmentCtx,
    ) -> crate::Result<Vec<SegmentRangeAndBucketEntry>> {
        panic!("STUB: not implemented");
    }
}
#[inline]
fn get_bucket_pos(val: u64, buckets: &[SegmentRangeAndBucketEntry]) -> usize {
    panic!("STUB: not implemented");
}
/// Converts the user provided f64 range value to fast field value space.
///
/// Internally fast field values are always stored as u64.
/// If the fast field has u64 `[1, 2, 5]`, these values are stored as is in the fast field.
/// A fast field with f64 `[1.0, 2.0, 5.0]` is converted to u64 space, using a
/// monotonic mapping function, so the order is preserved.
///
/// Consequently, a f64 user range 1.0..3.0 needs to be converted to fast field value space using
/// the same monotonic mapping function, so that the provided ranges contain the u64 values in the
/// fast field.
/// The alternative would be that every value read would be converted to the f64 range, but that is
/// more computational expensive when many documents are hit.
fn to_u64_range(
    range: &RangeAggregationRange,
    field_type: &ColumnType,
) -> crate::Result<InternalRangeAggregationRange> {
    panic!("STUB: not implemented");
}
/// Extends the provided buckets to contain the whole value range, by inserting buckets at the
/// beginning and end and filling gaps.
fn extend_validate_ranges(
    buckets: &[RangeAggregationRange],
    field_type: &ColumnType,
) -> crate::Result<Vec<InternalRangeAggregationRange>> {
    panic!("STUB: not implemented");
}
pub(crate) fn range_to_string(
    range: &Range<u64>,
    field_type: &ColumnType,
) -> crate::Result<String> {
    panic!("STUB: not implemented");
}
pub(crate) fn range_to_key(
    range: &Range<u64>,
    field_type: &ColumnType,
) -> crate::Result<Key> {
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use serde_json::Value;
    use super::*;
    use crate::aggregation::agg_req::Aggregations;
    use crate::aggregation::tests::{
        exec_request, exec_request_with_query, get_test_index_2_segments,
        get_test_index_with_num_docs,
    };
    pub fn get_collector_from_ranges(
        ranges: Vec<RangeAggregationRange>,
        field_type: ColumnType,
    ) -> SegmentRangeCollector<HighCardSubAggBuffer> {
        let req = RangeAggregation {
            field: "dummy".to_string(),
            ranges,
            ..Default::default()
        };
        let buckets: Vec<_> = extend_validate_ranges(&req.ranges, &field_type)
            .expect("unexpected error in extend_validate_ranges")
            .iter()
            .map(|range| {
                let key = range
                    .key
                    .clone()
                    .map(|key| Ok(Key::Str(key)))
                    .unwrap_or_else(|| range_to_key(&range.range, &field_type))
                    .expect("unexpected error in range_to_key");
                let to = if range.range.end == u64::MAX {
                    None
                } else {
                    Some(f64_from_fastfield_u64(range.range.end, field_type))
                };
                let from = if range.range.start == u64::MIN {
                    None
                } else {
                    Some(f64_from_fastfield_u64(range.range.start, field_type))
                };
                SegmentRangeAndBucketEntry {
                    range: range.range.clone(),
                    bucket: SegmentRangeBucketEntry {
                        doc_count: 0,
                        key,
                        from,
                        to,
                        bucket_id: 0,
                    },
                }
            })
            .collect();
        SegmentRangeCollector {
            parent_buckets: vec![buckets],
            column_type: field_type,
            accessor_idx: 0,
            sub_agg: None,
            bucket_id_provider: Default::default(),
            limits: AggregationLimitsGuard::default(),
        }
    }
    #[test]
    fn range_fraction_test() -> crate::Result<()> {
        let index = get_test_index_with_num_docs(false, 100)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "range" : { "range" : { "field" : "fraction_f64", "ranges" : [{
                    "from" : 0.0, "to" : 0.1 }, { "from" : 0.1, "to" : 0.2 },] }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["range"] ["buckets"] [0] ["key"], "*-0");
        assert_eq!(res["range"] ["buckets"] [0] ["doc_count"], 0);
        assert_eq!(res["range"] ["buckets"] [1] ["key"], "0-0.1");
        assert_eq!(res["range"] ["buckets"] [1] ["doc_count"], 10);
        assert_eq!(res["range"] ["buckets"] [2] ["key"], "0.1-0.2");
        assert_eq!(res["range"] ["buckets"] [2] ["doc_count"], 10);
        assert_eq!(res["range"] ["buckets"] [3] ["key"], "0.2-*");
        assert_eq!(res["range"] ["buckets"] [3] ["doc_count"], 80);
        Ok(())
    }
    #[test]
    fn range_fraction_test_with_sub_agg() -> crate::Result<()> {
        let index = get_test_index_with_num_docs(false, 100)?;
        let sub_agg_req: Aggregations = serde_json::from_value(
                json!({ "avg" : { "avg" : { "field" : "score_f64", } } }),
            )
            .unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "range" : { "range" : { "field" : "fraction_f64", "ranges" : [{
                    "from" : 0.0, "to" : 0.1 }, { "from" : 0.1, "to" : 0.2 },] }, "aggs"
                    : sub_agg_req } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(res["range"] ["buckets"] [0] ["key"], "*-0");
        assert_eq!(res["range"] ["buckets"] [0] ["doc_count"], 0);
        assert_eq!(res["range"] ["buckets"] [1] ["key"], "0-0.1");
        assert_eq!(res["range"] ["buckets"] [1] ["doc_count"], 10);
        assert_eq!(res["range"] ["buckets"] [2] ["key"], "0.1-0.2");
        assert_eq!(res["range"] ["buckets"] [2] ["doc_count"], 10);
        assert_eq!(res["range"] ["buckets"] [3] ["key"], "0.2-*");
        assert_eq!(res["range"] ["buckets"] [3] ["doc_count"], 80);
        Ok(())
    }
    #[test]
    fn range_keyed_buckets_test() -> crate::Result<()> {
        let index = get_test_index_with_num_docs(false, 100)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "range" : { "range" : { "field" : "fraction_f64", "ranges" : [{
                    "from" : 0.0, "to" : 0.1 }, { "from" : 0.1, "to" : 0.2 },], "keyed" :
                    true }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(
            res, json!({ "range" : { "buckets" : { "*-0" : { "key" : "*-0", "doc_count" :
            0, "to" : 0.0 }, "0-0.1" : { "key" : "0-0.1", "doc_count" : 10, "from" : 0.0,
            "to" : 0.1 }, "0.1-0.2" : { "key" : "0.1-0.2", "doc_count" : 10, "from" :
            0.1, "to" : 0.2 }, "0.2-*" : { "key" : "0.2-*", "doc_count" : 80, "from" :
            0.2 }, } } })
        );
        Ok(())
    }
    #[test]
    fn range_custom_key_test() -> crate::Result<()> {
        let index = get_test_index_with_num_docs(false, 100)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "range" : { "range" : { "field" : "fraction_f64", "ranges" : [{
                    "key" : "custom-key-0-to-0.1", "from" : 0.0, "to" : 0.1 }, { "from" :
                    0.1, "to" : 0.2 },], "keyed" : false }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(
            res, json!({ "range" : { "buckets" : [{ "key" : "*-0", "doc_count" : 0, "to"
            : 0.0 }, { "key" : "custom-key-0-to-0.1", "doc_count" : 10, "from" : 0.0,
            "to" : 0.1 }, { "key" : "0.1-0.2", "doc_count" : 10, "from" : 0.1, "to" : 0.2
            }, { "key" : "0.2-*", "doc_count" : 80, "from" : 0.2 }] } })
        );
        Ok(())
    }
    #[test]
    fn range_date_test_single_segment() -> crate::Result<()> {
        range_date_test_with_opt(true)
    }
    #[test]
    fn range_date_test_multi_segment() -> crate::Result<()> {
        range_date_test_with_opt(false)
    }
    fn range_date_test_with_opt(merge_segments: bool) -> crate::Result<()> {
        let index = get_test_index_2_segments(merge_segments)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "date_ranges" : { "range" : { "field" : "date", "ranges" : [{ "to"
                    : 1546300800000000000i64 }, { "from" : 1546300800000000000i64, "to" :
                    1546387200000000000i64 },], "keyed" : false }, } }
                ),
            )
            .unwrap();
        let agg_res = exec_request(agg_req, &index)?;
        let res: Value = serde_json::from_str(&serde_json::to_string(&agg_res)?)?;
        assert_eq!(res["date_ranges"] ["buckets"] [0] ["from_as_string"], Value::Null);
        assert_eq!(res["date_ranges"] ["buckets"] [0] ["key"], "*-2019-01-01T00:00:00Z");
        assert_eq!(
            res["date_ranges"] ["buckets"] [1] ["from_as_string"], "2019-01-01T00:00:00Z"
        );
        assert_eq!(
            res["date_ranges"] ["buckets"] [1] ["to_as_string"], "2019-01-02T00:00:00Z"
        );
        assert_eq!(
            res["date_ranges"] ["buckets"] [2] ["from_as_string"], "2019-01-02T00:00:00Z"
        );
        assert_eq!(res["date_ranges"] ["buckets"] [2] ["to_as_string"], Value::Null);
        Ok(())
    }
    #[test]
    fn range_custom_key_keyed_buckets_test() -> crate::Result<()> {
        let index = get_test_index_with_num_docs(false, 100)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "range" : { "range" : { "field" : "fraction_f64", "ranges" : [{
                    "key" : "custom-key-0-to-0.1", "from" : 0.0, "to" : 0.1 },], "keyed"
                    : true }, } }
                ),
            )
            .unwrap();
        let res = exec_request_with_query(agg_req, &index, None)?;
        assert_eq!(
            res, json!({ "range" : { "buckets" : { "*-0" : { "key" : "*-0", "doc_count" :
            0, "to" : 0.0 }, "custom-key-0-to-0.1" : { "key" : "custom-key-0-to-0.1",
            "doc_count" : 10, "from" : 0.0, "to" : 0.1 }, "0.1-*" : { "key" : "0.1-*",
            "doc_count" : 90, "from" : 0.1 }, } } })
        );
        Ok(())
    }
    #[test]
    fn bucket_test_extend_range_hole() {
        let buckets = vec![(10f64..20f64).into(), (30f64..40f64).into()];
        let collector = get_collector_from_ranges(buckets, ColumnType::F64);
        let buckets = collector.parent_buckets[0].clone();
        assert_eq!(buckets[0].range.start, u64::MIN);
        assert_eq!(buckets[0].range.end, 10f64.to_u64());
        assert_eq!(buckets[1].range.start, 10f64.to_u64());
        assert_eq!(buckets[1].range.end, 20f64.to_u64());
        assert_eq!(buckets[2].range.start, 20f64.to_u64());
        assert_eq!(buckets[2].range.end, 30f64.to_u64());
        assert_eq!(buckets[3].range.start, 30f64.to_u64());
        assert_eq!(buckets[3].range.end, 40f64.to_u64());
    }
    #[test]
    fn bucket_test_range_conversion_special_case() {
        let buckets = vec![
            (f64::MIN..10f64).into(), (10f64..20f64).into(), (20f64..f64::MAX).into(),
        ];
        let collector = get_collector_from_ranges(buckets, ColumnType::F64);
        let buckets = collector.parent_buckets[0].clone();
        assert_eq!(buckets[0].range.start, u64::MIN);
        assert_eq!(buckets[0].range.end, 10f64.to_u64());
        assert_eq!(buckets[1].range.start, 10f64.to_u64());
        assert_eq!(buckets[1].range.end, 20f64.to_u64());
        assert_eq!(buckets[2].range.start, 20f64.to_u64());
        assert_eq!(buckets[2].range.end, u64::MAX);
        assert_eq!(buckets.len(), 3);
    }
    #[test]
    fn bucket_range_test_negative_vals() {
        let buckets = vec![(- 10f64..- 1f64).into()];
        let collector = get_collector_from_ranges(buckets, ColumnType::F64);
        let buckets = collector.parent_buckets[0].clone();
        assert_eq!(& buckets[0].bucket.key.to_string(), "*--10");
        assert_eq!(& buckets[buckets.len() - 1].bucket.key.to_string(), "-1-*");
    }
    #[test]
    fn bucket_range_test_positive_vals() {
        let buckets = vec![(0f64..10f64).into()];
        let collector = get_collector_from_ranges(buckets, ColumnType::F64);
        let buckets = collector.parent_buckets[0].clone();
        assert_eq!(& buckets[0].bucket.key.to_string(), "*-0");
        assert_eq!(& buckets[buckets.len() - 1].bucket.key.to_string(), "10-*");
    }
    #[test]
    fn range_binary_search_test_u64() {
        let check_ranges = |ranges: Vec<RangeAggregationRange>| {
            let collector = get_collector_from_ranges(ranges, ColumnType::U64);
            let search = |val: u64| get_bucket_pos(val, &collector.parent_buckets[0]);
            assert_eq!(search(u64::MIN), 0);
            assert_eq!(search(9), 0);
            assert_eq!(search(10), 1);
            assert_eq!(search(11), 1);
            assert_eq!(search(99), 1);
            assert_eq!(search(100), 2);
            assert_eq!(search(u64::MAX - 1), 2);
        };
        let ranges = vec![(10.0..100.0).into()];
        check_ranges(ranges);
        let ranges = vec![
            RangeAggregationRange { key : None, to : Some(10.0), from : None, }, (10.0
            ..100.0).into(),
        ];
        check_ranges(ranges);
        let ranges = vec![
            RangeAggregationRange { key : None, to : Some(10.0), from : None, }, (10.0
            ..100.0).into(), RangeAggregationRange { key : None, to : None, from :
            Some(100.0), },
        ];
        check_ranges(ranges);
    }
    #[test]
    fn range_binary_search_test_f64() {
        let ranges = vec![(10.0..100.0).into()];
        let collector = get_collector_from_ranges(ranges, ColumnType::F64);
        let search = |val: u64| get_bucket_pos(val, &collector.parent_buckets[0]);
        assert_eq!(search(u64::MIN), 0);
        assert_eq!(search(9f64.to_u64()), 0);
        assert_eq!(search(10f64.to_u64()), 1);
        assert_eq!(search(11f64.to_u64()), 1);
        assert_eq!(search(99f64.to_u64()), 1);
        assert_eq!(search(100f64.to_u64()), 2);
        assert_eq!(search(u64::MAX - 1), 2);
    }
}
