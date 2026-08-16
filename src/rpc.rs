use crate::error::{AppError, AppResult};
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use std::thread;
use std::time::Duration;

pub struct SolanaClient {
    client: RpcClient,
    rpc_url: String,
}

impl SolanaClient {
    pub fn new(rpc_url: &str) -> AppResult<Self> {
        if rpc_url.is_empty() {
            return Err(AppError::RpcError("RPC URL is empty".to_string()));
        }
        if !rpc_url.starts_with("http://") && !rpc_url.starts_with("https://") {
            return Err(AppError::RpcError(format!(
                "Invalid RPC URL: must start with http:// or https://: {}",
                rpc_url
            )));
        }

        let client = RpcClient::new(rpc_url.to_string());

        Ok(SolanaClient {
            client,
            rpc_url: rpc_url.to_string(),
        })
    }

    pub fn endpoint(&self) -> &str {
        &self.rpc_url
    }

    pub fn get_balance(&self, pubkey_str: &str) -> AppResult<u64> {
        let pubkey = Pubkey::from_str(pubkey_str)
            .map_err(|e| AppError::RpcError(format!("Invalid public key: {}", e)))?;

        let balance_lamports = self
            .client
            .get_balance(&pubkey)
            .map_err(|e| AppError::RpcError(format!("Failed to fetch balance: {}", e)))?;

        Ok(balance_lamports)
    }

    pub fn get_balance_sol(&self, pubkey_str: &str) -> AppResult<f64> {
        let lamports = self.get_balance(pubkey_str)?;
        let sol = lamports_to_sol(lamports);
        Ok(sol)
    }

    pub fn is_online(&self) -> bool {
        self.client.get_slot().is_ok()
    }

    /// Request SOL via devnet airdrop.
    /// 
    /// # Arguments
    /// * `pubkey_str` - Recipient public key (base58 string)
    /// * `lamports` - Amount to request (in lamports)
    /// 
    /// # Returns
    /// Transaction signature (as a string)
    /// 
    /// # Note
    /// This returns immediately after submitting the request. The transaction
    /// is not yet confirmed. Use `wait_for_airdrop()` to wait for confirmation.
    pub fn request_airdrop(&self, pubkey_str: &str, lamports: u64) -> AppResult<String> {
        let pubkey = Pubkey::from_str(pubkey_str)
            .map_err(|e| AppError::RpcError(format!("Invalid public key: {}", e)))?;

        // requestAirdrop may fail if:
        // - The RPC endpoint doesn't support airdrops (mainnet, some custom endpoints)
        // - Rate limit exceeded (devnet limits ~24 airdrops per wallet per day)
        // - The address is invalid
        let sig = self
            .client
            .request_airdrop(&pubkey, lamports)
            .map_err(|e| {
                // Try to provide a helpful error message for common failures
                let msg = e.to_string();
                if msg.contains("429") || msg.contains("rate") {
                    AppError::RpcError(
                        "Airdrop rate limit exceeded. Try again in a few minutes.".to_string()
                    )
                } else if msg.contains("not available") {
                    AppError::RpcError(
                        "Airdrop not available on this endpoint (check RPC URL).".to_string()
                    )
                } else {
                    AppError::RpcError(format!("Airdrop request failed: {}", e))
                }
            })?;

        Ok(sig.to_string())
    }

    /// Wait for an airdrop transaction to be confirmed.
    /// 
    /// # Arguments
    /// * `signature_str` - Transaction signature from `request_airdrop()`
    /// * `max_wait_seconds` - How long to wait before giving up (default: 30)
    /// 
    /// # Returns
    /// true if confirmed, false if timeout
    /// 
    /// # Note
    /// Polls every 2 seconds. On devnet, confirmation usually takes 5-10 seconds.
    pub fn wait_for_airdrop(
        &self,
        signature_str: &str,
        max_wait_seconds: u64,
    ) -> AppResult<bool> {
        let signature = solana_sdk::signature::Signature::from_str(signature_str)
            .map_err(|e| AppError::RpcError(format!("Invalid signature: {}", e)))?;

        let start = std::time::Instant::now();
        let max_duration = Duration::from_secs(max_wait_seconds);

        loop {
            // Check the signature status
            let status = self
                .client
                .get_signature_status(&signature)
                .map_err(|e| AppError::RpcError(format!("Failed to check signature status: {}", e)))?;

            if let Some(status_result) = status {
                // Signature found on-chain
                if status_result.is_ok() {
                    // Transaction succeeded
                    return Ok(true);
                } else {
                    // Transaction failed on-chain
                    return Err(AppError::RpcError(
                        "Airdrop transaction failed on-chain".to_string(),
                    ));
                }
            }

            // Not confirmed yet. Check if we've exceeded max wait time.
            if start.elapsed() > max_duration {
                return Ok(false);
            }

            // Wait 2 seconds before polling again
            thread::sleep(Duration::from_secs(2));
        }
    }

    /// Convenience method: request airdrop and wait for confirmation.
    /// 
    /// Returns (signature, confirmed) tuple.
    pub fn airdrop_and_wait(
        &self,
        pubkey_str: &str,
        lamports: u64,
        max_wait_seconds: u64,
    ) -> AppResult<(String, bool)> {
        // Request the airdrop
        let signature = self.request_airdrop(pubkey_str, lamports)?;

        // Wait for confirmation
        let confirmed = self.wait_for_airdrop(&signature, max_wait_seconds)?;

        Ok((signature, confirmed))
    }
}

/// Convert lamports to SOL.
/// 1 SOL = 1_000_000_000 lamports (1e9)
pub fn lamports_to_sol(lamports: u64) -> f64 {
    lamports as f64 / 1_000_000_000.0
}

/// Convert SOL to lamports.
pub fn sol_to_lamports(sol: f64) -> u64 {
    (sol * 1_000_000_000.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lamports_to_sol() {
        assert_eq!(lamports_to_sol(0), 0.0);
        assert_eq!(lamports_to_sol(1_000_000_000), 1.0);
        assert_eq!(lamports_to_sol(2_500_000_000), 2.5);
    }

    #[test]
    fn test_sol_to_lamports() {
        assert_eq!(sol_to_lamports(0.0), 0);
        assert_eq!(sol_to_lamports(1.0), 1_000_000_000);
        assert_eq!(sol_to_lamports(2.5), 2_500_000_000);
    }

    #[test]
    fn test_sol_lamports_roundtrip() {
        let original_sol = 3.14159;
        let lamports = sol_to_lamports(original_sol);
        let back_to_sol = lamports_to_sol(lamports);
        
        // Allow small floating point error
        assert!((original_sol - back_to_sol).abs() < 0.00001);
    }

    #[test]
    fn test_invalid_rpc_url() {
        // Missing protocol
        let result = SolanaClient::new("api.devnet.solana.com");
        assert!(result.is_err());

        // Empty URL
        let result = SolanaClient::new("");
        assert!(result.is_err());
    }
}