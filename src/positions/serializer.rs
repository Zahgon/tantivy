use std::io::{self, Write};
use common::{BinarySerializable, CountingWriter, VInt};
use crate::positions::COMPRESSION_BLOCK_SIZE;
use crate::postings::compression::{BlockEncoder, VIntEncoder};
/// The PositionSerializer is in charge of serializing all of the positions
/// of all of the terms of a given field.
///
/// It is valid to call write_position_delta more than once per term.
pub struct PositionSerializer<W: io::Write> {
    block_encoder: BlockEncoder,
    positions_wrt: CountingWriter<W>,
    positions_buffer: Vec<u8>,
    block: Vec<u32>,
    bit_widths: Vec<u8>,
}
impl<W: io::Write> PositionSerializer<W> {
    /// Creates a new PositionSerializer writing into the given positions_wrt.
    pub fn new(positions_wrt: W) -> PositionSerializer<W> {
        panic!("STUB: not implemented");
    }
    /// Returns the number of bytes written in the positions write object
    /// at this point.
    /// When called before writing the positions of a term, this value is used as
    /// start offset.
    /// When called after writing the positions of a term, this value is used as
    /// end offset.
    pub fn written_bytes(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    fn remaining_block_len(&self) -> usize {
        panic!("STUB: not implemented");
    }
    /// Writes all of the given positions delta.
    pub fn write_positions_delta(&mut self, mut positions_delta: &[u32]) {
        panic!("STUB: not implemented");
    }
    fn flush_block(&mut self) {
        panic!("STUB: not implemented");
    }
    /// Close the positions for the current term.
    pub fn close_term(&mut self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Close the positions for this term and flushes the data.
    pub fn close(mut self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
