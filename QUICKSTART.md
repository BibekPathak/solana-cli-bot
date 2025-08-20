# 🚀 Quick Start Guide

Get your Solana CLI toolkit up and running in minutes!

## Prerequisites

1. **Install Rust** (if not already installed):
   ```bash
   # Windows/Linux/macOS
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Or visit https://rustup.rs/
   ```

2. **Verify installation**:
   ```bash
   rustc --version
   cargo --version
   ```

## Build & Run

### Option 1: Quick Build (Windows)
```powershell
# Run the PowerShell build script
.\build.ps1
```

### Option 2: Quick Build (Unix/Linux/macOS)
```bash
# Make the script executable and run it
chmod +x build.sh
./build.sh
```

### Option 3: Manual Build
```bash
# Build the project
cargo build --release

# Run the CLI
./target/release/simple --help
```

## First Steps

1. **Initialize configuration**:
   ```bash
   simple config init --network devnet
   ```

2. **Create your first wallet**:
   ```bash
   simple wallet create --output my-wallet.json
   ```

3. **Check the help**:
   ```bash
   simple --help
   simple wallet --help
   simple token --help
   ```

## Example Workflow

```bash
# 1. Set up for devnet testing
simple config init --network devnet

# 2. Create a wallet
simple wallet create --output test-wallet.json

# 3. Check balance (will be 0 on devnet)
simple wallet balance --address <YOUR_WALLET_ADDRESS>

# 4. Get some devnet SOL from a faucet
# Visit: https://faucet.solana.com/

# 5. Check balance again
simple wallet balance --address <YOUR_WALLET_ADDRESS>

# 6. Try other commands
simple token balance --mint <TOKEN_MINT> --owner <YOUR_ADDRESS>
simple nft list --owner <YOUR_ADDRESS>
```

## Troubleshooting

### Common Issues

1. **"Rust not found"**
   - Install Rust from https://rustup.rs/
   - Restart your terminal after installation

2. **"Permission denied" (Unix/Linux)**
   - Make build script executable: `chmod +x build.sh`

3. **Build errors**
   - Update Rust: `rustup update`
   - Clean and rebuild: `cargo clean && cargo build`

4. **Network connection issues**
   - Check your internet connection
   - Try a different RPC endpoint: `simple --rpc-url <NEW_URL>`

### Getting Help

- Run `simple --help` for general help
- Run `simple <command> --help` for specific command help
- Check the full [README.md](README.md) for detailed documentation

## Next Steps

1. **Explore commands**: Try different subcommands to see what's available
2. **Read the docs**: Check the full README for detailed usage
3. **Test on devnet**: Always test on devnet before mainnet
4. **Contribute**: Add missing implementations or improve existing ones

Happy building! 🦀⚡
