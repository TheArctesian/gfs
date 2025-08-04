# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

RustFS is a graph-based file system implementation in Rust, inspired by ZFS and TFS. It uses a directed acyclic graph (DAG) to represent file system objects and implements copy-on-write semantics, transactions, and integrity verification.

## Development Commands

### NixOS Development (Recommended)
```bash
nix develop          # Enter development shell with all dependencies
nix build           # Build the project
nix run . format    # Format a filesystem
nix run . mount     # Mount a filesystem
```

### Standard Cargo Commands
```bash
cargo build --release  # Build optimized binary
cargo test             # Run tests
cargo fmt              # Format code
cargo clippy           # Lint code
RUST_LOG=debug cargo run mount /tmp/test.img /tmp/mount --foreground  # Debug mount
```

### Testing Commands
```bash
# Create test filesystem
sudo ./target/release/rustfs format /tmp/test.img --size 1024

# Mount for testing
mkdir /tmp/rustfs-test
sudo ./target/release/rustfs mount /tmp/test.img /tmp/rustfs-test --foreground

# Cleanup
sudo umount /tmp/rustfs-test
```

## Architecture

RustFS is structured as a layered system:

### Core Components
- **Graph System** (`src/graph/`): DAG representation with nodes, edges, and Merkle trees
- **Block Management** (`src/block/`): COW block allocation with caching and compression
- **Transaction System** (`src/transaction/`): ACID transactions with journaling
- **Inode System** (`src/inode/`): POSIX-compatible metadata with graph integration
- **Journal** (`src/journal/`): Write-ahead logging for crash consistency
- **FUSE Interface** (`src/fuse_interface.rs`): Userspace filesystem mounting
- **Main FS** (`src/fs/`): High-level filesystem operations

### Key Data Structures
- `Node`: Graph vertices representing files/directories with UUIDs
- `Edge`: Graph edges defining relationships (parent-child, data references)
- `Block`: 4KB data blocks with checksums and COW semantics
- `Transaction`: Atomic operation groups with rollback capability
- `Inode`: POSIX metadata linked to graph nodes

### Design Principles
1. **Graph-Based**: Unlike traditional tree structures, uses DAG for flexible relationships
2. **Copy-on-Write**: All modifications create new versions for instant snapshots
3. **Transactional**: All operations are atomic with rollback capability
4. **Integrity**: End-to-end checksumming with multiple algorithms
5. **FUSE Integration**: Mounts as standard POSIX filesystem

## Important Implementation Details

### Graph Structure
- Nodes have UUIDs and contain metadata
- Edges define typed relationships (Child, Data, Snapshot, Clone)
- Adjacency lists provide O(1) traversal
- Merkle trees ensure cryptographic integrity

### Block System
- 4KB blocks with CRC32/BLAKE3 checksums
- Copy-on-write with transaction group tracking
- LRU cache for frequently accessed blocks
- Support for compression (planned: LZ4, Zstd, Gzip)

### Transaction Groups (TXGs)
- Inspired by ZFS transaction groups
- All operations in a TXG commit atomically
- Failed TXGs are rolled back completely
- Journal provides crash recovery

### FUSE Operations
- Standard POSIX operations (read, write, mkdir, etc.)
- Translates between FUSE inodes and graph nodes
- Handles permissions and extended attributes
- Supports mounting with various options

## Key Dependencies
- `fuser`: FUSE bindings for userspace filesystems
- `serde`/`bincode`: Serialization for on-disk structures
- `uuid`: Unique identifiers for graph nodes
- `parking_lot`: High-performance synchronization primitives
- `crossbeam`/`dashmap`: Concurrent data structures
- `blake3`: Fast cryptographic hashing
- `crc32fast`: Quick integrity checking

## Development Notes

### File Locations
- Core filesystem logic: `src/fs/mod.rs`
- Graph operations: `src/graph/mod.rs` 
- Block management: `src/block/mod.rs`
- Transaction handling: `src/transaction/mod.rs`
- FUSE interface: `src/fuse_interface.rs`
- CLI interface: `src/main.rs`

### Testing Strategy
- Unit tests for core data structures
- Integration tests for filesystem operations
- Performance benchmarks (planned)
- Crash consistency testing (planned)

### Current Limitations
- Compression algorithms not fully implemented
- Edge lookup optimization needed for large directories
- Double/triple indirect blocks not implemented
- Missing advanced features like deduplication

### Performance Considerations
- Graph traversal is cached for frequently accessed paths
- Block allocation uses free space bitmaps
- Journal checkpointing reduces recovery time
- COW semantics enable zero-copy snapshots

## Common Development Tasks

1. **Adding New Operations**: Extend `src/fs/mod.rs` and `src/fuse_interface.rs`
2. **Graph Modifications**: Update `src/graph/mod.rs` and ensure transaction logging
3. **Block Format Changes**: Modify `src/block/mod.rs` and update serialization
4. **FUSE Interface**: Extend `src/fuse_interface.rs` for new filesystem features
5. **Performance Optimization**: Profile and optimize hot paths in block/graph code

The codebase follows Rust best practices with comprehensive error handling and memory safety.