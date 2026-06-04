use crate::query::Scorer;
use crate::Score;
/// The `ScoreCombiner` trait defines how to compute
/// an overall score given a list of scores.
pub trait ScoreCombiner: Default + Clone + Send + Copy + 'static {
    /// Aggregates the score combiner with the given scorer.
    ///
    /// The `ScoreCombiner` may decide to call `.scorer.score()`
    /// or not.
    fn update<TScorer: Scorer>(&mut self, scorer: &mut TScorer);
    /// Clears the score combiner state back to its initial state.
    fn clear(&mut self);
    /// Returns the aggregate score.
    fn score(&self) -> Score;
}
/// Just ignores scores. The `DoNothingCombiner` does not
/// even call the scorers `.score()` function.
///
/// It is useful to optimize the case when scoring is disabled.
#[derive(Default, Clone, Copy)]
pub struct DoNothingCombiner;
impl ScoreCombiner for DoNothingCombiner {
    fn update<TScorer: Scorer>(&mut self, _scorer: &mut TScorer) {
        panic!("STUB: not implemented");
    }
    fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn score(&self) -> Score {
        panic!("STUB: not implemented");
    }
}
/// Sums the score of different scorers.
#[derive(Default, Clone, Copy)]
pub struct SumCombiner {
    score: Score,
}
impl ScoreCombiner for SumCombiner {
    fn update<TScorer: Scorer>(&mut self, scorer: &mut TScorer) {
        panic!("STUB: not implemented");
    }
    fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn score(&self) -> Score {
        panic!("STUB: not implemented");
    }
}
/// Take max score of different scorers
/// and optionally sum it with other matches multiplied by `tie_breaker`
#[derive(Default, Clone, Copy)]
pub struct DisjunctionMaxCombiner {
    max: Score,
    sum: Score,
    tie_breaker: Score,
}
impl DisjunctionMaxCombiner {
    /// Creates `DisjunctionMaxCombiner` with tie breaker
    pub fn with_tie_breaker(tie_breaker: Score) -> DisjunctionMaxCombiner {
        panic!("STUB: not implemented");
    }
}
impl ScoreCombiner for DisjunctionMaxCombiner {
    fn update<TScorer: Scorer>(&mut self, scorer: &mut TScorer) {
        panic!("STUB: not implemented");
    }
    fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
    #[inline]
    fn score(&self) -> Score {
        panic!("STUB: not implemented");
    }
}
