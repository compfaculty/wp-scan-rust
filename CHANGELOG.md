# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial Rust implementation of WPScan
- WordPress version detection (RSS, Atom, RDF, Readme, Unique Fingerprinting)
- Plugin enumeration (passive and aggressive modes)
- Theme enumeration (passive and aggressive modes)
- User enumeration via author ID brute-forcing
- Concurrent multi-target scanning from file
- Database management and automatic updates
- Configuration file support (JSON/YAML)
- CLI and JSON output formats
- Comprehensive test suite
- GitHub Actions CI/CD
- Documentation (ARCHITECTURE.md, CONTRIBUTING.md)

### Changed
- Converted from Ruby to Rust
- Async I/O using Tokio runtime
- Improved performance with concurrent scanning

## [0.1.0] - 2026-02-04

### Added
- Initial release
- Core scanning functionality
- Database integration
- Multi-target concurrent processing
