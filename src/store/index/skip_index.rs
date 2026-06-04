use common::{BinarySerializable, VInt};
use crate::directory::OwnedBytes;
use crate::store::index::block::CheckpointBlock;
use crate::store::index::Checkpoint;
use crate::DocId;
pub struct LayerCursor<'a> {
    remaining: &'a [u8],
    block: CheckpointBlock,
    cursor: usize,
}
impl Iterator for LayerCursor<'_> {
    type Item = Checkpoint;
    fn next(&mut self) -> Option<Checkpoint> {
        panic!("STUB: not implemented");
    }
}
struct Layer {
    data: OwnedBytes,
}
impl Layer {
    fn cursor(&self) -> impl Iterator<Item = Checkpoint> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<Checkpoint>()
    }
    fn cursor_at_offset(
        &self,
        start_offset: usize,
    ) -> impl Iterator<Item = Checkpoint> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<Checkpoint>()
    }
    fn seek_start_at_offset(&self, target: DocId, offset: usize) -> Option<Checkpoint> {
        panic!("STUB: not implemented");
    }
}
pub struct SkipIndex {
    layers: Vec<Layer>,
}
impl SkipIndex {
    pub fn open(mut data: OwnedBytes) -> SkipIndex {
        panic!("STUB: not implemented");
    }
    pub(crate) fn checkpoints(&self) -> impl Iterator<Item = Checkpoint> + '_ {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)] std::iter::empty::<Checkpoint>()
    }
    pub fn seek(&self, target: DocId) -> Option<Checkpoint> {
        panic!("STUB: not implemented");
    }
}
