# WPScan Rust

A WordPress security scanner written in Rust, converted from the original Ruby WPScan application.

## Features

- **WordPress Version Detection**: Multiple detection methods (RSS, Atom, RDF, Readme, Unique Fingerprinting)
- **Plugin Enumeration**: Passive and aggressive detection modes
- **Theme Enumeration**: Passive and aggressive detection modes  
- **User Enumeration**: Author ID brute-forcing
- **Concurrent Scanning**: Process multiple targets simultaneously from a file
- **Database Management**: Automatic updates from wpscan.org vulnerability database
- **Multiple Output Formats**: CLI text and JSON output

## Installation

```bash
cargo build --release
```

The binary will be located at `target/release/wp-scan-rust` (or `target/release/wp-scan-rust.exe` on Windows).

## Usage

### Single Target Scan

```bash
wp-scan-rust --url https://example.com
```

### Concurrent Multi-Target Scanning

Create a file `targets.txt` with one URL per line:

```
https://example1.com
https://example2.com
http://example3.com
```

Then run:

```bash
wp-scan-rust --targets-file targets.txt --concurrency 10
```

### Options

- `--url URL`: Single target URL to scan
- `--targets-file FILE`: File containing target URLs (one per line) for concurrent scanning
- `--concurrency N`: Number of concurrent scans (default: 10)
- `--api-token TOKEN`: WPScan API token for vulnerability data
- `--update`: Update the database before scanning
- `--no-update`: Do not update the database
- `--detection-mode MODE`: Detection mode: passive, aggressive, or mixed (default: mixed)
- `--format FORMAT`: Output format: cli or json (default: cli)
- `--verbose`: Verbose output
- `--force`: Force scan even if target doesn't appear to be WordPress
- `--timeout SECONDS`: Request timeout in seconds (default: 30)

### Configuration Files

WPScan Rust supports configuration files in JSON or YAML format. Configuration files are checked in this order:

1. `~/.wpscan/scan.json` or `~/.wpscan/scan.yml`
2. `.wpscan/scan.json` or `.wpscan/scan.yml` in current directory

Example `~/.wpscan/scan.yml`:

```yaml
cli_options:
  api_token: "your-api-token-here"
  verbose: true
  detection_mode: "mixed"
```

### Environment Variables

- `WPSCAN_API_TOKEN`: API token for WPScan vulnerability database (if not set in config file or CLI)

## Database

The vulnerability database is stored in `~/.wpscan/db/` and is automatically downloaded from `https://data.wpscan.org/` on first run or when outdated.

Database files include:
- `wp_fingerprints.json`: WordPress version fingerprints
- `metadata.json`: Plugin and theme metadata
- `dynamic_finders.yml`: Dynamic finder configurations
- Other supporting files

## Architecture

The application is structured as follows:

- **HTTP Client** (`src/http/`): Async HTTP client using reqwest
- **Database** (`src/db/`): Database management and loading
- **Scanner** (`src/scanner/`): Target representation and scanner orchestration
- **Controllers** (`src/controllers/`): High-level scanning logic
- **Finders** (`src/finders/`): Low-level detection implementations
- **Models** (`src/models/`): Data structures for WordPress entities
- **Concurrent** (`src/concurrent/`): Multi-target concurrent processing

## Development

### Building

```bash
make build
# or
cargo build --release
```

### Testing

```bash
make test
# or
cargo test
```

### Running

```bash
make run URL=https://example.com
# or
cargo run -- --url https://example.com
```

### Code Quality

```bash
make fmt      # Format code
make clippy   # Run linter
make check    # Check without building
```

See `make help` for all available targets.

## License

Dual License - See LICENSE file for details.

## Credits

Based on the original [WPScan](https://github.com/wpscanteam/wpscan) Ruby implementation by the WPScan Team.
