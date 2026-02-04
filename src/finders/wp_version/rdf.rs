use crate::error::Result;
use crate::finders::regex_patterns::{RDF_GENERATOR_PATTERN, WP_VERSION_PATTERN};
use crate::models::WpVersion;
use crate::scanner::target::Target;

pub struct RdfFinder {
    target: Target,
}

impl RdfFinder {
    pub fn new(target: Target) -> Self {
        Self { target }
    }
    
    pub async fn find(&self) -> Result<Option<WpVersion>> {
        let rdf_url = self.target.url("feed/rdf/").to_string();
        let response = self.target.http_client.fetch(&rdf_url).await?;
        
        // Check generator tag
        if let Some(captures) = RDF_GENERATOR_PATTERN.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    90,
                    "RDF Generator".to_string(),
                )));
            }
        }
        
        // Check general pattern
        if let Some(captures) = WP_VERSION_PATTERN.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    70,
                    "RDF Pattern".to_string(),
                )));
            }
        }
        
        Ok(None)
    }
}
