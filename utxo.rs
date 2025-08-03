use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UTXO {
    pub transaction_id: String,
    pub output_index: u32,
    pub amount: f64,
    pub recipient: String,
}

pub struct UTXOSet {
    pub unspent_outputs: HashMap<String, UTXO>,
}

impl UTXOSet {
    pub fn new() -> Self {
        UTXOSet {
            unspent_outputs: HashMap::new(),
        }
    }

    pub fn add_utxo(&mut self, utxo: UTXO) {
        self.unspent_outputs.insert(format!("{}:{}", utxo.transaction_id, utxo.output_index), utxo);
    }

    pub fn remove_utxo(&mut self, transaction_id: &str, output_index: u32) {
        self.unspent_outputs.remove(&format!("{}:{}", transaction_id, output_index));
    }

    pub fn find_utxo(&self, transaction_id: &str, output_index: u32) -> Option<&UTXO> {
        self.unspent_outputs.get(&format!("{}:{}", transaction_id, output_index))
    }

    pub fn get_balance(&self, public_key: &str) -> f64 {
        self.unspent_outputs.values()
            .filter(|utxo| utxo.recipient == public_key)
            .map(|utxo| utxo.amount)
            .sum()
    }
}

