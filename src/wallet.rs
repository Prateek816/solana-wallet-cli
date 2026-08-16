use crate::error::{AppError, AppResult};
use crate::config;
use solana_sdk::signer::keypair::Keypair;
use solana_sdk::pubkey::Pubkey;
use std::fs;
use std::path::PathBuf;

pub struct Wallet {
    keypair: Keypair,
    path: PathBuf,
}

impl Wallet {
    pub fn new() -> Self {
        let keypair = Keypair::new();
        let path = PathBuf::new();
        Wallet { keypair, path }
    }

    pub fn load_default() -> AppResult<Self> {
        let config = config::load_config()?;
        Self::load_from_path(&config.keypair_path)
    }

    pub fn load_from_path(path: &str) -> AppResult<Self> {
        let expanded_path = config::expand_path(path)?;

        if !expanded_path.exists() {
            return Err(AppError::WalletError(format!(
                "Keypair file not found: {}",
                path
            )));
        }

        let content = fs::read_to_string(&expanded_path)?;
        let bytes: Vec<u8> = serde_json::from_str(&content)?;

        if bytes.len() != 64 {
            return Err(AppError::WalletError(format!(
                "Invalid keypair file: expected 64 bytes, got {}",
                bytes.len()
            )));
        }

        let keypair = Keypair::from_bytes(&bytes)
            .map_err(|e| AppError::WalletError(format!("Failed to deserialize keypair: {}", e)))?;

        Ok(Wallet {
            keypair,
            path: expanded_path,
        })
    }

    pub fn save_to_path(&mut self, path: &str) -> AppResult<()> {
        let expanded_path = config::expand_path(path)?;

        if let Some(parent) = expanded_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        if expanded_path.exists() {
            return Err(AppError::WalletError(format!(
                "Keypair file already exists: {}. Use a different path or delete it first.",
                path
            )));
        }

        let bytes = self.keypair.to_bytes().to_vec();
        let json = serde_json::to_string(&bytes)?;

        fs::write(&expanded_path, json)?;

        self.path = expanded_path;

        Ok(())
    }

    pub fn save_default(&mut self) -> AppResult<()> {
        let config = config::load_config()?;
        self.save_to_path(&config.keypair_path)
    }

    pub fn public_key(&self) -> Pubkey {
        self.keypair.pubkey()
    }

    pub fn public_key_string(&self) -> String {
        self.public_key().to_string()
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    /// WARNING: This exposes the private key — only use internally for signing.
    pub(crate) fn keypair(&self) -> &Keypair {
        &self.keypair
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_wallet_generates_different_keys() {
        let wallet1 = Wallet::new();
        let wallet2 = Wallet::new();

        // Two new wallets should have different public keys
        assert_ne!(
            wallet1.public_key_string(),
            wallet2.public_key_string()
        );
    }

    #[test]
    fn test_public_key_is_valid_base58() {
        let wallet = Wallet::new();
        let pubkey_str = wallet.public_key_string();

        // A valid Solana public key is 44 characters (base58 encoded)
        // This is a rough check — Pubkey::from_str would validate more strictly
        assert!(!pubkey_str.is_empty());
        assert!(pubkey_str.len() > 40); // Usually ~44 chars
    }
}