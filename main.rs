use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};

mod transaction;
mod wallet;
mod merkle_tree;

use transaction::WACMTransaction;
use wallet::WACMWallet;
use merkle_tree::MerkleTree;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Block {
    pub transactions: Vec<String>,
    pub timestamp: u64,
    pub parent_hash: Option<String>,
    pub child_hashes: [Option<String>; 3],
    pub hash: String,
    pub merkle_root: String,
}

impl Block {
    pub fn new(transactions: Vec<String>, parent_hash: Option<String>) -> Self {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs();
        let transaction_hashes: Vec<String> = transactions.iter().map(|t| {
            let tx: WACMTransaction = serde_json::from_str(t).unwrap();
            format!("{:x}", Sha256::digest(tx.get_transaction_hash()))
        }).collect();
        let merkle_tree = MerkleTree::new(transaction_hashes);
        let merkle_root = merkle_tree.root;

        let mut block = Block {
            transactions,
            timestamp,
            parent_hash,
            child_hashes: [None, None, None],
            hash: String::new(),
            merkle_root,
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(serde_json::to_string(&self.transactions).unwrap());
        hasher.update(self.timestamp.to_string());
        if let Some(parent_hash) = &self.parent_hash {
            hasher.update(parent_hash);
        }
        hasher.update(&self.merkle_root);
        format!("{:x}", hasher.finalize())
    }

    pub fn create_genesis_block(initial_transaction: WACMTransaction) -> Self {
        Block::new(vec![serde_json::to_string(&initial_transaction).unwrap()], None)
    }

    pub fn verify_node(&self, parent_block: Option<&Block>) -> bool {
        // 1. Check integrity of node\'s hash
        if self.hash != self.calculate_hash() {
            println!("Hash integrity check failed.");
            return false;
        }

        // 2. Check link to parent
        if let Some(parent) = parent_block {
            if self.parent_hash.as_ref() != Some(&parent.hash) {
                println!("Parent hash link check failed.");
                return false;
            }
        } else if self.parent_hash.is_some() {
            println!("Genesis block should not have a parent hash.");
            return false;
        }

        // 3. Check validity of all transactions within it
        for tx_str in &self.transactions {
            let tx: WACMTransaction = match serde_json::from_str(tx_str) {
                Ok(t) => t,
                Err(_) => {
                    println!("Failed to deserialize transaction.");
                    return false;
                }
            };
            // For now, we only check if the signature exists. Full verification will require public key.
            if tx.signature.is_none() {
                println!("Transaction signature missing.");
                return false;
            }
        }

        // 4. Verify Merkle Root
        let transaction_hashes: Vec<String> = self.transactions.iter().map(|t| {
            let tx: WACMTransaction = serde_json::from_str(t).unwrap();
            format!("{:x}", Sha256::digest(tx.get_transaction_hash()))
        }).collect();
        let calculated_merkle_tree = MerkleTree::new(transaction_hashes);
        if self.merkle_root != calculated_merkle_tree.root {
            println!("Merkle root verification failed.");
            return false;
        }

        true
    }
}

fn main() {
    // Basic demonstration and testing
    println!("Starting Sierpinski Protocol demonstration...");

    // 1. Create a wallet and a transaction
    let mut wallet1 = WACMWallet::new().expect("Failed to create wallet");
    let mut wallet2 = WACMWallet::new().expect("Failed to create wallet");

    wallet1.add_balance(100.0);
    println!("Wallet 1 balance: {}", wallet1.get_balance());

    let mut tx1 = wallet1.create_transaction(wallet2.get_public_key().to_string(), 50.0).expect("Failed to create transaction");
    println!("Transaction 1 created: {:?}", tx1);

    // 2. Create a genesis block
    let genesis_block = Block::create_genesis_block(tx1.clone());
    println!("Genesis Block created: {:?}", genesis_block);

    // 3. Verify genesis block
    assert!(genesis_block.verify_node(None), "Genesis block verification failed!");
    println!("Genesis Block verified successfully.");

    // 4. Serialize and deserialize a block
    let serialized_block = serde_json::to_string(&genesis_block).expect("Failed to serialize block");
    println!("Serialized Block: {}", serialized_block);

    let deserialized_block: Block = serde_json::from_str(&serialized_block).expect("Failed to deserialize block");
    println!("Deserialized Block: {:?}", deserialized_block);

    assert_eq!(genesis_block.hash, deserialized_block.hash, "Serialization/Deserialization failed for Block");
    println!("Block serialization/deserialization successful.");

    // 5. Serialize and deserialize a transaction
    let serialized_tx = serde_json::to_string(&tx1).expect("Failed to serialize transaction");
    println!("Serialized Transaction: {}", serialized_tx);

    let deserialized_tx: WACMTransaction = serde_json::from_str(&serialized_tx).expect("Failed to deserialize transaction");
    println!("Deserialized Transaction: {:?}", deserialized_tx);

    assert_eq!(tx1.transaction_id, deserialized_tx.transaction_id, "Serialization/Deserialization failed for Transaction");
    println!("Transaction serialization/deserialization successful.");

    println!("Sierpinski Protocol demonstration finished.");
}



mod consensus;



mod branch;


mod network;


mod utxo;



mod security;


mod smart_contract;


mod bridge;


mod block_explorer;


mod cli;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    cli::run_cli().await
}



mod greetings;



mod mining_tui;


mod sharding;



mod zkp;



mod state_channel;



mod finality;



mod data_storage;



mod dos_prevention;



mod cold_storage;



mod testnet;



mod decentralized_identity;



mod decentralized_identity;


mod bootstrap_node;


