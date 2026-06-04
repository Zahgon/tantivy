use std::cmp;
use std::io::{self, Read, Write};
use byteorder::{ByteOrder, LittleEndian};
use common::{BinarySerializable, FixedSize};
use tantivy_bitpacker::{compute_num_bits, BitPacker};
use crate::directory::{FileSlice, OwnedBytes};
use crate::postings::TermInfo;
use crate::termdict::TermOrdinal;
const BLOCK_LEN: usize = 256;
#[derive(Debug, Eq, PartialEq, Default)]
struct TermInfoBlockMeta {
    offset: u64,
    ref_term_info: TermInfo,
    doc_freq_nbits: u8,
    postings_offset_nbits: u8,
    positions_offset_nbits: u8,
}
impl BinarySerializable for TermInfoBlockMeta {
    fn serialize<W: Write + ?Sized>(&self, write: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
}
impl FixedSize for TermInfoBlockMeta {
    const SIZE_IN_BYTES: usize = u64::SIZE_IN_BYTES + TermInfo::SIZE_IN_BYTES + 3;
}
impl TermInfoBlockMeta {
    fn num_bits(&self) -> u8 {
        panic!("STUB: not implemented");
    }
    fn deserialize_term_info(&self, data: &[u8], inner_offset: usize) -> TermInfo {
        panic!("STUB: not implemented");
    }
}
#[derive(Clone)]
pub struct TermInfoStore {
    num_terms: usize,
    block_meta_bytes: OwnedBytes,
    term_info_bytes: OwnedBytes,
}
fn extract_bits(data: &[u8], addr_bits: usize, num_bits: u8) -> u64 {
    panic!("STUB: not implemented");
}
impl TermInfoStore {
    pub fn open(term_info_store_file: FileSlice) -> io::Result<TermInfoStore> {
        panic!("STUB: not implemented");
    }
    pub fn get(&self, term_ord: TermOrdinal) -> TermInfo {
        panic!("STUB: not implemented");
    }
    pub fn num_terms(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
pub struct TermInfoStoreWriter {
    buffer_block_metas: Vec<u8>,
    buffer_term_infos: Vec<u8>,
    term_infos: Vec<TermInfo>,
    num_terms: u64,
}
fn bitpack_serialize<W: Write>(
    write: &mut W,
    bit_packer: &mut BitPacker,
    term_info_block_meta: &TermInfoBlockMeta,
    term_info: &TermInfo,
) -> io::Result<()> {
    panic!("STUB: not implemented");
}
impl TermInfoStoreWriter {
    pub fn new() -> TermInfoStoreWriter {
        panic!("STUB: not implemented");
    }
    fn flush_block(&mut self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn write_term_info(&mut self, term_info: &TermInfo) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn serialize<W: io::Write + ?Sized>(&mut self, write: &mut W) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use common::BinarySerializable;
    use tantivy_bitpacker::{compute_num_bits, BitPacker};
    use super::{extract_bits, TermInfoBlockMeta, TermInfoStore, TermInfoStoreWriter};
    use crate::directory::FileSlice;
    use crate::postings::TermInfo;
    #[test]
    fn test_term_info_block() {
        crate::tests::fixed_size_test::<TermInfoBlockMeta>();
    }
    #[test]
    fn test_bitpacked() {
        let mut buffer = Vec::new();
        let mut bitpack = BitPacker::new();
        bitpack.write(321u64, 9, &mut buffer).unwrap();
        assert_eq!(compute_num_bits(321u64), 9);
        bitpack.write(2u64, 2, &mut buffer).unwrap();
        assert_eq!(compute_num_bits(2u64), 2);
        bitpack.write(51, 6, &mut buffer).unwrap();
        assert_eq!(compute_num_bits(51), 6);
        bitpack.close(&mut buffer).unwrap();
        assert_eq!(buffer.len(), 3);
        assert_eq!(extract_bits(& buffer[..], 0, 9), 321u64);
        assert_eq!(extract_bits(& buffer[..], 9, 2), 2u64);
        assert_eq!(extract_bits(& buffer[..], 11, 6), 51u64);
    }
    #[test]
    fn test_term_info_block_meta_serialization() {
        let term_info_block_meta = TermInfoBlockMeta {
            offset: 2009u64,
            ref_term_info: TermInfo {
                doc_freq: 512,
                postings_range: 51..57,
                positions_range: 110..134,
            },
            doc_freq_nbits: 10,
            postings_offset_nbits: 5,
            positions_offset_nbits: 8,
        };
        let mut buffer: Vec<u8> = Vec::new();
        term_info_block_meta.serialize(&mut buffer).unwrap();
        let mut cursor: &[u8] = &buffer[..];
        let term_info_block_meta_serde = TermInfoBlockMeta::deserialize(&mut cursor)
            .unwrap();
        assert_eq!(term_info_block_meta_serde, term_info_block_meta);
    }
    #[test]
    fn test_pack() -> crate::Result<()> {
        let mut store_writer = TermInfoStoreWriter::new();
        let mut term_infos = vec![];
        let offset = |i| i * 13 + i * i;
        for i in 0usize..1000usize {
            let term_info = TermInfo {
                doc_freq: i as u32,
                postings_range: offset(i)..offset(i + 1),
                positions_range: offset(i) * 3..offset(i + 1) * 3,
            };
            store_writer.write_term_info(&term_info)?;
            term_infos.push(term_info);
        }
        let mut buffer = Vec::new();
        store_writer.serialize(&mut buffer)?;
        let term_info_store = TermInfoStore::open(FileSlice::from(buffer))?;
        for i in 0..1000 {
            assert_eq!(term_info_store.get(i as u64), term_infos[i], "term info {i}");
        }
        Ok(())
    }
}
