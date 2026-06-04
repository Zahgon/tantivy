use columnar::{Column, ColumnBlockAccessor, ColumnType, StrColumn};
use common::BitSet;
use rustc_hash::FxHashSet;
use serde::Serialize;
use tantivy_fst::Regex;
use crate::aggregation::accessor_helpers::{
    get_all_ff_reader_or_empty, get_dynamic_columns, get_ff_reader,
    get_missing_val_as_u64_lenient, get_numeric_or_date_column_types,
};
use crate::aggregation::agg_req::{Aggregation, AggregationVariants, Aggregations};
use crate::aggregation::bucket::{
    build_segment_filter_collector, build_segment_range_collector, CompositeAggReqData,
    CompositeAggregation, CompositeSourceAccessors, FilterAggReqData,
    HistogramAggReqData, HistogramBounds, IncludeExcludeParam, MissingTermAggReqData,
    RangeAggReqData, SegmentHistogramCollector, TermMissingAgg, TermsAggReqData,
    TermsAggregation, TermsAggregationInternal,
};
use crate::aggregation::metric::{
    build_segment_stats_collector, AverageAggregation, CardinalityAggReqData,
    CardinalityAggregationReq, CountAggregation, ExtendedStatsAggregation,
    MaxAggregation, MetricAggReqData, MinAggregation, SegmentCardinalityCollector,
    SegmentExtendedStatsCollector, SegmentPercentilesCollector, StatsAggregation,
    StatsType, SumAggregation, TermOrdSet, TopHitsAggReqData, TopHitsSegmentCollector,
    BITSET_MAX_TERM_ORD,
};
use crate::aggregation::segment_agg_result::{
    GenericSegmentAggregationResultsCollector, SegmentAggregationCollector,
};
use crate::aggregation::{f64_to_fastfield_u64, AggContextParams, Key};
use crate::{SegmentOrdinal, SegmentReader};
#[derive(Default)]
/// Datastructure holding all request data for executing aggregations on a segment.
/// It is passed to the collectors during collection.
pub struct AggregationsSegmentCtx {
    /// Request data for each aggregation type.
    pub per_request: PerRequestAggSegCtx,
    pub context: AggContextParams,
    pub column_block_accessor: ColumnBlockAccessor<u64>,
}
impl AggregationsSegmentCtx {
    pub(crate) fn push_term_req_data(&mut self, data: TermsAggReqData) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_cardinality_req_data(
        &mut self,
        data: CardinalityAggReqData,
    ) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_metric_req_data(&mut self, data: MetricAggReqData) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_top_hits_req_data(&mut self, data: TopHitsAggReqData) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_missing_term_req_data(
        &mut self,
        data: MissingTermAggReqData,
    ) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_histogram_req_data(
        &mut self,
        data: HistogramAggReqData,
    ) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_range_req_data(&mut self, data: RangeAggReqData) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_filter_req_data(&mut self, data: FilterAggReqData) -> usize {
        panic!("STUB: not implemented");
    }
    pub(crate) fn push_composite_req_data(
        &mut self,
        data: CompositeAggReqData,
    ) -> usize {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_term_req_data(&self, idx: usize) -> &TermsAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_cardinality_req_data(&self, idx: usize) -> &CardinalityAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_metric_req_data(&self, idx: usize) -> &MetricAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_top_hits_req_data(&self, idx: usize) -> &TopHitsAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_missing_term_req_data(
        &self,
        idx: usize,
    ) -> &MissingTermAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_histogram_req_data(&self, idx: usize) -> &HistogramAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_range_req_data(&self, idx: usize) -> &RangeAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_composite_req_data(&self, idx: usize) -> &CompositeAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_metric_req_data_mut(
        &mut self,
        idx: usize,
    ) -> &mut MetricAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_cardinality_req_data_mut(
        &mut self,
        idx: usize,
    ) -> &mut CardinalityAggReqData {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn get_histogram_req_data_mut(
        &mut self,
        idx: usize,
    ) -> &mut HistogramAggReqData {
        panic!("STUB: not implemented");
    }
    /// Move out the boxed Histogram request at `idx`, leaving `None`.
    #[inline]
    pub(crate) fn take_histogram_req_data(
        &mut self,
        idx: usize,
    ) -> Box<HistogramAggReqData> {
        panic!("STUB: not implemented");
    }
    /// Put back a Histogram request into an empty slot at `idx`.
    #[inline]
    pub(crate) fn put_back_histogram_req_data(
        &mut self,
        idx: usize,
        value: Box<HistogramAggReqData>,
    ) {
        panic!("STUB: not implemented");
    }
    /// Move out the boxed Range request at `idx`, leaving `None`.
    #[inline]
    pub(crate) fn take_range_req_data(&mut self, idx: usize) -> Box<RangeAggReqData> {
        panic!("STUB: not implemented");
    }
    /// Put back a Range request into an empty slot at `idx`.
    #[inline]
    pub(crate) fn put_back_range_req_data(
        &mut self,
        idx: usize,
        value: Box<RangeAggReqData>,
    ) {
        panic!("STUB: not implemented");
    }
    /// Move out the boxed Filter request at `idx`, leaving `None`.
    #[inline]
    pub(crate) fn take_filter_req_data(&mut self, idx: usize) -> Box<FilterAggReqData> {
        panic!("STUB: not implemented");
    }
    /// Put back a Filter request into an empty slot at `idx`.
    #[inline]
    pub(crate) fn put_back_filter_req_data(
        &mut self,
        idx: usize,
        value: Box<FilterAggReqData>,
    ) {
        panic!("STUB: not implemented");
    }
    /// Move out the Composite request at `idx`.
    #[inline]
    pub(crate) fn take_composite_req_data(
        &mut self,
        idx: usize,
    ) -> Box<CompositeAggReqData> {
        panic!("STUB: not implemented");
    }
    /// Put back a Composite request into an empty slot at `idx`.
    #[inline]
    pub(crate) fn put_back_composite_req_data(
        &mut self,
        idx: usize,
        value: Box<CompositeAggReqData>,
    ) {
        panic!("STUB: not implemented");
    }
}
/// Each type of aggregation has its own request data struct. This struct holds
/// all request data to execute the aggregation request on a single segment.
///
/// The request tree is represented by `agg_tree`. Tree nodes contain the index
/// of their context in corresponding request data vector (e.g. `term_req_data`
/// for a node with [AggKind::Terms]).
#[derive(Default)]
pub struct PerRequestAggSegCtx {
    /// TermsAggReqData contains the request data for a terms aggregation.
    pub term_req_data: Vec<Option<Box<TermsAggReqData>>>,
    /// HistogramAggReqData contains the request data for a histogram aggregation.
    pub histogram_req_data: Vec<Option<Box<HistogramAggReqData>>>,
    /// RangeAggReqData contains the request data for a range aggregation.
    pub range_req_data: Vec<Option<Box<RangeAggReqData>>>,
    /// FilterAggReqData contains the request data for a filter aggregation.
    pub filter_req_data: Vec<Option<Box<FilterAggReqData>>>,
    /// Shared by avg, min, max, sum, stats, extended_stats, count
    pub stats_metric_req_data: Vec<MetricAggReqData>,
    /// CardinalityAggReqData contains the request data for a cardinality aggregation.
    pub cardinality_req_data: Vec<CardinalityAggReqData>,
    /// TopHitsAggReqData contains the request data for a top_hits aggregation.
    pub top_hits_req_data: Vec<TopHitsAggReqData>,
    /// MissingTermAggReqData contains the request data for a missing term aggregation.
    pub missing_term_req_data: Vec<MissingTermAggReqData>,
    /// CompositeAggReqData contains the request data for a composite aggregation.
    pub composite_req_data: Vec<Option<Box<CompositeAggReqData>>>,
    /// Request tree used to build collectors.
    pub agg_tree: Vec<AggRefNode>,
}
impl PerRequestAggSegCtx {
    /// Estimate the memory consumption of this struct in bytes.
    fn get_memory_consumption(&self) -> usize {
        panic!("STUB: not implemented");
    }
    pub fn get_name(&self, node: &AggRefNode) -> &str {
        panic!("STUB: not implemented");
    }
    /// Convert the aggregation tree into a serializable struct representation.
    /// Each node contains: { name, kind, children }.
    #[allow(dead_code)]
    pub fn get_view_tree(&self) -> Vec<AggTreeViewNode> {
        panic!("STUB: not implemented");
    }
}
pub(crate) fn build_segment_agg_collectors_root(
    req: &mut AggregationsSegmentCtx,
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
pub(crate) fn build_segment_agg_collectors(
    req: &mut AggregationsSegmentCtx,
    nodes: &[AggRefNode],
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
fn build_segment_agg_collectors_generic(
    req: &mut AggregationsSegmentCtx,
    nodes: &[AggRefNode],
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
pub(crate) fn build_segment_agg_collector(
    req: &mut AggregationsSegmentCtx,
    node: &AggRefNode,
) -> crate::Result<Box<dyn SegmentAggregationCollector>> {
    panic!("STUB: not implemented");
}
/// See [PerRequestAggSegCtx]
#[derive(Debug, Clone)]
pub struct AggRefNode {
    pub kind: AggKind,
    pub idx_in_req_data: usize,
    pub children: Vec<AggRefNode>,
}
impl AggRefNode {
    pub fn get_sub_agg(
        &self,
        name: &str,
        pr: &PerRequestAggSegCtx,
    ) -> Option<&AggRefNode> {
        panic!("STUB: not implemented");
    }
}
#[derive(Copy, Clone, Debug)]
pub enum AggKind {
    Terms,
    Cardinality,
    /// One of: Statistics, Average, Min, Max, Sum, Count, Stats, ExtendedStats
    StatsKind(StatsType),
    TopHits,
    MissingTerm,
    Histogram,
    DateHistogram,
    Range,
    Filter,
    Composite,
}
impl AggKind {
    #[cfg_attr(not(test), allow(dead_code))]
    fn as_str(&self) -> &'static str {
        panic!("STUB: not implemented");
    }
}
/// Build AggregationsData by walking the request tree.
pub(crate) fn build_aggregations_data_from_req(
    aggs: &Aggregations,
    reader: &SegmentReader,
    segment_ordinal: SegmentOrdinal,
    context: AggContextParams,
) -> crate::Result<AggregationsSegmentCtx> {
    panic!("STUB: not implemented");
}
fn build_nodes(
    agg_name: &str,
    req: &Aggregation,
    reader: &SegmentReader,
    segment_ordinal: SegmentOrdinal,
    data: &mut AggregationsSegmentCtx,
    is_top_level: bool,
) -> crate::Result<Vec<AggRefNode>> {
    panic!("STUB: not implemented");
}
fn build_composite_node(
    agg_name: &str,
    reader: &SegmentReader,
    _segment_ordinal: SegmentOrdinal,
    data: &mut AggregationsSegmentCtx,
    sub_aggs: &Aggregations,
    req: &CompositeAggregation,
) -> crate::Result<AggRefNode> {
    panic!("STUB: not implemented");
}
fn build_children(
    aggs: &Aggregations,
    reader: &SegmentReader,
    segment_ordinal: SegmentOrdinal,
    data: &mut AggregationsSegmentCtx,
) -> crate::Result<Vec<AggRefNode>> {
    panic!("STUB: not implemented");
}
fn get_term_agg_accessors(
    reader: &SegmentReader,
    field_name: &str,
    missing: &Option<Key>,
) -> crate::Result<Vec<(Column<u64>, ColumnType)>> {
    panic!("STUB: not implemented");
}
enum TermsOrCardinalityRequest {
    Terms(TermsAggregation),
    Cardinality(CardinalityAggregationReq),
}
impl TermsOrCardinalityRequest {
    fn as_terms(&self) -> Option<&TermsAggregation> {
        panic!("STUB: not implemented");
    }
}
#[allow(clippy::too_many_arguments)]
fn build_terms_or_cardinality_nodes(
    agg_name: &str,
    field_name: &str,
    missing: &Option<Key>,
    reader: &SegmentReader,
    segment_ordinal: SegmentOrdinal,
    data: &mut AggregationsSegmentCtx,
    sub_aggs: &Aggregations,
    req: TermsOrCardinalityRequest,
    is_top_level: bool,
) -> crate::Result<Vec<AggRefNode>> {
    panic!("STUB: not implemented");
}
/// Builds a single BitSet of allowed term ordinals for a string dictionary column according to
/// include/exclude parameters.
///
/// When `reserve_missing_sentinel` is true, the bitset will have 1 additional slot for the missing
/// term ordinal
fn build_allowed_term_ids_for_str(
    str_col: &StrColumn,
    include: &Option<IncludeExcludeParam>,
    exclude: &Option<IncludeExcludeParam>,
    reserve_missing_sentinel: bool,
) -> crate::Result<Option<BitSet>> {
    panic!("STUB: not implemented");
}
/// Apply a callback to each matching term ordinal for the given include/exclude parameter.
fn for_each_matching_term_ord(
    str_col: &StrColumn,
    param: &IncludeExcludeParam,
    mut cb: impl FnMut(u32),
) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
/// Convert the aggregation tree to something serializable and easy to read.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct AggTreeViewNode {
    pub name: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub children: Vec<AggTreeViewNode>,
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregation::agg_req::Aggregations;
    use crate::aggregation::tests::get_test_index_2_segments;
    fn agg_from_json(
        val: serde_json::Value,
    ) -> crate::aggregation::agg_req::Aggregation {
        serde_json::from_value(val).unwrap()
    }
    #[test]
    fn test_tree_roots_and_expansion_terms_missing_on_numeric() -> crate::Result<()> {
        let index = get_test_index_2_segments(true)?;
        let reader = index.reader()?;
        let searcher = reader.searcher();
        let seg_reader = searcher.segment_reader(0u32);
        let terms_score_missing = agg_from_json(
            json!({ "terms" : { "field" : "score", "missing" : "NA" } }),
        );
        let avg_score = agg_from_json(json!({ "avg" : { "field" : "score" } }));
        let terms_string_with_child = agg_from_json(
            json!(
                { "terms" : { "field" : "string_id" }, "aggs" : { "histo" : { "histogram"
                : { "field" : "score", "interval" : 10.0 } } } }
            ),
        );
        let aggs: Aggregations = vec![
            ("t_score_missing_str".to_string(), terms_score_missing), ("avg_score"
            .to_string(), avg_score), ("terms_string".to_string(),
            terms_string_with_child),
        ]
            .into_iter()
            .collect();
        let data = build_aggregations_data_from_req(
            &aggs,
            seg_reader,
            0u32,
            Default::default(),
        )?;
        let printed_nodes = data.per_request.get_view_tree();
        let printed = serde_json::to_value(&printed_nodes).unwrap();
        let expected = json!(
            [{ "name" : "avg_score", "kind" : "Metric" }, { "name" :
            "t_score_missing_str", "kind" : "MissingTerm" }, { "name" :
            "t_score_missing_str", "kind" : "Terms" }, { "name" : "terms_string", "kind"
            : "Terms", "children" : [{ "name" : "histo", "kind" : "Histogram" }] }]
        );
        assert_eq!(
            printed, expected, "tree json:\n{}", serde_json::to_string_pretty(& printed)
            .unwrap()
        );
        Ok(())
    }
}
