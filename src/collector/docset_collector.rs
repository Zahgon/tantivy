use std::collections::HashSet;
use super::{Collector, SegmentCollector};
use crate::{DocAddress, DocId, Score};
/// Collectors that returns the set of DocAddress that matches the query.
///
/// This collector is mostly useful for tests.
pub struct DocSetCollector;
impl Collector for DocSetCollector {
    type Fruit = HashSet<DocAddress>;
    type Child = DocSetChildCollector;
    fn for_segment(
        &self,
        segment_local_id: crate::SegmentOrdinal,
        _segment: &crate::SegmentReader,
    ) -> crate::Result<Self::Child> {
        panic!("STUB: not implemented");
    }
    fn requires_scoring(&self) -> bool {
        panic!("STUB: not implemented");
    }
    fn merge_fruits(
        &self,
        segment_fruits: Vec<(u32, HashSet<DocId>)>,
    ) -> crate::Result<Self::Fruit> {
        panic!("STUB: not implemented");
    }
}
pub struct DocSetChildCollector {
    segment_local_id: u32,
    docs: HashSet<DocId>,
}
impl SegmentCollector for DocSetChildCollector {
    type Fruit = (u32, HashSet<DocId>);
    fn collect(&mut self, doc: crate::DocId, _score: Score) {
        panic!("STUB: not implemented");
    }
    fn harvest(self) -> (u32, HashSet<DocId>) {
        panic!("STUB: not implemented");
    }
}
