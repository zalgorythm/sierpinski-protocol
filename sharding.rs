//! This module implements sharding for the Sierpinski Protocol.
//! Sharding allows for horizontal scaling by partitioning the blockchain into smaller, more manageable pieces.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Represents a single shard in the Sierpinski Protocol.
/// Each shard is responsible for a subset of blocks and addresses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shard {
    /// Unique identifier for the shard.
    pub id: String,
    /// List of block hashes that belong to this shard.
    pub blocks: Vec<String>, // Store block hashes for simplicity
    /// List of addresses that this shard is responsible for.
    pub responsible_for_addresses: Vec<String>,
}

impl Shard {
    /// Creates a new `Shard` with a given ID.
    pub fn new(id: String) -> Self {
        Shard {
            id,
            blocks: Vec::new(),
            responsible_for_addresses: Vec::new(),
        }
    }

    /// Adds a block hash to the shard.
    pub fn add_block_hash(&mut self, block_hash: String) {
        self.blocks.push(block_hash);
    }

    /// Adds an address that this shard is responsible for.
    pub fn add_responsible_address(&mut self, address: String) {
        self.responsible_for_addresses.push(address);
    }

    /// Checks if the shard is responsible for a given address.
    pub fn is_responsible_for(&self, address: &str) -> bool {
        self.responsible_for_addresses.contains(&address.to_string())
    }
}

/// Manages multiple shards and provides methods for distributing data.
pub struct ShardManager {
    /// A map of shard IDs to their respective `Shard` instances.
    pub shards: HashMap<String, Shard>,
    /// The total number of shards in the system.
    pub num_shards: u32,
}

impl ShardManager {
    /// Creates a new `ShardManager` with a specified number of shards.
    /// Initializes each shard with a unique ID.
    pub fn new(num_shards: u32) -> Self {
        let mut shards = HashMap::new();
        for i in 0..num_shards {
            let shard_id = format!("shard_{}", i);
            shards.insert(shard_id.clone(), Shard::new(shard_id));
        }
        ShardManager {
            shards,
            num_shards,
        }
    }

    /// Returns an immutable reference to the shard responsible for a given address.
    /// Uses a simple hash-based sharding mechanism.
    pub fn get_shard_for_address(&self, address: &str) -> Option<&Shard> {
        // Simple hash-based sharding for demonstration
        let hash = sha2::Sha256::digest(address.as_bytes());
        let shard_index = (hash[0] as u32) % self.num_shards;
        self.shards.get(&format!("shard_{}", shard_index))
    }

    /// Returns a mutable reference to the shard responsible for a given address.
    /// Uses a simple hash-based sharding mechanism.
    pub fn get_shard_for_address_mut(&mut self, address: &str) -> Option<&mut Shard> {
        let hash = sha2::Sha256::digest(address.as_bytes());
        let shard_index = (hash[0] as u32) % self.num_shards;
        self.shards.get_mut(&format!("shard_{}", shard_index))
    }

    /// Distributes a block to the relevant shards.
    /// This is a simplified distribution. In a real system, blocks might contain
    /// transactions relevant to multiple shards, requiring more complex routing.
    pub fn distribute_block_to_shards(&mut self, block: &crate::Block) {
        for tx_str in &block.transactions {
            // Attempt to deserialize to get recipient for sharding
            if let Ok(tx) = serde_json::from_str::<crate::transaction::WACMTransaction>(tx_str) {
                if let Some(shard) = self.get_shard_for_address_mut(&tx.outputs[0].recipient) {
                    shard.add_block_hash(block.hash.clone());
                }
            }
        }
    }
}

