use crate::error::Result;
use crate::http::response::Response;
use reqwest::{Client, ClientBuilder, Method, RequestBuilder};
use std::time::Duration;
use url::Url;

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/144.0.0.0 Safari/537.36";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
#[allow(dead_code)]
pub struct HttpClient {
    client: Client,
    base_url: Option<Url>,
    user_agent: String,
    timeout: Duration,
    connect_timeout: Duration,
}

impl HttpClient {
    pub fn new() -> Result<Self> {
        Self::with_options(None, false)
    }

    #[allow(dead_code)]
    pub fn new_with_user_agent(user_agent: Option<String>) -> Result<Self> {
        Self::with_options(user_agent, false)
    }

    /// Builds an HTTP client with optional custom user agent and TLS verification behavior.
    /// When `accept_invalid_certs` is true, certificate verification (e.g. hostname/IP mismatch, self-signed) is disabled.
    pub fn with_options(
        user_agent: Option<String>,
        accept_invalid_certs: bool,
    ) -> Result<Self> {
        Self::with_timeouts_and_options(
            DEFAULT_TIMEOUT,
            DEFAULT_CONNECT_TIMEOUT,
            user_agent,
            accept_invalid_certs,
        )
    }

    #[allow(dead_code)]
    pub fn with_timeouts(timeout: Duration, connect_timeout: Duration) -> Result<Self> {
        Self::with_timeouts_and_options(timeout, connect_timeout, None, false)
    }

    fn with_timeouts_and_options(
        timeout: Duration,
        connect_timeout: Duration,
        user_agent: Option<String>,
        accept_invalid_certs: bool,
    ) -> Result<Self> {
        let ua = user_agent.as_deref().unwrap_or(DEFAULT_USER_AGENT);
        let client = ClientBuilder::new()
            .timeout(timeout)
            .connect_timeout(connect_timeout)
            .gzip(true)
            .brotli(true)
            .cookie_store(true)
            .user_agent(ua)
            .danger_accept_invalid_certs(accept_invalid_certs)
            .build()?;

        Ok(Self {
            client,
            base_url: None,
            user_agent: ua.to_string(),
            timeout,
            connect_timeout,
        })
    }
    
    pub fn with_base_url(mut self, url: Url) -> Self {
        self.base_url = Some(url);
        self
    }
    
    #[allow(dead_code)]
    pub fn with_user_agent(self, user_agent: String) -> Result<Self> {
        let base_url = self.base_url.clone();
        let mut new_self = Self::with_timeouts_and_options(
            self.timeout,
            self.connect_timeout,
            Some(user_agent.clone()),
            false,
        )?;
        new_self.base_url = base_url;
        Ok(new_self)
    }
    
    pub fn get(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::GET, url.as_str())
    }
    
    pub fn head(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::HEAD, url.as_str())
    }
    
    #[allow(dead_code)]
    pub fn post(&self, url: &str) -> RequestBuilder {
        let url = self.resolve_url(url);
        self.client.request(Method::POST, url.as_str())
    }
    
    fn resolve_url(&self, url: &str) -> Url {
        // Try parsing as absolute URL first
        if let Ok(parsed) = Url::parse(url) {
            return parsed;
        }
        
        // If absolute parse fails, try joining with base URL
        if let Some(ref base) = self.base_url {
            if let Ok(joined) = base.join(url) {
                return joined;
            }
        }
        
        // If all else fails, create a dummy URL as fallback
        // Note: This should rarely happen as URLs should be validated earlier
        // In production, consider logging a warning here
        Url::parse("http://localhost/").expect("Failed to create fallback URL")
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
    
    #[allow(dead_code)]
    pub fn client(&self) -> &Client {
        &self.client
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new().expect("Failed to create HTTP client")
    }
}
