use crate::error::Result;
use crate::models::WpVersion;
use crate::scanner::target::Target;
use regex::Regex;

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
        
        let wp_version_regex = Regex::new(r"(?i)wordpress[/\s]+([\d.]+)").unwrap();
        let generator_regex = Regex::new(r#"(?i)<admin:generatorAgent[^>]*>.*?wordpress[/\s]+([\d.]+)"#).unwrap();
        
        // Check generator tag
        if let Some(captures) = generator_regex.captures(&response.body) {
            if let Some(version) = captures.get(1) {
                return Ok(Some(WpVersion::new(
                    version.as_str().to_string(),
                    90,
                    "RDF Generator".to_string(),
                )));
            }
        }
        
        // Check general pattern
        if let Some(captures) = wp_version_regex.captures(&response.body) {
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
