use crate::config::Config;
use crate::error::Result;
use crate::http::HttpClient;
use url::Url;

#[derive(Clone)]
pub struct Target {
    pub url: Url,
    pub http_client: HttpClient,
    pub is_wordpress: Option<bool>,
}

impl Target {
    pub fn new(url: String, config: &Config) -> Result<Self> {
        let url = Url::parse(&url)
            .or_else(|_| Url::parse(&format!("http://{}", url)))?;
        
        let http_client = HttpClient::with_options(
            config.user_agent.clone(),
            !config.verify_ssl,
        )?
        .with_base_url(url.clone());
        
        Ok(Self {
            url,
            http_client,
            is_wordpress: None,
        })
    }
    
    pub fn url(&self, path: &str) -> Url {
        self.url.join(path).unwrap_or_else(|_| self.url.clone())
    }
    
    pub async fn detect_wordpress(&mut self) -> Result<bool> {
        // Check for common WordPress indicators
        let indicators = vec![
            "/wp-admin/",
            "/wp-content/",
            "/wp-includes/",
            "/wp-login.php",
            "/xmlrpc.php",
        ];
        
        for indicator in indicators {
            let check_url = self.url(indicator);
            let response = self.http_client.fetch_head(check_url.as_str()).await?;
            
            if response.is_success() || response.status == 403 {
                self.is_wordpress = Some(true);
                return Ok(true);
            }
        }
        
        // Check homepage for WordPress meta tags
        let homepage = self.http_client.fetch(self.url.as_str()).await?;
        if homepage.body.contains("wp-content") || 
           homepage.body.contains("wp-includes") ||
           homepage.body.contains("WordPress") {
            self.is_wordpress = Some(true);
            return Ok(true);
        }
        
        self.is_wordpress = Some(false);
        Ok(false)
    }
    
    pub fn is_wordpress_hosted(&self) -> bool {
        // Check if domain is wordpress.com
        if let Some(domain) = self.url.domain() {
            domain.ends_with(".wordpress.com") || domain == "wordpress.com"
        } else {
            false
        }
    }
}
