use clap::{Parser, Subcommand};
use colored::*;
use std::path::PathBuf;

mod commands;
mod config;
mod error;
mod utils;

use commands::{
    bundler, config as config_cmd, nft, program, pubsub, token, toolchain, wallet,
};
use config::Config;
use error::SimpleError;

#[derive(Parser)]
#[command(
    name = "simple",
    about = "A comprehensive Solana CLI toolkit",
    version,
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Set a custom RPC URL
    #[arg(long)]
    rpc_url: Option<String>,

    /// Set the network (mainnet, devnet, testnet)
    #[arg(long, default_value = "mainnet")]
    network: String,

    /// Verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Configuration file path
    #[arg(long)]
    config: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Wallet management operations
    Wallet {
        #[command(subcommand)]
        subcommand: wallet::WalletSubcommand,
    },
    /// Token operations (SPL tokens)
    Token {
        #[command(subcommand)]
        subcommand: token::TokenSubcommand,
    },
    /// NFT operations
    Nft {
        #[command(subcommand)]
        subcommand: nft::NftSubcommand,
    },
    /// Transaction bundling operations
    Bundler {
        #[command(subcommand)]
        subcommand: bundler::BundlerSubcommand,
    },
    /// Configuration management
    Config {
        #[command(subcommand)]
        subcommand: config_cmd::ConfigSubcommand,
    },
    /// Toolchain management
    Toolchain {
        #[command(subcommand)]
        subcommand: toolchain::ToolchainSubcommand,
    },
    /// Program interaction
    Program {
        #[command(subcommand)]
        subcommand: program::ProgramSubcommand,
    },
    /// WebSocket subscriptions
    Pubsub {
        #[command(subcommand)]
        subcommand: pubsub::PubsubSubcommand,
    },
}

#[tokio::main]
async fn main() -> Result<(), SimpleError> {
    let cli = Cli::parse();

    // Initialize colored output
    colored::control::set_override(true);

    // Load configuration
    let config = Config::load(cli.config.as_ref().map(|v| &**v), &cli.network, cli.rpc_url.as_deref())?;

    if cli.verbose {
        println!("{}", "⚡ simple - Solana CLI Toolkit".green().bold());
        println!("Network: {}", cli.network.blue());
        println!("RPC URL: {}", config.rpc_url.blue());
    }

    // Execute command
    match cli.command {
        Commands::Wallet { subcommand } => wallet::execute(subcommand, &config).await,
        Commands::Token { subcommand } => token::execute(subcommand, &config).await,
        Commands::Nft { subcommand } => nft::execute(subcommand, &config).await,
        Commands::Bundler { subcommand } => bundler::execute(subcommand, &config).await,
        Commands::Config { subcommand } => config_cmd::execute(subcommand, &config).await,
        Commands::Toolchain { subcommand } => toolchain::execute(subcommand, &config).await,
        Commands::Program { subcommand } => program::execute(subcommand, &config).await,
        Commands::Pubsub { subcommand } => pubsub::execute(subcommand, &config).await,
    }
}
