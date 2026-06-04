use std::io::Write;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread::JoinHandle;
use std::{io, thread};
use common::{BinarySerializable, CountingWriter, TerminatingWrite};
use super::DOC_STORE_VERSION;
use crate::directory::WritePtr;
use crate::store::footer::DocStoreFooter;
use crate::store::index::{Checkpoint, SkipIndexBuilder};
use crate::store::{Compressor, Decompressor, StoreReader};
use crate::DocId;
pub struct BlockCompressor(BlockCompressorVariants);
enum BlockCompressorVariants {
    SameThread(BlockCompressorImpl),
    DedicatedThread(DedicatedThreadBlockCompressorImpl),
}
impl BlockCompressor {
    pub fn new(
        compressor: Compressor,
        wrt: WritePtr,
        dedicated_thread: bool,
    ) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
    pub fn compress_block_and_write(
        &mut self,
        bytes: &[u8],
        num_docs_in_block: u32,
    ) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn stack_reader(&mut self, store_reader: StoreReader) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    pub fn close(self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
struct BlockCompressorImpl {
    compressor: Compressor,
    first_doc_in_block: DocId,
    offset_index_writer: SkipIndexBuilder,
    intermediary_buffer: Vec<u8>,
    writer: CountingWriter<WritePtr>,
}
impl BlockCompressorImpl {
    fn new(compressor: Compressor, writer: WritePtr) -> Self {
        panic!("STUB: not implemented");
    }
    fn compress_block_and_write(
        &mut self,
        data: &[u8],
        num_docs_in_block: u32,
    ) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn register_checkpoint(&mut self, checkpoint: Checkpoint) {
        panic!("STUB: not implemented");
    }
    /// Stacks a store reader on top of the documents written so far.
    /// This method is an optimization compared to iterating over the documents
    /// in the store and adding them one by one, as the store's data will
    /// not be decompressed and then recompressed.
    fn stack(&mut self, store_reader: StoreReader) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn close(mut self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
enum BlockCompressorMessage {
    CompressBlockAndWrite { block_data: Vec<u8>, num_docs_in_block: u32 },
    Stack(StoreReader),
}
struct DedicatedThreadBlockCompressorImpl {
    join_handle: Option<JoinHandle<io::Result<()>>>,
    tx: SyncSender<BlockCompressorMessage>,
}
impl DedicatedThreadBlockCompressorImpl {
    fn new(mut block_compressor: BlockCompressorImpl) -> io::Result<Self> {
        panic!("STUB: not implemented");
    }
    fn compress_block_and_write(
        &mut self,
        bytes: &[u8],
        num_docs_in_block: u32,
    ) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn stack_reader(&mut self, store_reader: StoreReader) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn send(&mut self, msg: BlockCompressorMessage) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    fn close(self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
/// Wait for the thread result to terminate and returns its result.
///
/// If the thread panicked, or if the result has already been harvested,
/// returns an explicit error.
fn harvest_thread_result(
    join_handle_opt: Option<JoinHandle<io::Result<()>>>,
) -> io::Result<()> {
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use std::io;
    use std::path::Path;
    use crate::directory::RamDirectory;
    use crate::store::store_compressor::BlockCompressor;
    use crate::store::Compressor;
    use crate::Directory;
    fn populate_block_compressor(
        mut block_compressor: BlockCompressor,
    ) -> io::Result<()> {
        block_compressor.compress_block_and_write(b"hello", 1)?;
        block_compressor.compress_block_and_write(b"happy", 1)?;
        block_compressor.close()?;
        Ok(())
    }
    #[test]
    fn test_block_store_compressor_impls_yield_the_same_result() {
        let ram_directory = RamDirectory::default();
        let path1 = Path::new("path1");
        let path2 = Path::new("path2");
        let wrt1 = ram_directory.open_write(path1).unwrap();
        let wrt2 = ram_directory.open_write(path2).unwrap();
        let block_compressor1 = BlockCompressor::new(Compressor::None, wrt1, true)
            .unwrap();
        let block_compressor2 = BlockCompressor::new(Compressor::None, wrt2, false)
            .unwrap();
        populate_block_compressor(block_compressor1).unwrap();
        populate_block_compressor(block_compressor2).unwrap();
        let data1 = ram_directory.open_read(path1).unwrap();
        let data2 = ram_directory.open_read(path2).unwrap();
        assert_eq!(data1.read_bytes().unwrap(), data2.read_bytes().unwrap());
    }
}
