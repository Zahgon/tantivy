use std::fmt;
use crate::docset::COLLECT_BLOCK_BUFFER_LEN;
use crate::query::{EnableScoring, Explanation, Query, Scorer, Weight};
use crate::{DocId, DocSet, Score, SegmentReader, TantivyError, Term};
/// `ConstScoreQuery` is a wrapper over a query to provide a constant score.
/// It can avoid unnecessary score computation on the wrapped query.
///
/// The document set matched by the `ConstScoreQuery` is strictly the same as the underlying query.
/// The configured score is used for each document.
pub struct ConstScoreQuery {
    query: Box<dyn Query>,
    score: Score,
}
impl ConstScoreQuery {
    /// Builds a const score query.
    pub fn new(query: Box<dyn Query>, score: Score) -> ConstScoreQuery {
        panic!("STUB: not implemented");
    }
}
impl Clone for ConstScoreQuery {
    fn clone(&self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl fmt::Debug for ConstScoreQuery {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("STUB: not implemented");
    }
}
impl Query for ConstScoreQuery {
    fn weight(
        &self,
        enable_scoring: EnableScoring<'_>,
    ) -> crate::Result<Box<dyn Weight>> {
        panic!("STUB: not implemented");
    }
    fn query_terms<'a>(&'a self, visitor: &mut dyn FnMut(&'a Term, bool)) {
        panic!("STUB: not implemented");
    }
}
struct ConstWeight {
    weight: Box<dyn Weight>,
    score: Score,
}
impl ConstWeight {
    pub fn new(weight: Box<dyn Weight>, score: Score) -> Self {
        panic!("STUB: not implemented");
    }
}
impl Weight for ConstWeight {
    fn scorer(
        &self,
        reader: &SegmentReader,
        boost: Score,
    ) -> crate::Result<Box<dyn Scorer>> {
        panic!("STUB: not implemented");
    }
    fn explain(&self, reader: &SegmentReader, doc: u32) -> crate::Result<Explanation> {
        panic!("STUB: not implemented");
    }
    fn count(&self, reader: &SegmentReader) -> crate::Result<u32> {
        panic!("STUB: not implemented");
    }
}
/// Wraps a `DocSet` and simply returns a constant `Scorer`.
/// The `ConstScorer` is useful if you have a `DocSet` where
/// you needed a scorer.
///
/// The `ConstScorer`'s constant score can be set
/// by calling `.set_score(...)`.
pub struct ConstScorer<TDocSet: DocSet> {
    docset: TDocSet,
    score: Score,
}
impl<TDocSet: DocSet> ConstScorer<TDocSet> {
    /// Creates a new `ConstScorer`.
    pub fn new(docset: TDocSet, score: Score) -> ConstScorer<TDocSet> {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet> From<TDocSet> for ConstScorer<TDocSet> {
    fn from(docset: TDocSet) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet> DocSet for ConstScorer<TDocSet> {
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
    fn fill_buffer(&mut self, buffer: &mut [DocId; COLLECT_BLOCK_BUFFER_LEN]) -> usize {
        panic!("STUB: not implemented");
    }
    fn doc(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn size_hint(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn cost(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet + 'static> Scorer for ConstScorer<TDocSet> {
    #[inline]
    fn score(&mut self) -> Score {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::ConstScoreQuery;
    use crate::query::{AllQuery, Query};
    use crate::schema::Schema;
    use crate::{DocAddress, Index, IndexWriter, TantivyDocument};
    #[test]
    fn test_const_score_query_explain() -> crate::Result<()> {
        let schema = Schema::builder().build();
        let index = Index::create_in_ram(schema);
        let mut index_writer: IndexWriter = index.writer_for_tests()?;
        index_writer.add_document(TantivyDocument::new())?;
        index_writer.commit()?;
        let reader = index.reader()?;
        let searcher = reader.searcher();
        let query = ConstScoreQuery::new(Box::new(AllQuery), 0.42);
        let explanation = query.explain(&searcher, DocAddress::new(0, 0u32)).unwrap();
        assert_eq!(
            explanation.to_pretty_json(),
            r#"{
  "value": 0.42,
  "description": "Const",
  "details": [
    {
      "value": 1.0,
      "description": "AllQuery"
    }
  ]
}"#
        );
        Ok(())
    }
}
