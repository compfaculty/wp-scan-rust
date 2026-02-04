use thiserror::Error;

#[derive(Error, Debug)]
pub enum WpscanError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("Invalid URL: {0}")]
    InvalidUrl(#[from] url::ParseError),
    
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Database file not found: {0}")]
    DatabaseFileNotFound(String),
    
    #[error("Database update failed: {0}")]
    DatabaseUpdateFailed(String),
    
    #[error("Checksum mismatch for {0}")]
    ChecksumMismatch(String),
    
    #[error("Not a WordPress site: {0}")]
    NotWordPress(String),
    
    #[error("WordPress.com hosted site")]
    WordPressHosted,
    
    #[error("Target not available: {0}")]
    #[allow(dead_code)]
    TargetNotAvailable(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Finder error: {0}")]
    #[allow(dead_code)]
    Finder(String),
}

pub type Result<T> = std::result::Result<T, WpscanError>;
