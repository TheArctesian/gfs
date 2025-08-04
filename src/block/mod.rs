use serde::{Deserialize, Serialize};
use std::sync::Arc;
use parking_lot::RwLock;
use std::collections::{HashMap, BTreeMap};
use crate::{Result, GFSError};

pub mod allocator;
pub mod cow;
pub mod cache;

pub use allocator::BlockAllocator;
pub use cow::CowBlock;
pub use cache::BlockCache;

pub const BLOCK_SIZE: usize = 4096;  // 4KB blocks
pub const BLOCK_SHIFT: usize = 12;   // log2(4096)

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BlockId(pub u64);

impl BlockId {
    pub fn new(id: u64) -> Self {
        BlockId(id)
    }
    
    pub fn offset(&self) -> u64 {
        self.0 << BLOCK_SHIFT
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub id: BlockId,
    pub checksum: u32,
    pub compression: CompressionType,
    pub birth_txg: u64,
    pub flags: BlockFlags,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CompressionType {
    None,
    Lz4,
    Zstd,
    Gzip,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BlockFlags {
    pub encrypted: bool,
    pub deduped: bool,
    pub verified: bool,
}

impl Default for BlockFlags {
    fn default() -> Self {
        BlockFlags {
            encrypted: false,
            deduped: false,
            verified: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Block {
    pub header: BlockHeader,
    pub data: Arc<Vec<u8>>,
}

impl Block {
    pub fn new(id: BlockId, data: Vec<u8>, txg: u64) -> Self {
        let mut header = BlockHeader {
            id,
            checksum: 0,
            compression: CompressionType::None,
            birth_txg: txg,
            flags: BlockFlags::default(),
        };
        
        header.checksum = Self::calculate_checksum(&data);
        
        Block {
            header,
            data: Arc::new(data),
        }
    }
    
    pub fn calculate_checksum(data: &[u8]) -> u32 {
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(data);
        hasher.finalize()
    }
    
    pub fn verify(&self) -> bool {
        Self::calculate_checksum(&self.data) == self.header.checksum
    }
    
    pub fn compress(&mut self, compression: CompressionType) -> Result<()> {
        match compression {
            CompressionType::None => Ok(()),
            CompressionType::Lz4 => {
                // TODO: Implement LZ4 compression
                self.header.compression = CompressionType::Lz4;
                Ok(())
            }
            CompressionType::Zstd => {
                // TODO: Implement Zstd compression
                self.header.compression = CompressionType::Zstd;
                Ok(())
            }
            CompressionType::Gzip => {
                // TODO: Implement Gzip compression
                self.header.compression = CompressionType::Gzip;
                Ok(())
            }
        }
    }
    
    pub fn decompress(&self) -> Result<Vec<u8>> {
        match self.header.compression {
            CompressionType::None => Ok((*self.data).clone()),
            _ => {
                // TODO: Implement decompression
                Ok((*self.data).clone())
            }
        }
    }
}

pub struct BlockManager {
    allocator: Arc<RwLock<BlockAllocator>>,
    cache: Arc<BlockCache>,
    blocks: Arc<RwLock<HashMap<BlockId, Block>>>,
    cow_blocks: Arc<RwLock<BTreeMap<u64, Vec<CowBlock>>>>,  // txg -> blocks
}

impl BlockManager {
    pub fn new(total_blocks: u64) -> Self {
        BlockManager {
            allocator: Arc::new(RwLock::new(BlockAllocator::new(total_blocks))),
            cache: Arc::new(BlockCache::new(1024)),  // 1024 blocks in cache
            blocks: Arc::new(RwLock::new(HashMap::new())),
            cow_blocks: Arc::new(RwLock::new(BTreeMap::new())),
        }
    }
    
    pub fn allocate(&self, _txg: u64) -> Result<BlockId> {
        self.allocator.write().allocate()
    }
    
    pub fn free(&self, block_id: BlockId) -> Result<()> {
        self.allocator.write().free(block_id)
    }
    
    pub fn write(&self, block: Block, txg: u64) -> Result<BlockId> {
        let block_id = block.header.id;
        
        // Copy-on-write: create a new version for this transaction group
        if self.blocks.read().contains_key(&block_id) {
            let new_id = self.allocate(txg)?;
            let mut cow_block = CowBlock::new(block_id, new_id, txg);
            cow_block.data = block.data.clone();
            
            self.cow_blocks
                .write()
                .entry(txg)
                .or_insert_with(Vec::new)
                .push(cow_block);
                
            Ok(new_id)
        } else {
            self.blocks.write().insert(block_id, block.clone());
            self.cache.insert(block_id, block);
            Ok(block_id)
        }
    }
    
    pub fn read(&self, block_id: BlockId) -> Result<Block> {
        // Check cache first
        if let Some(block) = self.cache.get(&block_id) {
            return Ok(block);
        }
        
        // Read from storage
        self.blocks
            .read()
            .get(&block_id)
            .cloned()
            .ok_or(GFSError::BlockNotFound(block_id.0))
    }
    
    pub fn commit_transaction(&self, txg: u64) -> Result<()> {
        let mut cow_blocks = self.cow_blocks.write();
        if let Some(blocks) = cow_blocks.remove(&txg) {
            let mut storage = self.blocks.write();
            for cow_block in blocks {
                // Replace old block with new version
                if let Some(block) = storage.get(&cow_block.old_id) {
                    let mut new_block = block.clone();
                    new_block.header.id = cow_block.new_id;
                    new_block.data = cow_block.data;
                    storage.insert(cow_block.new_id, new_block);
                    
                    // Free the old block
                    self.allocator.write().free(cow_block.old_id)?;
                }
            }
        }
        Ok(())
    }
    
    pub fn rollback_transaction(&self, txg: u64) -> Result<()> {
        let mut cow_blocks = self.cow_blocks.write();
        if let Some(blocks) = cow_blocks.remove(&txg) {
            // Free all newly allocated blocks
            let mut allocator = self.allocator.write();
            for cow_block in blocks {
                allocator.free(cow_block.new_id)?;
            }
        }
        Ok(())
    }
}