#![allow(dead_code)]

use crate::db::db_directory;
use crate::error::{Result, WpscanError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicFinderConfig {
    pub wordpress: Option<HashMap<String, Vec<FinderRule>>>,
    pub plugins: Option<HashMap<String, Vec<FinderRule>>>,
    pub themes: Option<HashMap<String, Vec<FinderRule>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinderRule {
    pub path: Option<String>,
    pub pattern: Option<String>,
    pub confidence: Option<u8>,
}

impl DynamicFinderConfig {
    pub fn load() -> Result<Self> {
        let db_dir = db_directory()?;
        let file_path = db_dir.join("dynamic_finders.yml");
        
        if !file_path.exists() {
            return Err(WpscanError::DatabaseFileNotFound(
                "dynamic_finders.yml".to_string()
            ));
        }
        
        let content = std::fs::read_to_string(&file_path)?;
        let config: DynamicFinderConfig = serde_yaml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn get_wordpress_finders(&self) -> Option<&HashMap<String, Vec<FinderRule>>> {
        self.wordpress.as_ref()
    }
    
    pub fn get_plugin_finders(&self, slug: &str) -> Option<&Vec<FinderRule>> {
        self.plugins.as_ref()?.get(slug)
    }
    
    pub fn get_theme_finders(&self, slug: &str) -> Option<&Vec<FinderRule>> {
        self.themes.as_ref()?.get(slug)
    }
}
