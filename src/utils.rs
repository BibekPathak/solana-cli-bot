use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use crate::error::{Result, SimpleError};

pub fn validate_solana_address(address: &str) -> Result<Pubkey> {
    Pubkey::from_str(address)
        .map_err(|_| SimpleError::InvalidAddress(address.to_string()))
}

pub fn format_sol_amount(lamports: u64) -> String {
    let sol = lamports as f64 / 1_000_000_000.0;
    format!("{:.9} SOL", sol)
}

pub fn parse_sol_amount(amount: &str) -> Result<u64> {
    let amount: f64 = amount.parse()
        .map_err(|_| SimpleError::InvalidAmount(amount.to_string()))?;
    
    let lamports = (amount * 1_000_000_000.0) as u64;
    Ok(lamports)
}

pub fn format_token_amount(amount: u64, decimals: u8) -> String {
    let divisor = 10_u64.pow(decimals as u32);
    let whole = amount / divisor;
    let fraction = amount % divisor;
    
    if fraction == 0 {
        format!("{}", whole)
    } else {
        let fraction_str = format!("{:0width$}", fraction, width = decimals as usize);
        let fraction_str = fraction_str.trim_end_matches('0');
        format!("{}.{}", whole, fraction_str)
    }
}

pub fn parse_token_amount(amount: &str, decimals: u8) -> Result<u64> {
    let parts: Vec<&str> = amount.split('.').collect();
    
    match parts.as_slice() {
        [whole] => {
            let whole: u64 = whole.parse()
                .map_err(|_| SimpleError::InvalidAmount(amount.to_string()))?;
            Ok(whole * 10_u64.pow(decimals as u32))
        }
        [whole, fraction] => {
            let whole: u64 = whole.parse()
                .map_err(|_| SimpleError::InvalidAmount(amount.to_string()))?;
            
            let fraction = if fraction.len() > decimals as usize {
                &fraction[..decimals as usize]
            } else {
                fraction
            };
            
            let fraction: u64 = fraction.parse()
                .map_err(|_| SimpleError::InvalidAmount(amount.to_string()))?;
            
            let padding = decimals as usize - fraction.to_string().len();
            let fraction = fraction * 10_u64.pow(padding as u32);
            
            Ok(whole * 10_u64.pow(decimals as u32) + fraction)
        }
        _ => Err(SimpleError::InvalidAmount(amount.to_string())),
    }
}

pub fn shorten_address(address: &str, length: usize) -> String {
    if address.len() <= length {
        address.to_string()
    } else {
        let half = (length - 3) / 2;
        format!("{}...{}", &address[..half], &address[address.len() - half..])
    }
}

pub fn get_config_dir() -> Result<std::path::PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| SimpleError::Config("Could not find config directory".to_string()))?
        .join("simple");
    Ok(config_dir)
}

pub fn ensure_config_dir() -> Result<std::path::PathBuf> {
    let config_dir = get_config_dir()?;
    std::fs::create_dir_all(&config_dir)
        .map_err(|e| SimpleError::Config(format!("Failed to create config directory: {}", e)))?;
    Ok(config_dir)
}


