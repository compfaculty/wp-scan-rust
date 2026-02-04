# Testing Guide

## Running Tests

### All Tests

```bash
cargo test
```

### Specific Test Suite

```bash
cargo test --test integration_test
cargo test --test http_test
cargo test --test db_test
cargo test --test models_test
cargo test --test finders_test
```

### With Output

```bash
cargo test -- --nocapture
```

### Single Test

```bash
cargo test test_name
```

## Test Coverage

### Using cargo-tarpaulin

Install cargo-tarpaulin:

```bash
cargo install cargo-tarpaulin
```

Run coverage:

```bash
cargo tarpaulin --out Html
```

Coverage report will be in `tarpaulin-report.html`.

### Using Make

```bash
make test-coverage
```

## Test Structure

### Unit Tests

Unit tests are in the same file as the code they test, in a `#[cfg(test)]` module.

Example:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_example() {
        assert_eq!(2 + 2, 4);
    }
}
```

### Integration Tests

Integration tests are in the `tests/` directory:

- `integration_test.rs`: Target and scanner integration tests
- `http_test.rs`: HTTP client tests
- `db_test.rs`: Database tests
- `models_test.rs`: Model tests
- `finders_test.rs`: Finder tests

## Writing Tests

### Async Tests

Use `#[tokio::test]` for async tests:

```rust
#[tokio::test]
async fn test_async_function() {
    let result = async_function().await;
    assert!(result.is_ok());
}
```

### Mocking HTTP Requests

For testing HTTP-dependent code, use `wiremock`:

```rust
use wiremock::{MockServer, Mock, ResponseTemplate};
use wiremock::matchers::method;

#[tokio::test]
async fn test_http_request() {
    let mock_server = MockServer::start().await;
    
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&mock_server)
        .await;
    
    // Test code using mock_server.uri()
}
```

## Continuous Integration

Tests run automatically on:
- Push to main/develop branches
- Pull requests
- Via GitHub Actions

See `.github/workflows/ci.yml` for CI configuration.
