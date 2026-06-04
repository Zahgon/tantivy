use std::io;
use std::ops::Range;
use common::{read_u32_vint, VInt};
use crate::store::index::{Checkpoint, CHECKPOINT_PERIOD};
use crate::DocId;
/// Represents a block of checkpoints.
///
/// The DocStore index checkpoints are organized into block
/// for code-readability and compression purpose.
///
/// A block can be of any size.
pub struct CheckpointBlock {
    pub checkpoints: Vec<Checkpoint>,
}
impl Default for CheckpointBlock {
    fn default() -> CheckpointBlock {
        panic!("STUB: not implemented");
    }
}
impl CheckpointBlock {
    /// If non-empty returns [start_doc, end_doc)
    /// for the overall block.
    pub fn doc_interval(&self) -> Option<Range<DocId>> {
        panic!("STUB: not implemented");
    }
    /// Adding another checkpoint in the block.
    pub fn push(&mut self, checkpoint: Checkpoint) {
        panic!("STUB: not implemented");
    }
    /// Returns the number of checkpoints in the block.
    pub fn len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    pub fn get(&self, idx: usize) -> Checkpoint {
        panic!("STUB: not implemented");
    }
    pub fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
    pub fn serialize(&mut self, buffer: &mut Vec<u8>) {
        panic!("STUB: not implemented");
    }
    pub fn deserialize(&mut self, data: &mut &[u8]) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use std::io;
    use crate::store::index::block::CheckpointBlock;
    use crate::store::index::Checkpoint;
    use crate::DocId;
    fn test_aux_ser_deser(checkpoints: &[Checkpoint]) -> io::Result<()> {
        let mut block = CheckpointBlock::default();
        for checkpoint in checkpoints {
            block.push(checkpoint.clone());
        }
        let mut buffer = Vec::new();
        block.serialize(&mut buffer);
        let mut block_deser = CheckpointBlock::default();
        let checkpoint = Checkpoint {
            doc_range: 0..1,
            byte_range: 2..3,
        };
        block_deser.push(checkpoint);
        let mut data = &buffer[..];
        block_deser.deserialize(&mut data)?;
        assert!(data.is_empty());
        assert_eq!(checkpoints, & block_deser.checkpoints[..]);
        Ok(())
    }
    #[test]
    fn test_block_serialize_empty() -> io::Result<()> {
        test_aux_ser_deser(&[])
    }
    #[test]
    fn test_block_serialize_simple() -> io::Result<()> {
        let checkpoints = vec![
            Checkpoint { doc_range : 10..12, byte_range : 100..120, }
        ];
        test_aux_ser_deser(&checkpoints)
    }
    #[test]
    fn test_block_serialize_large_byte_range() -> io::Result<()> {
        let checkpoints = vec![
            Checkpoint { doc_range : 10..12, byte_range : 8_000_000_000..9_000_000_000, }
        ];
        test_aux_ser_deser(&checkpoints)
    }
    #[test]
    fn test_block_serialize() -> io::Result<()> {
        let offsets: Vec<usize> = (0..11).map(|i| i * i * i).collect();
        let mut checkpoints = vec![];
        let mut start_doc = 0;
        for i in 0..10 {
            let end_doc = (i * i) as DocId;
            checkpoints
                .push(Checkpoint {
                    doc_range: start_doc..end_doc,
                    byte_range: offsets[i]..offsets[i + 1],
                });
            start_doc = end_doc;
        }
        test_aux_ser_deser(&checkpoints)
    }
}
