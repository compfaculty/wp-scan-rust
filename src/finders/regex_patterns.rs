use once_cell::sync::Lazy;
use regex::Regex;

// WordPress version detection patterns
// Shared across RSS, Atom, and RDF finders
pub static WP_VERSION_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)wordpress[/\s]+([\d.]+)").expect("Invalid WP_VERSION_PATTERN regex")
});

// RSS-specific generator pattern
pub static RSS_GENERATOR_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)generator=["']wordpress/([^"']+)["']"#).expect("Invalid RSS_GENERATOR_PATTERN regex")
});

// RSS comment pattern
pub static RSS_COMMENT_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)<!--.*wordpress.*?v=([\d.]+).*?-->").expect("Invalid RSS_COMMENT_PATTERN regex")
});

// Atom-specific generator pattern
pub static ATOM_GENERATOR_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<generator[^>]*>.*?wordpress[/\s]+([\d.]+)"#).expect("Invalid ATOM_GENERATOR_PATTERN regex")
});

// RDF-specific generator pattern
pub static RDF_GENERATOR_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?i)<admin:generatorAgent[^>]*>.*?wordpress[/\s]+([\d.]+)"#).expect("Invalid RDF_GENERATOR_PATTERN regex")
});

// Readme version pattern
pub static README_VERSION_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)version\s+([\d.]+)").expect("Invalid README_VERSION_PATTERN regex")
});

// Plugin path pattern for passive detection
pub static PLUGIN_PATH_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"/wp-content/plugins/([^/"']+)/"#).expect("Invalid PLUGIN_PATH_PATTERN regex")
});

// Theme path pattern for passive detection
pub static THEME_PATH_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"/wp-content/themes/([^/"']+)/"#).expect("Invalid THEME_PATH_PATTERN regex")
});
