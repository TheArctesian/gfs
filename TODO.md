# RustFS Development TODO

This document tracks the development roadmap for RustFS, organized by priority and component.

## High Priority (Core Functionality)

### Graph System Improvements
- [ ] **Edge Lookup Optimization**: Implement hash maps for O(1) child lookup by name
- [ ] **Graph Persistence**: Serialize/deserialize graph structure to disk
- [ ] **Edge Metadata**: Store creation time, permissions, and other metadata on edges
- [ ] **Graph Compaction**: Remove unreachable nodes and optimize storage

### Block Management
- [ ] **Double/Triple Indirect Blocks**: Support large files beyond direct + single indirect
- [ ] **Block Deduplication**: Content-addressable storage with reference counting
- [ ] **Compression Implementation**: 
  - [ ] LZ4 compression/decompression
  - [ ] Zstd compression/decompression  
  - [ ] Gzip compression/decompression
- [ ] **Block Verification**: Background scrubbing and corruption detection
- [ ] **Allocation Groups**: Optimize locality and reduce fragmentation

### FUSE Interface
- [ ] **Complete FUSE Operations**:
  - [ ] `setattr` - Change file attributes
  - [ ] `readlink` - Read symbolic link target
  - [ ] `symlink` - Create symbolic link
  - [ ] `rename` - Move/rename files
  - [ ] `link` - Create hard links
  - [ ] `chmod`/`chown` - Permission changes
- [ ] **Extended Attributes**: Full xattr support
- [ ] **File Locking**: POSIX file locking implementation
- [ ] **Performance Optimization**: Reduce FUSE overhead

### Transaction System
- [ ] **Transaction Replay Optimization**: Parallel replay of independent operations
- [ ] **Deadlock Detection**: Prevent transaction deadlocks
- [ ] **Transaction Timeouts**: Abort long-running transactions
- [ ] **Checkpoint Optimization**: Smart checkpointing based on workload

## Medium Priority (Features)

### Snapshots and Cloning
- [ ] **Snapshot Management**: List, delete, and restore snapshots
- [ ] **Incremental Snapshots**: Only store differences between snapshots
- [ ] **Clone Operations**: Create writable clones of snapshots
- [ ] **Snapshot Metadata**: Store creation time, description, and tags

### Encryption
- [ ] **Encryption at Rest**: AES-256 encryption for data blocks
- [ ] **Key Management**: Secure key derivation and storage
- [ ] **Per-File Encryption**: Different keys for different files
- [ ] **Metadata Encryption**: Encrypt file names and metadata

### Network Features
- [ ] **Network Block Device**: Export filesystem over network
- [ ] **Distributed Snapshots**: Replicate snapshots to remote systems
- [ ] **Remote Mounting**: Mount remote RustFS filesystems

### Advanced Features
- [ ] **Quota Management**: Per-user and per-group quotas
- [ ] **Access Control Lists**: Extended permission system
- [ ] **Audit Logging**: Track filesystem operations
- [ ] **Multi-Device Support**: RAID-like features across multiple devices

## Low Priority (Optimization & Polish)

### Performance
- [ ] **Benchmarking Suite**: Comprehensive performance testing
- [ ] **Profiling Integration**: Built-in performance profiling
- [ ] **Memory Usage Optimization**: Reduce memory footprint
- [ ] **Concurrent Operations**: Parallelize filesystem operations
- [ ] **Read-Ahead**: Predictive block loading
- [ ] **Write Coalescing**: Batch small writes

### Testing & Quality
- [ ] **Comprehensive Test Suite**:
  - [ ] Unit tests for all components
  - [ ] Integration tests for FUSE operations
  - [ ] Stress tests for concurrent operations
  - [ ] Crash consistency tests
- [ ] **Fuzzing**: Automated testing with random inputs
- [ ] **Static Analysis**: Additional linting and security checks
- [ ] **Memory Safety**: Valgrind integration for leak detection

### Documentation
- [ ] **API Documentation**: Complete rustdoc for all public APIs
- [ ] **Architecture Guide**: Detailed design documentation
- [ ] **Performance Guide**: Tuning and optimization recommendations
- [ ] **Troubleshooting Guide**: Common issues and solutions
- [ ] **Development Guide**: Contributing guidelines and code style

### Platform Support
- [ ] **macOS Support**: OSXFUSE integration
- [ ] **FreeBSD Support**: Native FUSE support
- [ ] **Windows Support**: WinFsp integration (long-term)

### Tools & Utilities
- [ ] **Filesystem Checker**: Verify and repair filesystem consistency
- [ ] **Defragmentation Tool**: Optimize block layout
- [ ] **Statistics Tool**: Detailed filesystem statistics
- [ ] **Migration Tool**: Import from other filesystems
- [ ] **Backup Tool**: Efficient backup and restore

## Infrastructure & Development

### Build System
- [ ] **Continuous Integration**: GitHub Actions for testing
- [ ] **Cross-Platform Builds**: Build for multiple architectures
- [ ] **Package Distribution**: Debian, RPM, and AUR packages
- [ ] **Docker Images**: Containerized filesystem for testing

### Monitoring & Observability
- [ ] **Metrics Collection**: Prometheus metrics export
- [ ] **Structured Logging**: JSON logging with correlation IDs
- [ ] **Health Checks**: Built-in filesystem health monitoring
- [ ] **Performance Counters**: Real-time operation statistics

### Security
- [ ] **Security Audit**: Professional security review
- [ ] **Privilege Dropping**: Run with minimal privileges
- [ ] **Sandboxing**: Seccomp and other isolation techniques
- [ ] **CVE Tracking**: Monitor and address security vulnerabilities

## Research & Experimentation

### Advanced Concepts
- [ ] **Machine Learning**: Predictive caching and optimization
- [ ] **Blockchain Integration**: Immutable audit trails
- [ ] **Content-Defined Chunking**: Variable-size blocks
- [ ] **Erasure Coding**: Reed-Solomon for redundancy
- [ ] **Persistent Memory**: NVDIMM and Intel Optane support

### Alternative Backends
- [ ] **Cloud Storage**: S3-compatible backend
- [ ] **Database Backend**: PostgreSQL/SQLite storage
- [ ] **Memory Backend**: RAM-only filesystem
- [ ] **Hybrid Storage**: Mix of NVMe, SSD, and HDD

## Implementation Notes

### Current Architecture Debt
- Graph edge lookup is O(n) and needs optimization
- Block allocation could be more efficient with allocation groups
- FUSE interface is missing many standard operations
- Transaction replay is single-threaded
- No background tasks for maintenance operations

### Performance Targets
- **Latency**: < 1ms for metadata operations
- **Throughput**: > 1GB/s for sequential I/O
- **Memory**: < 100MB overhead for typical workloads
- **CPU**: < 5% overhead compared to ext4

### Quality Standards
- All public APIs must have documentation
- Test coverage > 80% for critical paths
- No memory leaks in long-running operations
- Graceful handling of all error conditions
- Clear error messages for user-facing operations

This roadmap is living document and priorities may change based on user feedback and development progress.