use std::collections::BTreeSet;
use crate::{Result, GFSError};
use super::BlockId;

pub struct BlockAllocator {
    free_blocks: BTreeSet<BlockId>,
    total_blocks: u64,
    allocated_blocks: u64,
}

impl BlockAllocator {
    pub fn new(total_blocks: u64) -> Self {
        let mut free_blocks = BTreeSet::new();
        for i in 1..total_blocks {  // Block 0 is reserved for superblock
            free_blocks.insert(BlockId::new(i));
        }
        
        BlockAllocator {
            free_blocks,
            total_blocks,
            allocated_blocks: 0,
        }
    }
    
    pub fn allocate(&mut self) -> Result<BlockId> {
        self.free_blocks
            .iter()
            .next()
            .cloned()
            .map(|block_id| {
                self.free_blocks.remove(&block_id);
                self.allocated_blocks += 1;
                block_id
            })
            .ok_or_else(|| GFSError::TransactionFailed("No free blocks available".to_string()))
    }
    
    pub fn free(&mut self, block_id: BlockId) -> Result<()> {
        if block_id.0 == 0 {
            return Err(GFSError::TransactionFailed("Cannot free superblock".to_string()));
        }
        
        if self.free_blocks.insert(block_id) {
            self.allocated_blocks -= 1;
            Ok(())
        } else {
            Err(GFSError::TransactionFailed("Block already free".to_string()))
        }
    }
    
    pub fn available_blocks(&self) -> u64 {
        self.free_blocks.len() as u64
    }
    
    pub fn allocated_blocks(&self) -> u64 {
        self.allocated_blocks
    }
    
    pub fn total_blocks(&self) -> u64 {
        self.total_blocks
    }
}