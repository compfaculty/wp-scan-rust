mod cli;
mod config;
mod concurrent;
mod controllers;
mod db;
mod error;
mod finders;
mod http;
mod models;
mod scanner;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();
    
    // Handle concurrent target processing
    if let Some(targets_file) = &args.targets_file {
        concurrent::process_targets_file(targets_file, args.concurrency, &args).await?;
        return Ok(());
    }
    
    // Single target processing
    if let Some(url) = &args.url {
        let config = config::Config::from_args(&args)?;
        let mut scanner = scanner::Scanner::new(url.clone(), config).await?;
        scanner.run().await?;
    }
    // If no URL or targets file, clap will show help automatically
    
    Ok(())
}
