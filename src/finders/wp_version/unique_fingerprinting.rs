use crate::db::fingerprints::Fingerprints;
use crate::error::Result;
use crate::models::WpVersion;
use crate::scanner::target::Target;
use regex::Regex;

pub struct UniqueFingerprintingFinder {
    target: Target,
}

impl UniqueFingerprintingFinder {
    pub fn new(target: Target) -> Self {
        Self { target }
    }
    
    pub async fn find(&self) -> Result<Option<WpVersion>> {
        // Load fingerprints from database
        let fingerprints = match Fingerprints::load() {
            Ok(fp) => fp,
            Err(_) => return Ok(None), // Database not available
        };
        
        let wp_fingerprints = fingerprints.get_wordpress_fingerprints();
        
        // Check homepage and common files
        let urls_to_check = vec![
            self.target.url("").to_string(),
            self.target.url("wp-includes/").to_string(),
            self.target.url("wp-admin/").to_string(),
        ];
        
        for url in urls_to_check {
            let response = match self.target.http_client.fetch(&url).await {
                Ok(r) => r,
                Err(_) => continue,
            };
            
            // Check each fingerprint pattern
            for (version, patterns) in wp_fingerprints {
                for pattern in patterns {
                    if let Ok(re) = Regex::new(&pattern.pattern) {
                        if re.is_match(&response.body) {
                            return Ok(Some(WpVersion::new(
                                version.clone(),
                                pattern.confidence,
                                "Unique Fingerprinting".to_string(),
                            )));
                        }
                    }
                }
            }
        }
        
        Ok(None)
    }
}
