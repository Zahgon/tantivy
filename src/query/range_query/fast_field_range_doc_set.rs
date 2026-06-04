use core::fmt::Debug;
use std::ops::RangeInclusive;
use columnar::Column;
use crate::{DocId, DocSet, TERMINATED};
/// Helper to have a cursor over a vec of docids
#[derive(Debug)]
struct VecCursor {
    docs: Vec<u32>,
    current_pos: usize,
}
impl VecCursor {
    fn new() -> Self {
        panic!("STUB: not implemented");
    }
    fn next(&mut self) -> Option<u32> {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn current(&self) -> Option<u32> {
        panic!("STUB: not implemented");
    }
    fn get_cleared_data(&mut self) -> &mut Vec<u32> {
        panic!("STUB: not implemented");
    }
    fn last_doc(&self) -> Option<u32> {
        panic!("STUB: not implemented");
    }
    fn is_empty(&self) -> bool {
        panic!("STUB: not implemented");
    }
}
pub(crate) struct RangeDocSet<T> {
    /// The range filter on the values.
    value_range: RangeInclusive<T>,
    column: Column<T>,
    /// The next docid start range to fetch (inclusive).
    next_fetch_start: u32,
    /// Number of docs range checked in a batch.
    ///
    /// There are two patterns.
    /// - We do a full scan. => We can load large chunks. We don't know in advance if seek call
    ///   will come, so we start with small chunks
    /// - We load docs, interspersed with seek calls. When there are big jumps in the seek, we
    ///   should load small chunks. When the seeks are small, we can employ the same strategy as on
    ///   a full scan.
    fetch_horizon: u32,
    /// Current batch of loaded docs.
    loaded_docs: VecCursor,
    last_seek_pos_opt: Option<u32>,
}
const DEFAULT_FETCH_HORIZON: u32 = 128;
impl<T: Send + Sync + PartialOrd + Copy + Debug + 'static> RangeDocSet<T> {
    pub(crate) fn new(value_range: RangeInclusive<T>, column: Column<T>) -> Self {
        panic!("STUB: not implemented");
    }
    fn reset_fetch_range(&mut self) {
        panic!("STUB: not implemented");
    }
    /// Returns true if more data could be fetched
    fn fetch_block(&mut self) {
        panic!("STUB: not implemented");
    }
    /// check if the distance between the seek calls is large
    fn is_last_seek_distance_large(&self, new_seek: DocId) -> bool {
        panic!("STUB: not implemented");
    }
    /// Fetches a block for docid range [next_fetch_start .. next_fetch_start + HORIZON]
    fn fetch_horizon(&mut self, horizon: u32) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<T: Send + Sync + PartialOrd + Copy + Debug + 'static> DocSet for RangeDocSet<T> {
    #[inline]
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn doc(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    /// Advances the `DocSet` forward until reaching the target, or going to the
    /// lowest [`DocId`] greater than the target.
    ///
    /// If the end of the `DocSet` is reached, [`TERMINATED`] is returned.
    ///
    /// Calling `.seek(target)` on a terminated `DocSet` is legal. Implementation
    /// of `DocSet` should support it.
    ///
    /// Calling `seek(TERMINATED)` is also legal and is the normal way to consume a `DocSet`.
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
    fn size_hint(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    /// Returns a best-effort hint of the
    /// cost to drive the docset.
    fn cost(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::ops::Bound;
    use crate::collector::Count;
    use crate::directory::RamDirectory;
    use crate::query::RangeQuery;
    use crate::{schema, IndexBuilder, TantivyDocument, Term};
    #[test]
    fn range_query_fast_optional_field_minimum() {
        let mut schema_builder = schema::SchemaBuilder::new();
        let id_field = schema_builder.add_text_field("id", schema::STRING);
        let score_field = schema_builder
            .add_u64_field("score", schema::FAST | schema::INDEXED);
        let dir = RamDirectory::default();
        let index = IndexBuilder::new()
            .schema(schema_builder.build())
            .open_or_create(dir)
            .unwrap();
        {
            let mut writer = index.writer(15_000_000).unwrap();
            let count = 1000;
            for i in 0..count {
                let mut doc = TantivyDocument::new();
                doc.add_text(id_field, format!("doc{i}"));
                let nb_scores = i % 2;
                for _ in 0..nb_scores {
                    doc.add_u64(score_field, 80);
                }
                writer.add_document(doc).unwrap();
            }
            writer.commit().unwrap();
        }
        let reader = index.reader().unwrap();
        let searcher = reader.searcher();
        let query = RangeQuery::new(
            Bound::Included(Term::from_field_u64(score_field, 70)),
            Bound::Unbounded,
        );
        let count = searcher.search(&query, &Count).unwrap();
        assert_eq!(count, 500);
    }
    #[test]
    fn range_query_no_overlap_optimization() {
        let mut schema_builder = schema::SchemaBuilder::new();
        let id_field = schema_builder.add_text_field("id", schema::STRING);
        let value_field = schema_builder
            .add_u64_field("value", schema::FAST | schema::INDEXED);
        let dir = RamDirectory::default();
        let index = IndexBuilder::new()
            .schema(schema_builder.build())
            .open_or_create(dir)
            .unwrap();
        {
            let mut writer = index.writer(15_000_000).unwrap();
            for i in 0..100 {
                let mut doc = TantivyDocument::new();
                doc.add_text(id_field, format!("doc{i}"));
                doc.add_u64(value_field, 10 + (i % 11) as u64);
                writer.add_document(doc).unwrap();
            }
            writer.commit().unwrap();
        }
        let reader = index.reader().unwrap();
        let searcher = reader.searcher();
        let query = RangeQuery::new(
            Bound::Included(Term::from_field_u64(value_field, 100)),
            Bound::Included(Term::from_field_u64(value_field, 200)),
        );
        let count = searcher.search(&query, &Count).unwrap();
        assert_eq!(count, 0);
        let query2 = RangeQuery::new(
            Bound::Included(Term::from_field_u64(value_field, 0)),
            Bound::Included(Term::from_field_u64(value_field, 5)),
        );
        let count2 = searcher.search(&query2, &Count).unwrap();
        assert_eq!(count2, 0);
    }
}
