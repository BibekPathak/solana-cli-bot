# Simple - Solana CLI Toolkit Build Script
# PowerShell script for building the project on Windows

Write-Host "⚡ Building Simple - Solana CLI Toolkit" -ForegroundColor Green

# Check if Rust is installed
try {
    $rustVersion = rustc --version
    Write-Host "✅ Rust found: $rustVersion" -ForegroundColor Green
} catch {
    Write-Host "❌ Rust not found. Please install Rust from https://rustup.rs/" -ForegroundColor Red
    exit 1
}

# Check if Cargo is available
try {
    $cargoVersion = cargo --version
    Write-Host "✅ Cargo found: $cargoVersion" -ForegroundColor Green
} catch {
    Write-Host "❌ Cargo not found. Please install Rust and Cargo." -ForegroundColor Red
    exit 1
}

# Clean previous builds
Write-Host "🧹 Cleaning previous builds..." -ForegroundColor Yellow
cargo clean

# Build the project
Write-Host "🔨 Building project..." -ForegroundColor Yellow
cargo build --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build successful!" -ForegroundColor Green
    Write-Host "📦 Binary location: target/release/simple.exe" -ForegroundColor Cyan
    
    # Show help to verify the build
    Write-Host "📖 Testing CLI help..." -ForegroundColor Yellow
    ./target/release/simple.exe --help
    
} else {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}

Write-Host "🎉 Build complete! You can now run: ./target/release/simple.exe --help" -ForegroundColor Green
