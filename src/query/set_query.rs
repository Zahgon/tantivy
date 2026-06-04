use std::collections::HashMap;
use tantivy_fst::raw::CompiledAddr;
use tantivy_fst::{Automaton, Map};
use crate::query::score_combiner::DoNothingCombiner;
use crate::query::{AutomatonWeight, BooleanWeight, EnableScoring, Occur, Query, Weight};
use crate::schema::{Field, Schema};
use crate::Term;
/// A Term Set Query matches all of the documents containing any of the Term provided
#[derive(Debug, Clone)]
pub struct TermSetQuery {
    terms_map: HashMap<Field, Vec<Term>>,
}
impl TermSetQuery {
    /// Create a Term Set Query
    pub fn new<T: IntoIterator<Item = Term>>(terms: T) -> Self {
        panic!("STUB: not implemented");
    }
    fn specialized_weight(
        &self,
        schema: &Schema,
    ) -> crate::Result<BooleanWeight<DoNothingCombiner>> {
        panic!("STUB: not implemented");
    }
}
impl Query for TermSetQuery {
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
struct SetDfaWrapper(Map<Vec<u8>>);
impl Automaton for SetDfaWrapper {
    type State = Option<CompiledAddr>;
    fn start(&self) -> Option<CompiledAddr> {
        panic!("STUB: not implemented");
    }
    fn is_match(&self, state_opt: &Option<CompiledAddr>) -> bool {
        panic!("STUB: not implemented");
    }
    fn accept(
        &self,
        state_opt: &Option<CompiledAddr>,
        byte: u8,
    ) -> Option<CompiledAddr> {
        panic!("STUB: not implemented");
    }
    fn can_match(&self, state: &Self::State) -> bool {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use crate::collector::TopDocs;
    use crate::query::{QueryParser, TermSetQuery};
    use crate::schema::{Schema, TEXT};
    use crate::{assert_nearly_equals, Index, IndexWriter, Term};
    #[test]
    pub fn test_term_set_query() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        let field1 = schema_builder.add_text_field("field1", TEXT);
        let field2 = schema_builder.add_text_field("field2", TEXT);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema);
        {
            let mut index_writer: IndexWriter = index.writer_for_tests()?;
            index_writer.add_document(doc!(field1 => "doc1", field2 => "val1",))?;
            index_writer.add_document(doc!(field1 => "doc2", field2 => "val2",))?;
            index_writer.add_document(doc!(field1 => "doc3", field2 => "val3",))?;
            index_writer.add_document(doc!(field1 => "val3", field2 => "doc3",))?;
            index_writer.commit()?;
        }
        let reader = index.reader()?;
        let searcher = reader.searcher();
        {
            let terms = vec![Term::from_field_text(field1, "doc1")];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(2).order_by_score())?;
            assert_eq!(top_docs.len(), 1, "Expected 1 document");
            let (score, _) = top_docs[0];
            assert_nearly_equals!(1.0, score);
        }
        {
            let terms = vec![Term::from_field_text(field1, "doc4")];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(1).order_by_score())?;
            assert!(top_docs.is_empty(), "Expected 0 document");
        }
        {
            let terms = vec![
                Term::from_field_text(field1, "doc1"), Term::from_field_text(field1,
                "doc2"),
            ];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(2).order_by_score())?;
            assert_eq!(top_docs.len(), 2, "Expected 2 documents");
            for (score, _) in top_docs {
                assert_nearly_equals!(1.0, score);
            }
        }
        {
            let terms = vec![
                Term::from_field_text(field1, "doc1"), Term::from_field_text(field1,
                "doc1"), Term::from_field_text(field2, "val2"),
            ];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(3).order_by_score())?;
            assert_eq!(top_docs.len(), 2, "Expected 2 document");
            for (score, _) in top_docs {
                assert_nearly_equals!(1.0, score);
            }
        }
        {
            let terms = vec![Term::from_field_text(field1, "doc3")];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(3).order_by_score())?;
            assert_eq!(top_docs.len(), 1, "Expected 1 document");
            let terms = vec![Term::from_field_text(field2, "doc3")];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(3).order_by_score())?;
            assert_eq!(top_docs.len(), 1, "Expected 1 document");
            let terms = vec![
                Term::from_field_text(field1, "doc3"), Term::from_field_text(field2,
                "doc3"),
            ];
            let term_set_query = TermSetQuery::new(terms);
            let top_docs = searcher
                .search(&term_set_query, &TopDocs::with_limit(3).order_by_score())?;
            assert_eq!(top_docs.len(), 2, "Expected 2 document");
        }
        Ok(())
    }
    #[test]
    fn test_term_set_query_parser() -> crate::Result<()> {
        let mut schema_builder = Schema::builder();
        schema_builder.add_text_field("field", TEXT);
        let schema = schema_builder.build();
        let index = Index::create_in_ram(schema.clone());
        let mut index_writer: IndexWriter = index.writer_for_tests()?;
        let field = schema.get_field("field").unwrap();
        index_writer.add_document(doc!(field => "val1",))?;
        index_writer.add_document(doc!(field => "val2",))?;
        index_writer.add_document(doc!(field => "val3",))?;
        index_writer.commit()?;
        let reader = index.reader()?;
        let searcher = reader.searcher();
        let query_parser = QueryParser::for_index(&index, vec![]);
        let query = query_parser.parse_query("field: IN [val1 val2]")?;
        let top_docs = searcher
            .search(&query, &TopDocs::with_limit(3).order_by_score())?;
        assert_eq!(top_docs.len(), 2);
        Ok(())
    }
}
