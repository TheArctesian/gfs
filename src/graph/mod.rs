use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::{HashMap, HashSet};
use crc32fast::Hasher;

pub mod merkle;
pub use merkle::MerkleTree;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NodeId(pub Uuid);

impl NodeId {
    pub fn new() -> Self {
        NodeId(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NodeType {
    File,
    Directory,
    Symlink,
    Snapshot,
    DataBlock,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub node_type: NodeType,
    pub checksum: u32,
    pub birth_txg: u64,  // Transaction group when created
    pub modified_txg: u64,  // Last modification transaction group
    pub size: u64,
    pub references: u32,  // Reference count for COW
    pub metadata: HashMap<String, Vec<u8>>,
}

impl Node {
    pub fn new(node_type: NodeType, txg: u64) -> Self {
        Node {
            id: NodeId::new(),
            node_type,
            checksum: 0,
            birth_txg: txg,
            modified_txg: txg,
            size: 0,
            references: 1,
            metadata: HashMap::new(),
        }
    }
    
    pub fn calculate_checksum(&mut self, data: &[u8]) {
        let mut hasher = Hasher::new();
        hasher.update(data);
        self.checksum = hasher.finalize();
    }
    
    pub fn verify_checksum(&self, data: &[u8]) -> bool {
        let mut hasher = Hasher::new();
        hasher.update(data);
        hasher.finalize() == self.checksum
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EdgeType {
    Child,      // Directory -> File/Directory
    Data,       // File -> DataBlock
    Snapshot,   // Snapshot relationships
    Clone,      // Clone relationships
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: NodeId,
    pub to: NodeId,
    pub edge_type: EdgeType,
    pub name: Option<String>,  // For named relationships (e.g., filename)
    pub txg: u64,  // Transaction group when edge was created
}

pub struct Graph {
    nodes: HashMap<NodeId, Node>,
    edges: Vec<Edge>,
    adjacency: HashMap<NodeId, HashSet<NodeId>>,
    reverse_adjacency: HashMap<NodeId, HashSet<NodeId>>,
}

impl Graph {
    pub fn new() -> Self {
        Graph {
            nodes: HashMap::new(),
            edges: Vec::new(),
            adjacency: HashMap::new(),
            reverse_adjacency: HashMap::new(),
        }
    }
    
    pub fn add_node(&mut self, node: Node) -> NodeId {
        let id = node.id.clone();
        self.nodes.insert(id.clone(), node);
        self.adjacency.insert(id.clone(), HashSet::new());
        self.reverse_adjacency.insert(id.clone(), HashSet::new());
        id
    }
    
    pub fn add_edge(&mut self, edge: Edge) {
        self.adjacency
            .entry(edge.from.clone())
            .or_insert_with(HashSet::new)
            .insert(edge.to.clone());
            
        self.reverse_adjacency
            .entry(edge.to.clone())
            .or_insert_with(HashSet::new)
            .insert(edge.from.clone());
            
        self.edges.push(edge);
    }
    
    pub fn get_node(&self, id: &NodeId) -> Option<&Node> {
        self.nodes.get(id)
    }
    
    pub fn get_node_mut(&mut self, id: &NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id)
    }
    
    pub fn get_children(&self, id: &NodeId) -> Vec<&Node> {
        self.adjacency
            .get(id)
            .map(|children| {
                children
                    .iter()
                    .filter_map(|child_id| self.nodes.get(child_id))
                    .collect()
            })
            .unwrap_or_default()
    }
    
    pub fn get_parents(&self, id: &NodeId) -> Vec<&Node> {
        self.reverse_adjacency
            .get(id)
            .map(|parents| {
                parents
                    .iter()
                    .filter_map(|parent_id| self.nodes.get(parent_id))
                    .collect()
            })
            .unwrap_or_default()
    }
    
    pub fn snapshot(&mut self, root: &NodeId, txg: u64) -> NodeId {
        let snapshot_node = Node::new(NodeType::Snapshot, txg);
        let snapshot_id = self.add_node(snapshot_node);
        
        let edge = Edge {
            from: snapshot_id.clone(),
            to: root.clone(),
            edge_type: EdgeType::Snapshot,
            name: Some(format!("snapshot_{}", txg)),
            txg,
        };
        self.add_edge(edge);
        
        if let Some(node) = self.get_node_mut(root) {
            node.references += 1;
        }
        
        snapshot_id
    }
}