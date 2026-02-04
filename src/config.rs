use crate::cli::Args;
use crate::error::{Result, WpscanError};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use dirs::home_dir;

#[derive(Debug, Clone)]
pub struct Config {
    pub api_token: Option<String>,
    pub update: Option<bool>,
    pub detection_mode: DetectionMode,
    pub format: OutputFormat,
    pub verbose: bool,
    pub user_agent: Option<String>,
    pub proxy: Option<String>,
    pub timeout: u64,
    pub force: bool,
    pub max_threads: usize,
    pub verify_ssl: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectionMode {
    Passive,
    Aggressive,
    Mixed,
}

impl DetectionMode {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "passive" => Ok(Self::Passive),
            "aggressive" => Ok(Self::Aggressive),
            "mixed" => Ok(Self::Mixed),
            _ => Err(WpscanError::Config(format!("Invalid detection mode: {}", s))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Cli,
    Json,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "cli" => Ok(Self::Cli),
            "json" => Ok(Self::Json),
            _ => Err(WpscanError::Config(format!("Invalid output format: {}", s))),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct ConfigFile {
    #[serde(rename = "cli_options")]
    cli_options: Option<ConfigOptions>,
}

#[derive(Debug, Deserialize, Serialize)]
struct ConfigOptions {
    #[serde(rename = "api_token")]
    api_token: Option<String>,
    #[serde(rename = "update")]
    update: Option<bool>,
    #[serde(rename = "detection_mode")]
    detection_mode: Option<String>,
    #[serde(rename = "format")]
    format: Option<String>,
    #[serde(rename = "verbose")]
    verbose: Option<bool>,
    #[serde(rename = "user_agent")]
    user_agent: Option<String>,
    #[serde(rename = "proxy")]
    proxy: Option<String>,
    #[serde(rename = "timeout")]
    timeout: Option<u64>,
    #[serde(rename = "force")]
    force: Option<bool>,
    #[serde(rename = "max_threads")]
    max_threads: Option<usize>,
    #[serde(rename = "verify_ssl")]
    verify_ssl: Option<bool>,
}

impl Config {
    pub fn from_args(args: &Args) -> Result<Self> {
        // Load config from files (home dir first, then current dir)
        let mut config = Self::default();
        
        // Try loading from ~/.wpscan/scan.json or scan.yml
        if let Some(home) = home_dir() {
            let scan_json = home.join(".wpscan").join("scan.json");
            let scan_yml = home.join(".wpscan").join("scan.yml");
            
            if scan_json.exists() {
                config.merge_from_file(&scan_json)?;
            } else if scan_yml.exists() {
                config.merge_from_file(&scan_yml)?;
            }
        }
        
        // Try loading from .wpscan/scan.json or scan.yml in current dir
        let pwd_json = PathBuf::from(".wpscan").join("scan.json");
        let pwd_yml = PathBuf::from(".wpscan").join("scan.yml");
        
        if pwd_json.exists() {
            config.merge_from_file(&pwd_json)?;
        } else if pwd_yml.exists() {
            config.merge_from_file(&pwd_yml)?;
        }
        
        // Override with CLI args
        if let Some(token) = &args.api_token {
            config.api_token = Some(token.clone());
        }
        
        if args.update {
            config.update = Some(true);
        }
        if args.no_update {
            config.update = Some(false);
        }
        
        if !args.detection_mode.is_empty() {
            config.detection_mode = DetectionMode::from_str(&args.detection_mode)?;
        }
        
        if !args.format.is_empty() {
            config.format = OutputFormat::from_str(&args.format)?;
        }
        
        config.verbose = args.verbose;
        
        if let Some(ua) = &args.user_agent {
            config.user_agent = Some(ua.clone());
        }
        
        if let Some(proxy) = &args.proxy {
            config.proxy = Some(proxy.clone());
        }
        
        config.timeout = args.timeout;
        config.force = args.force;
        config.max_threads = args.max_threads;
        config.verify_ssl = args.verify_ssl;

        // Load API token from environment if not set
        if config.api_token.is_none() {
            if let Ok(token) = std::env::var("WPSCAN_API_TOKEN") {
                config.api_token = Some(token);
            }
        }
        
        Ok(config)
    }
    
    fn merge_from_file(&mut self, path: &PathBuf) -> Result<()> {
        let content = std::fs::read_to_string(path)?;
        
        let config_file: ConfigFile = if path.extension().and_then(|s| s.to_str()) == Some("json") {
            serde_json::from_str(&content)?
        } else {
            serde_yaml::from_str(&content)?
        };
        
        if let Some(opts) = config_file.cli_options {
            if let Some(token) = opts.api_token {
                self.api_token = Some(token);
            }
            if let Some(update) = opts.update {
                self.update = Some(update);
            }
            if let Some(mode) = opts.detection_mode {
                self.detection_mode = DetectionMode::from_str(&mode)?;
            }
            if let Some(format) = opts.format {
                self.format = OutputFormat::from_str(&format)?;
            }
            if let Some(verbose) = opts.verbose {
                self.verbose = verbose;
            }
            if let Some(ua) = opts.user_agent {
                self.user_agent = Some(ua);
            }
            if let Some(proxy) = opts.proxy {
                self.proxy = Some(proxy);
            }
            if let Some(timeout) = opts.timeout {
                self.timeout = timeout;
            }
            if let Some(force) = opts.force {
                self.force = force;
            }
            if let Some(max_threads) = opts.max_threads {
                self.max_threads = max_threads;
            }
            if let Some(verify_ssl) = opts.verify_ssl {
                self.verify_ssl = verify_ssl;
            }
        }

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_token: None,
            update: None,
            detection_mode: DetectionMode::Mixed,
            format: OutputFormat::Cli,
            verbose: false,
            user_agent: None,
            proxy: None,
            timeout: 30,
            force: false,
            max_threads: 5,
            verify_ssl: false,
        }
    }
}
