use crate::directory::OwnedBytes;
use crate::postings::compression::{compressed_block_size, COMPRESSION_BLOCK_SIZE};
use crate::query::Bm25Weight;
use crate::schema::IndexRecordOption;
use crate::{DocId, Score, TERMINATED};
fn encode_bitwidth(bitwidth: u8, delta_1: bool) -> u8 {
    panic!("STUB: not implemented");
}
fn decode_bitwidth(raw_bitwidth: u8) -> (u8, bool) {
    panic!("STUB: not implemented");
}
#[inline]
fn encode_block_wand_max_tf(max_tf: u32) -> u8 {
    panic!("STUB: not implemented");
}
#[inline]
fn decode_block_wand_max_tf(max_tf_code: u8) -> u32 {
    panic!("STUB: not implemented");
}
#[inline]
fn read_u32(data: &[u8]) -> u32 {
    panic!("STUB: not implemented");
}
#[inline]
fn write_u32(val: u32, buf: &mut Vec<u8>) {
    panic!("STUB: not implemented");
}
pub struct SkipSerializer {
    buffer: Vec<u8>,
}
impl SkipSerializer {
    pub fn new() -> SkipSerializer {
        panic!("STUB: not implemented");
    }
    pub fn write_doc(&mut self, last_doc: DocId, doc_num_bits: u8) {
        panic!("STUB: not implemented");
    }
    pub fn write_term_freq(&mut self, tf_num_bits: u8) {
        panic!("STUB: not implemented");
    }
    pub fn write_total_term_freq(&mut self, tf_sum: u32) {
        panic!("STUB: not implemented");
    }
    pub fn write_blockwand_max(&mut self, fieldnorm_id: u8, term_freq: u32) {
        panic!("STUB: not implemented");
    }
    pub fn data(&self) -> &[u8] {
        panic!("STUB: not implemented");
    }
    pub fn clear(&mut self) {
        panic!("STUB: not implemented");
    }
}
#[derive(Clone)]
pub(crate) struct SkipReader {
    last_doc_in_block: DocId,
    pub(crate) last_doc_in_previous_block: DocId,
    owned_read: OwnedBytes,
    skip_info: IndexRecordOption,
    byte_offset: usize,
    remaining_docs: u32,
    block_info: BlockInfo,
    position_offset: u64,
}
#[derive(Clone, Eq, PartialEq, Copy, Debug)]
pub(crate) enum BlockInfo {
    BitPacked {
        doc_num_bits: u8,
        strict_delta_encoded: bool,
        tf_num_bits: u8,
        tf_sum: u32,
        block_wand_fieldnorm_id: u8,
        block_wand_term_freq: u32,
    },
    VInt { num_docs: u32 },
}
impl Default for BlockInfo {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl SkipReader {
    pub fn new(
        data: OwnedBytes,
        doc_freq: u32,
        skip_info: IndexRecordOption,
    ) -> SkipReader {
        panic!("STUB: not implemented");
    }
    #[inline(always)]
    pub fn has_remaining_docs(&self) -> bool {
        panic!("STUB: not implemented");
    }
    pub fn reset(&mut self, data: OwnedBytes, doc_freq: u32) {
        panic!("STUB: not implemented");
    }
    pub fn block_max_score(&self, bm25_weight: &Bm25Weight) -> Option<Score> {
        panic!("STUB: not implemented");
    }
    pub(crate) fn last_doc_in_block(&self) -> DocId {
        panic!("STUB: not implemented");
    }
    pub fn position_offset(&self) -> u64 {
        panic!("STUB: not implemented");
    }
    #[inline]
    pub fn byte_offset(&self) -> usize {
        panic!("STUB: not implemented");
    }
    fn read_block_info(&mut self) {
        panic!("STUB: not implemented");
    }
    pub fn block_info(&self) -> BlockInfo {
        panic!("STUB: not implemented");
    }
    /// Advance the skip reader to the block that may contain the target.
    ///
    /// If the target is larger than all documents, the skip_reader
    /// then advance to the last Variable In block.
    pub fn seek(&mut self, target: DocId) -> bool {
        panic!("STUB: not implemented");
    }
    pub fn advance(&mut self) {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::{
        decode_bitwidth, encode_bitwidth, BlockInfo, IndexRecordOption, SkipReader,
        SkipSerializer,
    };
    use crate::directory::OwnedBytes;
    use crate::postings::compression::COMPRESSION_BLOCK_SIZE;
    #[test]
    fn test_encode_block_wand_max_tf() {
        for tf in 0..255 {
            assert_eq!(super::encode_block_wand_max_tf(tf), tf as u8);
        }
        for &tf in &[255, 256, 1_000_000, u32::MAX] {
            assert_eq!(super::encode_block_wand_max_tf(tf), 255);
        }
    }
    #[test]
    fn test_decode_block_wand_max_tf() {
        for tf in 0..255 {
            assert_eq!(super::decode_block_wand_max_tf(tf), tf as u32);
        }
        assert_eq!(super::decode_block_wand_max_tf(255), u32::MAX);
    }
    #[test]
    fn test_skip_with_freq() {
        let buf = {
            let mut skip_serializer = SkipSerializer::new();
            skip_serializer.write_doc(1u32, 2u8);
            skip_serializer.write_term_freq(3u8);
            skip_serializer.write_blockwand_max(13u8, 3u32);
            skip_serializer.write_doc(5u32, 5u8);
            skip_serializer.write_term_freq(2u8);
            skip_serializer.write_blockwand_max(8u8, 2u32);
            skip_serializer.data().to_owned()
        };
        let doc_freq = 3u32 + (COMPRESSION_BLOCK_SIZE * 2) as u32;
        let mut skip_reader = SkipReader::new(
            OwnedBytes::new(buf),
            doc_freq,
            IndexRecordOption::WithFreqs,
        );
        assert_eq!(skip_reader.last_doc_in_block(), 1u32);
        assert_eq!(
            skip_reader.block_info, BlockInfo::BitPacked { doc_num_bits : 2u8,
            strict_delta_encoded : true, tf_num_bits : 3u8, tf_sum : 0,
            block_wand_fieldnorm_id : 13, block_wand_term_freq : 3 }
        );
        skip_reader.advance();
        assert_eq!(skip_reader.last_doc_in_block(), 5u32);
        assert_eq!(
            skip_reader.block_info(), BlockInfo::BitPacked { doc_num_bits : 5u8,
            strict_delta_encoded : true, tf_num_bits : 2u8, tf_sum : 0,
            block_wand_fieldnorm_id : 8, block_wand_term_freq : 2 }
        );
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 3u32 });
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 0u32 });
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 0u32 });
    }
    #[test]
    fn test_skip_no_freq() {
        let buf = {
            let mut skip_serializer = SkipSerializer::new();
            skip_serializer.write_doc(1u32, 2u8);
            skip_serializer.write_doc(5u32, 5u8);
            skip_serializer.data().to_owned()
        };
        let doc_freq = 3u32 + (COMPRESSION_BLOCK_SIZE * 2) as u32;
        let mut skip_reader = SkipReader::new(
            OwnedBytes::new(buf),
            doc_freq,
            IndexRecordOption::Basic,
        );
        assert_eq!(skip_reader.last_doc_in_block(), 1u32);
        assert_eq!(
            skip_reader.block_info(), BlockInfo::BitPacked { doc_num_bits : 2u8,
            strict_delta_encoded : true, tf_num_bits : 0, tf_sum : 0u32,
            block_wand_fieldnorm_id : 0, block_wand_term_freq : 0 }
        );
        skip_reader.advance();
        assert_eq!(skip_reader.last_doc_in_block(), 5u32);
        assert_eq!(
            skip_reader.block_info(), BlockInfo::BitPacked { doc_num_bits : 5u8,
            strict_delta_encoded : true, tf_num_bits : 0, tf_sum : 0u32,
            block_wand_fieldnorm_id : 0, block_wand_term_freq : 0 }
        );
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 3u32 });
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 0u32 });
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 0u32 });
    }
    #[test]
    fn test_skip_multiple_of_block_size() {
        let buf = {
            let mut skip_serializer = SkipSerializer::new();
            skip_serializer.write_doc(1u32, 2u8);
            skip_serializer.data().to_owned()
        };
        let doc_freq = COMPRESSION_BLOCK_SIZE as u32;
        let mut skip_reader = SkipReader::new(
            OwnedBytes::new(buf),
            doc_freq,
            IndexRecordOption::Basic,
        );
        assert_eq!(skip_reader.last_doc_in_block(), 1u32);
        assert_eq!(
            skip_reader.block_info(), BlockInfo::BitPacked { doc_num_bits : 2u8,
            strict_delta_encoded : true, tf_num_bits : 0, tf_sum : 0u32,
            block_wand_fieldnorm_id : 0, block_wand_term_freq : 0 }
        );
        skip_reader.advance();
        assert_eq!(skip_reader.block_info(), BlockInfo::VInt { num_docs : 0u32 });
    }
    #[test]
    fn test_encode_decode_bitwidth() {
        for bitwidth in 0..32 {
            for delta_1 in [false, true] {
                assert_eq!(
                    (bitwidth, delta_1), decode_bitwidth(encode_bitwidth(bitwidth,
                    delta_1))
                );
            }
        }
        assert_eq!(0b01000010, encode_bitwidth(0b10, true));
        assert_eq!(0b00000010, encode_bitwidth(0b10, false));
    }
}
