use std::io;
use serde::{Deserialize, Serialize};
use super::Compressor;
/// Decompressor is deserialized from the doc store footer, when opening an index.
#[derive(Clone, Debug, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decompressor {
    /// No compression
    None,
    /// Use the lz4 decompressor (block format)
    #[cfg(feature = "lz4-compression")]
    Lz4,
    /// Use the zstd decompressor
    #[cfg(feature = "zstd-compression")]
    Zstd,
}
impl From<Compressor> for Decompressor {
    fn from(compressor: Compressor) -> Self {
        panic!("STUB: not implemented");
    }
}
impl Decompressor {
    pub(crate) fn from_id(id: u8) -> Decompressor {
        panic!("STUB: not implemented");
    }
    pub(crate) fn get_id(&self) -> u8 {
        panic!("STUB: not implemented");
    }
    pub(crate) fn decompress(&self, compressed_block: &[u8]) -> io::Result<Vec<u8>> {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub(crate) fn decompress_into(
        &self,
        compressed: &[u8],
        decompressed: &mut Vec<u8>,
    ) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compressor_decompressor_id_test() {
        assert_eq!(Decompressor::from(Compressor::None), Decompressor::None);
        #[cfg(feature = "lz4-compression")]
        assert_eq!(Decompressor::from(Compressor::Lz4), Decompressor::Lz4);
        #[cfg(feature = "zstd-compression")]
        assert_eq!(
            Decompressor::from(Compressor::Zstd(Default::default())), Decompressor::Zstd
        );
    }
}
