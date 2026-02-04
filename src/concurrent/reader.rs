use crate::error::{Result, WpscanError};
use std::fs;
use std::path::PathBuf;

pub fn read_targets_file(path: &PathBuf) -> Result<Vec<String>> {
    let content = fs::read_to_string(path)
        .map_err(|e| WpscanError::Io(e))?;
    
    let targets: Vec<String> = content
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            // Ensure URL has protocol
            if !line.starts_with("http://") && !line.starts_with("https://") {
                format!("http://{}", line)
            } else {
                line.to_string()
            }
        })
        .collect();
    
    if targets.is_empty() {
        return Err(WpscanError::Config(
            "No valid targets found in file".to_string()
        ));
    }
    
    Ok(targets)
}
