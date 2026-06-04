use super::IndexWriter;
use crate::schema::document::Document;
use crate::{FutureResult, Opstamp, TantivyDocument};
/// A prepared commit
pub struct PreparedCommit<'a, D: Document = TantivyDocument> {
    index_writer: &'a mut IndexWriter<D>,
    payload: Option<String>,
    opstamp: Opstamp,
}
impl<'a, D: Document> PreparedCommit<'a, D> {
    pub(crate) fn new(index_writer: &'a mut IndexWriter<D>, opstamp: Opstamp) -> Self {
        panic!("STUB: not implemented");
    }
    /// Returns the opstamp associated with the prepared commit.
    pub fn opstamp(&self) -> Opstamp {
        panic!("STUB: not implemented");
    }
    /// Adds an arbitrary payload to the commit.
    pub fn set_payload(&mut self, payload: &str) {
        panic!("STUB: not implemented");
    }
    /// Rollbacks any change.
    pub fn abort(self) -> crate::Result<Opstamp> {
        panic!("STUB: not implemented");
    }
    /// Proceeds to commit.
    /// See `.commit_future()`.
    pub fn commit(self) -> crate::Result<Opstamp> {
        panic!("STUB: not implemented");
    }
    /// Proceeds to commit.
    ///
    /// Unfortunately, contrary to what `PrepareCommit` may suggests,
    /// this operation is not at all really light.
    /// At this point deletes have not been flushed yet.
    pub fn commit_future(self) -> FutureResult<Opstamp> {
        panic!("STUB: not implemented");
    }
}
