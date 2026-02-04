use crate::error::Result;
use crate::http::response::Response;
use reqwest::{Client, ClientBuilder, Method, RequestBuilder};
use std::time::Duration;
use url::Url;

const DEFAULT_USER_AGENT: &str = "WPScan v0.1.0 (https://wpscan.com/wordpress-security-scanner)";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    base_url: Option<Url>,
    user_agent: String,
}

impl HttpClient {
    pub fn new() -> Result<Self> {
        Self::with_timeouts(DEFAULT_TIMEOUT, DEFAULT_CONNECT_TIMEOUT)
    }
    
    pub fn with_timeouts(timeout: Duration, connect_timeout: Duration) -> Result<Self> {
        let client = ClientBuilder::new()
            .timeout(timeout)
            .connect_timeout(connect_timeout)
            .gzip(true)
            .brotli(true)
            .cookie_store(true)
            .user_agent(DEFAULT_USER_AGENT)
            .build()?;
        
        Ok(Self {
            client,
            base_url: None,
            user_agent: DEFAULT_USER_AGENT.to_string(),
        })
    }
    
    pub fn with_base_url(mut self, url: Url) -> Self {
        self.base_url = Some(url);
        self
    }
    
    pub fn with_user_agent(mut self, user_agent: String) -> Self {
        self.user_agent = user_agent;
        // Note: reqwest Client doesn't allow changing user agent after creation
        // User agent is set at client creation time
        self
    }
    
    pub fn get(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::GET, url.as_str())
    }
    
    pub fn head(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::HEAD, url.as_str())
    }
    
    pub fn post(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::POST, url.as_str())
    }
    
    fn resolve_url(&self, url: &str) -> Url {
        if let Ok(parsed) = Url::parse(url) {
            return parsed;
        }
        
        if let Some(ref base) = self.base_url {
            if let Ok(joined) = base.join(url) {
                return joined;
            }
        }
        
        // Fallback: try parsing as absolute URL
        Url::parse(url).unwrap_or_else(|_| {
            // Last resort: create a dummy URL
            Url::parse("http://localhost/").unwrap()
        })
    }
    
    pub async fn fetch(&self, url: &str) -> Result<Response> {
        let start = std::time::Instant::now();
        let response = self.get(url).send().await?;
        let status = response.status();
        let response_url = response.url().clone();
        let headers = response.headers().clone();
        let body = response.text().await?;
        let elapsed = start.elapsed();
        
        Ok(Response {
            status: status.as_u16(),
            headers,
            body,
            url: response_url,
            elapsed,
        })
    }
    
    pub async fn fetch_head(&self, url: &str) -> Result<Response> {
        let start = std::time::Instant::now();
        let response = self.head(url).send().await?;
        let elapsed = start.elapsed();
        let status = response.status();
        let response_url = response.url().clone();
        let headers = response.headers().clone();
        
        // HEAD requests don't have body
        Ok(Response {
            status: status.as_u16(),
            headers,
            body: String::new(),
            url: response_url,
            elapsed,
        })
    }
    
    pub fn client(&self) -> &Client {
        &self.client
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new().expect("Failed to create HTTP client")
    }
}
