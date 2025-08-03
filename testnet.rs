use crate::Block;
use crate::network::SierpinskiNode;
use crate::wallet::WACMWallet;
use crate::utxo::UTXOSet;
use std::sync::{Arc, Mutex};

pub struct TestnetConfig {
    pub initial_difficulty: String,
    pub block_reward: f64,
    pub halving_interval: u64,
    pub target_block_time: u64,
}

impl Default for TestnetConfig {
    fn default() -> Self {
        TestnetConfig {
            initial_difficulty: "00".to_string(),
            block_reward: 10.0,
            halving_interval: 100,
            target_block_time: 10, // seconds
        }
    }
}

pub async fn start_testnet_node(config: TestnetConfig) -> Result<SierpinskiNode, Box<dyn std::error::Error>> {
    println!("Starting Sierpinski Testnet Node...");
    println!("Initial Difficulty: {}", config.initial_difficulty);
    println!("Block Reward: {}", config.block_reward);
    println!("Halving Interval: {}", config.halving_interval);
    println!("Target Block Time: {} seconds", config.target_block_time);

    // Simulate a genesis block for the testnet
    let genesis_block = Block::new(vec!["initial_testnet_transaction".to_string()], None);
    let mut node = SierpinskiNode::new().await?;
    node.ledger.push(genesis_block);

    // In a real testnet, you would configure the node to connect to specific testnet peers
    // and use the testnet-specific parameters from the config.

    Ok(node)
}

pub fn generate_test_wallets(count: usize) -> Vec<WACMWallet> {
    let mut wallets = Vec::new();
    for i in 0..count {
        if let Ok(wallet) = WACMWallet::new() {
            println!("Generated Test Wallet {}: {}", i + 1, wallet.get_public_key());
            wallets.push(wallet);
        }
    }
    wallets
}

pub fn distribute_initial_funds(utxo_set: &Arc<Mutex<UTXOSet>>, wallets: &[WACMWallet], amount_per_wallet: f64) {
    let mut utxo_set = utxo_set.lock().unwrap();
    for (i, wallet) in wallets.iter().enumerate() {
        let initial_utxo = crate::utxo::UTXO {
            transaction_id: format!("genesis_fund_{}", i),
            output_index: 0,
            amount: amount_per_wallet,
            recipient: wallet.get_public_key().to_string(),
        };
        utxo_set.add_utxo(initial_utxo);
        println!("Distributed {} WACM to test wallet {}", amount_per_wallet, wallet.get_public_key());
    }
}


