use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use super::JournalEntry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub sequence: u64,
    pub entries: VecDeque<JournalEntry>,
    pub timestamp: u64,
    pub checksum: u32,
}

impl Checkpoint {
    pub fn new(sequence: u64, entries: VecDeque<JournalEntry>) -> Self {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let mut checkpoint = Checkpoint {
            sequence,
            entries,
            timestamp,
            checksum: 0,
        };
        
        checkpoint.checksum = checkpoint.calculate_checksum();
        checkpoint
    }
    
    fn calculate_checksum(&self) -> u32 {
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&self.sequence.to_le_bytes());
        hasher.update(&self.timestamp.to_le_bytes());
        
        for entry in &self.entries {
            hasher.update(&entry.header.sequence.to_le_bytes());
            hasher.update(&entry.timestamp.to_le_bytes());
        }
        
        hasher.finalize()
    }
    
    pub fn verify(&self) -> bool {
        self.calculate_checksum() == self.checksum
    }
}