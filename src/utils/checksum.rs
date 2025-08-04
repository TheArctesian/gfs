use blake3;
use crc32fast;
use sha2::{Sha256, Digest};

#[derive(Debug, Clone, Copy)]
pub enum ChecksumType {
    Crc32,
    Blake3,
    Sha256,
}

pub fn calculate_checksum(data: &[u8], checksum_type: ChecksumType) -> Vec<u8> {
    match checksum_type {
        ChecksumType::Crc32 => {
            let mut hasher = crc32fast::Hasher::new();
            hasher.update(data);
            hasher.finalize().to_le_bytes().to_vec()
        }
        ChecksumType::Blake3 => {
            blake3::hash(data).as_bytes().to_vec()
        }
        ChecksumType::Sha256 => {
            let mut hasher = Sha256::new();
            hasher.update(data);
            hasher.finalize().to_vec()
        }
    }
}

pub fn verify_checksum(data: &[u8], expected: &[u8], checksum_type: ChecksumType) -> bool {
    let calculated = calculate_checksum(data, checksum_type);
    calculated == expected
}