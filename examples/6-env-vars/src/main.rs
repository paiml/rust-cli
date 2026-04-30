// Lesson 2.1 — Environment variables in CLIs
// Demonstrates: #[arg(env = "VAR")] for configuration via env, layered defaults.

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "env-vars",
    about = "List files in a data directory (configured via env or flag)"
)]
struct Args {
    /// Root data directory to list
    /// Can also be set with DATA_DIR environment variable
    #[arg(long, env = "DATA_DIR", default_value = ".")]
    dir: PathBuf,

    /// File extension filter (e.g. csv, json)
    /// Can also be set with DATA_EXT environment variable
    #[arg(long, env = "DATA_EXT")]
    ext: Option<String>,

    /// Show file sizes
    #[arg(long)]
    sizes: bool,
}

fn main() {
    let args = Args::parse();

    let entries = std::fs::read_dir(&args.dir).unwrap_or_else(|e| {
        eprintln!("Cannot read directory {}: {e}", args.dir.display());
        std::process::exit(1);
    });

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        if let Some(ref wanted_ext) = args.ext {
            let file_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if file_ext != wanted_ext {
                continue;
            }
        }

        if args.sizes {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            println!("{:>10}  {}", size, path.display());
        } else {
            println!("{}", path.display());
        }
    }
}
