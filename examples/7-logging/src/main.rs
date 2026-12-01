// Lesson 2.3 — Structured logging in Rust CLIs
// Demonstrates: env_logger initialization, log::info/warn/error, RUST_LOG levels.

use clap::Parser;
use log::{debug, error, info, warn};

#[derive(Parser)]
#[command(
    name = "logging",
    about = "Process a file with logging (set RUST_LOG=debug for full output)"
)]
struct Args {
    /// Path to a text file to process
    file: String,
}

fn process_line(i: usize, line: &str) -> Option<String> {
    if line.trim().is_empty() {
        debug!("Line {i}: skipping empty line");
        return None;
    }
    if line.starts_with('#') {
        warn!("Line {i}: skipping comment: {line}");
        return None;
    }
    Some(line.to_uppercase())
}

fn main() {
    env_logger::init();

    let args = Args::parse();
    info!("Starting processing of file: {}", args.file);

    let content = match std::fs::read_to_string(&args.file) {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to read {}: {e}", args.file);
            std::process::exit(1);
        }
    };

    let mut processed = 0usize;
    let mut skipped = 0usize;

    for (i, line) in content.lines().enumerate() {
        match process_line(i + 1, line) {
            Some(out) => {
                println!("{out}");
                processed += 1;
            }
            None => skipped += 1,
        }
    }

    info!("Done. Processed: {processed}  Skipped: {skipped}");
}
