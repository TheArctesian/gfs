# RustFS - A Graph-Based File System Implementation in Rust

RustFS is a modern, graph-based file system implementation in Rust, inspired by ZFS and TFS architectures. It uses a directed acyclic graph (DAG) to represent file system objects and their relationships, enabling features like copy-on-write semantics, efficient snapshots, and data integrity verification.

## Architecture Overview

RustFS is built around several core components:

### Graph-Based Object Model
- **Nodes**: Represent files, directories, and data blocks
- **Edges**: Define relationships between objects (parent-child, data references)
- **Merkle Trees**: Provide cryptographic integrity verification
- **Copy-on-Write**: Enables efficient snapshots and cloning

### Transaction System
- **ACID Transactions**: All operations are atomic and consistent
- **Write-Ahead Journaling**: Crash consistency and recovery
- **Transaction Groups**: Batch related operations for efficiency

### Block Management
- **4KB Block Size**: Optimized for modern storage
- **Dynamic Allocation**: Efficient space utilization
- **Compression Support**: Multiple algorithms (LZ4, Zstd, Gzip)
- **Checksumming**: Data integrity with CRC32, BLAKE3, and SHA256

## Features

### ✅ Implemented
- [x] Graph-based object representation
- [x] Copy-on-write block management
- [x] Transaction system with journaling
- [x] FUSE interface for mounting
- [x] Basic file operations (create, read, write, delete)
- [x] Directory operations
- [x] Snapshot creation
- [x] Checksumming and integrity verification

### 🚧 In Progress
- [ ] Compression implementation
- [ ] Advanced edge lookup optimization
- [ ] Double/triple indirect blocks
- [ ] Extended attributes
- [ ] Deduplication

### 📋 Planned
- [ ] Encryption at rest
- [ ] Network transparency
- [ ] Advanced snapshot management
- [ ] Performance optimizations
- [ ] Multi-device support (RAID-like features)

## Getting Started

### Prerequisites

**NixOS Users (Recommended):**
```bash
# With flakes
nix develop

# Without flakes
nix-shell
```

**Other Linux Distributions:**
- Rust toolchain (stable)
- FUSE3 development libraries
- pkg-config

### Building

```bash
# Build the project
cargo build --release

# Run tests
cargo test

# Format code
cargo fmt

# Check for issues
cargo clippy
```

### Usage

#### Format a New Filesystem
```bash
# Create a 1GB filesystem image
sudo ./target/release/rustfs format /tmp/test.img --size 262144

# Or format a block device (BE CAREFUL!)
sudo ./target/release/rustfs format /dev/sdb --size 1048576
```

#### Mount a Filesystem
```bash
# Create mount point
mkdir /tmp/rustfs-mount

# Mount filesystem
sudo ./target/release/rustfs mount /tmp/test.img /tmp/rustfs-mount

# Mount in foreground for debugging
sudo ./target/release/rustfs mount /tmp/test.img /tmp/rustfs-mount --foreground
```

#### Create Snapshots
```bash
# Create a snapshot
sudo ./target/release/rustfs snapshot /tmp/test.img backup-2024-01-01
```

#### Basic File Operations
```bash
# After mounting, use standard Unix commands
echo "Hello, RustFS!" > /tmp/rustfs-mount/test.txt
cat /tmp/rustfs-mount/test.txt
mkdir /tmp/rustfs-mount/subdir
ls -la /tmp/rustfs-mount/

# Unmount when done
sudo umount /tmp/rustfs-mount
```

### NixOS Integration

RustFS includes a NixOS module for system integration:

```nix
{
  inputs.rustfs.url = "github:your-username/rustfs";
  
  outputs = { self, nixpkgs, rustfs }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      modules = [
        rustfs.nixosModules.rustfs
        {
          services.rustfs = {
            enable = true;
            devices.home = {
              device = "/dev/disk/by-label/rustfs-home";
              mountPoint = "/home";
              options = [ "rw" "user_allow_other" ];
            };
          };
        }
      ];
    };
  };
}
```

## Design Principles

### Graph-Based Architecture
Unlike traditional filesystems that use hierarchical trees, RustFS uses a directed acyclic graph (DAG) where:
- Each file system object is a node with a unique UUID
- Relationships are explicit edges with metadata
- Multiple parents are possible (hard links)
- Snapshots are lightweight graph traversals

### Copy-on-Write Everything
All modifications create new versions:
- File writes create new data blocks
- Metadata changes create new inode versions
- Directory modifications create new directory blocks
- Enables instant snapshots and rollbacks

### Transaction Groups (TXGs)
Inspired by ZFS, operations are grouped into atomic units:
- All changes in a TXG commit together
- Failed TXGs are rolled back completely  
- Provides crash consistency without fsck

### Checksumming
Every block has integrity protection:
- Metadata blocks use BLAKE3 for speed
- Data blocks use CRC32 for compatibility
- End-to-end verification detects silent corruption

## Research References

This implementation is based on research from:

1. **[Operating Systems: Three Easy Pieces](https://pages.cs.wisc.edu/~remzi/OSTEP/)** - File system fundamentals
2. **[Linux Kernel Filesystem Documentation](https://www.kernel.org/doc/html/latest/filesystems/index.html)** - Kernel interfaces
3. **[FUSE Documentation](https://github.com/libfuse/libfuse)** - Userspace filesystem development
4. **ZFS Architecture** - Copy-on-write and transaction groups
5. **RedoxOS TFS** - Rust-based filesystem design patterns

## Performance Considerations

### Graph Traversal Optimization
- Adjacency lists for O(1) child lookup
- Reverse adjacency for parent traversal
- Edge caching for frequently accessed paths

### Block Allocation
- Free block tracking with bitmaps
- Allocation groups for locality
- Background defragmentation

### Journaling
- Separate intent log for metadata
- Periodic checkpointing
- Parallel transaction processing

## Contributing

Contributions are welcome! Areas needing work:

1. **Performance**: Benchmark and optimize critical paths
2. **Features**: Implement compression algorithms
3. **Testing**: Add comprehensive test coverage
4. **Documentation**: Improve code documentation
5. **Portability**: Support for other Unix-like systems

### Development Setup

```bash
# Clone and enter development environment
git clone https://github.com/your-username/rustfs
cd rustfs
nix develop  # or nix-shell

# Run development tools
cargo watch -x check      # Continuous compilation checking
cargo test -- --nocapture # Run tests with output
RUST_LOG=debug cargo run mount /tmp/test.img /tmp/mount --foreground
```
