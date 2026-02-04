use crate::cli::Args;
use crate::concurrent::read_targets_file;
use crate::config::Config;
use crate::scanner::{ScanResults, Scanner};
use anyhow::Result;
use futures::stream::{self, StreamExt};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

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

    let total = targets.len();
    println!("[+] Found {} targets to scan", total);
    println!("[+] Using {} concurrent workers\n", concurrency);

    let completed = Arc::new(AtomicUsize::new(0));
    let failed_count = Arc::new(AtomicUsize::new(0));
    let progress_handle = if args.verbose {
        let c = Arc::clone(&completed);
        let f = Arc::clone(&failed_count);
        let total_progress = total;
        Some(tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(2));
            loop {
                interval.tick().await;
                let n = c.load(Ordering::Relaxed);
                let failed_so_far = f.load(Ordering::Relaxed);
                println!("[+] Progress: {}/{} targets ({} failed so far)", n, total_progress, failed_so_far);
                if n >= total_progress {
                    break;
                }
            }
        }))
    } else {
        None
    };

    let collected: Vec<TargetResult> = stream::iter(targets)
        .map(|url| {
            let config = config.clone();
            let completed = Arc::clone(&completed);
            let failed_count = Arc::clone(&failed_count);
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
                completed.fetch_add(1, Ordering::Relaxed);
                if outcome.error.is_some() {
                    failed_count.fetch_add(1, Ordering::Relaxed);
                }
                outcome
            }
        })
        .buffer_unordered(concurrency)
        .collect()
        .await;

    if let Some(h) = progress_handle {
        let _ = h.await;
    }

    let processed = collected.len();
    let error_count = collected.iter().filter(|r| r.error.is_some()).count();
    let good: Vec<&TargetResult> = collected
        .iter()
        .filter(|r| {
            r.results
                .as_ref()
                .map_or(false, ScanResults::has_useful_data)
        })
        .collect();
    let hits = good.len();

    println!("\n[+] Stats: {} processed, {} failed, {} hits", processed, error_count, hits);

    // Output paths: same directory as targets file, stem + -all.json / -good.json
    let (all_path, good_path) = output_paths(targets_file);
    std::fs::write(
        &all_path,
        serde_json::to_string_pretty(&collected).expect("serialize all results"),
    )?;

    let good_created = !good.is_empty();
    if good_created {
        let good_owned: Vec<TargetResult> = good.into_iter().cloned().collect();
        std::fs::write(
            &good_path,
            serde_json::to_string_pretty(&good_owned).expect("serialize good results"),
        )?;
    }

    // Output files section: always list both files with path and status/size
    println!("[+] Output files:");
    let all_size = std::fs::metadata(&all_path).ok().map(|m| m.len());
    println!(
        "    {}  (created, {})",
        all_path.display(),
        all_size.map_or_else(|| "?".into(), format_bytes)
    );
    if good_created {
        let good_size = std::fs::metadata(&good_path).ok().map(|m| m.len());
        println!(
            "    {}  (created, {})",
            good_path.display(),
            good_size.map_or_else(|| "?".into(), format_bytes)
        );
    } else {
        println!("    {}  (skipped, 0 hits)", good_path.display());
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

fn format_bytes(n: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    if n >= GIB {
        format!("{:.1} GiB", n as f64 / GIB as f64)
    } else if n >= MIB {
        format!("{:.1} MiB", n as f64 / MIB as f64)
    } else if n >= KIB {
        format!("{:.1} KiB", n as f64 / KIB as f64)
    } else {
        format!("{} B", n)
    }
}
