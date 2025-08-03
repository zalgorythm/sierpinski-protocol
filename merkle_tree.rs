use sha2::{Sha256, Digest};

pub struct MerkleTree {
    pub root: String,
}

impl MerkleTree {
    pub fn new(leaves: Vec<String>) -> Self {
        let root = MerkleTree::build_tree(leaves);
        MerkleTree {
            root,
        }
    }

    fn build_tree(mut leaves: Vec<String>) -> String {
        if leaves.is_empty() {
            return String::new();
        }

        while leaves.len() > 1 {
            if leaves.len() % 2 != 0 {
                leaves.push(leaves.last().unwrap().clone());
            }
            let mut new_level = Vec::new();
            for i in (0..leaves.len()).step_by(2) {
                let mut hasher = Sha256::new();
                hasher.update(&leaves[i]);
                hasher.update(&leaves[i+1]);
                new_level.push(format!("{:x}", hasher.finalize()));
            }
            leaves = new_level;
        }
        leaves[0].clone()
    }
}

