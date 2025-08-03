use ring::signature::{Ed25519KeyPair, KeyPair};
use ring::rand::SystemRandom;
use base64::{engine::general_purpose, Engine as _};
use crate::transaction::WACMTransaction;

#[derive(Debug)]
pub enum WalletError {
    KeyGenerationError(String),
    InsufficientBalance,
}

impl std::fmt::Display for WalletError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            WalletError::KeyGenerationError(e) => write!(f, "Key generation error: {}", e),
            WalletError::InsufficientBalance => write!(f, "Insufficient balance"),
        }
    }
}

impl std::error::Error for WalletError {}

pub struct WACMWallet {
    pub key_pair: Ed25519KeyPair,
    pub public_key: String,
    pub balance: f64,
}

impl WACMWallet {
    pub fn new() -> Result<Self, WalletError> {
        let rng = SystemRandom::new();
        let pkcs8_bytes = Ed25519KeyPair::generate_pkcs8(&rng)
            .map_err(|e| WalletError::KeyGenerationError(e.to_string()))?;
        let key_pair = Ed25519KeyPair::from_pkcs8(pkcs8_bytes.as_ref())
            .map_err(|e| WalletError::KeyGenerationError(e.to_string()))?;
        let public_key = general_purpose::STANDARD.encode(key_pair.public_key().as_ref());
        
        Ok(WACMWallet {
            key_pair,
            public_key,
            balance: 0.0,
        })
    }

    pub fn get_public_key(&self) -> &str {
        &self.public_key
    }

    pub fn get_balance(&self) -> f64 {
        self.balance
    }

    pub fn add_balance(&mut self, amount: f64) {
        self.balance += amount;
    }

    pub fn subtract_balance(&mut self, amount: f64) -> Result<(), WalletError> {
        if self.balance >= amount {
            self.balance -= amount;
            Ok(())
        } else {
            Err(WalletError::InsufficientBalance)
        }
    }

    pub fn sign_transaction(&self, transaction: &mut WACMTransaction) {
        transaction.sign_transaction(&self.key_pair);
    }

    pub fn create_transaction(&mut self, recipient: String, amount: f64) -> Result<WACMTransaction, WalletError> {
        if self.balance < amount {
            return Err(WalletError::InsufficientBalance);
        }
        
        let mut transaction = WACMTransaction::new(
            self.public_key.clone(),
            recipient,
            amount,
        );
        
        self.sign_transaction(&mut transaction);
        self.subtract_balance(amount)?;
        
        Ok(transaction)
    }
}

