use crate::db::ensure_db_directory;
use crate::error::{Result, WpscanError};
use crate::http::HttpClient;
use sha2::{Digest, Sha512};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const DB_BASE_URL: &str = "https://data.wpscan.org";
const REQUIRED_FILES: &[&str] = &[
    "metadata.json",
    "wp_fingerprints.json",
    "timthumbs-v3.txt",
    "config_backups.txt",
    "db_exports.txt",
    "dynamic_finders.yml",
    "LICENSE",
    "sponsor.txt",
];

pub struct DbUpdater {
    db_dir: PathBuf,
    http_client: HttpClient,
}

impl DbUpdater {
    pub fn new() -> Result<Self> {
        let db_dir = ensure_db_directory()?;
        Ok(Self {
            db_dir,
            http_client: HttpClient::new()?,
        })
    }
    
    #[allow(dead_code)]
    pub fn db_directory(&self) -> &PathBuf {
        &self.db_dir
    }
    
    pub fn last_update_file(&self) -> PathBuf {
        self.db_dir.join(".last_update")
    }
    
    pub fn last_update(&self) -> Result<Option<SystemTime>> {
        let update_file = self.last_update_file();
        if !update_file.exists() {
            return Ok(None);
        }
        
        let content = std::fs::read_to_string(&update_file)?;
        let timestamp: u64 = content.trim().parse()
            .map_err(|_| WpscanError::Database("Invalid timestamp in .last_update".to_string()))?;
        
        Ok(Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(timestamp)))
    }
    
    pub fn is_outdated(&self) -> Result<bool> {
        match self.last_update()? {
            None => Ok(true),
            Some(last_update) => {
                let five_days_ago = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs()
                    .saturating_sub(5 * 24 * 60 * 60);
                
                let last_update_secs = last_update
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                
                Ok(last_update_secs < five_days_ago)
            }
        }
    }
    
    pub fn missing_files(&self) -> Vec<String> {
        REQUIRED_FILES
            .iter()
            .filter_map(|file| {
                if !self.db_dir.join(file).exists() {
                    Some(file.to_string())
                } else {
                    None
                }
            })
            .collect()
    }
    
    pub fn local_file_path(&self, filename: &str) -> PathBuf {
        self.db_dir.join(filename)
    }
    
    pub fn remote_file_url(&self, filename: &str) -> String {
        format!("{}/{}", DB_BASE_URL, filename)
    }
    
    pub async fn remote_file_checksum(&self, filename: &str) -> Result<String> {
        let url = format!("{}.sha512", self.remote_file_url(filename));
        let response = self.http_client.fetch(&url).await?;
        
        if !response.is_success() {
            return Err(WpscanError::DatabaseUpdateFailed(
                format!("Failed to fetch checksum for {}", filename)
            ));
        }
        
        Ok(response.body.trim().to_string())
    }
    
    pub fn local_file_checksum(&self, filename: &str) -> Result<String> {
        let file_path = self.local_file_path(filename);
        let mut file = std::fs::File::open(&file_path)?;
        let mut hasher = Sha512::new();
        std::io::copy(&mut file, &mut hasher)?;
        let hash = hasher.finalize();
        Ok(format!("{:x}", hash))
    }
    
    pub async fn download_file(&self, filename: &str) -> Result<String> {
        let url = self.remote_file_url(filename);
        let response = self.http_client.fetch(&url).await?;
        
        if !response.is_success() {
            return Err(WpscanError::DatabaseUpdateFailed(
                format!("Failed to download {}", filename)
            ));
        }
        
        let file_path = self.local_file_path(filename);
        std::fs::write(&file_path, response.body.as_bytes())?;
        
        // Verify checksum
        let local_checksum = self.local_file_checksum(filename)?;
        Ok(local_checksum)
    }
    
    pub async fn update(&self) -> Result<Vec<String>> {
        let mut updated = Vec::new();
        
        for filename in REQUIRED_FILES {
            let remote_checksum = self.remote_file_checksum(filename).await?;
            
            // Check if file exists and matches checksum
            let needs_update = if self.local_file_path(filename).exists() {
                match self.local_file_checksum(filename) {
                    Ok(local_checksum) => local_checksum != remote_checksum,
                    Err(_) => true,
                }
            } else {
                true
            };
            
            if needs_update {
                // Create backup if file exists
                let file_path = self.local_file_path(filename);
                let backup_path = file_path.with_extension("back");
                if file_path.exists() {
                    std::fs::copy(&file_path, &backup_path)?;
                }
                
                // Download and verify
                let downloaded_checksum = self.download_file(filename).await?;
                
                if downloaded_checksum != remote_checksum {
                    // Restore backup if checksum mismatch
                    if backup_path.exists() {
                        std::fs::copy(&backup_path, &file_path)?;
                    }
                    return Err(WpscanError::ChecksumMismatch(filename.to_string()));
                }
                
                // Remove backup on success
                if backup_path.exists() {
                    let _ = std::fs::remove_file(&backup_path);
                }
                
                updated.push(filename.to_string());
            }
        }
        
        // Update last_update timestamp
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        std::fs::write(self.last_update_file(), timestamp.to_string())?;
        
        Ok(updated)
    }
}

impl Default for DbUpdater {
    fn default() -> Self {
        Self::new().expect("Failed to create database updater")
    }
}
