use std::sync::Arc;
use crate::fs::GraphFS;

pub struct FuseFS {
    gfs: Arc<GraphFS>,
}

impl FuseFS {
    pub fn new(gfs: Arc<GraphFS>) -> Self {
        FuseFS { gfs }
    }
}

#[cfg(feature = "fuse")]
mod fuse_impl {
    use super::*;
    use fuser::{
        FileAttr, FileType, Filesystem, MountOption, ReplyAttr, ReplyData, ReplyDirectory,
        ReplyEntry, ReplyOpen, ReplyWrite, Request,
    };
    use libc::ENOENT;
    use std::ffi::OsStr;
    use std::time::{Duration, SystemTime};
    use crate::graph::NodeId;
    use crate::inode::{InodeNumber, FileType as GFSFileType};

    const TTL: Duration = Duration::from_secs(1);

    impl FuseFS {
        pub fn mount<P: AsRef<std::path::Path>>(
            self,
            mountpoint: P,
            options: &[MountOption],
        ) -> Result<(), Box<dyn std::error::Error>> {
            fuser::mount2(self, mountpoint, options)?;
            Ok(())
        }
        
        fn inode_to_file_attr(&self, ino: InodeNumber) -> Option<FileAttr> {
            let inode_table = self.gfs.inode_table.read();
            let inode = inode_table.get(ino)?;
            
            let file_type = match inode.file_type {
                GFSFileType::Regular => FileType::RegularFile,
                GFSFileType::Directory => FileType::Directory,
                GFSFileType::Symlink => FileType::Symlink,
                GFSFileType::BlockDevice => FileType::BlockDevice,
                GFSFileType::CharDevice => FileType::CharDevice,
                GFSFileType::Fifo => FileType::NamedPipe,
                GFSFileType::Socket => FileType::Socket,
            };
            
            Some(FileAttr {
                ino: inode.ino.0,
                size: inode.size,
                blocks: (inode.size + 511) / 512,  // 512-byte blocks
                atime: inode.atime,
                mtime: inode.mtime,
                ctime: inode.ctime,
                crtime: inode.birth_time,
                kind: file_type,
                perm: inode.mode.bits(),
                nlink: inode.nlink,
                uid: inode.uid,
                gid: inode.gid,
                rdev: 0,
                blksize: 4096,
                flags: 0,
            })
        }
        
        fn find_node_by_ino(&self, ino: u64) -> Option<NodeId> {
            let inode_table = self.gfs.inode_table.read();
            let inode = inode_table.get(InodeNumber(ino))?;
            Some(inode.node_id.clone())
        }
    }

    impl Filesystem for FuseFS {
        fn lookup(&mut self, _req: &Request, parent: u64, name: &OsStr, reply: ReplyEntry) {
            reply.error(ENOENT);
        }
        
        fn getattr(&mut self, _req: &Request, ino: u64, reply: ReplyAttr) {
            match self.inode_to_file_attr(InodeNumber(ino)) {
                Some(attr) => reply.attr(&TTL, &attr),
                None => reply.error(ENOENT),
            }
        }
    }
}

#[cfg(not(feature = "fuse"))]
impl FuseFS {
    pub fn mount<P: AsRef<std::path::Path>>(
        self,
        _mountpoint: P,
        _options: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        Err("FUSE support not compiled. Build with --features fuse".into())
    }
}