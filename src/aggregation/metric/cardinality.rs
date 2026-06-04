use std::fmt::Debug;
use std::hash::Hash;
use std::io;
use columnar::column_values::CompactSpaceU64Accessor;
use columnar::{Column, ColumnType, Dictionary, StrColumn};
use common::{BitSet, TinySet};
use datasketches::hll::{Coupon, HllSketch, HllType, HllUnion};
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::aggregation::agg_data::AggregationsSegmentCtx;
use crate::aggregation::intermediate_agg_result::{
    IntermediateAggregationResult, IntermediateAggregationResults,
    IntermediateMetricResult,
};
use crate::aggregation::segment_agg_result::SegmentAggregationCollector;
use crate::aggregation::*;
use crate::TantivyError;
/// Log2 of the number of registers for the HLL sketch.
/// 2^11 = 2048 registers, giving ~2.3% relative error and ~1KB per sketch (Hll4).
const LG_K: u8 = 11;
/// Promote FxHashSet<u64> -> PagedBitset at ~3% density (`len * 32 >
/// dict_num_terms`). Past this point the bitset (~`dict_num_terms / 7.5`
/// bytes) is smaller than the hashset (~10 B/entry minimum) and avoids
/// the per-insert hash.
const PROMOTION_RATIO: u64 = 32;
/// # Cardinality
///
/// The cardinality aggregation allows for computing an estimate
/// of the number of different values in a data set based on the
/// Apache DataSketches HyperLogLog algorithm. This is particularly useful for
/// understanding the uniqueness of values in a large dataset where counting
/// each unique value individually would be computationally expensive.
///
/// For example, you might use a cardinality aggregation to estimate the number
/// of unique visitors to a website by aggregating on a field that contains
/// user IDs or session IDs.
///
/// To use the cardinality aggregation, you'll need to provide a field to
/// aggregate on. The following example demonstrates a request for the cardinality
/// of the "user_id" field:
///
/// ```JSON
/// {
///     "cardinality": {
///         "field": "user_id"
///     }
/// }
/// ```
///
/// This request will return an estimate of the number of unique values in the
/// "user_id" field.
///
/// ## Missing Values
///
/// The `missing` parameter defines how documents that are missing a value should be treated.
/// By default, documents without a value for the specified field are ignored. However, you can
/// specify a default value for these documents using the `missing` parameter. This can be useful
/// when you want to include documents with missing values in the aggregation.
///
/// For example, the following request treats documents with missing values in the "user_id"
/// field as if they had a value of "unknown":
///
/// ```JSON
/// {
///     "cardinality": {
///         "field": "user_id",
///         "missing": "unknown"
///     }
/// }
/// ```
///
/// # Estimation Accuracy
///
/// The cardinality aggregation provides an approximate count, which is usually
/// accurate within a small error range. This trade-off allows for efficient
/// computation even on very large datasets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CardinalityAggregationReq {
    /// The field name to compute the percentiles on.
    pub field: String,
    /// The missing parameter defines how documents that are missing a value should be treated.
    /// By default they will be ignored but it is also possible to treat them as if they had a
    /// value. Examples in JSON format:
    /// { "field": "my_numbers", "missing": "10.0" }
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub missing: Option<Key>,
}
/// Contains all information required by the SegmentCardinalityCollector to perform the
/// cardinality aggregation on a segment.
pub struct CardinalityAggReqData {
    /// The column accessor to access the fast field values.
    pub accessor: Column<u64>,
    /// The column_type of the field.
    pub column_type: ColumnType,
    /// The string dictionary column if the field is of type string.
    pub str_dict_column: Option<StrColumn>,
    /// The missing value normalized to the internal u64 representation of the field type.
    pub missing_value_for_accessor: Option<u64>,
    /// The name of the aggregation.
    pub name: String,
    /// The aggregation request.
    pub req: CardinalityAggregationReq,
}
impl CardinalityAggReqData {
    /// Estimate the memory consumption of this struct in bytes.
    pub fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl CardinalityAggregationReq {
    /// Creates a new [`CardinalityAggregationReq`] instance from a field name.
    pub fn from_field_name(field_name: String) -> Self {
        panic!("STUB: not implemented");
    }
    /// Returns the field name the aggregation is computed on.
    pub fn field_name(&self) -> &str {
        panic!("STUB: not implemented");
    }
}
/// A CouponCache is here to cache the mapping term ordinal -> coupon (see above).
/// The idea is that we do not want to fetch terms associated to several term ordinals,
/// several times due to the fact that we have several buckets.
enum CouponCache {
    Dense { coupon_map: Vec<Coupon>, missing_coupon_opt: Option<Coupon> },
    Sparse { coupon_map: FxHashMap<u64, Coupon>, missing_coupon_opt: Option<Coupon> },
}
impl CouponCache {
    fn new(
        term_ords: Vec<u64>,
        coupons: Vec<Coupon>,
        missing_coupon_opt: Option<Coupon>,
    ) -> CouponCache {
        panic!("STUB: not implemented");
    }
}
const BITSET_PAGE_SHIFT: u32 = 10;
const BITSET_PAGE_BITS: u64 = 1u64 << BITSET_PAGE_SHIFT;
const BITSET_PAGE_MASK: u64 = BITSET_PAGE_BITS - 1;
const BITSET_WORDS_PER_PAGE: usize = (BITSET_PAGE_BITS / 64) as usize;
#[derive(Clone)]
struct PagedBitsetPage {
    words: [TinySet; BITSET_WORDS_PER_PAGE],
}
impl PagedBitsetPage {
    fn new() -> Self {
        panic!("STUB: not implemented");
    }
}
pub(crate) struct PagedBitset {
    pages: Vec<Option<Box<PagedBitsetPage>>>,
    /// Cached number of set bits, maintained on insert.
    count: u64,
}
impl PagedBitset {
    /// Allocates a directory big enough to hold ords up to and including
    /// `max_term_ord`. Pages are allocated lazily on first set.
    fn with_max_term_ord(max_term_ord: u64) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn insert(&mut self, term_ord: u64) {
        panic!("STUB: not implemented");
    }
    /// Number of set bits. O(1).
    #[inline]
    fn len(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    /// Iterate set ords in ascending order.
    fn iter_sorted(&self) -> impl Iterator<Item = u64> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<u64>()
    }
}
/// Threshold below which we use `BitSet` instead of `TermOrdSet`.
///
/// Both `BitSet` and `FxHashSet<u64>` have the same 32-byte struct, so the comparison is heap only:
///   * `BitSet` at T=256: 5 `TinySet` words covering 258 bits (with the missing-value sentinel) =
///     40 bytes.
///   * `FxHashSet<u64>` after one insert: 4-bucket hashbrown table ≈ 56 bytes
pub(crate) const BITSET_MAX_TERM_ORD: u64 = 256;
pub(crate) trait TermOrdAccumulator: Sized {
    /// Construct an empty accumulator.
    /// `max_term_ord_inclusive` is the largest term_ord that may be
    /// inserted (used to size pre-allocated bitsets and the dense bitset
    /// on promotion).
    fn new(max_term_ord_inclusive: u64) -> Self;
    fn insert(&mut self, term_ord: u64);
    /// Bulk insert. Implementations may override to hoist any inner
    /// dispatch outside the loop. Default loops `insert`.
    #[inline]
    fn extend_from_iter<I: IntoIterator<Item = u64>>(&mut self, ords: I) {
        for ord in ords {
            self.insert(ord);
        }
    }
    /// Hook called once per ingested block. Adaptive impls use this to
    /// decide on sparse->dense promotion.
    fn maybe_compact(&mut self) {}
    fn len(&self) -> usize;
    fn iter_ords(&self) -> impl Iterator<Item = u64> + '_;
}
impl TermOrdAccumulator for BitSet {
    #[inline]
    fn new(max_term_ord_inclusive: u64) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn insert(&mut self, term_ord: u64) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    fn iter_ords(&self) -> impl Iterator<Item = u64> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<u64>()
    }
}
pub(crate) struct TermOrdSet {
    inner: TermOrdSetInner,
    /// Largest term_ord that may be inserted. Used for both sizing the
    /// dense bitset on promotion and as the promotion-threshold reference.
    max_term_ord_inclusive: u64,
}
enum TermOrdSetInner {
    Sparse(FxHashSet<u64>),
    Dense(PagedBitset),
}
impl TermOrdAccumulator for TermOrdSet {
    fn new(max_term_ord_inclusive: u64) -> Self {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn insert(&mut self, term_ord: u64) {
        panic!("STUB: not implemented");
    }
    /// Hoist the Sparse/Dense match outside the per-ord loop so that a
    /// block of inserts dispatches once.
    fn extend_from_iter<I: IntoIterator<Item = u64>>(&mut self, ords: I) {
        panic!("STUB: not implemented");
    }
    fn maybe_compact(&mut self) {
        panic!("STUB: not implemented");
    }
    fn len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    fn iter_ords(&self) -> impl Iterator<Item = u64> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<u64>()
    }
}
pub(crate) struct SegmentCardinalityCollector<S: TermOrdAccumulator> {
    /// Buckets are Some(_) until they get consumed by into_intermediate_results().
    buckets: Vec<Option<SegmentCardinalityCollectorBucket<S>>>,
    accessor_idx: usize,
    /// The column accessor to access the fast field values.
    accessor: Column<u64>,
    /// The column_type of the field.
    column_type: ColumnType,
    /// The missing value normalized to the internal u64 representation of the field type.
    missing_value_for_accessor: Option<u64>,
    coupon_cache: Option<CouponCache>,
    /// Largest term_ord that may be inserted into a bucket. For str columns
    /// this is `accessor.max_value()`; for non-str columns this is unused
    /// (no inserts go into `entries`) and set to 0.
    max_term_ord_inclusive: u64,
}
impl<S: TermOrdAccumulator> Debug for SegmentCardinalityCollector<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        panic!("STUB: not implemented");
    }
}
/// Per-bucket state. Shape depends on column kind: str columns dedup
/// term ords and only build the HLL sketch at finalization (saves the
/// ~96 B `CardinalityCollector` per bucket during collect); numeric/IpAddr
/// columns feed the sketch directly during collect.
pub(crate) enum SegmentCardinalityCollectorBucket<S: TermOrdAccumulator> {
    Str(S),
    Numeric(CardinalityCollector),
}
impl<S: TermOrdAccumulator> SegmentCardinalityCollectorBucket<S> {
    #[inline(always)]
    pub fn new(column_type: ColumnType, max_term_ord_inclusive: u64) -> Self {
        panic!("STUB: not implemented");
    }
    fn into_intermediate_metric_result(
        self,
        coupon_cache_opt: Option<&CouponCache>,
    ) -> crate::Result<IntermediateMetricResult> {
        panic!("STUB: not implemented");
    }
}
/// Builds a coupon cache from the given buckets, dictionary, and optional missing value.
/// Returns a mapping from term_ord to the hash (coupon) of the associated term.
fn build_coupon_cache<S: TermOrdAccumulator>(
    buckets: &[Option<SegmentCardinalityCollectorBucket<S>>],
    dictionary: &Dictionary,
    missing_value_opt: Option<&Key>,
) -> io::Result<CouponCache> {
    panic!("STUB: not implemented");
}
fn append_to_sketch<S: TermOrdAccumulator>(
    term_ords: &S,
    coupon_cache: &CouponCache,
    sketch: &mut CardinalityCollector,
) {
    panic!("STUB: not implemented");
}
impl<S: TermOrdAccumulator> SegmentCardinalityCollector<S> {
    pub fn from_req(
        column_type: ColumnType,
        accessor_idx: usize,
        accessor: Column<u64>,
        missing_value_for_accessor: Option<u64>,
        max_term_ord_inclusive: u64,
    ) -> Self {
        panic!("STUB: not implemented");
    }
    fn fetch_block_with_field(
        &mut self,
        docs: &[crate::DocId],
        agg_data: &mut AggregationsSegmentCtx,
    ) {
        panic!("STUB: not implemented");
    }
}
impl<S: TermOrdAccumulator + 'static> SegmentAggregationCollector
for SegmentCardinalityCollector<S> {
    fn add_intermediate_aggregation_result(
        &mut self,
        agg_data: &AggregationsSegmentCtx,
        results: &mut IntermediateAggregationResults,
        bucket_id: BucketId,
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
    fn compute_metric_value(
        &self,
        bucket_id: BucketId,
        sub_agg_name: &str,
        sub_agg_property: &str,
        agg_data: &AggregationsSegmentCtx,
    ) -> Option<f64> {
        panic!("STUB: not implemented");
    }
}
#[derive(Clone, Debug)]
/// The cardinality collector used during segment collection and for merging results.
/// Uses Apache DataSketches HLL (lg_k=11, Hll4) for compact binary serialization
/// and cross-language compatibility (e.g. Java `datasketches` library).
pub struct CardinalityCollector {
    sketch: HllSketch,
    /// Salt derived from `ColumnType`, used to differentiate values of different column types
    /// that map to the same u64 (e.g. bool `false` = 0 vs i64 `0`).
    /// Not serialized — only needed during insertion, not after sketch registers are populated.
    salt: u8,
}
impl Default for CardinalityCollector {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl PartialEq for CardinalityCollector {
    fn eq(&self, _other: &Self) -> bool {
        panic!("STUB: not implemented");
    }
}
impl Serialize for CardinalityCollector {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        panic!("STUB: not implemented");
    }
}
impl<'de> Deserialize<'de> for CardinalityCollector {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        panic!("STUB: not implemented");
    }
}
impl CardinalityCollector {
    fn new(salt: u8) -> Self {
        panic!("STUB: not implemented");
    }
    /// Insert a value into the HLL sketch, salted by the column type.
    /// The salt ensures that identical u64 values from different column types
    /// (e.g. bool `false` vs i64 `0`) are counted as distinct.
    fn insert<T: Hash>(&mut self, value: T) {
        panic!("STUB: not implemented");
    }
    fn insert_coupon(&mut self, coupon: Coupon) {
        panic!("STUB: not implemented");
    }
    /// Compute the final cardinality estimate.
    pub fn finalize(self) -> Option<f64> {
        panic!("STUB: not implemented");
    }
    /// Serialize the HLL sketch to its compact binary representation.
    /// The format is cross-language compatible with Apache DataSketches (Java, C++, Python).
    pub fn to_sketch_bytes(&self) -> Vec<u8> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn merge_fruits(
        &mut self,
        right: CardinalityCollector,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::net::IpAddr;
    use std::str::FromStr;
    use columnar::MonotonicallyMappableToU64;
    use crate::aggregation::agg_req::Aggregations;
    use crate::aggregation::tests::{exec_request, get_test_index_from_terms};
    use crate::schema::{IntoIpv6Addr, Schema, FAST, STRING};
    use crate::Index;
    #[test]
    fn cardinality_aggregation_test_empty_index() -> crate::Result<()> {
        let values = vec![];
        let index = get_test_index_from_terms(false, &values)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "string_id", } }, }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 0.0);
        Ok(())
    }
    #[test]
    fn cardinality_aggregation_test_single_segment() -> crate::Result<()> {
        cardinality_aggregation_test_merge_segment(true)
    }
    #[test]
    fn cardinality_aggregation_test() -> crate::Result<()> {
        cardinality_aggregation_test_merge_segment(false)
    }
    fn cardinality_aggregation_test_merge_segment(
        merge_segments: bool,
    ) -> crate::Result<()> {
        let segment_and_terms = vec![
            vec!["terma"], vec!["termb"], vec!["termc"], vec!["terma"], vec!["terma"],
            vec!["terma"], vec!["termb"], vec!["terma"],
        ];
        let index = get_test_index_from_terms(merge_segments, &segment_and_terms)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "string_id", } }, }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 3.0);
        Ok(())
    }
    /// Build a single-segment string-cardinality index with 32 unique terms.
    /// `column.max_value() = 31` is well below `BITSET_MAX_TERM_ORD`,
    /// so the bucket exercises the `BitSet` path end to end.
    #[test]
    fn cardinality_aggregation_test_str_bitset() -> crate::Result<()> {
        let terms: Vec<String> = (0..32).map(|i| format!("term_{i}")).collect();
        let term_refs: Vec<Vec<&str>> = terms
            .iter()
            .map(|t| vec![t.as_str()])
            .collect::<Vec<_>>();
        let index = get_test_index_from_terms(true, &term_refs)?;
        let agg_req: Aggregations = serde_json::from_value(
                json!({ "cardinality" : { "cardinality" : { "field" : "string_id" } }, }),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 32.0);
        Ok(())
    }
    /// `BitSet` path with a `missing` parameter: the column-level missing
    /// sentinel (`column.max_value() + 1`) flows into the bitset, the
    /// dict lookup filter at finalization drops it, and the missing
    /// coupon is applied separately.
    #[test]
    fn cardinality_aggregation_test_str_bitset_with_missing() {
        let mut schema_builder = Schema::builder();
        let name_field = schema_builder.add_text_field("name", STRING | FAST);
        let index = Index::create_in_ram(schema_builder.build());
        let mut writer = index.writer_for_tests().unwrap();
        for i in 0..16 {
            let term = format!("t{i:02}");
            writer.add_document(doc!(name_field => term)).unwrap();
        }
        writer.add_document(doc!()).unwrap();
        writer.commit().unwrap();
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "name", "missing" :
                    "MISSING_SENTINEL_KEY", } }, }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index).unwrap();
        assert_eq!(res["cardinality"] ["value"], 17.0);
    }
    /// Unit-test the PagedBitset itself: cross-page inserts produce sorted
    /// iteration, len() matches the inserted set, and duplicates are
    /// idempotent.
    #[test]
    fn paged_bitset_basic() {
        use super::PagedBitset;
        let ords = [0u64, 1, 63, 64, 1023, 1024, 1025, 4096, 4097, 9999, 10_000];
        let max_ord = *ords.iter().max().unwrap();
        let mut bitset = PagedBitset::with_max_term_ord(max_ord);
        for &ord in &ords {
            bitset.insert(ord);
            bitset.insert(ord);
        }
        assert_eq!(bitset.len(), ords.len() as u64);
        let collected: Vec<u64> = bitset.iter_sorted().collect();
        let mut expected: Vec<u64> = ords.to_vec();
        expected.sort_unstable();
        assert_eq!(collected, expected);
    }
    /// Unit-test `TermOrdSet`: starts Sparse, promotes to Dense on
    /// `maybe_compact` once the density threshold is crossed, and
    /// `iter_ords()` yields the same set in either state. Ords spanning
    /// multiple paged-bitset pages exercise the Dense iter ordering.
    #[test]
    fn term_ord_set_promotes_on_maybe_compact() {
        use super::{TermOrdAccumulator, TermOrdSet, PROMOTION_RATIO};
        let max_term_ord = 64u64;
        let mut set = <TermOrdSet as TermOrdAccumulator>::new(max_term_ord);
        set.insert(0);
        set.insert(7);
        set.maybe_compact();
        assert_eq!(set.len(), 2);
        set.insert(20);
        assert_eq!(set.len(), 3);
        assert!(3u64 * PROMOTION_RATIO > max_term_ord);
        set.maybe_compact();
        set.insert(15);
        set.insert(15);
        assert_eq!(set.len(), 4);
        let mut collected: Vec<u64> = set.iter_ords().collect();
        collected.sort_unstable();
        assert_eq!(collected, vec![0, 7, 15, 20]);
    }
    /// Unit-test the `BitSet` impl of `TermOrdAccumulator`: insert,
    /// dedup, and iter_ords order.
    #[test]
    fn bitset_accumulator_basic() {
        use common::BitSet;
        use super::TermOrdAccumulator;
        let mut set = <BitSet as TermOrdAccumulator>::new(255);
        for ord in [0u64, 1, 63, 64, 65, 128, 200, 200, 0] {
            <BitSet as TermOrdAccumulator>::insert(&mut set, ord);
        }
        assert_eq!(< BitSet as TermOrdAccumulator >::len(& set), 7);
        let collected: Vec<u64> = set.iter_ords().collect();
        assert_eq!(collected, vec![0, 1, 63, 64, 65, 128, 200]);
    }
    #[test]
    fn cardinality_aggregation_u64() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let id_field = schema_builder.add_u64_field("id", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut writer = index.writer_for_tests()?;
            writer.add_document(doc!(id_field => 1u64))?;
            writer.add_document(doc!(id_field => 2u64))?;
            writer.add_document(doc!(id_field => 3u64))?;
            writer.add_document(doc!())?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "id", "missing" :
                    0u64 }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 4.0);
        Ok(())
    }
    #[test]
    fn cardinality_aggregation_ip_addr() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field = schema_builder.add_ip_addr_field("ip_field", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut writer = index.writer_for_tests()?;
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
                json!({ "cardinality" : { "cardinality" : { "field" : "ip_field" }, } }),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 2.0);
        Ok(())
    }
    #[test]
    fn cardinality_aggregation_json() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field = schema_builder.add_json_field("json", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut writer = index.writer_for_tests()?;
            writer.add_document(doc!(field => json!({ "value" : false })))?;
            writer.add_document(doc!(field => json!({ "value" : true })))?;
            writer
                .add_document(doc!(field => json!({ "value" : i64::from_u64(0u64) })))?;
            writer
                .add_document(doc!(field => json!({ "value" : i64::from_u64(1u64) })))?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "json.value" }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 4.0);
        Ok(())
    }
    /// A JSON path that resolves to both a Str column and a numeric column
    /// produces two collector instances per segment — one with `Str` buckets
    /// and one with `Numeric` buckets. Their `IntermediateMetricResult`s must
    /// merge into the union cardinality.
    #[test]
    fn cardinality_aggregation_json_str_and_numeric() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field = schema_builder.add_json_field("json", FAST);
        let index = Index::create_in_ram(schema_builder.build());
        {
            let mut writer = index.writer_for_tests()?;
            writer.add_document(doc!(field => json!({ "value" : "hello" })))?;
            writer.add_document(doc!(field => json!({ "value" : "world" })))?;
            writer.add_document(doc!(field => json!({ "value" : "hello" })))?;
            writer
                .add_document(doc!(field => json!({ "value" : i64::from_u64(7u64) })))?;
            writer
                .add_document(doc!(field => json!({ "value" : i64::from_u64(42u64) })))?;
            writer
                .add_document(doc!(field => json!({ "value" : i64::from_u64(7u64) })))?;
            writer.commit()?;
        }
        let agg_req: Aggregations = serde_json::from_value(
                json!(
                    { "cardinality" : { "cardinality" : { "field" : "json.value" }, } }
                ),
            )
            .unwrap();
        let res = exec_request(agg_req, &index)?;
        assert_eq!(res["cardinality"] ["value"], 4.0);
        Ok(())
    }
    #[test]
    fn cardinality_collector_serde_roundtrip() {
        use super::CardinalityCollector;
        let mut collector = CardinalityCollector::default();
        collector.insert("hello");
        collector.insert("world");
        collector.insert("hello");
        let serialized = serde_json::to_vec(&collector).unwrap();
        let deserialized: CardinalityCollector = serde_json::from_slice(&serialized)
            .unwrap();
        let original_estimate = collector.finalize().unwrap();
        let roundtrip_estimate = deserialized.finalize().unwrap();
        assert_eq!(original_estimate, roundtrip_estimate);
        assert_eq!(original_estimate, 2.0);
    }
    #[test]
    fn cardinality_collector_merge() {
        use super::CardinalityCollector;
        let mut left = CardinalityCollector::default();
        left.insert("a");
        left.insert("b");
        let mut right = CardinalityCollector::default();
        right.insert("b");
        right.insert("c");
        left.merge_fruits(right).unwrap();
        let estimate = left.finalize().unwrap();
        assert_eq!(estimate, 3.0);
    }
    /// Verifies that merging two small sketches (both in List/Set coupon mode)
    /// produces an exact result — i.e. the HllUnion does not unnecessarily
    /// promote to the full HLL array when the combined cardinality is small.
    #[test]
    fn cardinality_collector_merge_stays_exact_for_small_sets() {
        use super::CardinalityCollector;
        let mut left = CardinalityCollector::default();
        for i in 0u64..50 {
            left.insert(i);
        }
        let mut right = CardinalityCollector::default();
        for i in 30u64..100 {
            right.insert(i);
        }
        left.merge_fruits(right).unwrap();
        let estimate = left.finalize().unwrap();
        assert_eq!(estimate, 100.0);
    }
    #[test]
    fn cardinality_collector_serialize_deserialize_binary() {
        use datasketches::hll::HllSketch;
        use super::CardinalityCollector;
        let mut collector = CardinalityCollector::default();
        collector.insert("apple");
        collector.insert("banana");
        collector.insert("cherry");
        let bytes = collector.to_sketch_bytes();
        let deserialized = HllSketch::deserialize(&bytes).unwrap();
        assert!((deserialized.estimate() - 3.0).abs() < 0.01);
    }
    /// Tests that the `missing` parameter correctly counts a single empty document
    /// for both u64 and str columns.
    #[test]
    fn cardinality_aggregation_missing_value_single_empty_doc() {
        let mut schema_builder = Schema::builder();
        let id_field = schema_builder.add_u64_field("id", FAST);
        let name_field = schema_builder.add_text_field("name", STRING | FAST);
        let index = Index::create_in_ram(schema_builder.build());
        let mut writer = index.writer_for_tests().unwrap();
        writer.add_document(doc!(id_field => 1u64, name_field => "some_name")).unwrap();
        writer.add_document(doc!()).unwrap();
        writer.commit().unwrap();
        {
            let agg_req: Aggregations = serde_json::from_value(
                    json!(
                        { "cardinality" : { "cardinality" : { "field" : "id", "missing" :
                        42u64 }, } }
                    ),
                )
                .unwrap();
            let res = exec_request(agg_req, &index).unwrap();
            assert_eq!(res["cardinality"] ["value"], 2.0);
        }
        {
            let agg_req: Aggregations = serde_json::from_value(
                    json!(
                        { "cardinality" : { "cardinality" : { "field" : "id", "missing" :
                        1u64 }, } }
                    ),
                )
                .unwrap();
            let res = exec_request(agg_req, &index).unwrap();
            assert_eq!(res["cardinality"] ["value"], 1.0);
        }
        {
            let agg_req: Aggregations = serde_json::from_value(
                    json!(
                        { "cardinality" : { "cardinality" : { "field" : "name", "missing"
                        : "other_name" }, } }
                    ),
                )
                .unwrap();
            let res = exec_request(agg_req, &index).unwrap();
            assert_eq!(res["cardinality"] ["value"], 2.0);
        }
        {
            let agg_req: Aggregations = serde_json::from_value(
                    json!(
                        { "cardinality" : { "cardinality" : { "field" : "name", "missing"
                        : "some_name" }, } }
                    ),
                )
                .unwrap();
            let res = exec_request(agg_req, &index).unwrap();
            assert_eq!(res["cardinality"] ["value"], 1.0);
        }
        {
            let agg_req: Aggregations = serde_json::from_value(
                    json!(
                        { "cardinality" : { "cardinality" : { "field" : "name", "missing"
                        : 3, }, } }
                    ),
                )
                .unwrap();
            let res = exec_request(agg_req, &index).unwrap();
            assert_eq!(res["cardinality"] ["value"], 2.0);
        }
    }
    #[test]
    fn cardinality_collector_salt_differentiates_types() {
        use super::CardinalityCollector;
        let mut collector_bool = CardinalityCollector::new(5);
        collector_bool.insert(0u64);
        collector_bool.insert(1u64);
        let mut collector_i64 = CardinalityCollector::new(2);
        collector_i64.insert(0u64);
        collector_i64.insert(1u64);
        collector_bool.merge_fruits(collector_i64).unwrap();
        let estimate = collector_bool.finalize().unwrap();
        assert_eq!(estimate, 4.0);
    }
}
