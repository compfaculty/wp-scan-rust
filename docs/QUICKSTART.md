# Quick Start Guide

Get up and running with WPScan Rust in minutes!

## Installation

### From Source

```bash
git clone https://github.com/yourusername/wp-scan-rust.git
cd wp-scan-rust
cargo build --release
```

Binary will be at `target/release/wp-scan-rust` (or `.exe` on Windows).

### Using Make

```bash
make build
make install  # Optional: install to ~/.cargo/bin
```

## First Scan

### Single Target

```bash
./target/release/wp-scan-rust --url https://example.com
```

### Update Database First

```bash
./target/release/wp-scan-rust --update
```

### Scan with Verbose Output

```bash
./target/release/wp-scan-rust --url https://example.com --verbose
```

### JSON Output

```bash
./target/release/wp-scan-rust --url https://example.com --format json
```

## Concurrent Multi-Target Scanning

1. Create a file `targets.txt`:

```
https://site1.com
https://site2.com
http://site3.com
```

2. Run concurrent scan:

```bash
./target/release/wp-scan-rust --targets-file targets.txt --concurrency 10
```

## Configuration

### API Token Setup

Create `~/.wpscan/scan.yml`:

```yaml
cli_options:
  api_token: "your-api-token-here"
```

Or use environment variable:

```bash
export WPSCAN_API_TOKEN="your-token"
```

### Detection Modes

- **Passive**: Only checks visible content (faster, less intrusive)
- **Aggressive**: Checks known paths (slower, more thorough)
- **Mixed**: Combines both (default, balanced)

```bash
./target/release/wp-scan-rust --url https://example.com --detection-mode aggressive
```

## Common Use Cases

### WordPress Version Detection Only

```bash
./target/release/wp-scan-rust --url https://example.com --detection-mode passive
```

### Full Enumeration

```bash
./target/release/wp-scan-rust --url https://example.com --verbose
```

### Stealth Mode (Passive Only)

```bash
./target/release/wp-scan-rust --url https://example.com --detection-mode passive
```

## Troubleshooting

### Database Not Found

Update the database:

```bash
./target/release/wp-scan-rust --update
```

### Target Not WordPress

Force scan anyway:

```bash
./target/release/wp-scan-rust --url https://example.com --force
```

### Connection Timeout

Increase timeout:

```bash
./target/release/wp-scan-rust --url https://example.com --timeout 60
```

## Next Steps

- Read [ARCHITECTURE.md](ARCHITECTURE.md) for system design
- Check [API.md](API.md) for programmatic usage
- See [CONTRIBUTING.md](CONTRIBUTING.md) to contribute
