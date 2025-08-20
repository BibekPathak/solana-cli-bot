use thiserror::Error;

#[derive(Error, Debug)]
pub enum SimpleError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Solana client error: {0}")]
    SolanaClient(#[from] solana_client::client_error::ClientError),

    #[error("Solana transaction error: {0}")]
    Transaction(#[from] solana_sdk::transaction::TransactionError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("WebSocket error: {0}")]
    WebSocket(#[from] tungstenite::Error),

    #[error("Invalid address: {0}")]
    InvalidAddress(String),

    #[error("Invalid amount: {0}")]
    InvalidAmount(String),

    #[error("Wallet not found: {0}")]
    WalletNotFound(String),

    #[error("Token account not found: {0}")]
    TokenAccountNotFound(String),

    #[error("Program error: {0}")]
    Program(String),

    #[error("Bundler error: {0}")]
    Bundler(String),

    #[error("Toolchain error: {0}")]
    Toolchain(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, SimpleError>;
