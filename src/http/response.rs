use crate::error::Result;
use reqwest::Response as ReqwestResponse;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub headers: reqwest::header::HeaderMap,
    pub body: String,
    pub url: url::Url,
    pub elapsed: Duration,
}

impl Response {
    pub fn from_reqwest(response: ReqwestResponse, body: String, elapsed: Duration) -> Result<Self> {
        Ok(Self {
            status: response.status().as_u16(),
            headers: response.headers().clone(),
            body,
            url: response.url().clone(),
            elapsed,
        })
    }
    
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
    
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }
    
    pub fn is_client_error(&self) -> bool {
        (400..500).contains(&self.status)
    }
    
    pub fn is_server_error(&self) -> bool {
        (500..600).contains(&self.status)
    }
    
    pub fn header(&self, name: &str) -> Option<&reqwest::header::HeaderValue> {
        self.headers.get(name)
    }
    
    pub fn content_type(&self) -> Option<&str> {
        self.headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
    }
}
