use crate::config::Config;
use crate::controllers;
use crate::db::updater::DbUpdater;
use crate::error::{Result, WpscanError};
use crate::scanner::target::Target;
use serde::Serialize;

pub struct Scanner {
    target: Target,
    config: Config,
    results: ScanResults,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct ScanResults {
    pub wp_version: Option<crate::models::WpVersion>,
    pub plugins: Vec<crate::models::Plugin>,
    pub themes: Vec<crate::models::Theme>,
    pub users: Vec<crate::models::User>,
}

impl ScanResults {
    /// True if at least one finding: WP version, plugins, themes, or users.
    pub fn has_useful_data(&self) -> bool {
        self.wp_version.is_some()
            || !self.plugins.is_empty()
            || !self.themes.is_empty()
            || !self.users.is_empty()
    }
}

impl Scanner {
    pub async fn new(url: String, config: Config) -> Result<Self> {
        let target = Target::new(url, &config)?;
        
        Ok(Self {
            target,
            config,
            results: ScanResults::default(),
        })
    }
    
    pub async fn run(&mut self) -> Result<()> {
        self.run_inner(true).await
    }

    /// Like run() but does not print results to stdout. Use for batch/targets-file mode.
    pub async fn run_quiet(&mut self) -> Result<()> {
        self.run_inner(false).await
    }

    async fn run_inner(&mut self, output_stdout: bool) -> Result<()> {
        // Update database if needed
        if self.should_update_db() {
            let updater = DbUpdater::new()?;
            updater.update().await?;
        }

        // Validate target
        self.validate_target().await?;

        // Run controllers
        self.run_controllers().await?;

        if output_stdout {
            self.output_results()?;
        }

        Ok(())
    }

    pub fn results(&self) -> &ScanResults {
        &self.results
    }

    pub fn target_url(&self) -> &str {
        self.target.url.as_str()
    }
    
    fn should_update_db(&self) -> bool {
        if let Some(update) = self.config.update {
            return update;
        }
        
        // Check if database is outdated
        if let Ok(updater) = DbUpdater::new() {
            if updater.missing_files().is_empty() {
                if let Ok(outdated) = updater.is_outdated() {
                    return outdated;
                }
            } else {
                return true;
            }
        }
        
        false
    }
    
    async fn validate_target(&mut self) -> Result<()> {
        // Check if WordPress.com hosted
        if self.target.is_wordpress_hosted() {
            return Err(WpscanError::WordPressHosted);
        }
        
        // Check if WordPress site
        if !self.config.force {
            let is_wp = self.target.detect_wordpress().await?;
            if !is_wp {
                return Err(WpscanError::NotWordPress(
                    "Target does not appear to be a WordPress site".to_string()
                ));
            }
        }
        
        Ok(())
    }
    
    async fn run_controllers(&mut self) -> Result<()> {
        // Core controller (already handled in validate_target)
        
        // WordPress version detection
        if let Ok(Some(version)) = controllers::wp_version::detect_version(&self.target, self.config.detection_mode).await {
            self.results.wp_version = Some(version);
        }
        
        // Enumeration (plugins, themes, users)
        let plugins = controllers::enumeration::enumerate_plugins(
            &self.target,
            self.config.detection_mode,
        ).await.unwrap_or_default();
        self.results.plugins = plugins;
        
        let themes = controllers::enumeration::enumerate_themes(
            &self.target,
            self.config.detection_mode,
        ).await.unwrap_or_default();
        self.results.themes = themes;
        
        let users = controllers::enumeration::enumerate_users(&self.target)
            .await.unwrap_or_default();
        self.results.users = users;
        
        Ok(())
    }
    
    fn output_results(&self) -> Result<()> {
        match self.config.format {
            crate::config::OutputFormat::Cli => self.output_cli(),
            crate::config::OutputFormat::Json => self.output_json(),
        }
    }
    
    fn output_cli(&self) -> Result<()> {
        println!("\n[+] WordPress Security Scan Results");
        println!("=====================================\n");
        
        if let Some(ref version) = self.results.wp_version {
            println!("[+] WordPress version: {} (found by: {})", 
                version.number, version.found_by);
        }
        
        if !self.results.plugins.is_empty() {
            println!("\n[+] Plugins found: {}", self.results.plugins.len());
            for plugin in &self.results.plugins {
                println!("  - {} ({})", plugin.slug, plugin.location);
            }
        }
        
        if !self.results.themes.is_empty() {
            println!("\n[+] Themes found: {}", self.results.themes.len());
            for theme in &self.results.themes {
                println!("  - {} ({})", theme.slug, theme.location);
            }
        }
        
        if !self.results.users.is_empty() {
            println!("\n[+] Users found: {}", self.results.users.len());
            for user in &self.results.users {
                println!("  - {} (ID: {})", user.login, user.id);
            }
        }
        
        Ok(())
    }
    
    fn output_json(&self) -> Result<()> {
        let json = serde_json::json!({
            "wp_version": self.results.wp_version,
            "plugins": self.results.plugins,
            "themes": self.results.themes,
            "users": self.results.users,
        });
        
        println!("{}", serde_json::to_string_pretty(&json)?);
        Ok(())
    }
}
