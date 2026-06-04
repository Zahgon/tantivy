use std::sync::Arc;
use crate::fieldnorm::FieldNormReader;
use crate::query::Explanation;
use crate::schema::Field;
use crate::{Score, Searcher, Term};
const K1: Score = 1.2;
const B: Score = 0.75;
/// An interface to compute the statistics needed in BM25 scoring.
///
/// The standard implementation is a [Searcher] but you can also
/// create your own to adjust the statistics.
pub trait Bm25StatisticsProvider {
    /// The total number of tokens in a given field across all documents in
    /// the index.
    fn total_num_tokens(&self, field: Field) -> crate::Result<u64>;
    /// The total number of documents in the index.
    fn total_num_docs(&self) -> crate::Result<u64>;
    /// The number of documents containing the given term.
    fn doc_freq(&self, term: &Term) -> crate::Result<u64>;
}
impl Bm25StatisticsProvider for Searcher {
    fn total_num_tokens(&self, field: Field) -> crate::Result<u64> {
        panic!("STUB: not implemented");
    }
    fn total_num_docs(&self) -> crate::Result<u64> {
        panic!("STUB: not implemented");
    }
    fn doc_freq(&self, term: &Term) -> crate::Result<u64> {
        panic!("STUB: not implemented");
    }
}
pub(crate) fn idf(doc_freq: u64, doc_count: u64) -> Score {
    panic!("STUB: not implemented");
}
fn cached_tf_component(fieldnorm: u32, average_fieldnorm: Score) -> Score {
    panic!("STUB: not implemented");
}
fn compute_tf_cache(average_fieldnorm: Score) -> Arc<[Score; 256]> {
    panic!("STUB: not implemented");
}
/// A struct used for computing BM25 scores.
#[derive(Clone)]
pub struct Bm25Weight {
    idf_explain: Option<Explanation>,
    weight: Score,
    cache: Arc<[Score; 256]>,
    average_fieldnorm: Score,
}
impl Bm25Weight {
    /// Increase the weight by a multiplicative factor.
    pub fn boost_by(&self, boost: Score) -> Bm25Weight {
        panic!("STUB: not implemented");
    }
    /// Construct a [Bm25Weight] for a phrase of terms.
    pub fn for_terms(
        statistics: &dyn Bm25StatisticsProvider,
        terms: &[Term],
    ) -> crate::Result<Bm25Weight> {
        panic!("STUB: not implemented");
    }
    /// Construct a [Bm25Weight] for a single term.
    pub fn for_one_term(
        term_doc_freq: u64,
        total_num_docs: u64,
        avg_fieldnorm: Score,
    ) -> Bm25Weight {
        panic!("STUB: not implemented");
    }
    /// Construct a [Bm25Weight] for a single term.
    /// This method does not carry the [Explanation] for the idf.
    pub fn for_one_term_without_explain(
        term_doc_freq: u64,
        total_num_docs: u64,
        avg_fieldnorm: Score,
    ) -> Bm25Weight {
        panic!("STUB: not implemented");
    }
    pub(crate) fn new(idf_explain: Explanation, average_fieldnorm: Score) -> Bm25Weight {
        panic!("STUB: not implemented");
    }
    pub(crate) fn new_without_explain(idf: f32, average_fieldnorm: Score) -> Bm25Weight {
        panic!("STUB: not implemented");
    }
    /// Compute the BM25 score of a single document.
    #[inline]
    pub fn score(&self, fieldnorm_id: u8, term_freq: u32) -> Score {
        panic!("STUB: not implemented");
    }
    /// Compute the maximum possible BM25 score given this weight.
    pub fn max_score(&self) -> Score {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn tf_factor(&self, fieldnorm_id: u8, term_freq: u32) -> Score {
        panic!("STUB: not implemented");
    }
    /// Produce an [Explanation] of a BM25 score.
    pub fn explain(&self, fieldnorm_id: u8, term_freq: u32) -> Explanation {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::idf;
    use crate::{assert_nearly_equals, Score};
    #[test]
    fn test_idf() {
        let score: Score = 2.0;
        assert_nearly_equals!(idf(1, 2), score.ln());
    }
}
