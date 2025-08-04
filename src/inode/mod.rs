use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::SystemTime;
use crate::graph::{NodeId, Node, NodeType};
use crate::block::BlockId;

pub mod permissions;
pub use permissions::{Permissions, FileMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InodeNumber(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileType {
    Regular,
    Directory,
    Symlink,
    BlockDevice,
    CharDevice,
    Fifo,
    Socket,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inode {
    pub ino: InodeNumber,
    pub node_id: NodeId,  // Link to graph node
    pub file_type: FileType,
    pub mode: FileMode,
    pub nlink: u32,  // Number of hard links
    pub uid: u32,
    pub gid: u32,
    pub size: u64,
    pub blocks: Vec<BlockId>,  // Direct blocks
    pub indirect_blocks: Vec<BlockId>,  // Single indirect
    pub double_indirect: Option<BlockId>,  // Double indirect
    pub triple_indirect: Option<BlockId>,  // Triple indirect
    pub atime: SystemTime,
    pub mtime: SystemTime,
    pub ctime: SystemTime,
    pub birth_time: SystemTime,
    pub xattrs: HashMap<String, Vec<u8>>,  // Extended attributes
    pub flags: InodeFlags,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct InodeFlags {
    pub immutable: bool,
    pub append_only: bool,
    pub no_dump: bool,
    pub no_atime: bool,
    pub compressed: bool,
    pub encrypted: bool,
}

impl Default for InodeFlags {
    fn default() -> Self {
        InodeFlags {
            immutable: false,
            append_only: false,
            no_dump: false,
            no_atime: false,
            compressed: false,
            encrypted: false,
        }
    }
}

impl Inode {
    pub fn new(ino: InodeNumber, node_id: NodeId, file_type: FileType) -> Self {
        let now = SystemTime::now();
        Inode {
            ino,
            node_id,
            file_type,
            mode: FileMode::default_for_type(file_type),
            nlink: 1,
            uid: 0,
            gid: 0,
            size: 0,
            blocks: Vec::new(),
            indirect_blocks: Vec::new(),
            double_indirect: None,
            triple_indirect: None,
            atime: now,
            mtime: now,
            ctime: now,
            birth_time: now,
            xattrs: HashMap::new(),
            flags: InodeFlags::default(),
        }
    }
    
    pub fn add_block(&mut self, block_id: BlockId) {
        const DIRECT_BLOCKS: usize = 12;
        const INDIRECT_BLOCKS: usize = 1024;  // Assuming 4KB blocks, 8 bytes per pointer
        
        if self.blocks.len() < DIRECT_BLOCKS {
            self.blocks.push(block_id);
        } else if self.indirect_blocks.len() < INDIRECT_BLOCKS {
            self.indirect_blocks.push(block_id);
        } else {
            // TODO: Implement double and triple indirect blocks
        }
    }
    
    pub fn truncate(&mut self, new_size: u64) {
        self.size = new_size;
        
        // Calculate how many blocks we need
        let blocks_needed = (new_size + 4095) / 4096;  // Round up
        let current_blocks = self.blocks.len() + self.indirect_blocks.len();
        
        if blocks_needed < current_blocks as u64 {
            // Free excess blocks
            let to_remove = current_blocks - blocks_needed as usize;
            
            // Remove from indirect blocks first
            let indirect_to_remove = to_remove.min(self.indirect_blocks.len());
            self.indirect_blocks.truncate(self.indirect_blocks.len() - indirect_to_remove);
            
            // Then from direct blocks if needed
            let direct_to_remove = to_remove - indirect_to_remove;
            if direct_to_remove > 0 {
                self.blocks.truncate(self.blocks.len() - direct_to_remove);
            }
        }
        
        self.mtime = SystemTime::now();
        self.ctime = SystemTime::now();
    }
    
    pub fn update_times(&mut self, access: bool, modify: bool) {
        let now = SystemTime::now();
        
        if access && !self.flags.no_atime {
            self.atime = now;
        }
        
        if modify {
            self.mtime = now;
            self.ctime = now;
        }
    }
    
    pub fn set_xattr(&mut self, name: String, value: Vec<u8>) {
        self.xattrs.insert(name, value);
        self.ctime = SystemTime::now();
    }
    
    pub fn get_xattr(&self, name: &str) -> Option<&Vec<u8>> {
        self.xattrs.get(name)
    }
    
    pub fn remove_xattr(&mut self, name: &str) -> Option<Vec<u8>> {
        let result = self.xattrs.remove(name);
        if result.is_some() {
            self.ctime = SystemTime::now();
        }
        result
    }
    
    pub fn to_node(&self, txg: u64) -> Node {
        let node_type = match self.file_type {
            FileType::Regular => NodeType::File,
            FileType::Directory => NodeType::Directory,
            FileType::Symlink => NodeType::Symlink,
            _ => NodeType::File,
        };
        
        let mut node = Node::new(node_type, txg);
        node.id = self.node_id.clone();
        node.size = self.size;
        
        // Store inode metadata in node
        node.metadata.insert("ino".to_string(), self.ino.0.to_le_bytes().to_vec());
        node.metadata.insert("uid".to_string(), self.uid.to_le_bytes().to_vec());
        node.metadata.insert("gid".to_string(), self.gid.to_le_bytes().to_vec());
        node.metadata.insert("mode".to_string(), self.mode.bits().to_le_bytes().to_vec());
        
        node
    }
}

pub struct InodeTable {
    inodes: HashMap<InodeNumber, Inode>,
    next_ino: u64,
}

impl InodeTable {
    pub fn new() -> Self {
        InodeTable {
            inodes: HashMap::new(),
            next_ino: 1,  // Reserve 0 for invalid inode
        }
    }
    
    pub fn allocate_inode(&mut self, node_id: NodeId, file_type: FileType) -> InodeNumber {
        let ino = InodeNumber(self.next_ino);
        self.next_ino += 1;
        
        let inode = Inode::new(ino, node_id, file_type);
        self.inodes.insert(ino, inode);
        
        ino
    }
    
    pub fn get(&self, ino: InodeNumber) -> Option<&Inode> {
        self.inodes.get(&ino)
    }
    
    pub fn get_mut(&mut self, ino: InodeNumber) -> Option<&mut Inode> {
        self.inodes.get_mut(&ino)
    }
    
    pub fn remove(&mut self, ino: InodeNumber) -> Option<Inode> {
        self.inodes.remove(&ino)
    }
    
    pub fn get_by_node_id(&self, node_id: &NodeId) -> Option<&Inode> {
        self.inodes.values().find(|inode| inode.node_id.0 == node_id.0)
    }
}