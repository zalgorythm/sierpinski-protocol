use std::fs;
use std::path::Path;
use crate::wallet::WACMWallet;

pub fn export_private_key_cold_storage(wallet: &WACMWallet, file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    // In a real scenario, this would involve more secure methods like BIP39 mnemonics
    // or QR codes for offline storage. For now, we export the raw PKCS8 bytes.
    let pkcs8_bytes = wallet.key_pair.pkcs8_bytes();
    fs::write(file_path, pkcs8_bytes.as_ref())?;
    Ok(())
}

pub fn import_private_key_cold_storage(file_path: &Path) -> Result<WACMWallet, Box<dyn std::error::Error>> {
    let pkcs8_bytes = fs::read(file_path)?;
    let key_pair = ring::signature::Ed25519KeyPair::from_pkcs8(&pkcs8_bytes)?;
    Ok(WACMWallet::from_key_pair(key_pair))
}

