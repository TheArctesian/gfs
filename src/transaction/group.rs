use std::sync::Arc;
use parking_lot::RwLock;
use std::collections::VecDeque;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionGroup {
    pub txg: u64,
    pub transactions: Vec<super::Transaction>,
    pub timestamp: u64,
}

impl TransactionGroup {
    pub fn new(txg: u64) -> Self {
        TransactionGroup {
            txg,
            transactions: Vec::new(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
    
    pub fn add_transaction(&mut self, tx: super::Transaction) {
        self.transactions.push(tx);
    }
    
    pub fn size(&self) -> usize {
        self.transactions.len()
    }
}

pub struct TransactionGroupManager {
    groups: Arc<RwLock<VecDeque<TransactionGroup>>>,
    max_groups: usize,
}

impl TransactionGroupManager {
    pub fn new(max_groups: usize) -> Self {
        TransactionGroupManager {
            groups: Arc::new(RwLock::new(VecDeque::new())),
            max_groups,
        }
    }
    
    pub fn add_group(&self, group: TransactionGroup) {
        let mut groups = self.groups.write();
        groups.push_back(group);
        
        while groups.len() > self.max_groups {
            groups.pop_front();
        }
    }
    
    pub fn get_group(&self, txg: u64) -> Option<TransactionGroup> {
        self.groups
            .read()
            .iter()
            .find(|g| g.txg == txg)
            .cloned()
    }
    
    pub fn latest_group(&self) -> Option<TransactionGroup> {
        self.groups.read().back().cloned()
    }
}