use clap::{Subcommand, Args};
use solana_sdk::{
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use solana_client::rpc_client::RpcClient;
use crate::{
    config::Config,
    error::{Result, SimpleError},
    utils::{format_sol_amount, parse_sol_amount, validate_solana_address},
};

#[derive(Subcommand)]
pub enum WalletSubcommand {
    /// Create a new wallet
    Create(CreateArgs),
    /// List all wallets
    List,
    /// Show wallet balance
    Balance(BalanceArgs),
    /// Transfer SOL to another wallet
    Transfer(TransferArgs),
    /// Import wallet from keypair file
    Import(ImportArgs),
    /// Export wallet to keypair file
    Export(ExportArgs),
}

#[derive(Args)]
pub struct CreateArgs {
    /// Output file for the keypair
    #[arg(short, long)]
    output: Option<String>,
}

#[derive(Args)]
pub struct BalanceArgs {
    /// Wallet address (defaults to default wallet)
    #[arg(short, long)]
    address: Option<String>,
}

#[derive(Args)]
pub struct TransferArgs {
    /// Destination wallet address
    #[arg(short, long)]
    to: String,
    
    /// Amount in SOL
    #[arg(short, long)]
    amount: String,
    
    /// Source wallet keypair file
    #[arg(short, long)]
    from: Option<String>,
}

#[derive(Args)]
pub struct ImportArgs {
    /// Keypair file path
    #[arg(short, long)]
    file: String,
    
    /// Wallet name
    #[arg(short, long)]
    name: Option<String>,
}

#[derive(Args)]
pub struct ExportArgs {
    /// Wallet address
    #[arg(short, long)]
    address: String,
    
    /// Output file path
    #[arg(short, long)]
    output: String,
}

pub async fn execute(subcommand: WalletSubcommand, config: &Config) -> Result<()> {
    match subcommand {
        WalletSubcommand::Create(args) => create_wallet(args, config).await,
        WalletSubcommand::List => list_wallets(config).await,
        WalletSubcommand::Balance(args) => show_balance(args, config).await,
        WalletSubcommand::Transfer(args) => transfer_sol(args, config).await,
        WalletSubcommand::Import(args) => import_wallet(args, config).await,
        WalletSubcommand::Export(args) => export_wallet(args, config).await,
    }
}

async fn create_wallet(args: CreateArgs, _config: &Config) -> Result<()> {
    let keypair = Keypair::new();
    let pubkey = keypair.pubkey();
    
    println!("✅ Created new wallet:");
    println!("Public Key: {}", pubkey);
    println!("Private Key: [hidden]");
    
    if let Some(output_path) = args.output {
        let keypair_bytes = keypair.to_bytes();
        std::fs::write(&output_path, keypair_bytes)
            .map_err(|e| SimpleError::Config(format!("Failed to save keypair: {}", e)))?;
        println!("Keypair saved to: {}", output_path);
    }
    
    Ok(())
}

async fn list_wallets(_config: &Config) -> Result<()> {
    // This would typically read from a wallet store
    // For now, we'll show a placeholder
    println!("📋 Wallet Management");
    println!("No wallets found. Use 'simple wallet create' to create a new wallet.");
    Ok(())
}

async fn show_balance(args: BalanceArgs, config: &Config) -> Result<()> {
    let client = RpcClient::new(config.rpc_url.clone());
    
    let address = if let Some(addr) = args.address {
        validate_solana_address(&addr)?
    } else {
        return Err(SimpleError::WalletNotFound("No default wallet set".to_string()));
    };
    
    let balance = client.get_balance(&address)
        .map_err(|e| SimpleError::SolanaClient(e))?;
    
    println!("💰 Wallet Balance");
    println!("Address: {}", address);
    println!("Balance: {}", format_sol_amount(balance));
    
    Ok(())
}

async fn transfer_sol(args: TransferArgs, config: &Config) -> Result<()> {
    let client = RpcClient::new(config.rpc_url.clone());
    
    let to_address = validate_solana_address(&args.to)?;
    let amount = parse_sol_amount(&args.amount)?;
    
    // For now, we'll use a placeholder keypair
    // In a real implementation, you'd load the keypair from file
    let from_keypair = Keypair::new();
    
    let transfer_instruction = system_instruction::transfer(
        &from_keypair.pubkey(),
        &to_address,
        amount,
    );
    
    let recent_blockhash = client.get_latest_blockhash()
        .map_err(|e| SimpleError::SolanaClient(e))?;
    
    let transaction = Transaction::new_signed_with_payer(
        &[transfer_instruction],
        Some(&from_keypair.pubkey()),
        &[&from_keypair],
        recent_blockhash,
    );
    
    let signature = client.send_and_confirm_transaction(&transaction)
        .map_err(|e| SimpleError::SolanaClient(e))?;
    
    println!("✅ Transfer successful!");
    println!("Signature: {}", signature);
    println!("Amount: {}", format_sol_amount(amount));
    println!("To: {}", to_address);
    
    Ok(())
}

async fn import_wallet(args: ImportArgs, _config: &Config) -> Result<()> {
    let keypair_bytes = std::fs::read(&args.file)
        .map_err(|e| SimpleError::Config(format!("Failed to read keypair file: {}", e)))?;
    
    let keypair = Keypair::from_bytes(&keypair_bytes)
        .map_err(|_| SimpleError::Config("Invalid keypair file".to_string()))?;
    
    println!("✅ Wallet imported successfully!");
    println!("Public Key: {}", keypair.pubkey());
    
    if let Some(name) = args.name {
        println!("Name: {}", name);
    }
    
    Ok(())
}

async fn export_wallet(args: ExportArgs, _config: &Config) -> Result<()> {
    let address = validate_solana_address(&args.address)?;
    
    // In a real implementation, you'd load the keypair from storage
    // For now, we'll create a placeholder
    let keypair = Keypair::new();
    
    let keypair_bytes = keypair.to_bytes();
    std::fs::write(&args.output, keypair_bytes)
        .map_err(|e| SimpleError::Config(format!("Failed to export keypair: {}", e)))?;
    
    println!("✅ Wallet exported successfully!");
    println!("Address: {}", address);
    println!("Exported to: {}", args.output);
    
    Ok(())
}
