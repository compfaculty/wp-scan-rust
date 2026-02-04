use crate::db::db_directory;
use crate::error::{Result, WpscanError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fingerprint {
    pub pattern: String,
    pub version: String,
    pub confidence: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fingerprints {
    pub wordpress: HashMap<String, Vec<Fingerprint>>,
}

impl Fingerprints {
    pub fn load() -> Result<Self> {
        let db_dir = db_directory()?;
        let file_path = db_dir.join("wp_fingerprints.json");
        
        if !file_path.exists() {
            return Err(WpscanError::DatabaseFileNotFound(
                "wp_fingerprints.json".to_string()
            ));
        }
        
        let content = std::fs::read_to_string(&file_path)?;
        let fingerprints: Fingerprints = serde_json::from_str(&content)?;
        Ok(fingerprints)
    }
    
    pub fn get_wordpress_fingerprints(&self) -> &HashMap<String, Vec<Fingerprint>> {
        &self.wordpress
    }
}
