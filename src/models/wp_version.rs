use crate::models::vulnerability::Vulnerability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WpVersion {
    pub number: String,
    pub confidence: u8,
    pub found_by: String,
    pub interesting_entries: Vec<String>,
    pub vulnerabilities: Vec<Vulnerability>,
}

impl WpVersion {
    pub fn new(number: String, confidence: u8, found_by: String) -> Self {
        Self {
            number,
            confidence,
            found_by,
            interesting_entries: Vec::new(),
            vulnerabilities: Vec::new(),
        }
    }
    
    #[allow(dead_code)]
    pub fn is_vulnerable(&self) -> bool {
        !self.vulnerabilities.is_empty()
    }
}
