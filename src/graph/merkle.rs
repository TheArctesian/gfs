use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleNode {
    pub hash: [u8; 32],
    pub left: Option<Box<MerkleNode>>,
    pub right: Option<Box<MerkleNode>>,
    pub is_leaf: bool,
}

impl MerkleNode {
    pub fn new_leaf(data: &[u8]) -> Self {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(data);
        let hash = hasher.finalize().into();
        
        MerkleNode {
            hash,
            left: None,
            right: None,
            is_leaf: true,
        }
    }
    
    pub fn new_internal(left: MerkleNode, right: MerkleNode) -> Self {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&left.hash);
        hasher.update(&right.hash);
        let hash = hasher.finalize().into();
        
        MerkleNode {
            hash,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
            is_leaf: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleTree {
    pub root: Option<MerkleNode>,
    pub depth: usize,
}

impl MerkleTree {
    pub fn new() -> Self {
        MerkleTree {
            root: None,
            depth: 0,
        }
    }
    
    pub fn build(data_blocks: Vec<Vec<u8>>) -> Self {
        if data_blocks.is_empty() {
            return MerkleTree::new();
        }
        
        let mut nodes: VecDeque<MerkleNode> = data_blocks
            .iter()
            .map(|block| MerkleNode::new_leaf(block))
            .collect();
        
        let mut depth = 0;
        
        while nodes.len() > 1 {
            let mut next_level = VecDeque::new();
            
            while !nodes.is_empty() {
                let left = nodes.pop_front().unwrap();
                let right = if nodes.is_empty() {
                    left.clone()
                } else {
                    nodes.pop_front().unwrap()
                };
                
                next_level.push_back(MerkleNode::new_internal(left, right));
            }
            
            nodes = next_level;
            depth += 1;
        }
        
        MerkleTree {
            root: nodes.pop_front(),
            depth,
        }
    }
    
    pub fn root_hash(&self) -> Option<[u8; 32]> {
        self.root.as_ref().map(|r| r.hash)
    }
    
    pub fn verify(&self, data_blocks: &[Vec<u8>]) -> bool {
        let computed = MerkleTree::build(data_blocks.to_vec());
        match (self.root_hash(), computed.root_hash()) {
            (Some(h1), Some(h2)) => h1 == h2,
            (None, None) => true,
            _ => false,
        }
    }
}