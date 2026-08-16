use std::io;
use thiserror::Error;

#[derive(Error,Debug)]
pub enum AppError {
    #[error("IO error : {0}")]
    IoError(#[from] io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Config error: {0}")]
    ConfigError(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Wallet error: {0}")]
    WalletError(String),

    #[error("RPC error: {0}")]
    RpcError(String),

    #[error("Transaction error: {0}")]
    TransactionError(String),
}

pub type AppResult<T> = Result<T, AppError>;
