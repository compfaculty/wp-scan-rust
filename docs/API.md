# API Documentation

## HTTP Client

### HttpClient

Main HTTP client for making requests.

```rust
use wp_scan_rust::http::HttpClient;

let client = HttpClient::new()?;
let response = client.fetch("https://example.com").await?;
```

#### Methods

- `new() -> Result<Self>`: Create new HTTP client
- `fetch(url: &str) -> Result<Response>`: Fetch URL and return response
- `fetch_head(url: &str) -> Result<Response>`: Fetch HEAD request

## Scanner

### Target

Represents a WordPress target.

```rust
use wp_scan_rust::scanner::Target;

let target = Target::new("https://example.com".to_string())?;
let is_wp = target.detect_wordpress().await?;
```

#### Methods

- `new(url: String) -> Result<Self>`: Create new target
- `detect_wordpress() -> Result<bool>`: Detect if target is WordPress
- `is_wordpress_hosted() -> bool`: Check if WordPress.com hosted
- `url(path: &str) -> Url`: Join path to base URL

### Scanner

Main scanner orchestrator.

```rust
use wp_scan_rust::scanner::Scanner;
use wp_scan_rust::config::Config;

let config = Config::default();
let mut scanner = Scanner::new("https://example.com".to_string(), config).await?;
scanner.run().await?;
```

## Finders

### WordPress Version Detection

```rust
use wp_scan_rust::finders::wp_version;
use wp_scan_rust::config::DetectionMode;

let version = wp_version::detect_wp_version(&target, DetectionMode::Mixed).await?;
```

### Plugin Enumeration

```rust
use wp_scan_rust::finders::plugins;

let plugins = plugins::enumerate_plugins(&target, DetectionMode::Mixed, &plugin_slugs).await?;
```

### Theme Enumeration

```rust
use wp_scan_rust::finders::themes;

let themes = themes::enumerate_themes(&target, DetectionMode::Mixed, &theme_slugs).await?;
```

## Models

### WpVersion

```rust
use wp_scan_rust::models::WpVersion;

let version = WpVersion::new("5.0".to_string(), 90, "RSS".to_string());
assert!(version.is_vulnerable());
```

### Plugin

```rust
use wp_scan_rust::models::Plugin;

let plugin = Plugin::new(
    "akismet".to_string(),
    "/wp-content/plugins/akismet/".to_string(),
    "Passive".to_string(),
);
```

### Theme

```rust
use wp_scan_rust::models::Theme;

let theme = Theme::new(
    "twentytwenty".to_string(),
    "/wp-content/themes/twentytwenty/".to_string(),
    "Passive".to_string(),
);
```

### User

```rust
use wp_scan_rust::models::User;

let user = User::new(1, "admin".to_string(), "Author ID".to_string());
```

## Database

### DbUpdater

```rust
use wp_scan_rust::db::updater::DbUpdater;

let updater = DbUpdater::new()?;
let updated = updater.update().await?;
```

### PluginMetadata

```rust
use wp_scan_rust::db::plugins::PluginMetadata;

let metadata = PluginMetadata::load()?;
let popular = metadata.popular_slugs();
```

## Error Handling

All functions return `Result<T>` where errors are `WpscanError`:

```rust
use wp_scan_rust::error::{Result, WpscanError};

fn example() -> Result<()> {
    // ...
    Ok(())
}
```
