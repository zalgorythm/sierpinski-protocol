use crate::{Block, WACMTransaction};
use crate::merkle_tree::MerkleTree;
use crate::consensus::{mine_fractal_hash, calculate_fractal_hash};

pub struct Branch {
    pub blocks: Vec<Block>,
    pub pending_transactions: Vec<WACMTransaction>,
}

impl Branch {
    pub fn new() -> Self {
        Branch {
            blocks: Vec::new(),
            pending_transactions: Vec::new(),
        }
    }

    pub fn add_transaction(&mut self, transaction: WACMTransaction) {
        self.pending_transactions.push(transaction);
    }

    pub fn create_new_branch(&mut self, parent_block: &Block, difficulty: &str) -> Result<[Block; 3], &'static str> {
        if self.pending_transactions.is_empty() {
            return Err("No pending transactions to create new branch");
        }

        // Divide pending transactions into three groups
        let tx_count = self.pending_transactions.len();
        let chunk_size = (tx_count + 2) / 3; // Round up division

        let mut tx_groups: Vec<Vec<String>> = Vec::new();
        for i in 0..3 {
            let start = i * chunk_size;
            let end = std::cmp::min(start + chunk_size, tx_count);
            if start < tx_count {
                let group: Vec<String> = self.pending_transactions[start..end]
                    .iter()
                    .map(|tx| serde_json::to_string(tx).unwrap())
                    .collect();
                tx_groups.push(group);
            } else {
                tx_groups.push(Vec::new());
            }
        }

        // Create three child blocks
        let mut child_blocks = Vec::new();
        for group in tx_groups {
            let child_block = Block::new(group, Some(parent_block.hash.clone()));
            child_blocks.push(child_block);
        }

        // Calculate merkle roots for mining
        let child_merkle_roots = [
            child_blocks[0].merkle_root.clone(),
            child_blocks[1].merkle_root.clone(),
            child_blocks[2].merkle_root.clone(),
        ];

        // Mine the fractal hash
        let (nonce, fractal_hash) = mine_fractal_hash(&parent_block.hash, &child_merkle_roots, difficulty);

        // Update parent block with child hashes
        // Note: In a real implementation, you'd need to update the parent block's child_hashes
        // For now, we'll just verify the fractal hash is valid
        let calculated_hash = calculate_fractal_hash(&parent_block.hash, nonce, &child_merkle_roots);
        if calculated_hash != fractal_hash {
            return Err("Fractal hash calculation failed");
        }

        // Clear pending transactions
        self.pending_transactions.clear();

        Ok([child_blocks[0].clone(), child_blocks[1].clone(), child_blocks[2].clone()])
    }
}

