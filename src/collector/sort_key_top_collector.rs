use std::ops::Range;
use crate::collector::sort_key::{Comparator, SegmentSortKeyComputer, SortKeyComputer};
use crate::collector::{Collector, SegmentCollector, TopNComputer};
use crate::query::Weight;
use crate::schema::Schema;
use crate::{DocAddress, DocId, Result, Score, SegmentReader};
pub(crate) struct TopBySortKeyCollector<TSortKeyComputer> {
    sort_key_computer: TSortKeyComputer,
    doc_range: Range<usize>,
}
impl<TSortKeyComputer> TopBySortKeyCollector<TSortKeyComputer> {
    pub fn new(sort_key_computer: TSortKeyComputer, doc_range: Range<usize>) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<TSortKeyComputer> Collector for TopBySortKeyCollector<TSortKeyComputer>
where
    TSortKeyComputer: SortKeyComputer + Send + Sync + 'static,
{
    type Fruit = Vec<(TSortKeyComputer::SortKey, DocAddress)>;
    type Child = TopBySortKeySegmentCollector<
        TSortKeyComputer::Child,
        TSortKeyComputer::Comparator,
    >;
    fn check_schema(&self, schema: &Schema) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    fn for_segment(
        &self,
        segment_ord: u32,
        segment_reader: &SegmentReader,
    ) -> Result<Self::Child> {
        panic!("STUB: not implemented");
    }
    fn requires_scoring(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(&self, segment_fruits: Vec<Self::Fruit>) -> Result<Self::Fruit> {
        panic!("STUB: not implemented");
    }
    fn collect_segment(
        &self,
        weight: &dyn Weight,
        segment_ord: u32,
        reader: &SegmentReader,
    ) -> crate::Result<Vec<(TSortKeyComputer::SortKey, DocAddress)>> {
        panic!("STUB: not implemented");
    }
}
fn merge_top_k<D: Ord, TSortKey: Clone + std::fmt::Debug, C: Comparator<TSortKey>>(
    sort_key_docs: impl Iterator<Item = (TSortKey, D)>,
    doc_range: Range<usize>,
    comparator: C,
) -> Vec<(TSortKey, D)> {
    panic!("STUB: not implemented");
}
pub struct TopBySortKeySegmentCollector<TSegmentSortKeyComputer, C>
where
    TSegmentSortKeyComputer: SegmentSortKeyComputer,
    C: Comparator<TSegmentSortKeyComputer::SegmentSortKey>,
{
    pub(crate) topn_computer: TopNComputer<
        TSegmentSortKeyComputer::SegmentSortKey,
        DocId,
        C,
    >,
    pub(crate) segment_ord: u32,
    pub(crate) segment_sort_key_computer: TSegmentSortKeyComputer,
}
impl<TSegmentSortKeyComputer, C> SegmentCollector
for TopBySortKeySegmentCollector<TSegmentSortKeyComputer, C>
where
    TSegmentSortKeyComputer: 'static + SegmentSortKeyComputer,
    C: Comparator<TSegmentSortKeyComputer::SegmentSortKey> + 'static,
{
    type Fruit = Vec<(TSegmentSortKeyComputer::SortKey, DocAddress)>;
    fn collect(&mut self, doc: DocId, score: Score) {
        panic!("STUB: not implemented");
    }
    fn harvest(self) -> Self::Fruit {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::ops::Range;
    use rand;
    use rand::seq::SliceRandom as _;
    use super::merge_top_k;
    use crate::collector::sort_key::ComparatorEnum;
    use crate::Order;
    fn test_merge_top_k_aux(
        order: Order,
        doc_range: Range<usize>,
        expected: &[(crate::Score, usize)],
    ) {
        let mut vals: Vec<(crate::Score, usize)> = (0..10)
            .map(|val| (val as f32, val))
            .collect();
        vals.shuffle(&mut rand::rng());
        let vals_merged = merge_top_k(
            vals.into_iter(),
            doc_range,
            ComparatorEnum::from(order),
        );
        assert_eq!(& vals_merged, expected);
    }
    #[test]
    fn test_merge_top_k() {
        test_merge_top_k_aux(Order::Asc, 0..0, &[]);
        test_merge_top_k_aux(Order::Asc, 3..3, &[]);
        test_merge_top_k_aux(Order::Asc, 0..3, &[(0.0f32, 0), (1.0f32, 1), (2.0f32, 2)]);
        test_merge_top_k_aux(
            Order::Asc,
            0..11,
            &[
                (0.0f32, 0),
                (1.0f32, 1),
                (2.0f32, 2),
                (3.0f32, 3),
                (4.0f32, 4),
                (5.0f32, 5),
                (6.0f32, 6),
                (7.0f32, 7),
                (8.0f32, 8),
                (9.0f32, 9),
            ],
        );
        test_merge_top_k_aux(Order::Asc, 1..3, &[(1.0f32, 1), (2.0f32, 2)]);
        test_merge_top_k_aux(Order::Desc, 0..2, &[(9.0f32, 9), (8.0f32, 8)]);
        test_merge_top_k_aux(Order::Desc, 2..4, &[(7.0f32, 7), (6.0f32, 6)]);
    }
}
