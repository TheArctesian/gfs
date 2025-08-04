use std::collections::HashMap;
use parking_lot::RwLock;
use super::{Block, BlockId};

pub struct BlockCache {
    cache: RwLock<HashMap<BlockId, Block>>,
    capacity: usize,
}

impl BlockCache {
    pub fn new(capacity: usize) -> Self {
        BlockCache {
            cache: RwLock::new(HashMap::with_capacity(capacity)),
            capacity,
        }
    }
    
    pub fn insert(&self, block_id: BlockId, block: Block) {
        let mut cache = self.cache.write();
        
        // Simple eviction: remove oldest if at capacity
        if cache.len() >= self.capacity {
            if let Some(first_key) = cache.keys().next().cloned() {
                cache.remove(&first_key);
            }
        }
        
        cache.insert(block_id, block);
    }
    
    pub fn get(&self, block_id: &BlockId) -> Option<Block> {
        self.cache.read().get(block_id).cloned()
    }
    
    pub fn remove(&self, block_id: &BlockId) -> Option<Block> {
        self.cache.write().remove(block_id)
    }
    
    pub fn clear(&self) {
        self.cache.write().clear();
    }
}