use sha2::{Sha256, Digest};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::Block;

pub fn calculate_fractal_hash(parent_hash: &str, nonce: u64, child_merkle_roots: &[String; 3]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(parent_hash);
    hasher.update(nonce.to_string());
    for root in child_merkle_roots {
        hasher.update(root);
    }
    format!("{:x}", hasher.finalize())
}

pub fn mine_fractal_hash(parent_hash: &str, child_merkle_roots: &[String; 3], difficulty: &str) -> (u64, String) {
    let mut nonce = 0;
    loop {
        let hash = calculate_fractal_hash(parent_hash, nonce, child_merkle_roots);
        if hash.starts_with(difficulty) {
            return (nonce, hash);
        }
        nonce += 1;
    }
}

pub fn adjust_difficulty(last_block_timestamps: &[u64], target_time_per_block: u64, current_difficulty: &str) -> String {
    if last_block_timestamps.len() < 2 {
        return current_difficulty.to_string(); // Not enough data to adjust
    }

    let total_time: u64 = last_block_timestamps.windows(2)
                                            .map(|w| w[0].abs_diff(w[1]))
                                            .sum();
    let average_time = total_time / (last_block_timestamps.len() - 1) as u64;

    let mut new_difficulty = current_difficulty.to_string();

    if average_time < target_time_per_block / 2 {
        // Too fast, increase difficulty (add a leading zero)
        new_difficulty.push_str("0");
    } else if average_time > target_time_per_block * 2 {
        // Too slow, decrease difficulty (remove a leading zero)
        if new_difficulty.len() > 1 {
            new_difficulty.pop();
        }
    }
    new_difficulty
}

pub fn calculate_block_reward(parent_nodes_mined: u64) -> f64 {
    const INITIAL_REWARD: f64 = 50.0;
    const HALVING_INTERVAL: u64 = 210_000;

    let halving_count = parent_nodes_mined / HALVING_INTERVAL;
    INITIAL_REWARD / (2.0_f64).powf(halving_count as f64)
}

pub fn resolve_fork(branch1: &[Block], branch2: &[Block]) -> Vec<Block> {
    let pow1 = branch1.len();
    let pow2 = branch2.len();

    if pow1 > pow2 {
        branch1.to_vec()
    } else if pow2 > pow1 {
        branch2.to_vec()
    } else {
        // If proof-of-work is equal, favor the branch with more transactions
        let total_tx1: usize = branch1.iter().map(|block| block.transactions.len()).sum();
        let total_tx2: usize = branch2.iter().map(|block| block.transactions.len()).sum();

        if total_tx1 >= total_tx2 {
            branch1.to_vec()
        } else {
            branch2.to_vec()
        }
    }
}

pub fn calculate_transaction_fee(pending_transactions_count: usize, network_congestion_factor: f64) -> f64 {
    // This is a simplified model. A real fee market would be more complex,
    // potentially using EIP-1559 like mechanisms.
    const BASE_FEE: f64 = 0.001;
    const FEE_PER_TRANSACTION: f64 = 0.0001;

    let dynamic_fee = BASE_FEE + (pending_transactions_count as f64 * FEE_PER_TRANSACTION * network_congestion_factor);
    dynamic_fee
}

