use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(name = "wpscan")]
#[command(about = "WordPress Security Scanner", long_about = None)]
pub struct Args {
    /// The URL of the WordPress site to scan
    #[arg(long, value_name = "URL")]
    pub url: Option<String>,
    
    /// File containing target URLs (one per line) for concurrent scanning
    #[arg(long = "targets-file", value_name = "FILE")]
    pub targets_file: Option<PathBuf>,
    
    /// Number of concurrent scans when using --targets-file
    #[arg(long, default_value = "10")]
    pub concurrency: usize,
    
    /// API token for WPScan vulnerability database
    #[arg(long = "api-token", value_name = "TOKEN")]
    pub api_token: Option<String>,
    
    /// Update the database before scanning
    #[arg(long)]
    pub update: bool,
    
    /// Do not update the database
    #[arg(long = "no-update")]
    pub no_update: bool,
    
    /// Detection mode: passive, aggressive, or mixed
    #[arg(long = "detection-mode", value_name = "MODE", default_value = "mixed")]
    pub detection_mode: String,
    
    /// Output format: cli or json
    #[arg(long = "format", value_name = "FORMAT", default_value = "cli")]
    pub format: String,
    
    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,
    
    /// Enumerate plugins
    #[arg(long = "enumerate", value_name = "OPTIONS")]
    pub enumerate: Option<String>,
    
    /// User agent string
    #[arg(long = "user-agent", value_name = "UA")]
    pub user_agent: Option<String>,
    
    /// Proxy URL (http://, https://, socks5://)
    #[arg(long, value_name = "URL")]
    pub proxy: Option<String>,
    
    /// Request timeout in seconds
    #[arg(long, default_value = "30")]
    pub timeout: u64,
    
    /// Force scan even if target doesn't appear to be WordPress
    #[arg(long)]
    pub force: bool,
    
    /// Maximum threads for enumeration
    #[arg(long = "max-threads", default_value = "5")]
    pub max_threads: usize,

    /// Verify SSL certificates (default: do not verify, for IP/self-signed targets)
    #[arg(long = "verify-ssl")]
    pub verify_ssl: bool,
}
