// Lesson 2.3 — Error handling with anyhow
// Demonstrates: anyhow::Result, the ? operator, bail!, ensure!, context().

use anyhow::{bail, ensure, Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(name = "error-handling", about = "Parse a key=value config file")]
struct Args {
    /// Path to a key=value config file
    file: String,

    /// Key to look up
    key: String,
}

#[derive(Debug)]
struct ConfigEntry {
    key: String,
    value: String,
}

fn parse_config(content: &str) -> Result<Vec<ConfigEntry>> {
    let mut entries = Vec::new();

    for (i, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((k, v)) = line.split_once('=') else {
            bail!("Line {}: expected key=value, got: {line:?}", i + 1);
        };

        ensure!(!k.trim().is_empty(), "Line {}: key cannot be empty", i + 1);

        entries.push(ConfigEntry {
            key: k.trim().to_string(),
            value: v.trim().to_string(),
        });
    }

    Ok(entries)
}

fn main() -> Result<()> {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file)
        .with_context(|| format!("Could not read file: {}", args.file))?;

    let entries = parse_config(&content)
        .with_context(|| format!("Failed to parse config file: {}", args.file))?;

    let found = entries.iter().find(|e| e.key == args.key);

    match found {
        Some(entry) => println!("{}", entry.value),
        None => bail!("Key '{}' not found in {}", args.key, args.file),
    }

    Ok(())
}
