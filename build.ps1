$ErrorActionPreference = "Stop"

Write-Host "Building Aquila Core (Rust)..." -ForegroundColor Cyan
cd aquila-core
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Error "Rust build failed."
}
cd ..

Write-Host "Rust build complete." -ForegroundColor Green

Write-Host "Building Aquila Swift Package..." -ForegroundColor Cyan
cd aquila-swift
# Note: This requires Swift to be installed and in the PATH
swift build
if ($LASTEXITCODE -ne 0) {
    Write-Error "Swift build failed. Ensure Swift is installed and configured."
}
cd ..

Write-Host "Aquila Build Complete." -ForegroundColor Green
