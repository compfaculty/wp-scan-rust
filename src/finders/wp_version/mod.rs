pub mod rss;
pub mod atom;
pub mod rdf;
pub mod readme;
pub mod unique_fingerprinting;

use crate::error::Result;
use crate::models::WpVersion;
use crate::scanner::target::Target;
use crate::config::DetectionMode;

pub async fn detect_wp_version(target: &Target, mode: DetectionMode) -> Result<Option<WpVersion>> {
    // Try RSS finder first
    let rss_finder = rss::RssFinder::new(target.clone());
    if let Ok(Some(version)) = rss_finder.find_async().await {
        if version.confidence >= 40 {
            return Ok(Some(version));
        }
    }
    
    // Try Atom finder
    let atom_finder = atom::AtomFinder::new(target.clone());
    if let Ok(Some(version)) = atom_finder.find().await {
        if version.confidence >= 40 {
            return Ok(Some(version));
        }
    }
    
    // Try RDF finder
    let rdf_finder = rdf::RdfFinder::new(target.clone());
    if let Ok(Some(version)) = rdf_finder.find().await {
        if version.confidence >= 40 {
            return Ok(Some(version));
        }
    }
    
    // Try Readme finder (aggressive only)
    if mode == DetectionMode::Aggressive || mode == DetectionMode::Mixed {
        let readme_finder = readme::ReadmeFinder::new(target.clone());
        if let Ok(Some(version)) = readme_finder.find().await {
            if version.confidence >= 40 {
                return Ok(Some(version));
            }
        }
    }
    
    // Try Unique Fingerprinting
    let unique_finder = unique_fingerprinting::UniqueFingerprintingFinder::new(target.clone());
    if let Ok(Some(version)) = unique_finder.find().await {
        if version.confidence >= 40 {
            return Ok(Some(version));
        }
    }
    
    Ok(None)
}
