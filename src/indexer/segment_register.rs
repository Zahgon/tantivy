use std::collections::{HashMap, HashSet};
use std::fmt::{self, Debug, Display, Formatter};
use crate::index::{SegmentId, SegmentMeta};
use crate::indexer::delete_queue::DeleteCursor;
use crate::indexer::segment_entry::SegmentEntry;
/// The segment register keeps track
/// of the list of segment, their size as well
/// as the state they are in.
///
/// It is consumed by indexes to get the list of
/// segments that are currently searchable,
/// and by the index merger to identify
/// merge candidates.
#[derive(Default)]
pub struct SegmentRegister {
    segment_states: HashMap<SegmentId, SegmentEntry>,
}
impl Debug for SegmentRegister {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        panic!("STUB: not implemented");
    }
}
impl Display for SegmentRegister {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        panic!("STUB: not implemented");
    }
}
impl SegmentRegister {
    pub fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
    pub fn get_mergeable_segments(
        &self,
        in_merge_segment_ids: &HashSet<SegmentId>,
    ) -> Vec<SegmentMeta> {
        panic!("STUB: not implemented");
    }
    pub fn segment_ids(&self) -> Vec<SegmentId> {
        panic!("STUB: not implemented");
    }
    pub fn segment_entries(&self) -> Vec<SegmentEntry> {
        panic!("STUB: not implemented");
    }
    pub fn segment_metas(&self) -> Vec<SegmentMeta> {
        panic!("STUB: not implemented");
    }
    pub fn contains_all(&self, segment_ids: &[SegmentId]) -> bool {
        panic!("STUB: not implemented");
    }
    pub fn add_segment_entry(&mut self, segment_entry: SegmentEntry) {
        panic!("STUB: not implemented");
    }
    pub fn remove_segment(&mut self, segment_id: &SegmentId) {
        panic!("STUB: not implemented");
    }
    pub fn get(&self, segment_id: &SegmentId) -> Option<SegmentEntry> {
        panic!("STUB: not implemented");
    }
    pub fn new(
        segment_metas: Vec<SegmentMeta>,
        delete_cursor: &DeleteCursor,
    ) -> SegmentRegister {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::SegmentMetaInventory;
    use crate::indexer::delete_queue::*;
    fn segment_ids(segment_register: &SegmentRegister) -> Vec<SegmentId> {
        segment_register
            .segment_metas()
            .into_iter()
            .map(|segment_meta| segment_meta.id())
            .collect()
    }
    #[test]
    fn test_segment_register() {
        let inventory = SegmentMetaInventory::default();
        let delete_queue = DeleteQueue::default();
        let mut segment_register = SegmentRegister::default();
        let segment_id_a = SegmentId::generate_random();
        let segment_id_b = SegmentId::generate_random();
        let segment_id_merged = SegmentId::generate_random();
        {
            let segment_meta = inventory.new_segment_meta(segment_id_a, 0u32);
            let segment_entry = SegmentEntry::new(
                segment_meta,
                delete_queue.cursor(),
                None,
            );
            segment_register.add_segment_entry(segment_entry);
        }
        assert_eq!(segment_ids(& segment_register), vec![segment_id_a]);
        {
            let segment_meta = inventory.new_segment_meta(segment_id_b, 0u32);
            let segment_entry = SegmentEntry::new(
                segment_meta,
                delete_queue.cursor(),
                None,
            );
            segment_register.add_segment_entry(segment_entry);
        }
        segment_register.remove_segment(&segment_id_a);
        segment_register.remove_segment(&segment_id_b);
        {
            let segment_meta_merged = inventory
                .new_segment_meta(segment_id_merged, 0u32);
            let segment_entry = SegmentEntry::new(
                segment_meta_merged,
                delete_queue.cursor(),
                None,
            );
            segment_register.add_segment_entry(segment_entry);
        }
        assert_eq!(segment_ids(& segment_register), vec![segment_id_merged]);
    }
}
