use crate::cli::Args;
use crate::concurrent::read_targets_file;
use crate::config::Config;
use crate::scanner::scanner::Scanner;
use anyhow::Result;
use futures::stream::{self, StreamExt};
use std::path::PathBuf;

pub async fn process_targets_file(
    targets_file: &PathBuf,
    concurrency: usize,
    args: &Args,
) -> Result<()> {
    let targets = read_targets_file(targets_file)?;
    let config = Config::from_args(args)?;
    
    println!("[+] Found {} targets to scan", targets.len());
    println!("[+] Using {} concurrent workers\n", concurrency);
    
    let results: Vec<_> = stream::iter(targets)
        .map(|url| {
            let config = config.clone();
            async move {
                match Scanner::new(url.clone(), config).await {
                    Ok(mut scanner) => {
                        match scanner.run().await {
                            Ok(_) => {
                                if args.verbose {
                                    eprintln!("[+] Completed scan for: {}", url);
                                }
                                Ok(())
                            }
                            Err(e) => {
                                eprintln!("[-] Error scanning {}: {}", url, e);
                                Err(e)
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("[-] Error initializing scanner for {}: {}", url, e);
                        Err(e)
                    }
                }
            }
        })
        .buffer_unordered(concurrency)
        .collect()
        .await;
    
    let success_count = results.iter().filter(|r| r.is_ok()).count();
    let error_count = results.len() - success_count;
    
    println!("\n[+] Scan complete: {} succeeded, {} failed", success_count, error_count);
    
    Ok(())
}
