# Contributing to WPScan Rust

Thank you for your interest in contributing to WPScan Rust!

## Development Setup

1. Clone the repository:
```bash
git clone https://github.com/yourusername/wp-scan-rust.git
cd wp-scan-rust
```

2. Install Rust (if not already installed):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

3. Build the project:
```bash
make build
# or
cargo build --release
```

4. Run tests:
```bash
make test
# or
cargo test
```

## Code Style

- Follow Rust standard formatting: `cargo fmt`
- Run clippy: `cargo clippy -- -D warnings`
- Use meaningful variable and function names
- Add comments for complex logic
- Write tests for new features

## Testing

- Unit tests: Place in same file with `#[cfg(test)]` module
- Integration tests: Place in `tests/` directory
- Run all tests: `cargo test`
- Run with output: `cargo test -- --nocapture`

## Adding New Features

1. Create a feature branch from `main`
2. Implement the feature with tests
3. Update documentation if needed
4. Ensure all tests pass and code compiles
5. Submit a pull request

## Pull Request Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Code Review

- All PRs require at least one approval
- Address review comments promptly
- Keep PRs focused and reasonably sized
- Update CHANGELOG.md for user-facing changes

## Reporting Issues

When reporting issues, please include:

- WPScan Rust version
- Rust version (`rustc --version`)
- Operating system
- Steps to reproduce
- Expected vs actual behavior
- Relevant error messages or logs

## Questions?

Feel free to open an issue for questions or discussions.
