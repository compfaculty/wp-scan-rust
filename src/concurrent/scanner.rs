use crate::cli::Args;
use crate::concurrent::read_targets_file;
use crate::config::Config;
use crate::scanner::{ScanResults, Scanner};
use anyhow::Result;
use futures::stream::{self, StreamExt};
use serde::Serialize;
use std::path::PathBuf;

/// One record in the all/good JSON output files.
#[derive(Debug, Clone, Serialize)]
pub struct TargetResult {
    pub url: String,
    pub results: Option<ScanResults>,
    pub error: Option<String>,
}

pub async fn process_targets_file(
    targets_file: &PathBuf,
    concurrency: usize,
    args: &Args,
) -> Result<()> {
    let targets = read_targets_file(targets_file)?;
    let config = Config::from_args(args)?;

    println!("[+] Found {} targets to scan", targets.len());
    println!("[+] Using {} concurrent workers\n", concurrency);

    let collected: Vec<TargetResult> = stream::iter(targets)
        .map(|url| {
            let config = config.clone();
            async move {
                let outcome = match Scanner::new(url.clone(), config).await {
                    Ok(mut scanner) => match scanner.run_quiet().await {
                        Ok(_) => TargetResult {
                            url: scanner.target_url().to_string(),
                            results: Some(scanner.results().clone()),
                            error: None,
                        },
                        Err(e) => {
                            if args.verbose {
                                eprintln!("[-] Error scanning {}: {}", url, e);
                            }
                            TargetResult {
                                url,
                                results: None,
                                error: Some(e.to_string()),
                            }
                        }
                    },
                    Err(e) => {
                        if args.verbose {
                            eprintln!("[-] Error initializing scanner for {}: {}", url, e);
                        }
                        TargetResult {
                            url,
                            results: None,
                            error: Some(e.to_string()),
                        }
                    }
                };
                outcome
            }
        })
        .buffer_unordered(concurrency)
        .collect()
        .await;

    let success_count = collected.iter().filter(|r| r.error.is_none()).count();
    let error_count = collected.len() - success_count;
    println!("\n[+] Scan complete: {} succeeded, {} failed", success_count, error_count);

    // Output paths: same directory as targets file, stem + -all.json / -good.json
    let (all_path, good_path) = output_paths(targets_file);
    std::fs::write(
        &all_path,
        serde_json::to_string_pretty(&collected).expect("serialize all results"),
    )?;
    println!("[+] Results written to {}", all_path.display());

    let good: Vec<&TargetResult> = collected
        .iter()
        .filter(|r| {
            r.results
                .as_ref()
                .map_or(false, ScanResults::has_useful_data)
        })
        .collect();
    if !good.is_empty() {
        let good_owned: Vec<TargetResult> = good.into_iter().cloned().collect();
        std::fs::write(
            &good_path,
            serde_json::to_string_pretty(&good_owned).expect("serialize good results"),
        )?;
        println!("[+] Good results written to {}", good_path.display());
    }

    Ok(())
}

fn output_paths(targets_file: &PathBuf) -> (PathBuf, PathBuf) {
    let dir = targets_file
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."));
    let stem = targets_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("targets");
    let all_path = dir.join(format!("{}-all.json", stem));
    let good_path = dir.join(format!("{}-good.json", stem));
    (all_path, good_path)
}
