#!/bin/bash

# Simple - Solana CLI Toolkit Build Script
# Bash script for building the project on Unix/Linux/macOS

echo "⚡ Building Simple - Solana CLI Toolkit"

# Check if Rust is installed
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    echo "✅ Rust found: $RUST_VERSION"
else
    echo "❌ Rust not found. Please install Rust from https://rustup.rs/"
    exit 1
fi

# Check if Cargo is available
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    echo "✅ Cargo found: $CARGO_VERSION"
else
    echo "❌ Cargo not found. Please install Rust and Cargo."
    exit 1
fi

# Clean previous builds
echo "🧹 Cleaning previous builds..."
cargo clean

# Build the project
echo "🔨 Building project..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📦 Binary location: target/release/simple"
    
    # Show help to verify the build
    echo "📖 Testing CLI help..."
    ./target/release/simple --help
    
else
    echo "❌ Build failed!"
    exit 1
fi

echo "🎉 Build complete! You can now run: ./target/release/simple --help"
