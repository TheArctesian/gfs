use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Permissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

impl Permissions {
    pub fn new(read: bool, write: bool, execute: bool) -> Self {
        Permissions { read, write, execute }
    }
    
    pub fn from_bits(bits: u16) -> Self {
        Permissions {
            read: bits & 0o4 != 0,
            write: bits & 0o2 != 0,
            execute: bits & 0o1 != 0,
        }
    }
    
    pub fn to_bits(&self) -> u16 {
        let mut bits = 0;
        if self.read { bits |= 0o4; }
        if self.write { bits |= 0o2; }
        if self.execute { bits |= 0o1; }
        bits
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMode {
    pub user: Permissions,
    pub group: Permissions,
    pub other: Permissions,
    pub setuid: bool,
    pub setgid: bool,
    pub sticky: bool,
}

impl FileMode {
    pub fn new(mode: u16) -> Self {
        FileMode {
            user: Permissions::from_bits((mode >> 6) & 0o7),
            group: Permissions::from_bits((mode >> 3) & 0o7),
            other: Permissions::from_bits(mode & 0o7),
            setuid: mode & 0o4000 != 0,
            setgid: mode & 0o2000 != 0,
            sticky: mode & 0o1000 != 0,
        }
    }
    
    pub fn bits(&self) -> u16 {
        let mut mode = 0;
        mode |= self.user.to_bits() << 6;
        mode |= self.group.to_bits() << 3;
        mode |= self.other.to_bits();
        if self.setuid { mode |= 0o4000; }
        if self.setgid { mode |= 0o2000; }
        if self.sticky { mode |= 0o1000; }
        mode
    }
    
    pub fn default_for_type(file_type: super::FileType) -> Self {
        use super::FileType;
        match file_type {
            FileType::Directory => FileMode::new(0o755),
            FileType::Regular => FileMode::new(0o644),
            FileType::Symlink => FileMode::new(0o777),
            _ => FileMode::new(0o644),
        }
    }
}