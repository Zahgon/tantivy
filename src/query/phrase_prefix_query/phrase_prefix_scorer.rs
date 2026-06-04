use crate::docset::{DocSet, SeekDangerResult, TERMINATED};
use crate::fieldnorm::FieldNormReader;
use crate::postings::Postings;
use crate::query::bm25::Bm25Weight;
use crate::query::phrase_query::{intersection_count, PhraseScorer};
use crate::query::Scorer;
use crate::{DocId, Score};
#[expect(clippy::large_enum_variant)]
enum PhraseKind<TPostings: Postings> {
    SinglePrefix { position_offset: u32, postings: TPostings, positions: Vec<u32> },
    MultiPrefix(PhraseScorer<TPostings>),
}
impl<TPostings: Postings> PhraseKind<TPostings> {
    fn get_intersection(&mut self) -> &[u32] {
        panic!("STUB: not implemented");
    }
}
impl<TPostings: Postings> DocSet for PhraseKind<TPostings> {
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn doc(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn size_hint(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
}
impl<TPostings: Postings> Scorer for PhraseKind<TPostings> {
    #[inline]
    fn score(&mut self) -> Score {
        panic!("STUB: not implemented");
    }
}
pub struct PhrasePrefixScorer<TPostings: Postings> {
    phrase_scorer: PhraseKind<TPostings>,
    suffixes: Vec<TPostings>,
    suffix_offset: u32,
    phrase_count: u32,
    suffix_position_buffer: Vec<u32>,
}
impl<TPostings: Postings> PhrasePrefixScorer<TPostings> {
    pub fn new(
        mut term_postings: Vec<(usize, TPostings)>,
        similarity_weight_opt: Option<Bm25Weight>,
        fieldnorm_reader: FieldNormReader,
        suffixes: Vec<TPostings>,
        suffix_pos: usize,
    ) -> PhrasePrefixScorer<TPostings> {
        panic!("STUB: not implemented");
    }
    pub fn phrase_count(&self) -> u32 {
        panic!("STUB: not implemented");
    }
    fn matches_prefix(&mut self) -> bool {
        panic!("STUB: not implemented");
    }
}
impl<TPostings: Postings> DocSet for PhrasePrefixScorer<TPostings> {
    fn advance(&mut self) -> DocId {
        panic!("STUB: not implemented");
    }
    fn seek(&mut self, target: DocId) -> DocId {
        panic!("STUB: not implemented");
    }
    fn seek_danger(&mut self, target: DocId) -> SeekDangerResult {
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
impl<TPostings: Postings> Scorer for PhrasePrefixScorer<TPostings> {
    #[inline]
    fn score(&mut self) -> Score {
        panic!("STUB: not implemented");
    }
}
