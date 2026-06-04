use std::collections::hash_set::HashSet;
use std::fmt::{self, Debug, Formatter};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use super::segment_register::SegmentRegister;
use crate::error::TantivyError;
use crate::index::{SegmentId, SegmentMeta};
use crate::indexer::delete_queue::DeleteCursor;
use crate::indexer::SegmentEntry;
#[derive(Default)]
struct SegmentRegisters {
    uncommitted: SegmentRegister,
    committed: SegmentRegister,
}
#[derive(PartialEq, Eq)]
pub(crate) enum SegmentsStatus {
    Committed,
    Uncommitted,
}
impl SegmentRegisters {
    /// Check if all the segments are committed or uncommitted.
    ///
    /// If some segment is missing or segments are in a different state (this should not happen
    /// if tantivy is used correctly), returns `None`.
    fn segments_status(&self, segment_ids: &[SegmentId]) -> Option<SegmentsStatus> {
        panic!("STUB: not implemented");
    }
}
/// The segment manager stores the list of segments
/// as well as their state.
///
/// It guarantees the atomicity of the
/// changes (merges especially)
#[derive(Default)]
pub struct SegmentManager {
    registers: RwLock<SegmentRegisters>,
}
impl Debug for SegmentManager {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl SegmentManager {
    pub fn from_segments(
        segment_metas: Vec<SegmentMeta>,
        delete_cursor: &DeleteCursor,
    ) -> SegmentManager {
        panic!("STUB: not implemented");
    }
    pub fn get_mergeable_segments(
        &self,
        in_merge_segment_ids: &HashSet<SegmentId>,
    ) -> (Vec<SegmentMeta>, Vec<SegmentMeta>) {
        panic!("STUB: not implemented");
    }
    /// Returns all of the segment entries (committed or uncommitted)
    pub fn segment_entries(&self) -> Vec<SegmentEntry> {
        panic!("STUB: not implemented");
    }
    fn read(&self) -> RwLockReadGuard<'_, SegmentRegisters> {
        panic!("STUB: not implemented");
    }
    fn write(&self) -> RwLockWriteGuard<'_, SegmentRegisters> {
        panic!("STUB: not implemented");
    }
    /// Deletes all empty segments
    fn remove_empty_segments(&self) {
        panic!("STUB: not implemented");
    }
    pub(crate) fn remove_all_segments(&self) {
        panic!("STUB: not implemented");
    }
    pub fn commit(&self, segment_entries: Vec<SegmentEntry>) {
        panic!("STUB: not implemented");
    }
    /// Marks a list of segments as in merge.
    ///
    /// Returns an error if some segments are missing, or if
    /// the `segment_ids` are not either all committed or all
    /// uncommitted.
    pub fn start_merge(
        &self,
        segment_ids: &[SegmentId],
    ) -> crate::Result<Vec<SegmentEntry>> {
        panic!("STUB: not implemented");
    }
    pub fn add_segment(&self, segment_entry: SegmentEntry) {
        panic!("STUB: not implemented");
    }
    pub(crate) fn end_merge(
        &self,
        before_merge_segment_ids: &[SegmentId],
        after_merge_segment_entry: Option<SegmentEntry>,
    ) -> crate::Result<SegmentsStatus> {
        panic!("STUB: not implemented");
    }
    pub fn committed_segment_metas(&self) -> Vec<SegmentMeta> {
        panic!("STUB: not implemented");
    }
}
