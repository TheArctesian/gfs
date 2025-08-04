use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write, Seek, SeekFrom};
use std::path::Path;
use crate::{Result, GFSError};
use crate::transaction::Transaction;

pub mod checkpoint;
pub use checkpoint::Checkpoint;

const JOURNAL_MAGIC: u32 = 0x4A524E4C;  // "JRNL"
const JOURNAL_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalHeader {
    pub magic: u32,
    pub version: u32,
    pub sequence: u64,
    pub checksum: u32,
}

impl JournalHeader {
    pub fn new(sequence: u64) -> Self {
        JournalHeader {
            magic: JOURNAL_MAGIC,
            version: JOURNAL_VERSION,
            sequence,
            checksum: 0,
        }
    }
    
    pub fn validate(&self) -> bool {
        self.magic == JOURNAL_MAGIC && self.version == JOURNAL_VERSION
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntry {
    pub header: JournalHeader,
    pub transaction: Transaction,
    pub timestamp: u64,
}

impl JournalEntry {
    pub fn new(transaction: Transaction, sequence: u64) -> Self {
        JournalEntry {
            header: JournalHeader::new(sequence),
            transaction,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

pub struct Journal {
    file: Option<File>,
    entries: VecDeque<JournalEntry>,
    sequence: u64,
    max_entries: usize,
    checkpoint_interval: usize,
    entries_since_checkpoint: usize,
}

impl Journal {
    pub fn new(max_entries: usize, checkpoint_interval: usize) -> Self {
        Journal {
            file: None,
            entries: VecDeque::with_capacity(max_entries),
            sequence: 0,
            max_entries,
            checkpoint_interval,
            entries_since_checkpoint: 0,
        }
    }
    
    pub fn open<P: AsRef<Path>>(&mut self, path: P) -> io::Result<()> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;
        
        self.file = Some(file);
        self.load_entries()?;
        Ok(())
    }
    
    pub fn create<P: AsRef<Path>>(&mut self, path: P) -> io::Result<()> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        
        self.file = Some(file);
        self.sequence = 0;
        self.entries.clear();
        Ok(())
    }
    
    fn load_entries(&mut self) -> io::Result<()> {
        if let Some(ref mut file) = self.file {
            file.seek(SeekFrom::Start(0))?;
            let mut buffer = Vec::new();
            file.read_to_end(&mut buffer)?;
            
            if buffer.is_empty() {
                return Ok(());
            }
            
            // Parse entries from buffer
            let mut offset = 0;
            while offset < buffer.len() {
                // Try to deserialize an entry
                match bincode::deserialize::<JournalEntry>(&buffer[offset..]) {
                    Ok(entry) => {
                        if entry.header.validate() {
                            self.sequence = entry.header.sequence.max(self.sequence);
                            // Calculate size of serialized entry to advance offset
                            let entry_size = bincode::serialized_size(&entry)
                                .unwrap_or(0) as usize;
                            
                            self.entries.push_back(entry);
                            offset += entry_size;
                        } else {
                            break;  // Invalid entry, stop reading
                        }
                    }
                    Err(_) => break,  // Failed to deserialize, stop reading
                }
                
                // Limit entries in memory
                while self.entries.len() > self.max_entries {
                    self.entries.pop_front();
                }
            }
        }
        
        Ok(())
    }
    
    pub fn append(&mut self, transaction: Transaction) -> Result<()> {
        self.sequence += 1;
        let entry = JournalEntry::new(transaction, self.sequence);
        
        // Write to disk
        if let Some(ref mut file) = self.file {
            let serialized = bincode::serialize(&entry)
                .map_err(|e| GFSError::Io(io::Error::new(io::ErrorKind::Other, e)))?;
            
            file.seek(SeekFrom::End(0))
                .map_err(|e| GFSError::Io(e))?;
            file.write_all(&serialized)
                .map_err(|e| GFSError::Io(e))?;
            file.sync_all()
                .map_err(|e| GFSError::Io(e))?;
        }
        
        // Keep in memory
        self.entries.push_back(entry);
        while self.entries.len() > self.max_entries {
            self.entries.pop_front();
        }
        
        self.entries_since_checkpoint += 1;
        
        // Check if we need to checkpoint
        if self.entries_since_checkpoint >= self.checkpoint_interval {
            self.checkpoint()?;
        }
        
        Ok(())
    }
    
    pub fn replay(&self) -> Vec<Transaction> {
        self.entries
            .iter()
            .map(|entry| entry.transaction.clone())
            .collect()
    }
    
    pub fn replay_from(&self, sequence: u64) -> Vec<Transaction> {
        self.entries
            .iter()
            .filter(|entry| entry.header.sequence > sequence)
            .map(|entry| entry.transaction.clone())
            .collect()
    }
    
    pub fn checkpoint(&mut self) -> Result<()> {
        // Create a checkpoint with current state
        let _checkpoint = Checkpoint::new(self.sequence, self.entries.clone());
        
        // Save checkpoint to disk
        // TODO: Implement checkpoint saving
        
        self.entries_since_checkpoint = 0;
        
        // Truncate journal file after checkpoint
        if let Some(ref mut file) = self.file {
            file.set_len(0)
                .map_err(|e| GFSError::Io(e))?;
            file.seek(SeekFrom::Start(0))
                .map_err(|e| GFSError::Io(e))?;
            
            // Write current entries back
            for entry in &self.entries {
                let serialized = bincode::serialize(entry)
                    .map_err(|e| GFSError::Io(io::Error::new(io::ErrorKind::Other, e)))?;
                file.write_all(&serialized)
                    .map_err(|e| GFSError::Io(e))?;
            }
            
            file.sync_all()
                .map_err(|e| GFSError::Io(e))?;
        }
        
        Ok(())
    }
    
    pub fn truncate(&mut self, keep_last: usize) -> Result<()> {
        while self.entries.len() > keep_last {
            self.entries.pop_front();
        }
        
        // Rewrite journal file
        if let Some(ref mut file) = self.file {
            file.set_len(0)
                .map_err(|e| GFSError::Io(e))?;
            file.seek(SeekFrom::Start(0))
                .map_err(|e| GFSError::Io(e))?;
            
            for entry in &self.entries {
                let serialized = bincode::serialize(entry)
                    .map_err(|e| GFSError::Io(io::Error::new(io::ErrorKind::Other, e)))?;
                file.write_all(&serialized)
                    .map_err(|e| GFSError::Io(e))?;
            }
            
            file.sync_all()
                .map_err(|e| GFSError::Io(e))?;
        }
        
        Ok(())
    }
    
    pub fn last_sequence(&self) -> u64 {
        self.sequence
    }
    
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}