use crate::Block;

pub fn check_finality(ledger: &[Block], block_hash: &str, confirmation_depth: usize) -> bool {
    if ledger.is_empty() {
        return false;
    }

    let mut found_index = None;
    for (i, block) in ledger.iter().enumerate() {
        if block.hash == block_hash {
            found_index = Some(i);
            break;
        }
    }

    if let Some(index) = found_index {
        // A block is considered final if it has 'confirmation_depth' blocks built on top of it.
        // This means its index + confirmation_depth must be less than the total number of blocks.
        index + confirmation_depth < ledger.len()
    } else {
        false // Block not found in the ledger
    }
}

pub fn get_immutable_blocks(ledger: &[Block], confirmation_depth: usize) -> Vec<Block> {
    if ledger.len() <= confirmation_depth {
        return Vec::new(); // Not enough blocks for any to be immutable
    }

    // Blocks up to (ledger.len() - confirmation_depth) are considered immutable
    ledger[0..(ledger.len() - confirmation_depth)].to_vec()
}

