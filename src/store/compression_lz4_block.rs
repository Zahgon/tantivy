use std::io::{self};
use std::mem;
use lz4_flex::{compress_into, decompress_into};
#[inline]
#[expect(clippy::uninit_vec)]
pub fn compress(uncompressed: &[u8], compressed: &mut Vec<u8>) -> io::Result<()> {
    panic!("STUB: not implemented");
}
#[inline]
#[expect(clippy::uninit_vec)]
pub fn decompress(compressed: &[u8], decompressed: &mut Vec<u8>) -> io::Result<()> {
    panic!("STUB: not implemented");
}
