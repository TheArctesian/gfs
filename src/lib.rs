pub mod block;
pub mod graph;
pub mod inode;
pub mod journal;
pub mod transaction;
pub mod utils;
pub mod fs;
pub mod fuse_interface;

pub use fs::GraphFS;
pub use graph::{Node, Edge, MerkleTree};

#[derive(Debug, thiserror::Error)]
pub enum GFSError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Block not found: {0}")]
    BlockNotFound(u64),
    
    #[error("Inode not found: {0}")]
    InodeNotFound(u64),
    
    #[error("Transaction failed: {0}")]
    TransactionFailed(String),
    
    #[error("Checksum mismatch")]
    ChecksumMismatch,
    
    #[error("Graph consistency error: {0}")]
    GraphInconsistency(String),
    
    #[error("FUSE error: {0}")]
    FuseError(String),
}

pub type Result<T> = std::result::Result<T, GFSError>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Graph, NodeType};
    use crate::block::{BlockManager, Block, BlockId};
    use crate::transaction::TransactionManager;

    #[test]
    fn test_graph_operations() {
        let mut graph = Graph::new();
        
        // Create a file node
        let file_node = Node::new(NodeType::File, 1);
        let file_id = file_node.id.clone();
        graph.add_node(file_node);
        
        // Create a directory node
        let dir_node = Node::new(NodeType::Directory, 1);
        let dir_id = dir_node.id.clone();
        graph.add_node(dir_node);
        
        // Verify nodes exist
        assert!(graph.get_node(&file_id).is_some());
        assert!(graph.get_node(&dir_id).is_some());
        
        // Create edge from directory to file
        let edge = crate::graph::Edge {
            from: dir_id.clone(),
            to: file_id.clone(),
            edge_type: crate::graph::EdgeType::Child,
            name: Some("test.txt".to_string()),
            txg: 1,
        };
        graph.add_edge(edge);
        
        // Verify relationship
        let children = graph.get_children(&dir_id);
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id.0, file_id.0);
    }

    #[test]
    fn test_block_management() {
        let block_manager = BlockManager::new(1000);
        
        // Allocate a block
        let block_id = block_manager.allocate(1).unwrap();
        assert_eq!(block_id.0, 1); // First non-reserved block
        
        // Create and write a block
        let data = b"Hello, RustFS!".to_vec();
        let block = Block::new(block_id, data.clone(), 1);
        
        // Verify checksum
        assert!(block.verify());
        
        // Write and read back
        let written_id = block_manager.write(block.clone(), 1).unwrap();
        let read_block = block_manager.read(written_id).unwrap();
        
        assert_eq!(*read_block.data, data);
        assert!(read_block.verify());
    }

    #[test]
    fn test_transaction_system() {
        let tx_manager = TransactionManager::new();
        
        // Begin transaction
        let mut tx = tx_manager.begin_transaction();
        assert_eq!(tx.txg, 0);
        
        // Add operations
        let node_id = crate::graph::NodeId::new();
        tx.add_operation(crate::transaction::Operation::CreateNode {
            node_id: node_id.clone(),
            node_type: NodeType::File,
        });
        
        assert_eq!(tx.operations.len(), 1);
        
        // Commit transaction
        let tx_id = tx.id;
        tx_manager.commit_transaction(tx_id).unwrap();
    }

    #[test]
    fn test_merkle_tree() {
        let data_blocks = vec![
            b"block1".to_vec(),
            b"block2".to_vec(),
            b"block3".to_vec(),
            b"block4".to_vec(),
        ];
        
        let merkle_tree = crate::graph::MerkleTree::build(data_blocks.clone());
        
        // Verify the tree has a root
        assert!(merkle_tree.root.is_some());
        assert!(merkle_tree.root_hash().is_some());
        
        // Verify the tree
        assert!(merkle_tree.verify(&data_blocks));
        
        // Verify with modified data fails
        let mut modified_data = data_blocks.clone();
        modified_data[0] = b"modified".to_vec();
        assert!(!merkle_tree.verify(&modified_data));
    }

    #[test]
    fn test_filesystem_operations() {
        let gfs = GraphFS::new(1000);
        
        // This would require more complex setup with proper root node
        // For now, just verify we can create the filesystem
        assert!(!gfs.has_root());
    }
}