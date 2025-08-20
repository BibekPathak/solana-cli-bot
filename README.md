# ⚡ Simple - Solana CLI Toolkit

A comprehensive Rust-based CLI toolkit for Solana blockchain operations. Manage wallets, tokens, NFTs, bundle transactions, interact with programs, and subscribe to real-time blockchain data - all in one simple, efficient tool!

## 🚀 Features

- **Wallet Management**: Create, import, export, and manage Solana wallets
- **Token Operations**: Transfer, mint, burn, and manage SPL tokens
- **NFT Operations**: Mint, transfer, and manage NFTs
- **Transaction Bundling**: Bundle multiple transactions for MEV and batch operations
- **Program Interaction**: Deploy, upgrade, and interact with Solana programs
- **Real-time Subscriptions**: WebSocket subscriptions for account changes, logs, and more
- **Configuration Management**: Easy configuration setup and management
- **Toolchain Management**: Install and manage Solana development tools

## 🛠️ Building the Project

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- [Cargo](https://doc.rust-lang.org/cargo/) (comes with Rust)

### Build Instructions

1. **Clone and navigate to the project directory:**
   ```bash
   cd solana_cli_bot
   ```

2. **Build the project:**
   ```bash
   cargo build --release
   ```

3. **Install the binary (optional):**
   ```bash
   cargo install --path .
   ```

4. **Run the CLI:**
   ```bash
   # If installed globally
   simple --help
   
   # Or run directly
   cargo run -- --help
   ```

## 📖 Usage Examples

### Wallet Operations
```bash
# Create a new wallet
simple wallet create --output my-wallet.json

# Check wallet balance
simple wallet balance --address <WALLET_ADDRESS>

# Transfer SOL
simple wallet transfer --to <DESTINATION> --amount 1.5 --from my-wallet.json
```

### Token Operations
```bash
# Check token balance
simple token balance --mint <TOKEN_MINT_ADDRESS> --owner <OWNER_ADDRESS>

# Transfer tokens
simple token transfer --mint <TOKEN_MINT> --amount 100 --to <DESTINATION>
```

### NFT Operations
```bash
# Mint an NFT
simple nft mint --name "My NFT" --symbol "MNFT" --uri "https://metadata.uri"

# Transfer NFT
simple nft transfer --mint <NFT_MINT_ADDRESS> --to <DESTINATION>
```

### Configuration
```bash
# Initialize configuration for mainnet
simple config init --network mainnet

# Show current configuration
simple config show

# Set custom RPC URL
simple --rpc-url https://your-rpc-endpoint.com wallet balance
```

### Program Operations
```bash
# Deploy a program
simple program deploy --program program.so --keypair program-keypair.json

# Call a program
simple program call --program <PROGRAM_ADDRESS> --data <BASE64_DATA> --accounts <ACCOUNT1> <ACCOUNT2>
```

### Real-time Subscriptions
```bash
# Subscribe to account changes
simple pubsub account --account <ACCOUNT_ADDRESS>

# Subscribe to program logs
simple pubsub logs --program <PROGRAM_ID>
```

## 🔧 Configuration

The tool supports multiple networks and can be configured via:

- Command line arguments (`--rpc-url`, `--network`)
- Environment variables (`SOLANA_RPC_URL`, `SOLANA_NETWORK`)
- Configuration files

### Supported Networks
- `mainnet` (default)
- `devnet`
- `testnet`
- `localnet`

### Environment Variables
```bash
export SOLANA_RPC_URL="https://api.mainnet-beta.solana.com"
export SOLANA_NETWORK="mainnet"
```

## 📁 Project Structure

```
src/
├── main.rs              # Main CLI entry point
├── error.rs             # Error handling
├── config.rs            # Configuration management
├── utils.rs             # Utility functions
└── commands/            # Command implementations
    ├── mod.rs
    ├── wallet.rs        # Wallet operations
    ├── token.rs         # Token operations
    ├── nft.rs          # NFT operations
    ├── bundler.rs      # Transaction bundling
    ├── config.rs       # Configuration commands
    ├── toolchain.rs    # Toolchain management
    ├── program.rs      # Program interactions
    └── pubsub.rs       # WebSocket subscriptions
```

## 🚧 Development Status

This is a **work-in-progress** implementation. Many features show placeholder messages with "[Implementation needed]" - these are areas where you can add the actual Solana blockchain interactions.

### Next Steps for Full Implementation

1. **Wallet Management**: Implement actual keypair loading/saving and transaction signing
2. **Token Operations**: Add SPL token program interactions
3. **NFT Operations**: Integrate with Metaplex for NFT operations
4. **Transaction Bundling**: Implement MEV bundle creation and submission
5. **WebSocket Subscriptions**: Add real WebSocket connections for real-time data
6. **Program Interactions**: Implement actual program deployment and calling

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Implement your changes
4. Add tests
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## ⚠️ Disclaimer

This tool is for educational and development purposes. Always test thoroughly on devnet before using on mainnet. Never share private keys or sensitive information.

## 🔗 Links

- [Solana Documentation](https://docs.solana.com/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Clap Documentation](https://docs.rs/clap/)
