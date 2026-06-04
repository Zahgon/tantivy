use std::fmt;
use std::ops::Bound;
use std::sync::Arc;
use tantivy_fst::Regex;
use crate::query::Occur;
use crate::schema::{Field, Term};
use crate::Score;
#[derive(Clone)]
pub enum LogicalLiteral {
    Term(Term),
    Phrase { terms: Vec<(usize, Term)>, slop: u32, prefix: bool },
    Range { lower: Bound<Term>, upper: Bound<Term> },
    Set { elements: Vec<Term> },
    All,
    Regex { pattern: Arc<Regex>, field: Field },
}
pub enum LogicalAst {
    Clause(Vec<(Occur, LogicalAst)>),
    Leaf(Box<LogicalLiteral>),
    Boost(Box<LogicalAst>, Score),
}
impl LogicalAst {
    pub fn boost(self, boost: Score) -> LogicalAst {
        panic!("STUB: not implemented");
    }
    pub fn simplify(self) -> LogicalAst {
        panic!("STUB: not implemented");
    }
}
fn occur_letter(occur: Occur) -> &'static str {
    panic!("STUB: not implemented");
}
impl fmt::Debug for LogicalAst {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        panic!("STUB: not implemented");
    }
}
impl From<LogicalLiteral> for LogicalAst {
    fn from(literal: LogicalLiteral) -> LogicalAst {
        panic!("STUB: not implemented");
    }
}
impl fmt::Debug for LogicalLiteral {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        panic!("STUB: not implemented");
    }
}
