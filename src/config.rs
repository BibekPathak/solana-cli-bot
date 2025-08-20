use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::error::{Result, SimpleError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub network: String,
    pub rpc_url: String,
    pub ws_url: String,
    pub commitment: String,
    pub default_wallet: Option<String>,
}

impl Config {
    pub fn load(
        config_path: Option<&Path>,
        network: &str,
        rpc_url: Option<&str>,
    ) -> Result<Self> {
        let mut config = if let Some(path) = config_path {
            Self::load_from_file(path)?
        } else {
            Self::default_for_network(network)?
        };

        // Override with command line arguments
        if let Some(url) = rpc_url {
            config.rpc_url = url.to_string();
        }

        Ok(config)
    }

    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| SimpleError::Config(format!("Failed to read config file: {}", e)))?;
        
        toml::from_str(&content)
            .map_err(|e| SimpleError::Config(format!("Failed to parse config file: {}", e)))
    }

    pub fn default_for_network(network: &str) -> Result<Self> {
        match network.to_lowercase().as_str() {
            "mainnet" => Ok(Self {
                network: "mainnet".to_string(),
                rpc_url: "https://api.mainnet-beta.solana.com".to_string(),
                ws_url: "wss://api.mainnet-beta.solana.com".to_string(),
                commitment: "confirmed".to_string(),
                default_wallet: None,
            }),
            "devnet" => Ok(Self {
                network: "devnet".to_string(),
                rpc_url: "https://api.devnet.solana.com".to_string(),
                ws_url: "wss://api.devnet.solana.com".to_string(),
                commitment: "confirmed".to_string(),
                default_wallet: None,
            }),
            "testnet" => Ok(Self {
                network: "testnet".to_string(),
                rpc_url: "https://api.testnet.solana.com".to_string(),
                ws_url: "wss://api.testnet.solana.com".to_string(),
                commitment: "confirmed".to_string(),
                default_wallet: None,
            }),
            "localnet" => Ok(Self {
                network: "localnet".to_string(),
                rpc_url: "http://localhost:8899".to_string(),
                ws_url: "ws://localhost:8900".to_string(),
                commitment: "confirmed".to_string(),
                default_wallet: None,
            }),
            _ => Err(SimpleError::Config(format!("Unknown network: {}", network))),
        }
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| SimpleError::Config(format!("Failed to serialize config: {}", e)))?;
        
        std::fs::write(path, content)
            .map_err(|e| SimpleError::Config(format!("Failed to write config file: {}", e)))
    }

    pub fn get_commitment(&self) -> solana_sdk::commitment_config::CommitmentConfig {
        match self.commitment.as_str() {
            "processed" => solana_sdk::commitment_config::CommitmentConfig::processed(),
            "confirmed" => solana_sdk::commitment_config::CommitmentConfig::confirmed(),
            "finalized" => solana_sdk::commitment_config::CommitmentConfig::finalized(),
            _ => solana_sdk::commitment_config::CommitmentConfig::confirmed(),
        }
    }
}
