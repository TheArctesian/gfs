use std::sync::Arc;
use parking_lot::{RwLock, Mutex};
use std::collections::{HashMap, VecDeque};
use serde::{Deserialize, Serialize};
use crate::{Result, GFSError};

pub mod group;
pub use group::TransactionGroup;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TransactionId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionState {
    Active,
    Committing,
    Committed,
    Aborted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: TransactionId,
    pub txg: u64,  // Transaction group number
    pub state: TransactionState,
    pub operations: Vec<Operation>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Operation {
    CreateNode {
        node_id: crate::graph::NodeId,
        node_type: crate::graph::NodeType,
    },
    DeleteNode {
        node_id: crate::graph::NodeId,
    },
    UpdateNode {
        node_id: crate::graph::NodeId,
        data: Vec<u8>,
    },
    CreateEdge {
        from: crate::graph::NodeId,
        to: crate::graph::NodeId,
        edge_type: crate::graph::EdgeType,
    },
    DeleteEdge {
        from: crate::graph::NodeId,
        to: crate::graph::NodeId,
    },
    AllocateBlock {
        block_id: crate::block::BlockId,
    },
    FreeBlock {
        block_id: crate::block::BlockId,
    },
    WriteBlock {
        block_id: crate::block::BlockId,
        data: Vec<u8>,
    },
}

impl Transaction {
    pub fn new(id: TransactionId, txg: u64) -> Self {
        Transaction {
            id,
            txg,
            state: TransactionState::Active,
            operations: Vec::new(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
    
    pub fn add_operation(&mut self, op: Operation) {
        self.operations.push(op);
    }
    
    pub fn commit(&mut self) -> Result<()> {
        if self.state != TransactionState::Active {
            return Err(GFSError::TransactionFailed(
                "Transaction is not active".to_string()
            ));
        }
        
        self.state = TransactionState::Committing;
        // Actual commit logic would go here
        self.state = TransactionState::Committed;
        Ok(())
    }
    
    pub fn abort(&mut self) -> Result<()> {
        if self.state == TransactionState::Committed {
            return Err(GFSError::TransactionFailed(
                "Cannot abort committed transaction".to_string()
            ));
        }
        
        self.state = TransactionState::Aborted;
        Ok(())
    }
}

pub struct TransactionManager {
    current_txg: Arc<RwLock<u64>>,
    active_transactions: Arc<RwLock<HashMap<TransactionId, Transaction>>>,
    committed_transactions: Arc<RwLock<VecDeque<Transaction>>>,
    next_tx_id: Arc<Mutex<u64>>,
    max_history: usize,
}

impl TransactionManager {
    pub fn new() -> Self {
        TransactionManager {
            current_txg: Arc::new(RwLock::new(0)),
            active_transactions: Arc::new(RwLock::new(HashMap::new())),
            committed_transactions: Arc::new(RwLock::new(VecDeque::new())),
            next_tx_id: Arc::new(Mutex::new(0)),
            max_history: 1000,
        }
    }
    
    pub fn begin_transaction(&self) -> Transaction {
        let tx_id = {
            let mut id = self.next_tx_id.lock();
            let current = *id;
            *id += 1;
            TransactionId(current)
        };
        
        let txg = *self.current_txg.read();
        let tx = Transaction::new(tx_id, txg);
        
        self.active_transactions.write().insert(tx_id, tx.clone());
        tx
    }
    
    pub fn commit_transaction(&self, tx_id: TransactionId) -> Result<()> {
        let mut active = self.active_transactions.write();
        
        if let Some(mut tx) = active.remove(&tx_id) {
            tx.commit()?;
            
            let mut committed = self.committed_transactions.write();
            committed.push_back(tx);
            
            // Keep only max_history transactions
            while committed.len() > self.max_history {
                committed.pop_front();
            }
            
            Ok(())
        } else {
            Err(GFSError::TransactionFailed(
                "Transaction not found".to_string()
            ))
        }
    }
    
    pub fn abort_transaction(&self, tx_id: TransactionId) -> Result<()> {
        let mut active = self.active_transactions.write();
        
        if let Some(mut tx) = active.remove(&tx_id) {
            tx.abort()?;
            Ok(())
        } else {
            Err(GFSError::TransactionFailed(
                "Transaction not found".to_string()
            ))
        }
    }
    
    pub fn advance_txg(&self) -> u64 {
        let mut txg = self.current_txg.write();
        *txg += 1;
        *txg
    }
    
    pub fn current_txg(&self) -> u64 {
        *self.current_txg.read()
    }
    
    pub fn sync(&self) -> Result<()> {
        // Force all active transactions to commit or abort
        let active_ids: Vec<TransactionId> = self.active_transactions
            .read()
            .keys()
            .cloned()
            .collect();
            
        for tx_id in active_ids {
            // Try to commit, if it fails, abort
            if self.commit_transaction(tx_id).is_err() {
                self.abort_transaction(tx_id)?;
            }
        }
        
        self.advance_txg();
        Ok(())
    }
}