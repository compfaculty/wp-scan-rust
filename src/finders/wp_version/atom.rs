use crate::error::Result;
use crate::finders::regex_patterns::{ATOM_GENERATOR_PATTERN, WP_VERSION_PATTERN};
use crate::models::WpVersion;
use crate::scanner::target::Target;

pub struct AtomFinder {
    target: Target,
}

impl AtomFinder {
    pub fn new(target: Target) -> Self {
        Self { target }
    }
    
    pub async fn find(&self) -> Result<Option<WpVersion>> {
        let atom_urls = vec![
            self.target.url("feed/atom/").to_string(),
            self.target.url("feed/").to_string(),
        ];
        
        for url in atom_urls {
            let response = self.target.http_client.fetch(&url).await?;
            
            // Check generator tag
            if let Some(captures) = ATOM_GENERATOR_PATTERN.captures(&response.body) {
                if let Some(version) = captures.get(1) {
                    return Ok(Some(WpVersion::new(
                        version.as_str().to_string(),
                        90,
                        "Atom Generator".to_string(),
                    )));
                }
            }
            
            // Check general pattern
            if let Some(captures) = WP_VERSION_PATTERN.captures(&response.body) {
                if let Some(version) = captures.get(1) {
                    return Ok(Some(WpVersion::new(
                        version.as_str().to_string(),
                        70,
                        "Atom Pattern".to_string(),
                    )));
                }
            }
        }
        
        Ok(None)
    }
}
