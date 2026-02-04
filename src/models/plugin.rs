use crate::models::vulnerability::Vulnerability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub slug: String,
    pub location: String,
    pub version: Option<String>,
    pub found_by: String,
    pub vulnerabilities: Vec<Vulnerability>,
}

impl Plugin {
    pub fn new(slug: String, location: String, found_by: String) -> Self {
        Self {
            slug,
            location,
            version: None,
            found_by,
            vulnerabilities: Vec::new(),
        }
    }
    
    #[allow(dead_code)]
    pub fn is_vulnerable(&self) -> bool {
        !self.vulnerabilities.is_empty()
    }
}
