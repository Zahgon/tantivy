//! Contains the intermediate aggregation tree, that can be merged.
//! Intermediate aggregation results can be used to merge results between segments or between
//! indices.
use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::hash::Hash;
use std::net::Ipv6Addr;
use columnar::ColumnType;
use itertools::Itertools;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use super::agg_req::{Aggregation, AggregationVariants, Aggregations};
use super::agg_result::{AggregationResult, BucketResult, MetricResult, RangeBucketEntry};
use super::bucket::{
    composite_intermediate_key_ordering, cut_off_buckets, get_agg_name_and_property,
    intermediate_histogram_buckets_to_final_buckets, CompositeAggregation, GetDocCount,
    MissingOrder, Order, OrderTarget, RangeAggregation, TermsAggregation,
};
use super::metric::{
    IntermediateAverage, IntermediateCount, IntermediateExtendedStats, IntermediateMax,
    IntermediateMin, IntermediateStats, IntermediateSum, PercentilesCollector,
    TopHitsTopNComputer,
};
use super::segment_agg_result::AggregationLimitsGuard;
use super::{format_date, AggregationError, Key, SerializedKey};
use crate::aggregation::agg_result::{
    AggregationResults, BucketEntries, BucketEntry, CompositeBucketEntry,
    FilterBucketResult,
};
use crate::aggregation::bucket::TermsAggregationInternal;
use crate::aggregation::metric::CardinalityCollector;
use crate::TantivyError;
/// Contains the intermediate aggregation result, which is optimized to be merged with other
/// intermediate results.
///
/// Notice: This struct should not be de/serialized via JSON format.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntermediateAggregationResults {
    pub(crate) aggs_res: FxHashMap<String, IntermediateAggregationResult>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialOrd, PartialEq)]
/// The key to identify a bucket.
/// This might seem redundant with `Key`, but the point is to have a different
/// Serialize implementation.
pub enum IntermediateKey {
    /// Ip Addr key
    IpAddr(Ipv6Addr),
    /// Bool key
    Bool(bool),
    /// String key
    Str(String),
    /// `f64` key
    F64(f64),
    /// `i64` key
    I64(i64),
    /// `u64` key
    U64(u64),
}
impl From<Key> for IntermediateKey {
    fn from(value: Key) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<IntermediateKey> for Key {
    fn from(value: IntermediateKey) -> Self {
        panic!("STUB: not implemented");
    }
}
impl Eq for IntermediateKey {}
impl std::fmt::Display for IntermediateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl std::hash::Hash for IntermediateKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        panic!("STUB: not implemented");
    }
}
impl IntermediateAggregationResults {
    /// Returns a reference to the intermediate aggregation result for the given key.
    pub fn get(&self, key: &str) -> Option<&IntermediateAggregationResult> {
        panic!("STUB: not implemented");
    }
    /// Removes and returns the intermediate aggregation result for the given key.
    pub fn remove(&mut self, key: &str) -> Option<IntermediateAggregationResult> {
        panic!("STUB: not implemented");
    }
    /// Returns an iterator over the keys in the intermediate aggregation results.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<&String>()
    }
    /// Add a result
    pub fn push(
        &mut self,
        key: String,
        value: IntermediateAggregationResult,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Convert intermediate result and its aggregation request to the final result.
    pub fn into_final_result(
        self,
        req: Aggregations,
        mut limits: AggregationLimitsGuard,
    ) -> crate::Result<AggregationResults> {
        panic!("STUB: not implemented");
    }
    /// Convert intermediate result and its aggregation request to the final result.
    pub(crate) fn into_final_result_internal(
        self,
        req: &Aggregations,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<AggregationResults> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn empty_from_req(req: &Aggregations) -> Self {
        panic!("STUB: not implemented");
    }
    /// Merge another intermediate aggregation result into this result.
    pub fn merge_fruits(
        &mut self,
        mut other: IntermediateAggregationResults,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
pub(crate) fn empty_from_req(req: &Aggregation) -> IntermediateAggregationResult {
    panic!("STUB: not implemented");
}
/// An aggregation is either a bucket or a metric.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
pub enum IntermediateAggregationResult {
    /// Bucket variant
    Bucket(IntermediateBucketResult),
    /// Metric variant
    Metric(IntermediateMetricResult),
}
impl IntermediateAggregationResult {
    pub(crate) fn into_final_result(
        self,
        req: &Aggregation,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<AggregationResult> {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(
        &mut self,
        other: IntermediateAggregationResult,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
/// Holds the intermediate data for metric results
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IntermediateMetricResult {
    /// Intermediate average result.
    Percentiles(PercentilesCollector),
    /// Intermediate average result.
    Average(IntermediateAverage),
    /// Intermediate count result.
    Count(IntermediateCount),
    /// Intermediate max result.
    Max(IntermediateMax),
    /// Intermediate min result.
    Min(IntermediateMin),
    /// Intermediate stats result.
    Stats(IntermediateStats),
    /// Intermediate stats result.
    ExtendedStats(IntermediateExtendedStats),
    /// Intermediate sum result.
    Sum(IntermediateSum),
    /// Intermediate top_hits result
    TopHits(TopHitsTopNComputer),
    /// Intermediate cardinality result
    Cardinality(CardinalityCollector),
}
impl IntermediateMetricResult {
    fn into_final_metric_result(self, req: &Aggregation) -> MetricResult {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(&mut self, other: IntermediateMetricResult) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
/// The intermediate bucket results. Internally they can be easily merged via the keys of the
/// buckets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IntermediateBucketResult {
    /// This is the range entry for a bucket, which contains a key, count, from, to, and optionally
    /// sub_aggregations.
    Range(IntermediateRangeBucketResult),
    /// This is the histogram entry for a bucket, which contains a key, count, and optionally
    /// sub_aggregations.
    Histogram {
        /// The column_type of the underlying `Column` is DateTime
        is_date_agg: bool,
        /// The histogram buckets
        buckets: Vec<IntermediateHistogramBucketEntry>,
    },
    /// Term aggregation
    Terms {
        /// The term buckets
        buckets: IntermediateTermBucketResult,
    },
    /// Filter aggregation - a single bucket with sub-aggregations
    Filter {
        /// Document count in the filter bucket
        doc_count: u64,
        /// Sub-aggregation results
        sub_aggregations: IntermediateAggregationResults,
    },
    /// Composite aggregation
    Composite {
        /// The composite buckets
        buckets: IntermediateCompositeBucketResult,
    },
}
impl IntermediateBucketResult {
    pub(crate) fn into_final_bucket_result(
        self,
        req: &Aggregation,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<BucketResult> {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(&mut self, other: IntermediateBucketResult) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
/// Range aggregation including error counts
pub struct IntermediateRangeBucketResult {
    pub(crate) buckets: FxHashMap<SerializedKey, IntermediateRangeBucketEntry>,
    pub(crate) column_type: Option<ColumnType>,
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
/// Term aggregation including error counts
pub struct IntermediateTermBucketResult {
    pub(crate) entries: FxHashMap<IntermediateKey, IntermediateTermBucketEntry>,
    pub(crate) sum_other_doc_count: u64,
    pub(crate) doc_count_error_upper_bound: u64,
}
impl IntermediateTermBucketResult {
    /// Returns a reference to the map of bucket entries keyed by [`IntermediateKey`].
    pub fn entries(&self) -> &FxHashMap<IntermediateKey, IntermediateTermBucketEntry> {
        panic!("STUB: not implemented");
    }
    /// Returns the count of documents not included in the returned buckets.
    pub fn sum_other_doc_count(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    /// Returns the upper bound of the error on document counts in the returned buckets.
    pub fn doc_count_error_upper_bound(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    pub(crate) fn into_final_result(
        self,
        req: &TermsAggregation,
        sub_aggregation_req: &Aggregations,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<BucketResult> {
        panic!("STUB: not implemented");
    }
}
trait MergeFruits {
    fn merge_fruits(&mut self, other: Self) -> crate::Result<()>;
}
fn merge_maps<V: MergeFruits + Clone, T: Eq + PartialEq + Hash>(
    entries_left: &mut FxHashMap<T, V>,
    mut entries_right: FxHashMap<T, V>,
) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
/// This is the histogram entry for a bucket, which contains a key, count, and optionally
/// sub_aggregations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntermediateHistogramBucketEntry {
    /// The unique the bucket is identified.
    pub key: f64,
    /// The number of documents in the bucket.
    pub doc_count: u64,
    /// The sub_aggregation in this bucket.
    pub sub_aggregation: IntermediateAggregationResults,
}
impl IntermediateHistogramBucketEntry {
    pub(crate) fn into_final_bucket_entry(
        self,
        req: &Aggregations,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<BucketEntry> {
        panic!("STUB: not implemented");
    }
}
/// This is the range entry for a bucket, which contains a key, count, and optionally
/// sub_aggregations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntermediateRangeBucketEntry {
    /// The unique key the bucket is identified with.
    pub key: IntermediateKey,
    /// The number of documents in the bucket.
    pub doc_count: u64,
    /// The sub_aggregation in this bucket.
    pub sub_aggregation_res: IntermediateAggregationResults,
    /// The from range of the bucket. Equals `f64::MIN` when `None`.
    pub from: Option<f64>,
    /// The to range of the bucket. Equals `f64::MAX` when `None`.
    pub to: Option<f64>,
}
impl IntermediateRangeBucketEntry {
    pub(crate) fn into_final_bucket_entry(
        self,
        req: &Aggregations,
        _range_req: &RangeAggregation,
        column_type: Option<ColumnType>,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<RangeBucketEntry> {
        panic!("STUB: not implemented");
    }
}
/// This is the term entry for a bucket, which contains a count, and optionally
/// sub_aggregations.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntermediateTermBucketEntry {
    /// The number of documents in the bucket.
    pub doc_count: u32,
    /// The sub_aggregation in this bucket.
    pub sub_aggregation: IntermediateAggregationResults,
}
impl MergeFruits for IntermediateTermBucketEntry {
    fn merge_fruits(&mut self, other: IntermediateTermBucketEntry) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
impl MergeFruits for IntermediateRangeBucketEntry {
    fn merge_fruits(
        &mut self,
        other: IntermediateRangeBucketEntry,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
impl MergeFruits for IntermediateHistogramBucketEntry {
    fn merge_fruits(
        &mut self,
        other: IntermediateHistogramBucketEntry,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
/// Entry for the composite bucket.
pub type IntermediateCompositeBucketEntry = IntermediateTermBucketEntry;
/// The fully typed key for composite aggregation
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CompositeIntermediateKey {
    /// Bool key
    Bool(bool),
    /// String key
    Str(String),
    /// Float key
    F64(f64),
    /// Signed integer key
    I64(i64),
    /// Unsigned integer key
    U64(u64),
    /// DateTime key, nanoseconds since epoch
    DateTime(i64),
    /// IP Address key
    IpAddr(Ipv6Addr),
    /// Missing value key
    Null,
}
impl Eq for CompositeIntermediateKey {}
impl std::hash::Hash for CompositeIntermediateKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        panic!("STUB: not implemented");
    }
}
/// Composite aggregation page.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntermediateCompositeBucketResult {
    pub(crate) entries: FxHashMap<
        Vec<CompositeIntermediateKey>,
        IntermediateCompositeBucketEntry,
    >,
    pub(crate) target_size: u32,
    pub(crate) orders: Vec<(Order, MissingOrder)>,
}
impl IntermediateCompositeBucketResult {
    pub(crate) fn into_final_result(
        self,
        req: &CompositeAggregation,
        sub_aggregation_req: &Aggregations,
        limits: &mut AggregationLimitsGuard,
    ) -> crate::Result<BucketResult> {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(
        &mut self,
        other: IntermediateCompositeBucketResult,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Trim the composite buckets to the target size, according to the ordering.
    pub(crate) fn trim(&mut self) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
fn trim_composite_buckets(
    entries: FxHashMap<Vec<CompositeIntermediateKey>, IntermediateCompositeBucketEntry>,
    orders: &[(Order, MissingOrder)],
    target_size: u32,
) -> crate::Result<
    Vec<(Vec<CompositeIntermediateKey>, IntermediateCompositeBucketEntry)>,
> {
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use pretty_assertions::assert_eq;
    use super::*;
    fn get_sub_test_tree(data: &[(String, u64)]) -> IntermediateAggregationResults {
        let mut map = HashMap::new();
        let mut buckets = FxHashMap::default();
        for (key, doc_count) in data {
            buckets
                .insert(
                    key.to_string(),
                    IntermediateRangeBucketEntry {
                        key: IntermediateKey::Str(key.to_string()),
                        doc_count: *doc_count,
                        sub_aggregation_res: Default::default(),
                        from: None,
                        to: None,
                    },
                );
        }
        map.insert(
            "my_agg_level2".to_string(),
            IntermediateAggregationResult::Bucket(
                IntermediateBucketResult::Range(IntermediateRangeBucketResult {
                    buckets,
                    column_type: None,
                }),
            ),
        );
        IntermediateAggregationResults {
            aggs_res: map.into_iter().collect(),
        }
    }
    fn get_intermediate_tree_with_ranges(
        data: &[(String, u64, String, u64)],
    ) -> IntermediateAggregationResults {
        let mut map = HashMap::new();
        let mut buckets: FxHashMap<_, _> = Default::default();
        for (key, doc_count, sub_aggregation_key, sub_aggregation_count) in data {
            buckets
                .insert(
                    key.to_string(),
                    IntermediateRangeBucketEntry {
                        key: IntermediateKey::Str(key.to_string()),
                        doc_count: *doc_count,
                        from: None,
                        to: None,
                        sub_aggregation_res: get_sub_test_tree(
                            &[(sub_aggregation_key.to_string(), *sub_aggregation_count)],
                        ),
                    },
                );
        }
        map.insert(
            "my_agg_level1".to_string(),
            IntermediateAggregationResult::Bucket(
                IntermediateBucketResult::Range(IntermediateRangeBucketResult {
                    buckets,
                    column_type: None,
                }),
            ),
        );
        IntermediateAggregationResults {
            aggs_res: map.into_iter().collect(),
        }
    }
    #[test]
    fn test_merge_fruits_tree_1() {
        let mut tree_left = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 50, "1900".to_string(), 25),
                ("blue".to_string(), 30, "1900".to_string(), 30),
            ],
        );
        let tree_right = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 60, "1900".to_string(), 30),
                ("blue".to_string(), 25, "1900".to_string(), 50),
            ],
        );
        tree_left.merge_fruits(tree_right).unwrap();
        let tree_expected = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 110, "1900".to_string(), 55),
                ("blue".to_string(), 55, "1900".to_string(), 80),
            ],
        );
        assert_eq!(tree_left, tree_expected);
    }
    #[test]
    fn test_merge_fruits_tree_2() {
        let mut tree_left = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 50, "1900".to_string(), 25),
                ("blue".to_string(), 30, "1900".to_string(), 30),
            ],
        );
        let tree_right = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 60, "1900".to_string(), 30),
                ("green".to_string(), 25, "1900".to_string(), 50),
            ],
        );
        tree_left.merge_fruits(tree_right).unwrap();
        let tree_expected = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 110, "1900".to_string(), 55),
                ("blue".to_string(), 30, "1900".to_string(), 30),
                ("green".to_string(), 25, "1900".to_string(), 50),
            ],
        );
        assert_eq!(tree_left, tree_expected);
    }
    #[test]
    fn test_merge_fruits_tree_empty() {
        let mut tree_left = get_intermediate_tree_with_ranges(
            &[
                ("red".to_string(), 50, "1900".to_string(), 25),
                ("blue".to_string(), 30, "1900".to_string(), 30),
            ],
        );
        let orig = tree_left.clone();
        tree_left.merge_fruits(IntermediateAggregationResults::default()).unwrap();
        assert_eq!(tree_left, orig);
    }
}
