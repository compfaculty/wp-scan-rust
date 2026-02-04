# Architecture

## Overview

WPScan Rust is a WordPress security scanner written in Rust, converted from the original Ruby implementation. It uses async I/O with Tokio for efficient concurrent scanning.

## Core Components

### HTTP Client (`src/http/`)

The HTTP client layer provides async HTTP requests using `reqwest`:

- **HttpClient**: Main HTTP client wrapper with cookie support, timeouts, and retry logic
- **Response**: Response wrapper with status codes, headers, and body parsing

### Database Layer (`src/db/`)

Manages the local vulnerability database:

- **Updater**: Downloads and updates database files from `https://data.wpscan.org/`
- **Fingerprints**: Loads WordPress version fingerprints from JSON
- **Plugins/Themes**: Loads plugin and theme metadata
- **Dynamic Finders**: Loads dynamic finder configurations from YAML

Database location: `~/.wpscan/db/`

### Scanner (`src/scanner/`)

Core scanning orchestration:

- **Target**: Represents a WordPress target URL with detection capabilities
- **Scanner**: Orchestrates controllers and aggregates results

### Controllers (`src/controllers/`)

High-level scanning logic organized by functionality:

- **Core**: Database updates, target validation, WordPress detection
- **WpVersion**: WordPress version detection coordination
- **Enumeration**: Plugin, theme, and user enumeration
- **MainTheme**: Main theme detection
- **VulnApi**: Vulnerability API integration
- **InterestingFindings**: Various security findings

### Finders (`src/finders/`)

Low-level detection implementations:

- **wp_version/**: RSS, Atom, RDF, Readme, Unique Fingerprinting
- **plugins/**: Passive and aggressive plugin detection
- **themes/**: Passive and aggressive theme detection
- **users/**: User enumeration via author ID brute-forcing

### Models (`src/models/`)

Data structures:

- **WpVersion**: WordPress version with confidence and vulnerabilities
- **Plugin**: Plugin information with location and vulnerabilities
- **Theme**: Theme information with location and vulnerabilities
- **User**: User information with ID and login
- **Vulnerability**: CVE information

### Concurrent Processing (`src/concurrent/`)

Multi-target scanning:

- **reader**: Reads target URLs from file
- **scanner**: Concurrent scanner using Tokio's `buffer_unordered`

## Data Flow

```
CLI Args → Config → Scanner → Controllers → Finders → HTTP Client → Results
```

1. CLI arguments parsed and merged with config files
2. Scanner initialized with target URL
3. Controllers run sequentially:
   - Core: Validate target and update database
   - WpVersion: Detect WordPress version
   - Enumeration: Find plugins, themes, users
4. Finders perform actual detection (HTTP requests, pattern matching)
5. Results aggregated and output (CLI or JSON)

## Concurrency Model

For single targets: Sequential controller execution with async I/O

For multiple targets: Tokio `buffer_unordered` with configurable concurrency limit

## Error Handling

- **WpscanError**: Domain-specific error types using `thiserror`
- **Result<T>**: Alias for `Result<T, WpscanError>`
- Application-level errors use `anyhow::Result`

## Configuration

Configuration files checked in order:
1. `~/.wpscan/scan.json` or `scan.yml`
2. `.wpscan/scan.json` or `scan.yml` (current directory)
3. CLI arguments (override config files)
4. Environment variables (`WPSCAN_API_TOKEN`)

## Database Format

Database files downloaded from `https://data.wpscan.org/`:

- `wp_fingerprints.json`: WordPress version fingerprints
- `metadata.json`: Plugin/theme metadata (popular, vulnerable, all lists)
- `dynamic_finders.yml`: Dynamic finder configurations
- Checksums verified via `.sha512` files
