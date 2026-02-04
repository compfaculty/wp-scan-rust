.PHONY: build test clean run install help check fmt clippy doc

# Default target
help:
	@echo "WPScan Rust - Makefile"
	@echo ""
	@echo "Available targets:"
	@echo "  build      - Build the project in release mode"
	@echo "  test       - Run all tests"
	@echo "  check      - Check code without building"
	@echo "  fmt        - Format code with rustfmt"
	@echo "  clippy     - Run clippy linter"
	@echo "  doc        - Generate documentation"
	@echo "  clean      - Remove build artifacts"
	@echo "  install    - Install the binary to cargo bin"
	@echo "  run        - Run with example URL (requires --url)"
	@echo ""

# Build release binary
build:
	cargo build --release
	@echo ""
	@echo "Build complete! Binary location: target/release/wp-scan-rust$(if $(filter Windows_NT,$(OS)),.exe,)"

# Run tests
test:
	cargo test -- --nocapture

# Run tests with coverage (requires cargo-tarpaulin)
test-coverage:
	cargo tarpaulin --out Html --output-dir coverage

# Check code
check:
	cargo check

# Format code
fmt:
	cargo fmt

# Run clippy
clippy:
	cargo clippy -- -D warnings

# Generate documentation
doc:
	cargo doc --no-deps --open

# Clean build artifacts
clean:
	cargo clean

# Install binary
install:
	cargo install --path .

# Run with example (requires URL argument)
run:
	@if [ -z "$(URL)" ]; then \
		echo "Usage: make run URL=https://example.com"; \
		exit 1; \
	fi
	cargo run -- --url $(URL)

# Run with targets file
run-concurrent:
	@if [ -z "$(FILE)" ]; then \
		echo "Usage: make run-concurrent FILE=targets.txt"; \
		exit 1; \
	fi
	cargo run -- --targets-file $(FILE) --concurrency 10

# Update database
update-db:
	cargo run -- --update

# CI test (for GitHub Actions)
ci-test:
	cargo test --verbose
	cargo clippy -- -D warnings
	cargo fmt -- --check

# Build for multiple platforms (requires cross)
build-all:
	cross build --release --target x86_64-unknown-linux-gnu
	cross build --release --target x86_64-pc-windows-gnu
	cross build --release --target x86_64-apple-darwin
