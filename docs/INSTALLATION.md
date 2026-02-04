# Installation Guide

## Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)
- Git (for cloning)

## Installing Rust

If you don't have Rust installed, install it using rustup:

### Linux/macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Windows

Download and run the installer from https://rustup.rs/

## Building from Source

1. Clone the repository:

```bash
git clone https://github.com/yourusername/wp-scan-rust.git
cd wp-scan-rust
```

2. Build the project:

```bash
cargo build --release
```

The binary will be at `target/release/wp-scan-rust` (or `.exe` on Windows).

## Installing with Cargo

```bash
cargo install --path .
```

This installs the binary to `~/.cargo/bin/wp-scan-rust` (or `%USERPROFILE%\.cargo\bin\wp-scan-rust.exe` on Windows).

## Using Make

If you have `make` installed:

```bash
make build    # Build release binary
make install  # Install to cargo bin
make test     # Run tests
```

## Docker (Future)

Docker images will be available once the project is stable:

```bash
docker pull wpscan/rust:latest
docker run wpscan/rust --url https://example.com
```

## Verification

After installation, verify it works:

```bash
wp-scan-rust --help
```

You should see the help output with all available options.

## Updating

To update from source:

```bash
git pull
cargo build --release
```

Or if installed via cargo:

```bash
cargo install --force --path .
```
