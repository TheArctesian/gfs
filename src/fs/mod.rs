use std::sync::Arc;
use parking_lot::RwLock;
use std::path::Path;
use crate::{Result, GFSError};
use crate::graph::{Graph, Node, NodeId, NodeType, Edge, EdgeType};
use crate::block::BlockManager;
use crate::inode::{InodeTable, InodeNumber, FileType};
use crate::transaction::{TransactionManager, Transaction};
use crate::journal::Journal;

pub struct GraphFS {
    graph: Arc<RwLock<Graph>>,
    block_manager: Arc<BlockManager>,
    inode_table: Arc<RwLock<InodeTable>>,
    transaction_manager: Arc<TransactionManager>,
    journal: Arc<RwLock<Journal>>,
    root_node: Arc<RwLock<Option<NodeId>>>,
}

impl GraphFS {
    pub fn new(total_blocks: u64) -> Self {
        GraphFS {
            graph: Arc::new(RwLock::new(Graph::new())),
            block_manager: Arc::new(BlockManager::new(total_blocks)),
            inode_table: Arc::new(RwLock::new(InodeTable::new())),
            transaction_manager: Arc::new(TransactionManager::new()),
            journal: Arc::new(RwLock::new(Journal::new(1000, 100))),
            root_node: Arc::new(RwLock::new(None)),
        }
    }
    
    pub fn format<P: AsRef<Path>>(&mut self, device_path: P) -> Result<()> {
        // Create root directory
        let root_node = Node::new(NodeType::Directory, 0);
        let root_id = root_node.id.clone();
        
        {
            let mut graph = self.graph.write();
            graph.add_node(root_node);
        }
        
        // Create root inode
        {
            let mut inode_table = self.inode_table.write();
            let root_ino = inode_table.allocate_inode(root_id.clone(), FileType::Directory);
            
            if let Some(root_inode) = inode_table.get_mut(root_ino) {
                root_inode.nlink = 2;  // . and parent reference
            }
        }
        
        *self.root_node.write() = Some(root_id);
        
        // Initialize journal
        let journal_path = device_path.as_ref().with_extension("journal");
        self.journal.write().create(journal_path)?;
        
        Ok(())
    }
    
    pub fn mount<P: AsRef<Path>>(&mut self, device_path: P) -> Result<()> {
        // Load filesystem from device
        // TODO: Implement loading from device
        
        // Load journal
        let journal_path = device_path.as_ref().with_extension("journal");
        self.journal.write().open(journal_path)?;
        
        // Replay journal
        let transactions = self.journal.read().replay();
        for transaction in transactions {
            self.replay_transaction(transaction)?;
        }
        
        Ok(())
    }
    
    pub fn create_file(&self, parent: NodeId, name: &str) -> Result<NodeId> {
        let mut tx = self.transaction_manager.begin_transaction();
        
        // Create file node
        let file_node = Node::new(NodeType::File, tx.txg);
        let file_id = file_node.id.clone();
        
        // Add to graph
        {
            let mut graph = self.graph.write();
            graph.add_node(file_node);
            
            let edge = Edge {
                from: parent.clone(),
                to: file_id.clone(),
                edge_type: EdgeType::Child,
                name: Some(name.to_string()),
                txg: tx.txg,
            };
            graph.add_edge(edge);
        }
        
        // Create inode
        {
            let mut inode_table = self.inode_table.write();
            let _ino = inode_table.allocate_inode(file_id.clone(), FileType::Regular);
            
            if let Some(parent_inode) = self.find_inode_by_node(&parent)? {
                // Update parent's mtime
                if let Some(parent_inode_mut) = inode_table.get_mut(parent_inode) {
                    parent_inode_mut.update_times(false, true);
                }
            }
        }
        
        // Record operations
        tx.add_operation(crate::transaction::Operation::CreateNode {
            node_id: file_id.clone(),
            node_type: NodeType::File,
        });
        
        tx.add_operation(crate::transaction::Operation::CreateEdge {
            from: parent,
            to: file_id.clone(),
            edge_type: EdgeType::Child,
        });
        
        // Commit transaction
        self.transaction_manager.commit_transaction(tx.id)?;
        self.journal.write().append(tx)?;
        
        Ok(file_id)
    }
    
    pub fn create_directory(&self, parent: NodeId, name: &str) -> Result<NodeId> {
        let mut tx = self.transaction_manager.begin_transaction();
        
        // Create directory node
        let dir_node = Node::new(NodeType::Directory, tx.txg);
        let dir_id = dir_node.id.clone();
        
        // Add to graph
        {
            let mut graph = self.graph.write();
            graph.add_node(dir_node);
            
            let edge = Edge {
                from: parent.clone(),
                to: dir_id.clone(),
                edge_type: EdgeType::Child,
                name: Some(name.to_string()),
                txg: tx.txg,
            };
            graph.add_edge(edge);
        }
        
        // Create inode with nlink = 2 (. and parent)
        {
            let mut inode_table = self.inode_table.write();
            let ino = inode_table.allocate_inode(dir_id.clone(), FileType::Directory);
            
            if let Some(dir_inode) = inode_table.get_mut(ino) {
                dir_inode.nlink = 2;
            }
            
            // Update parent's nlink (for new subdirectory)
            if let Some(parent_inode) = self.find_inode_by_node(&parent)? {
                if let Some(parent_inode_mut) = inode_table.get_mut(parent_inode) {
                    parent_inode_mut.nlink += 1;
                    parent_inode_mut.update_times(false, true);
                }
            }
        }
        
        // Record operations
        tx.add_operation(crate::transaction::Operation::CreateNode {
            node_id: dir_id.clone(),
            node_type: NodeType::Directory,
        });
        
        tx.add_operation(crate::transaction::Operation::CreateEdge {
            from: parent,
            to: dir_id.clone(),
            edge_type: EdgeType::Child,
        });
        
        // Commit transaction
        self.transaction_manager.commit_transaction(tx.id)?;
        self.journal.write().append(tx)?;
        
        Ok(dir_id)
    }
    
    pub fn delete(&self, parent: NodeId, name: &str) -> Result<()> {
        let mut tx = self.transaction_manager.begin_transaction();
        
        // Find the node to delete
        let target_id = self.find_child(&parent, name)?
            .ok_or_else(|| GFSError::TransactionFailed("File not found".to_string()))?;
        
        // Check if it's a directory and if it's empty
        let (is_directory, has_children) = {
            let graph = self.graph.read();
            let is_dir = if let Some(node) = graph.get_node(&target_id) {
                matches!(node.node_type, NodeType::Directory)
            } else {
                false
            };
            let children = graph.get_children(&target_id);
            (is_dir, !children.is_empty())
        };
        
        if is_directory && has_children {
            return Err(GFSError::TransactionFailed("Directory not empty".to_string()));
        }
        
        // Remove from graph
        {
            let _graph = self.graph.write();
            // TODO: Remove edges and node from graph
        }
        
        // Update inode table
        {
            let mut inode_table = self.inode_table.write();
            if let Some(ino) = self.find_inode_by_node(&target_id)? {
                if let Some(inode) = inode_table.get_mut(ino) {
                    inode.nlink -= 1;
                    if inode.nlink == 0 {
                        // TODO: Free blocks and remove inode
                        inode_table.remove(ino);
                    }
                }
            }
            
            // Update parent's mtime
            if let Some(parent_ino) = self.find_inode_by_node(&parent)? {
                if let Some(parent_inode) = inode_table.get_mut(parent_ino) {
                    if is_directory {
                        parent_inode.nlink -= 1;
                    }
                    parent_inode.update_times(false, true);
                }
            }
        }
        
        // Record operation
        tx.add_operation(crate::transaction::Operation::DeleteNode {
            node_id: target_id,
        });
        
        // Commit transaction
        self.transaction_manager.commit_transaction(tx.id)?;
        self.journal.write().append(tx)?;
        
        Ok(())
    }
    
    pub fn read(&self, node_id: &NodeId, offset: u64, size: usize) -> Result<Vec<u8>> {
        let inode_table = self.inode_table.read();
        let ino = self.find_inode_by_node(node_id)?
            .ok_or_else(|| GFSError::InodeNotFound(0))?;
        
        let inode = inode_table.get(ino)
            .ok_or_else(|| GFSError::InodeNotFound(ino.0))?;
        
        // Calculate which blocks to read
        let block_size = crate::block::BLOCK_SIZE as u64;
        let start_block = (offset / block_size) as usize;
        let end_block = ((offset + size as u64 + block_size - 1) / block_size) as usize;
        
        let mut data = Vec::new();
        
        for block_index in start_block..end_block {
            if block_index < inode.blocks.len() {
                let block = self.block_manager.read(inode.blocks[block_index])?;
                data.extend_from_slice(&block.data);
            } else if block_index - inode.blocks.len() < inode.indirect_blocks.len() {
                let indirect_index = block_index - inode.blocks.len();
                let block = self.block_manager.read(inode.indirect_blocks[indirect_index])?;
                data.extend_from_slice(&block.data);
            }
            // TODO: Handle double and triple indirect blocks
        }
        
        // Trim to requested offset and size
        let data_offset = (offset % block_size) as usize;
        let end_pos = (data_offset + size).min(data.len());
        
        if data_offset < data.len() {
            data = data[data_offset..end_pos].to_vec();
        } else {
            data.clear();
        }
        
        Ok(data)
    }
    
    pub fn write(&self, node_id: &NodeId, _offset: u64, data: &[u8]) -> Result<usize> {
        let mut tx = self.transaction_manager.begin_transaction();
        let written = data.len();
        
        // TODO: Implement write logic with COW
        
        // Record operation
        tx.add_operation(crate::transaction::Operation::UpdateNode {
            node_id: node_id.clone(),
            data: data.to_vec(),
        });
        
        // Commit transaction
        self.transaction_manager.commit_transaction(tx.id)?;
        self.journal.write().append(tx)?;
        
        Ok(written)
    }
    
    pub fn has_root(&self) -> bool {
        self.root_node.read().is_some()
    }
    
    pub fn snapshot(&self, _name: &str) -> Result<NodeId> {
        let root = self.root_node.read().clone()
            .ok_or_else(|| GFSError::TransactionFailed("No root node".to_string()))?;
        
        let txg = self.transaction_manager.advance_txg();
        let snapshot_id = self.graph.write().snapshot(&root, txg);
        
        Ok(snapshot_id)
    }
    
    fn find_child(&self, parent: &NodeId, _name: &str) -> Result<Option<NodeId>> {
        let graph = self.graph.read();
        let children = graph.get_children(parent);
        
        // TODO: Implement proper edge lookup by name
        // For now, just return the first child (placeholder)
        Ok(children.first().map(|child| child.id.clone()))
    }
    
    fn find_inode_by_node(&self, node_id: &NodeId) -> Result<Option<InodeNumber>> {
        let inode_table = self.inode_table.read();
        Ok(inode_table.get_by_node_id(node_id).map(|inode| inode.ino))
    }
    
    fn replay_transaction(&self, transaction: Transaction) -> Result<()> {
        // Replay operations from journal
        for operation in &transaction.operations {
            match operation {
                crate::transaction::Operation::CreateNode { node_id: _, node_type } => {
                    let node = Node::new(node_type.clone(), transaction.txg);
                    self.graph.write().add_node(node);
                }
                crate::transaction::Operation::DeleteNode { node_id: _ } => {
                    // TODO: Remove node from graph
                }
                // TODO: Implement other operations
                _ => {}
            }
        }
        
        Ok(())
    }
}