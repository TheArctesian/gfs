use std::sync::Arc;
use super::BlockId;

#[derive(Debug, Clone)]
pub struct CowBlock {
    pub old_id: BlockId,
    pub new_id: BlockId,
    pub txg: u64,
    pub data: Arc<Vec<u8>>,
}

impl CowBlock {
    pub fn new(old_id: BlockId, new_id: BlockId, txg: u64) -> Self {
        CowBlock {
            old_id,
            new_id,
            txg,
            data: Arc::new(Vec::new()),
        }
    }
}