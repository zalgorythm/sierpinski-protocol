use serde::{Serialize, Deserialize};
use uuid::Uuid;
use sha2::{Sha256, Digest};
use ring::signature::{Ed25519KeyPair, UnparsedPublicKey};
use base64::{engine::general_purpose, Engine as _};
use crate::utxo::UTXO;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WACMTransaction {
    pub id: String,
    pub inputs: Vec<TransactionInput>,
    pub outputs: Vec<TransactionOutput>,
    pub signature: Option<String>,
    pub fee: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TransactionInput {
    pub utxo_id: String, // Format: "transaction_id:output_index"
    pub signature: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TransactionOutput {
    pub amount: f64,
    pub recipient: String,
}

impl WACMTransaction {
    pub fn new(inputs: Vec<TransactionInput>, outputs: Vec<TransactionOutput>, fee: f64) -> Self {
        WACMTransaction {
            id: Uuid::new_v4().to_string(),
            inputs,
            outputs,
            signature: None,
            fee,
        }
    }

    pub fn get_transaction_hash(&self) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(self.id.as_bytes());
        for input in &self.inputs {
            hasher.update(input.utxo_id.as_bytes());
            hasher.update(input.signature.as_bytes());
        }
        for output in &self.outputs {
            hasher.update(output.amount.to_string().as_bytes());
            hasher.update(output.recipient.as_bytes());
        }
        hasher.update(self.fee.to_string().as_bytes());
        hasher.finalize().to_vec()
    }

    pub fn sign_transaction(&mut self, key_pair: &Ed25519KeyPair) {
        let message = self.get_transaction_hash();
        let signature = key_pair.sign(&message);
        self.signature = Some(general_purpose::STANDARD.encode(signature.as_ref()));
    }

    pub fn verify_signature(&self, public_key_bytes: &[u8]) -> bool {
        if let Some(signature_str) = &self.signature {
            let signature_bytes = match general_purpose::STANDARD.decode(signature_str) {
                Ok(bytes) => bytes,
                Err(_) => return false,
            };
            let public_key = UnparsedPublicKey::new(&ring::signature::ED25519, public_key_bytes);
            let message = self.get_transaction_hash();
            public_key.verify(&message, &signature_bytes).is_ok()
        } else {
            false
        }
    }
}

