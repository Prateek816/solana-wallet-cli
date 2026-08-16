use crate::error::{AppError,AppResult};
use serde::{Deserialize,Serialize};
use std::path::{Path,PathBuf};


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub rpc_url: String,
    pub keypair_path: String,
}

impl Default for Config{
    fn default() -> Self {
        Self {
            rpc_url: "https://api.devnet.solana.com".to_string(),
            keypair_path: "~/.solana-wallet-cli/keypair.json".to_string(),
        }
    }
}

pub fn config_dir()->AppResult<PathBuf>{
    let dir = dirs::home_dir().ok_or_else(|| AppError::ConfigError("Cannot determine home directory".to_string()))?
        .join(".solana-wallet-cli");

    
    if !dir.exists() {
        std::fs::create_dir_all(&dir)?;
    }

    Ok(dir)
}

pub fn config_file_path() -> AppResult<PathBuf> {
    Ok(config_dir()?.join("config.json"))
}

pub fn load_config()->AppResult<Config>{
    let path = config_file_path()?;

    if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    } else {
        Ok(Config::default())
    }
}

pub fn save_config(config: &Config) -> AppResult<()> {
    let path = config_file_path()?;
    let content = serde_json::to_string_pretty(config)?;
    std::fs::write(&path, content)?;
    Ok(())
}

pub fn expand_path(path: &str) -> AppResult<PathBuf> {
    if path.starts_with("~") {
        let home = dirs::home_dir()
            .ok_or_else(|| AppError::ConfigError("Cannot determine home directory".to_string()))?;
        Ok(home.join(&path[2..]))
    } else {
        Ok(PathBuf::from(path))
    }
}

