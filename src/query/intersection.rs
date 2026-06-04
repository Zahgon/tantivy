use common::TinySet;
use super::size_hint::estimate_intersection;
use crate::docset::{DocSet, SeekDangerResult, BLOCK_NUM_TINYBITSETS, TERMINATED};
use crate::query::term_query::TermScorer;
use crate::query::{EmptyScorer, Scorer};
use crate::{DocId, Score};
/// Returns the intersection scorer.
///
/// The score associated with the documents is the sum of the
/// score of the `Scorer`s given in argument.
///
/// For better performance, the function uses a
/// specialized implementation if the two
/// shortest scorers are `TermScorer`s.
///
/// num_docs_segment is the number of documents in the segment. It is used for estimating the
/// `size_hint` of the intersection.
pub fn intersect_scorers(
    mut scorers: Vec<Box<dyn Scorer>>,
    segment_num_docs: u32,
) -> Box<dyn Scorer> {
    panic!("STUB: not implemented");
}
/// Creates a `DocSet` that iterate through the intersection of two or more `DocSet`s.
pub struct Intersection<TDocSet: DocSet, TOtherDocSet: DocSet = Box<dyn Scorer>> {
    left: TDocSet,
    right: TDocSet,
    others: Vec<TOtherDocSet>,
    segment_num_docs: u32,
}
fn go_to_first_doc<TDocSet: DocSet>(docsets: &mut [TDocSet]) -> DocId {
    panic!("STUB: not implemented");
}
impl<TDocSet: DocSet> Intersection<TDocSet, TDocSet> {
    /// num_docs is the number of documents in the segment.
    pub(crate) fn new(
        mut docsets: Vec<TDocSet>,
        segment_num_docs: u32,
    ) -> Intersection<TDocSet, TDocSet> {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet> Intersection<TDocSet, TDocSet> {
    pub(crate) fn docset_mut_specialized(&mut self, ord: usize) -> &mut TDocSet {
        panic!("STUB: not implemented");
    }
}
impl<TDocSet: DocSet, TOtherDocSet: DocSet> DocSet
for Intersection<TDocSet, TOtherDocSet> {
    #[inline]
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
    /// Seeks to the target if necessary and checks if the target is an exact match.
    ///
    /// Some implementations may choose to advance past the target if beneficial for performance.
    /// The return value is `true` if the target is in the docset, and `false` otherwise.
    fn seek_danger(&mut self, target: DocId) -> SeekDangerResult {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn doc(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn size_hint(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn cost(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    fn count_including_deleted(&mut self) -> u32 {
        panic!("STUB: not implemented");
    }
}
const EMPTY_BLOCK: [TinySet; BLOCK_NUM_TINYBITSETS] = [TinySet::EMPTY; BLOCK_NUM_TINYBITSETS];
/// ANDs `other` into `mask` in-place. Returns `true` if the result is all zeros.
#[inline]
fn and_blocks_and_return_is_empty(
    mask: &mut [TinySet; BLOCK_NUM_TINYBITSETS],
    update: &[TinySet; BLOCK_NUM_TINYBITSETS],
) -> bool {
    panic!("STUB: not implemented");
}
impl<TDocSet: DocSet, TOtherDocSet: DocSet> Intersection<TDocSet, TOtherDocSet> {
    fn count_including_deleted_sparse(&mut self) -> u32 {
        panic!("STUB: not implemented");
    }
    /// Dense block-wise bitmask intersection count.
    ///
    /// Fills a 1024-doc window from each iterator, ANDs the bitmasks together,
    /// and popcounts the result. `fill_bitset_block` handles seeking tails forward
    /// when they lag behind the current block.
    fn count_including_deleted_dense(&mut self) -> u32 {
        panic!("STUB: not implemented");
    }
}
impl<TScorer, TOtherScorer> Scorer for Intersection<TScorer, TOtherScorer>
where
    TScorer: Scorer,
    TOtherScorer: Scorer,
{
    #[inline]
    fn score(&mut self) -> Score {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use super::Intersection;
    use crate::collector::Count;
    use crate::docset::{DocSet, TERMINATED};
    use crate::postings::tests::test_skip_against_unoptimized;
    use crate::query::{QueryParser, VecDocSet};
    use crate::schema::{Schema, TEXT};
    use crate::Index;
    #[test]
    fn test_intersection() {
        {
            let left = VecDocSet::from(vec![1, 3, 9]);
            let right = VecDocSet::from(vec![3, 4, 9, 18]);
            let mut intersection = Intersection::new(vec![left, right], 10);
            assert_eq!(intersection.doc(), 3);
            assert_eq!(intersection.advance(), 9);
            assert_eq!(intersection.doc(), 9);
            assert_eq!(intersection.advance(), TERMINATED);
        }
        {
            let a = VecDocSet::from(vec![1, 3, 9]);
            let b = VecDocSet::from(vec![3, 4, 9, 18]);
            let c = VecDocSet::from(vec![1, 5, 9, 111]);
            let mut intersection = Intersection::new(vec![a, b, c], 10);
            assert_eq!(intersection.doc(), 9);
            assert_eq!(intersection.advance(), TERMINATED);
        }
    }
    #[test]
    fn test_intersection_zero() {
        let left = VecDocSet::from(vec![0]);
        let right = VecDocSet::from(vec![0]);
        let mut intersection = Intersection::new(vec![left, right], 10);
        assert_eq!(intersection.doc(), 0);
        assert_eq!(intersection.advance(), TERMINATED);
    }
    #[test]
    fn test_intersection_skip() {
        let left = VecDocSet::from(vec![0, 1, 2, 4]);
        let right = VecDocSet::from(vec![2, 5]);
        let mut intersection = Intersection::new(vec![left, right], 10);
        assert_eq!(intersection.seek(2), 2);
        assert_eq!(intersection.doc(), 2);
    }
    #[test]
    fn test_intersection_skip_against_unoptimized() {
        test_skip_against_unoptimized(
            || {
                let left = VecDocSet::from(vec![4]);
                let right = VecDocSet::from(vec![2, 5]);
                Box::new(Intersection::new(vec![left, right], 10))
            },
            vec![0, 2, 4, 5, 6],
        );
        test_skip_against_unoptimized(
            || {
                let mut left = VecDocSet::from(vec![1, 4, 5, 6]);
                let mut right = VecDocSet::from(vec![2, 5, 10]);
                left.advance();
                right.advance();
                Box::new(Intersection::new(vec![left, right], 10))
            },
            vec![0, 1, 2, 3, 4, 5, 6, 7, 10, 11],
        );
        test_skip_against_unoptimized(
            || {
                Box::new(
                    Intersection::new(
                        vec![
                            VecDocSet::from(vec![1, 4, 5, 6]), VecDocSet::from(vec![1, 2,
                            5, 6]), VecDocSet::from(vec![1, 4, 5, 6]),
                            VecDocSet::from(vec![1, 5, 6]), VecDocSet::from(vec![2, 4, 5,
                            7, 8]),
                        ],
                        10,
                    ),
                )
            },
            vec![0, 1, 2, 3, 4, 5, 6, 7, 10, 11],
        );
    }
    #[test]
    fn test_intersection_empty() {
        let a = VecDocSet::from(vec![1, 3]);
        let b = VecDocSet::from(vec![1, 4]);
        let c = VecDocSet::from(vec![3, 9]);
        let intersection = Intersection::new(vec![a, b, c], 10);
        assert_eq!(intersection.doc(), TERMINATED);
    }
    #[test]
    fn test_intersection_abc() {
        let a = VecDocSet::from(vec![2, 3, 6]);
        let b = VecDocSet::from(vec![1, 3, 5]);
        let c = VecDocSet::from(vec![1, 3, 5]);
        let mut intersection = Intersection::new(vec![c, b, a], 10);
        let mut docs = Vec::new();
        use crate::DocSet;
        while intersection.doc() != TERMINATED {
            docs.push(intersection.doc());
            intersection.advance();
        }
        assert_eq!(& docs, & [3]);
    }
    #[test]
    fn test_intersection_termination() {
        use crate::query::score_combiner::DoNothingCombiner;
        use crate::query::{BufferedUnionScorer, ConstScorer, VecDocSet};
        let a1 = ConstScorer::new(VecDocSet::from(vec![0u32, 10000]), 1.0);
        let a2 = ConstScorer::new(VecDocSet::from(vec![0u32, 10000]), 1.0);
        let mut b_scorers = vec![];
        for _ in 0..2 {
            b_scorers.push(ConstScorer::new(VecDocSet::from(vec![0, 10000]), 1.0));
        }
        let union = BufferedUnionScorer::build(
            b_scorers,
            DoNothingCombiner::default,
            30000,
        );
        let mut m_docs = vec![0, 20000];
        for i in 30000..30100 {
            m_docs.push(i);
        }
        let m = ConstScorer::new(VecDocSet::from(m_docs), 1.0);
        let mut intersection = crate::query::intersect_scorers(
            vec![Box::new(a1), Box::new(a2), Box::new(union), Box::new(m)],
            40000,
        );
        while intersection.doc() != TERMINATED {
            intersection.advance();
        }
    }
    fn sorted_deduped_vec(
        max_val: u32,
        max_size: usize,
    ) -> impl Strategy<Value = Vec<u32>> {
        prop::collection::vec(0..max_val, 0..max_size)
            .prop_map(|mut vec| {
                vec.sort();
                vec.dedup();
                vec
            })
    }
    proptest! {
        #[test] fn prop_test_intersection_consistency(a in sorted_deduped_vec(100, 10), b
        in sorted_deduped_vec(100, 10), num_docs in 100u32..500u32) { let left =
        VecDocSet::from(a.clone()); let right = VecDocSet::from(b.clone()); let mut
        intersection = Intersection::new(vec![left, right], num_docs); let expected : Vec
        < u32 > = a.iter().cloned().filter(| doc | b.contains(doc)).collect(); for
        expected_doc in expected { assert_eq!(intersection.doc(), expected_doc);
        intersection.advance(); } assert_eq!(intersection.doc(), TERMINATED); }
    }
    proptest! {
        #[test] fn prop_test_count_including_deleted_matches_default(a in
        sorted_deduped_vec(1200, 400), b in sorted_deduped_vec(1200, 400), c in
        sorted_deduped_vec(1200, 400), num_docs in 1200u32..2000u32,) { let expected :
        u32 = a.iter().filter(| doc | b.contains(doc) && c.contains(doc)).count() as u32;
        let make_intersection = || { Intersection::new(vec![VecDocSet::from(a.clone()),
        VecDocSet::from(b.clone()), VecDocSet::from(c.clone()),], num_docs,) }; let mut
        intersection = make_intersection(); let count = intersection
        .count_including_deleted(); prop_assert_eq!(count, expected,
        "count_including_deleted mismatch: a={:?}, b={:?}, c={:?}", a, b, c); }
    }
    #[test]
    fn test_count_including_deleted_two_way() {
        let left = VecDocSet::from(vec![1, 3, 9]);
        let right = VecDocSet::from(vec![3, 4, 9, 18]);
        let mut intersection = Intersection::new(vec![left, right], 100);
        assert_eq!(intersection.count_including_deleted(), 2);
    }
    #[test]
    fn test_count_including_deleted_empty() {
        let a = VecDocSet::from(vec![1, 3]);
        let b = VecDocSet::from(vec![1, 4]);
        let c = VecDocSet::from(vec![3, 9]);
        let mut intersection = Intersection::new(vec![a, b, c], 100);
        assert_eq!(intersection.count_including_deleted(), 0);
    }
    /// Test with enough documents to exercise the dense path (>= num_docs/32).
    #[test]
    fn test_count_including_deleted_dense_path() {
        let docs_a: Vec<u32> = (0..2000).step_by(2).collect();
        let docs_b: Vec<u32> = (0..2000).step_by(3).collect();
        let expected = docs_a.iter().filter(|d| *d % 3 == 0).count() as u32;
        let a = VecDocSet::from(docs_a);
        let b = VecDocSet::from(docs_b);
        let mut intersection = Intersection::new(vec![a, b], 2000);
        assert_eq!(intersection.count_including_deleted(), expected);
    }
    /// Test that spans multiple blocks (>1024 docs).
    #[test]
    fn test_count_including_deleted_multi_block() {
        let docs_a: Vec<u32> = (0..5000).collect();
        let docs_b: Vec<u32> = (0..5000).step_by(7).collect();
        let expected = docs_b.len() as u32;
        let a = VecDocSet::from(docs_a);
        let b = VecDocSet::from(docs_b);
        let mut intersection = Intersection::new(vec![a, b], 5000);
        assert_eq!(intersection.count_including_deleted(), expected);
    }
    #[test]
    fn test_bug_2811_intersection_candidate_should_increase() {
        let mut schema_builder = Schema::builder();
        let text_field = schema_builder.add_text_field("text", TEXT);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        let mut writer = index.writer_for_tests().unwrap();
        writer.add_document(doc!(text_field => "hello happy tax")).unwrap();
        writer.add_document(doc!(text_field => "hello")).unwrap();
        writer.add_document(doc!(text_field => "hello")).unwrap();
        writer.add_document(doc!(text_field => "happy tax")).unwrap();
        writer.commit().unwrap();
        let query_parser = QueryParser::for_index(&index, Vec::new());
        let query = query_parser
            .parse_query(r#"+text:hello +text:"happy tax""#)
            .unwrap();
        let searcher = index.reader().unwrap().searcher();
        let c = searcher.search(&*query, &Count).unwrap();
        assert_eq!(c, 1);
    }
}
