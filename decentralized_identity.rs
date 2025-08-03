use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecentralizedIdentity {
    pub did: String, // Decentralized Identifier
    pub public_key: String,
    pub associated_data: String, // e.g., IPFS hash of DID document
}

impl DecentralizedIdentity {
    pub fn new(public_key: String, associated_data: String) -> Self {
        let did_hash = Sha256::digest(format!("{}{}", public_key, associated_data).as_bytes());
        let did = format!("did:sierpinski:{:x}", did_hash);
        DecentralizedIdentity {
            did,
            public_key,
            associated_data,
        }
    }

    pub fn verify_identity(&self, public_key_to_verify: &str, associated_data_to_verify: &str) -> bool {
        let expected_did_hash = Sha256::digest(format!("{}{}", public_key_to_verify, associated_data_to_verify).as_bytes());
        let expected_did = format!("did:sierpinski:{:x}", expected_did_hash);
        self.did == expected_did
    }

    pub fn update_associated_data(&mut self, new_associated_data: String) {
        self.associated_data = new_associated_data;
        let did_hash = Sha256::digest(format!("{}{}", self.public_key, self.associated_data).as_bytes());
        self.did = format!("did:sierpinski:{:x}", did_hash);
    }
}

