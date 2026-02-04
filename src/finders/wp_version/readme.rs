use crate::error::Result;
use crate::models::WpVersion;
use crate::scanner::target::Target;
use regex::Regex;

pub struct ReadmeFinder {
    target: Target,
}

impl ReadmeFinder {
    pub fn new(target: Target) -> Self {
        Self { target }
    }
    
    pub async fn find(&self) -> Result<Option<WpVersion>> {
        let readme_url = self.target.url("readme.html").to_string();
        let response = self.target.http_client.fetch(&readme_url).await?;
        
        // Look for "Version X.X.X" in h1#logo
        let version_regex = Regex::new(r"(?i)version\s+([\d.]+)").unwrap();
        
        if let Some(captures) = version_regex.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                let version_str = version.as_str().to_string();
                
                // Since WP 4.7, Readme only contains major version
                let confidence = if version_str >= "4.7".to_string() {
                    10
                } else {
                    90
                };
                
                return Ok(Some(WpVersion::new(
                    version_str,
                    confidence,
                    "Readme (Aggressive Detection)".to_string(),
                )));
            }
        }
        
        Ok(None)
    }
}
