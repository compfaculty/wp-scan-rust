use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub login: String,
    pub name: Option<String>,
    pub found_by: String,
}

impl User {
    pub fn new(id: u32, login: String, found_by: String) -> Self {
        Self {
            id,
            login,
            name: None,
            found_by,
        }
    }
}
