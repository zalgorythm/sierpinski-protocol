use crate::{Block, WACMTransaction, utxo::{UTXO, UTXOSet}};
use std::collections::HashSet;
use ring::signature::{Ed25519KeyPair, KeyPair};
use ring::rand::SystemRandom;
use base64::{engine::general_purpose, Engine as _};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, SaltString};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use chacha20poly1305::aead::{Aead, NewAead};
use std::fs;
use std::path::Path;

pub fn check_double_spend(transaction: &WACMTransaction, utxo_set: &UTXOSet) -> bool {
    let mut used_utxos = HashSet::new();
    
    for input in &transaction.inputs {
        // Check if UTXO exists
        let parts: Vec<&str> = input.utxo_id.split(":").collect();
        if parts.len() != 2 {
            return false; // Invalid UTXO format
        }
        
        let transaction_id = parts[0];
        let output_index: u32 = match parts[1].parse() {
            Ok(index) => index,
            Err(_) => return false,
        };
        
        if utxo_set.find_utxo(transaction_id, output_index).is_none() {
            return false; // UTXO doesn\"t exist (already spent or never existed)
        }
        
        // Check if this UTXO is already used in this transaction
        if used_utxos.contains(&input.utxo_id) {
            return false; // Double spend within the same transaction
        }
        
        used_utxos.insert(&input.utxo_id);
    }
    
    true // No double spend detected
}

pub fn validate_transaction_against_utxo(transaction: &WACMTransaction, utxo_set: &UTXOSet) -> bool {
    // Check for double spending
    if !check_double_spend(transaction, utxo_set) {
        return false;
    }
    
    // Check if input amounts equal output amounts (simplified)
    let input_total: f64 = transaction.inputs.iter()
        .map(|input| {
            let parts: Vec<&str> = input.utxo_id.split(":").collect();
            if parts.len() == 2 {
                let transaction_id = parts[0];
                let output_index: u32 = parts[1].parse().unwrap_or(0);
                utxo_set.find_utxo(transaction_id, output_index)
                    .map(|utxo| utxo.amount)
                    .unwrap_or(0.0)
            } else {
                0.0
            }
        })
        .sum();
    
    let output_total: f64 = transaction.outputs.iter()
        .map(|output| output.amount)
        .sum();
    
    // Allow for transaction fees (input can be greater than output)
    input_total >= output_total
}

pub fn secure_storage(private_key_bytes: &[u8], password: &str, file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();

    let key_material = Sha256::digest(password.as_bytes()).to_vec();
    let key = Key::from_slice(&key_material[0..32]); // Use first 32 bytes for key
    let cipher = ChaCha20Poly1305::new(key);
    let nonce = Nonce::from_slice(&key_material[32..44]); // Use next 12 bytes for nonce

    let ciphertext = cipher.encrypt(nonce, private_key_bytes)?;

    let mut file_content = password_hash.as_bytes().to_vec();
    file_content.extend_from_slice(&ciphertext);

    fs::write(file_path, file_content)?;
    Ok(())
}

pub fn wallet_restore(file_path: &Path, password: &str) -> Result<Ed25519KeyPair, Box<dyn std::error::Error>> {
    let file_content = fs::read(file_path)?;

    let password_hash_str_len = 97; // Argon2 hash string length
    let password_hash_str = String::from_utf8(file_content[0..password_hash_str_len].to_vec())?;
    let ciphertext = &file_content[password_hash_str_len..];

    let parsed_hash = PasswordHash::new(&password_hash_str)?;
    Argon2::default().verify_password(password.as_bytes(), &parsed_hash)?;

    let key_material = Sha256::digest(password.as_bytes()).to_vec();
    let key = Key::from_slice(&key_material[0..32]);
    let cipher = ChaCha20Poly1305::new(key);
    let nonce = Nonce::from_slice(&key_material[32..44]);

    let decrypted_bytes = cipher.decrypt(nonce, ciphertext)?;

    let key_pair = Ed25519KeyPair::from_pkcs8(&decrypted_bytes)?;
    Ok(key_pair)
}

