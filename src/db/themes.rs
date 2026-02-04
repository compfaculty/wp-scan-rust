use crate::db::db_directory;
use crate::error::{Result, WpscanError};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeMetadata {
    pub popular: Vec<String>,
    pub vulnerable: Vec<String>,
    pub all: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub themes: Option<ThemeMetadata>,
}

impl ThemeMetadata {
    pub fn load() -> Result<Self> {
        let db_dir = db_directory()?;
        let file_path = db_dir.join("metadata.json");
        
        if !file_path.exists() {
            return Err(WpscanError::DatabaseFileNotFound(
                "metadata.json".to_string()
            ));
        }
        
        let content = std::fs::read_to_string(&file_path)?;
        let metadata: Metadata = serde_json::from_str(&content)?;
        
        metadata.themes.ok_or_else(|| {
            WpscanError::Database("Theme metadata not found in metadata.json".to_string())
        })
    }
    
    pub fn popular_slugs(&self) -> &[String] {
        &self.popular
    }
    
    #[allow(dead_code)]
    pub fn vulnerable_slugs(&self) -> &[String] {
        &self.vulnerable
    }
    
    #[allow(dead_code)]
    pub fn all_slugs(&self) -> &[String] {
        &self.all
    }
}
