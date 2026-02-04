use crate::error::Result;
use crate::finders::regex_patterns::{RSS_COMMENT_PATTERN, RSS_GENERATOR_PATTERN, WP_VERSION_PATTERN};
use crate::models::WpVersion;
use crate::scanner::target::Target;

pub struct RssFinder {
    target: Target,
}

impl RssFinder {
    pub fn new(target: Target) -> Self {
        Self { target }
    }
    
    async fn check_rss_url(&self, url: &str) -> Result<Option<WpVersion>> {
        let response = self.target.http_client.fetch(url).await?;
        
        // Check generator tag
        if let Some(captures) = RSS_GENERATOR_PATTERN.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    90,
                    "RSS Generator".to_string(),
                )));
            }
        }
        
        // Check comments
        if let Some(captures) = RSS_COMMENT_PATTERN.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    90,
                    "RSS Comment".to_string(),
                )));
            }
        }
        
        // Check general WordPress version pattern
        if let Some(captures) = WP_VERSION_PATTERN.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    70,
                    "RSS Pattern".to_string(),
                )));
            }
        }
        
        Ok(None)
    }
    
    pub async fn find_async(&self) -> Result<Option<WpVersion>> {
        let rss_urls = vec![
            self.target.url("feed/").to_string(),
            self.target.url("comments/feed/").to_string(),
            self.target.url("feed/rss/").to_string(),
            self.target.url("feed/rss2/").to_string(),
        ];
        
        for url in rss_urls {
            if let Ok(Some(version)) = self.check_rss_url(&url).await {
                return Ok(Some(version));
            }
        }
        
        Ok(None)
    }
}
