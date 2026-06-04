use std::any::Any;
use std::borrow::BorrowMut;
use std::collections::HashSet;
use std::io::Write;
use std::ops::Deref;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use rayon::{ThreadPool, ThreadPoolBuilder};
use super::segment_manager::SegmentManager;
use crate::core::META_FILEPATH;
use crate::directory::{Directory, DirectoryClone, GarbageCollectionResult};
use crate::fastfield::AliveBitSet;
use crate::index::{Index, IndexMeta, IndexSettings, Segment, SegmentId, SegmentMeta};
use crate::indexer::delete_queue::DeleteCursor;
use crate::indexer::index_writer::advance_deletes;
use crate::indexer::merge_operation::MergeOperationInventory;
use crate::indexer::merger::IndexMerger;
use crate::indexer::segment_manager::SegmentsStatus;
use crate::indexer::stamper::Stamper;
use crate::indexer::{
    DefaultMergePolicy, MergeCandidate, MergeOperation, MergePolicy, SegmentEntry,
    SegmentSerializer,
};
use crate::{FutureResult, Opstamp, TantivyError};
const PANIC_CAUGHT: &str = "Panic caught in merge thread";
/// Save the index meta file.
/// This operation is atomic:
/// Either
/// - it fails, in which case an error is returned, and the `meta.json` remains untouched,
/// - it success, and `meta.json` is written and flushed.
///
/// This method is not part of tantivy's public API
pub(crate) fn save_metas(
    metas: &IndexMeta,
    directory: &dyn Directory,
) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
#[derive(Clone)]
pub(crate) struct SegmentUpdater(Arc<InnerSegmentUpdater>);
impl Deref for SegmentUpdater {
    type Target = InnerSegmentUpdater;
    #[inline]
    fn deref(&self) -> &Self::Target {
        panic!("STUB: not implemented");
    }
}
fn garbage_collect_files(
    segment_updater: SegmentUpdater,
) -> crate::Result<GarbageCollectionResult> {
    panic!("STUB: not implemented");
}
/// Merges a list of segments the list of segment givens in the `segment_entries`.
/// This function happens in the calling thread and is computationally expensive.
fn merge(
    index: &Index,
    mut segment_entries: Vec<SegmentEntry>,
    target_opstamp: Opstamp,
) -> crate::Result<Option<SegmentEntry>> {
    panic!("STUB: not implemented");
}
/// Advanced: Merges a list of segments from different indices in a new index.
///
/// Returns `TantivyError` if the indices list is empty or their
/// schemas don't match.
///
/// `output_directory`: is assumed to be empty.
///
/// # Warning
/// This function does NOT check or take the `IndexWriter` is running. It is not
/// meant to work if you have an `IndexWriter` running for the origin indices, or
/// the destination `Index`.
#[doc(hidden)]
pub fn merge_indices<T: Into<Box<dyn Directory>>>(
    indices: &[Index],
    output_directory: T,
) -> crate::Result<Index> {
    panic!("STUB: not implemented");
}
/// Advanced: Merges a list of segments from different indices in a new index.
/// Additional you can provide a delete bitset for each segment to ignore doc_ids.
///
/// Returns `TantivyError` if the indices list is empty or their
/// schemas don't match.
///
/// `output_directory`: is assumed to be empty.
///
/// # Warning
/// This function does NOT check or take the `IndexWriter` is running. It is not
/// meant to work if you have an `IndexWriter` running for the origin indices, or
/// the destination `Index`.
#[doc(hidden)]
pub fn merge_filtered_segments<T: Into<Box<dyn Directory>>>(
    segments: &[Segment],
    target_settings: IndexSettings,
    filter_doc_ids: Vec<Option<AliveBitSet>>,
    output_directory: T,
) -> crate::Result<Index> {
    panic!("STUB: not implemented");
}
pub(crate) struct InnerSegmentUpdater {
    active_index_meta: RwLock<Arc<IndexMeta>>,
    pool: ThreadPool,
    merge_thread_pool: ThreadPool,
    index: Index,
    segment_manager: SegmentManager,
    merge_policy: RwLock<Arc<dyn MergePolicy>>,
    killed: AtomicBool,
    stamper: Stamper,
    merge_operations: MergeOperationInventory,
}
impl SegmentUpdater {
    pub fn create(
        index: Index,
        stamper: Stamper,
        delete_cursor: &DeleteCursor,
        num_merge_threads: usize,
    ) -> crate::Result<SegmentUpdater> {
        panic!("STUB: not implemented");
    }
    pub fn get_merge_policy(&self) -> Arc<dyn MergePolicy> {
        panic!("STUB: not implemented");
    }
    pub fn set_merge_policy(&self, merge_policy: Box<dyn MergePolicy>) {
        panic!("STUB: not implemented");
    }
    fn schedule_task<
        T: 'static + Send,
        F: FnOnce() -> crate::Result<T> + 'static + Send,
    >(&self, task: F) -> FutureResult<T> {
        panic!("STUB: not implemented");
    }
    pub fn schedule_add_segment(&self, segment_entry: SegmentEntry) -> FutureResult<()> {
        panic!("STUB: not implemented");
    }
    /// Orders `SegmentManager` to remove all segments
    pub(crate) fn remove_all_segments(&self) {
        panic!("STUB: not implemented");
    }
    pub fn kill(&mut self) {
        panic!("STUB: not implemented");
    }
    pub fn is_alive(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Apply deletes up to the target opstamp to all segments.
    ///
    /// The method returns copies of the segment entries,
    /// updated with the delete information.
    fn purge_deletes(
        &self,
        target_opstamp: Opstamp,
    ) -> crate::Result<Vec<SegmentEntry>> {
        panic!("STUB: not implemented");
    }
    pub fn save_metas(
        &self,
        opstamp: Opstamp,
        commit_message: Option<String>,
    ) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn schedule_garbage_collect(&self) -> FutureResult<GarbageCollectionResult> {
        panic!("STUB: not implemented");
    }
    /// List the files that are useful to the index.
    ///
    /// This does not include lock files, or files that are obsolete
    /// but have not yet been deleted by the garbage collector.
    fn list_files(&self) -> HashSet<PathBuf> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn schedule_commit(
        &self,
        opstamp: Opstamp,
        payload: Option<String>,
    ) -> FutureResult<Opstamp> {
        panic!("STUB: not implemented");
    }
    fn store_meta(&self, index_meta: &IndexMeta) {
        panic!("STUB: not implemented");
    }
    fn load_meta(&self) -> Arc<IndexMeta> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn make_merge_operation(
        &self,
        segment_ids: &[SegmentId],
    ) -> MergeOperation {
        panic!("STUB: not implemented");
    }
    pub fn start_merge(
        &self,
        merge_operation: MergeOperation,
    ) -> FutureResult<Option<SegmentMeta>> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn get_mergeable_segments(&self) -> (Vec<SegmentMeta>, Vec<SegmentMeta>) {
        panic!("STUB: not implemented");
    }
    fn consider_merge_options(&self) {
        panic!("STUB: not implemented");
    }
    /// Queues a `end_merge` in the segment updater and blocks until it is successfully processed.
    fn end_merge(
        &self,
        merge_operation: MergeOperation,
        mut after_merge_segment_entry: Option<SegmentEntry>,
    ) -> crate::Result<Option<SegmentMeta>> {
        panic!("STUB: not implemented");
    }
    /// Wait for current merging threads.
    ///
    /// Upon termination of the current merging threads,
    /// merge opportunity may appear.
    ///
    /// We keep waiting until the merge policy judges that
    /// no opportunity is available.
    ///
    /// Note that it is not required to call this
    /// method in your application.
    /// Terminating your application without letting
    /// merge terminate is perfectly safe.
    ///
    /// Obsolete files will eventually be cleaned up
    /// by the directory garbage collector.
    pub fn wait_merging_thread(&self) -> crate::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::merge_indices;
    use crate::collector::TopDocs;
    use crate::directory::RamDirectory;
    use crate::fastfield::AliveBitSet;
    use crate::index::{SegmentId, SegmentMetaInventory};
    use crate::indexer::merge_policy::tests::MergeWheneverPossible;
    use crate::indexer::merger::IndexMerger;
    use crate::indexer::segment_updater::merge_filtered_segments;
    use crate::query::QueryParser;
    use crate::schema::*;
    use crate::{Directory, DocAddress, Index, Segment};
    #[test]
    fn test_segment_sort_large_max_doc() {
        let inventory = SegmentMetaInventory::default();
        let mut metas = [
            inventory.new_segment_meta(SegmentId::generate_random(), 100),
            inventory.new_segment_meta(SegmentId::generate_random(), (1u32 << 31) - 1),
            inventory.new_segment_meta(SegmentId::generate_random(), 50_000),
        ];
        metas.sort_by_key(|m| std::cmp::Reverse(m.max_doc()));
        assert_eq!(metas[0].max_doc(), (1u32 << 31) - 1);
        assert_eq!(metas[1].max_doc(), 50_000);
        assert_eq!(metas[2].max_doc(), 100);
    }
    #[test]
    fn test_delete_during_merge() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let index = Index::create_in_ram(schema_builder.build());
        let mut index_writer = index.writer_for_tests()?;
        index_writer.set_merge_policy(Box::new(MergeWheneverPossible));
        for _ in 0..100 {
            index_writer.add_document(doc!(text_field => "a"))?;
            index_writer.add_document(doc!(text_field => "b"))?;
        }
        index_writer.commit()?;
        for _ in 0..100 {
            index_writer.add_document(doc!(text_field => "c"))?;
            index_writer.add_document(doc!(text_field => "d"))?;
        }
        index_writer.commit()?;
        index_writer.add_document(doc!(text_field => "e"))?;
        index_writer.add_document(doc!(text_field => "f"))?;
        index_writer.commit()?;
        let term = Term::from_field_text(text_field, "a");
        index_writer.delete_term(term);
        index_writer.commit()?;
        let reader = index.reader()?;
        assert_eq!(reader.searcher().num_docs(), 302);
        index_writer.wait_merging_threads()?;
        reader.reload()?;
        assert_eq!(reader.searcher().segment_readers().len(), 1);
        assert_eq!(reader.searcher().num_docs(), 302);
        Ok(())
    }
    #[test]
    fn delete_all_docs_min() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let index = Index::create_in_ram(schema_builder.build());
        let mut index_writer = index.writer_for_tests()?;
        for _ in 0..10 {
            index_writer.add_document(doc!(text_field => "a"))?;
            index_writer.add_document(doc!(text_field => "b"))?;
        }
        index_writer.commit()?;
        let seg_ids = index.searchable_segment_ids()?;
        assert!(! seg_ids.is_empty());
        let term = Term::from_field_text(text_field, "a");
        index_writer.delete_term(term);
        index_writer.commit()?;
        let term = Term::from_field_text(text_field, "b");
        index_writer.delete_term(term);
        index_writer.commit()?;
        index_writer.wait_merging_threads()?;
        let reader = index.reader()?;
        assert_eq!(reader.searcher().num_docs(), 0);
        let seg_ids = index.searchable_segment_ids()?;
        assert!(seg_ids.is_empty());
        reader.reload()?;
        assert_eq!(reader.searcher().num_docs(), 0);
        assert!(index.searchable_segment_metas() ?.is_empty());
        assert!(reader.searcher().segment_readers().is_empty());
        Ok(())
    }
    #[test]
    fn delete_all_docs() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let index = Index::create_in_ram(schema_builder.build());
        let mut index_writer = index.writer_for_tests()?;
        for _ in 0..100 {
            index_writer.add_document(doc!(text_field => "a"))?;
            index_writer.add_document(doc!(text_field => "b"))?;
        }
        index_writer.commit()?;
        for _ in 0..100 {
            index_writer.add_document(doc!(text_field => "c"))?;
            index_writer.add_document(doc!(text_field => "d"))?;
        }
        index_writer.commit()?;
        index_writer.add_document(doc!(text_field => "e"))?;
        index_writer.add_document(doc!(text_field => "f"))?;
        index_writer.commit()?;
        let seg_ids = index.searchable_segment_ids()?;
        assert!(! seg_ids.is_empty());
        let term_vals = vec!["a", "b", "c", "d", "e", "f"];
        for term_val in term_vals {
            let term = Term::from_field_text(text_field, term_val);
            index_writer.delete_term(term);
            index_writer.commit()?;
        }
        index_writer.wait_merging_threads()?;
        let reader = index.reader()?;
        assert_eq!(reader.searcher().num_docs(), 0);
        let seg_ids = index.searchable_segment_ids()?;
        assert!(seg_ids.is_empty());
        reader.reload()?;
        assert_eq!(reader.searcher().num_docs(), 0);
        assert!(index.searchable_segment_metas() ?.is_empty());
        assert!(reader.searcher().segment_readers().is_empty());
        Ok(())
    }
    #[test]
    fn test_remove_all_segments() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let index = Index::create_in_ram(schema_builder.build());
        let mut index_writer = index.writer_for_tests()?;
        for _ in 0..100 {
            index_writer.add_document(doc!(text_field => "a"))?;
            index_writer.add_document(doc!(text_field => "b"))?;
        }
        index_writer.commit()?;
        index_writer.segment_updater().remove_all_segments();
        let seg_vec = index_writer.segment_updater().segment_manager.segment_entries();
        assert!(seg_vec.is_empty());
        Ok(())
    }
    #[test]
    fn test_merge_segments() -> crate::Result<()> {
        let mut indices = vec![];
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let schema = schema_builder.build();
        for _ in 0..3 {
            let index = Index::create_in_ram(schema.clone());
            let mut index_writer = index.writer_for_tests()?;
            for _ in 0..100 {
                index_writer.add_document(doc!(text_field => "fizz"))?;
                index_writer.add_document(doc!(text_field => "buzz"))?;
            }
            index_writer.commit()?;
            for _ in 0..1000 {
                index_writer.add_document(doc!(text_field => "foo"))?;
                index_writer.add_document(doc!(text_field => "bar"))?;
            }
            index_writer.commit()?;
            indices.push(index);
        }
        assert_eq!(indices.len(), 3);
        let output_directory: Box<dyn Directory> = Box::<RamDirectory>::default();
        let index = merge_indices(&indices, output_directory)?;
        assert_eq!(index.schema(), schema);
        let segments = index.searchable_segments()?;
        assert_eq!(segments.len(), 1);
        let segment_metas = segments[0].meta();
        assert_eq!(segment_metas.num_deleted_docs(), 0);
        assert_eq!(segment_metas.num_docs(), 6600);
        Ok(())
    }
    #[test]
    fn test_merge_empty_indices_array() {
        let merge_result = merge_indices(&[], RamDirectory::default());
        assert!(merge_result.is_err());
    }
    #[test]
    fn test_merge_mismatched_schema() -> crate::Result<()> {
        let first_index = {
            let mut schema_builder = Schema::builder();
            let text_field = schema_builder.add_text_field("text", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(text_field => "some text"))?;
            index_writer.commit()?;
            index
        };
        let second_index = {
            let mut schema_builder = Schema::builder();
            let body_field = schema_builder.add_text_field("body", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(body_field => "some body"))?;
            index_writer.commit()?;
            index
        };
        let result = merge_indices(
            &[first_index, second_index],
            RamDirectory::default(),
        );
        assert!(result.is_err());
        Ok(())
    }
    #[test]
    fn test_merge_filtered_segments() -> crate::Result<()> {
        let first_index = {
            let mut schema_builder = Schema::builder();
            let text_field = schema_builder.add_text_field("text", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(text_field => "some text 1"))?;
            index_writer.add_document(doc!(text_field => "some text 2"))?;
            index_writer.commit()?;
            index
        };
        let second_index = {
            let mut schema_builder = Schema::builder();
            let text_field = schema_builder.add_text_field("text", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(text_field => "some text 3"))?;
            index_writer.add_document(doc!(text_field => "some text 4"))?;
            index_writer.delete_term(Term::from_field_text(text_field, "4"));
            index_writer.commit()?;
            index
        };
        let mut segments: Vec<Segment> = Vec::new();
        segments.extend(first_index.searchable_segments()?);
        segments.extend(second_index.searchable_segments()?);
        let target_settings = first_index.settings().clone();
        let filter_segment_1 = AliveBitSet::for_test_from_deleted_docs(&[1], 2);
        let filter_segment_2 = AliveBitSet::for_test_from_deleted_docs(&[0], 2);
        let filter_segments = vec![Some(filter_segment_1), Some(filter_segment_2)];
        let merged_index = merge_filtered_segments(
            &segments,
            target_settings,
            filter_segments,
            RamDirectory::default(),
        )?;
        let segments = merged_index.searchable_segments()?;
        assert_eq!(segments.len(), 1);
        let segment_metas = segments[0].meta();
        assert_eq!(segment_metas.num_deleted_docs(), 0);
        assert_eq!(segment_metas.num_docs(), 1);
        Ok(())
    }
    #[test]
    fn test_merge_single_filtered_segments() -> crate::Result<()> {
        let first_index = {
            let mut schema_builder = Schema::builder();
            let text_field = schema_builder.add_text_field("text", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(text_field => "test text"))?;
            index_writer.add_document(doc!(text_field => "some text 2"))?;
            index_writer.add_document(doc!(text_field => "some text 3"))?;
            index_writer.add_document(doc!(text_field => "some text 4"))?;
            index_writer.delete_term(Term::from_field_text(text_field, "4"));
            index_writer.commit()?;
            index
        };
        let mut segments: Vec<Segment> = Vec::new();
        segments.extend(first_index.searchable_segments()?);
        let target_settings = first_index.settings().clone();
        let filter_segment = AliveBitSet::for_test_from_deleted_docs(&[0], 4);
        let filter_segments = vec![Some(filter_segment)];
        let index = merge_filtered_segments(
            &segments,
            target_settings,
            filter_segments,
            RamDirectory::default(),
        )?;
        let segments = index.searchable_segments()?;
        assert_eq!(segments.len(), 1);
        let segment_metas = segments[0].meta();
        assert_eq!(segment_metas.num_deleted_docs(), 0);
        assert_eq!(segment_metas.num_docs(), 2);
        let searcher = index.reader()?.searcher();
        {
            let text_field = index.schema().get_field("text").unwrap();
            let do_search = |term: &str| {
                let query = QueryParser::for_index(&index, vec![text_field])
                    .parse_query(term)
                    .unwrap();
                let top_docs: Vec<(f32, DocAddress)> = searcher
                    .search(&query, &TopDocs::with_limit(3).order_by_score())
                    .unwrap();
                top_docs.iter().map(|el| el.1.doc_id).collect::<Vec<_>>()
            };
            assert_eq!(do_search("test"), vec![] as Vec < u32 >);
            assert_eq!(do_search("text"), vec![0, 1]);
        }
        Ok(())
    }
    #[test]
    fn test_apply_doc_id_filter_in_merger() -> crate::Result<()> {
        let first_index = {
            let mut schema_builder = Schema::builder();
            let text_field = schema_builder.add_text_field("text", TEXT);
            let index = Index::create_in_ram(schema_builder.build());
            let mut index_writer = index.writer_for_tests()?;
            index_writer.add_document(doc!(text_field => "some text 1"))?;
            index_writer.add_document(doc!(text_field => "some text 2"))?;
            index_writer.add_document(doc!(text_field => "some text 3"))?;
            index_writer.add_document(doc!(text_field => "some text 4"))?;
            index_writer.delete_term(Term::from_field_text(text_field, "4"));
            index_writer.commit()?;
            index
        };
        let mut segments: Vec<Segment> = Vec::new();
        segments.extend(first_index.searchable_segments()?);
        let target_settings = first_index.settings().clone();
        {
            let filter_segment = AliveBitSet::for_test_from_deleted_docs(&[1], 4);
            let filter_segments = vec![Some(filter_segment)];
            let target_schema = segments[0].schema();
            let merged_index = Index::create(
                RamDirectory::default(),
                target_schema,
                target_settings.clone(),
            )?;
            let merger: IndexMerger = IndexMerger::open_with_custom_alive_set(
                merged_index.schema(),
                &segments[..],
                filter_segments,
            )?;
            let doc_ids_alive: Vec<_> = merger.readers[0].doc_ids_alive().collect();
            assert_eq!(doc_ids_alive, vec![0, 2]);
        }
        {
            let filter_segments = vec![None];
            let target_schema = segments[0].schema();
            let merged_index = Index::create(
                RamDirectory::default(),
                target_schema,
                target_settings,
            )?;
            let merger: IndexMerger = IndexMerger::open_with_custom_alive_set(
                merged_index.schema(),
                &segments[..],
                filter_segments,
            )?;
            let doc_ids_alive: Vec<_> = merger.readers[0].doc_ids_alive().collect();
            assert_eq!(doc_ids_alive, vec![0, 1, 2]);
        }
        Ok(())
    }
}
