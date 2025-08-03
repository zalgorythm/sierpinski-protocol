use crate::Block;
use std::collections::HashMap;

pub struct BlockExplorer {
    pub blocks: HashMap<String, Block>,
}

impl BlockExplorer {
    pub fn new() -> Self {
        BlockExplorer {
            blocks: HashMap::new(),
        }
    }

    pub fn add_block(&mut self, block: Block) {
        self.blocks.insert(block.hash.clone(), block);
    }

    pub fn get_block_by_hash(&self, hash: &str) -> Option<&Block> {
        self.blocks.get(hash)
    }

    pub fn search_transaction(&self, transaction_id: &str) -> Option<(&Block, &str)> {
        for block in self.blocks.values() {
            for tx_str in &block.transactions {
                if tx_str.contains(transaction_id) {
                    return Some((block, tx_str));
                }
            }
        }
        None
    }

    pub fn visualize_fractal(&self) {
        println!("\n--- Sierpinski Protocol Fractal Visualization ---");
        // This is a simplified visualization. A real visualization would involve a GUI or web interface.
        for block in self.blocks.values() {
            println!("Block Hash: {}", block.hash);
            if let Some(parent_hash) = &block.parent_hash {
                println!("  Parent: {}", parent_hash);
            }
            println!("  Child Hashes: {:?}", block.child_hashes);
            println!("  Transactions: {}", block.transactions.len());
            println!("--------------------------------------------------");
        }
        println!("--- End of Fractal Visualization ---\n");
    }
}

