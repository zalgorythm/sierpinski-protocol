# 🔺 The Sierpinski Protocol

A revolutionary fractal-based blockchain protocol that combines mathematical elegance with infinite scalability.

## 🌟 Overview

The Sierpinski Protocol is a next-generation blockchain that uses fractal mathematics to achieve unprecedented scalability and efficiency. Each block can spawn exactly three child blocks, creating a beautiful fractal structure that mirrors the famous Sierpinski triangle.

## ✨ Key Features

### 🔗 Core Blockchain Features
- **Fractal Consensus**: Unique FractalHash algorithm based on Sierpinski triangle mathematics
- **UTXO Model**: Prevents double-spending with unspent transaction outputs
- **Digital Signatures**: Ed25519 cryptographic signatures for transaction security
- **Merkle Trees**: Efficient transaction integrity verification
- **Dynamic Difficulty**: Automatic adjustment to maintain consistent block times

### 🌐 Network & Communication
- **Peer-to-Peer Network**: Built on libp2p for robust networking
- **Node Discovery**: Automatic peer discovery using mDNS
- **Transaction Pool**: Efficient management of unconfirmed transactions
- **Sync Protocol**: Seamless synchronization for new and returning nodes

### 🔒 Security & Privacy
- **Secure Storage**: Encrypted private key storage with password protection
- **Zero-Knowledge Proofs**: Privacy-preserving transaction verification
- **DoS Protection**: Rate limiting and attack prevention mechanisms
- **Cold Storage**: Offline wallet storage capabilities

### ⚡ Advanced Features
- **Sharding**: Horizontal scaling through fractal sharding
- **State Channels**: Off-chain transactions for high-frequency trading
- **Smart Contracts**: Governance and custom contract execution
- **Bridge Protocol**: Cross-chain asset transfers
- **Finality Mechanism**: Immutable transaction confirmation

### 🎨 User Experience
- **Interactive CLI**: Full-featured command-line interface
- **Mining TUI**: Beautiful terminal-based mining interface
- **Quick Start Guide**: Guided onboarding for new users
- **Easter Eggs**: Hidden features for the curious explorer

## 🚀 Quick Start

### Installation

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. **Clone and Build**:
   ```bash
   git clone <repository-url>
   cd sierpinski_protocol_rust
   cargo build --release
   ```

3. **Run the Protocol**:
   ```bash
   cargo run
   ```

### First Steps

1. **Create a Wallet**:
   ```
   Sierpinski> create_wallet
   ```

2. **Start a Node**:
   ```
   Sierpinski> start_node
   ```

3. **Begin Mining**:
   ```
   Sierpinski> mine_tui
   ```

## 📖 Commands Reference

### Wallet Management
- `create_wallet` - Generate a new Waclainium wallet
- `load_wallet <file> <password>` - Load encrypted wallet from file
- `save_wallet <file> <password>` - Save wallet to encrypted file
- `get_balance` - Display current Waclainium balance

### Network Operations
- `start_node` - Join the Sierpinski network
- `view_ledger` - Explore the fractal blockchain
- `send_wacm <recipient> <amount> <fee>` - Transfer Waclainium

### Mining
- `mine` - Start basic mining
- `mine_tui` - Launch interactive mining interface

### Utilities
- `quickstart` - Display guided tour
- `help` - Show all available commands
- `easter_egg` - Discover hidden features
- `exit` - Close the application

## 🏗️ Architecture

### Core Components

#### Block Structure
```rust
pub struct Block {
    pub transactions: Vec<String>,
    pub timestamp: u64,
    pub parent_hash: Option<String>,
    pub child_hashes: [Option<String>; 3],
    pub hash: String,
    pub merkle_root: String,
}
```

#### Transaction Model
```rust
pub struct WACMTransaction {
    pub id: String,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub signature: Option<String>,
    pub fee: f64,
}
```

#### Wallet System
```rust
pub struct WACMWallet {
    pub key_pair: Ed25519KeyPair,
    pub public_key: String,
    pub balance: f64,
}
```

### Consensus Algorithm

The Sierpinski Protocol uses a unique **FractalHash** consensus mechanism:

1. **Parent Selection**: Choose the parent block
2. **Child Generation**: Create three child blocks with pending transactions
3. **Merkle Computation**: Calculate Merkle roots for each child
4. **FractalHash Mining**: Find nonce that satisfies difficulty target
5. **Network Broadcast**: Distribute the new fractal branch

### Network Protocol

Built on **libp2p** with the following features:
- **mDNS Discovery**: Automatic peer discovery on local networks
- **Noise Protocol**: Encrypted communication channels
- **Yamux Multiplexing**: Efficient connection management
- **Custom Protocols**: Sierpinski-specific message types

## 🔧 Development

### Building from Source

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Generate documentation
cargo doc --open
```

### Dependencies

- **serde**: Serialization framework
- **tokio**: Async runtime
- **libp2p**: Peer-to-peer networking
- **ring**: Cryptographic operations
- **ratatui**: Terminal user interface
- **crossterm**: Cross-platform terminal manipulation

## 🧪 Testing

The protocol includes comprehensive testing:

```bash
# Run all tests
cargo test

# Run specific test module
cargo test --test integration_tests

# Run with output
cargo test -- --nocapture
```

## 📊 Performance

### Scalability Metrics
- **Theoretical TPS**: Infinite (through fractal sharding)
- **Block Time**: 10 minutes (adjustable)
- **Confirmation Depth**: 6 blocks for finality
- **Network Latency**: Sub-second propagation

### Resource Requirements
- **Memory**: ~100MB base usage
- **Storage**: Compressed block storage
- **CPU**: Optimized for modern processors
- **Network**: Minimal bandwidth requirements

## 🤝 Contributing

We welcome contributions to the Sierpinski Protocol! Please see our contributing guidelines for more information.

### Development Setup

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Submit a pull request

## 📜 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- **Wacław Sierpiński** - For the mathematical foundation
- **Satoshi Nakamoto** - For blockchain inspiration
- **The Rust Community** - For excellent tooling and libraries

## 🔮 Roadmap

### Phase 1: Foundation ✅
- Core blockchain implementation
- Basic consensus mechanism
- Wallet functionality

### Phase 2: Network ✅
- P2P communication
- Node synchronization
- Transaction pooling

### Phase 3: Security ✅
- UTXO model
- Cryptographic security
- Attack prevention

### Phase 4: Advanced Features ✅
- Smart contracts
- Sharding implementation
- Zero-knowledge proofs

### Phase 5: User Experience ✅
- CLI interface
- Mining TUI
- Documentation

### Phase 6: Future (Planned)
- Mobile applications
- Web interface
- Mainnet launch

---

**"In the infinite recursion of triangles, lies the secret to unlimited scalability."**
*- The Sierpinski Prophecy*

🔺 **Welcome to the future of blockchain technology!** 🔺

