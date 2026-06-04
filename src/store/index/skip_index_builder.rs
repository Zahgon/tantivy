use std::io;
use std::io::Write;
use common::{BinarySerializable, VInt};
use crate::store::index::block::CheckpointBlock;
use crate::store::index::{Checkpoint, CHECKPOINT_PERIOD};
struct LayerBuilder {
    buffer: Vec<u8>,
    pub block: CheckpointBlock,
}
impl LayerBuilder {
    fn finish(self) -> Vec<u8> {
        panic!("STUB: not implemented");
    }
    fn new() -> LayerBuilder {
        panic!("STUB: not implemented");
    }
    /// Serializes the block, and return a checkpoint representing
    /// the entire block.
    ///
    /// If the block was empty to begin with, simply return `None`.
    fn flush_block(&mut self) -> Option<Checkpoint> {
        panic!("STUB: not implemented");
    }
    fn push(&mut self, checkpoint: Checkpoint) {
        panic!("STUB: not implemented");
    }
    fn insert(&mut self, checkpoint: Checkpoint) -> Option<Checkpoint> {
        panic!("STUB: not implemented");
    }
}
pub struct SkipIndexBuilder {
    layers: Vec<LayerBuilder>,
}
impl SkipIndexBuilder {
    pub fn new() -> SkipIndexBuilder {
        panic!("STUB: not implemented");
    }
    fn get_layer(&mut self, layer_id: usize) -> &mut LayerBuilder {
        panic!("STUB: not implemented");
    }
    pub fn insert(&mut self, checkpoint: Checkpoint) {
        panic!("STUB: not implemented");
    }
    pub fn serialize_into<W: Write>(mut self, output: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
