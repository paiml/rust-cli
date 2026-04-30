// Lesson 2.1 — Multi-subcommand CLI design
// Demonstrates: clap Subcommand derive, dispatching to per-subcommand functions.

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "filestat", about = "File analysis with subcommands")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Count lines in a file
    Lines {
        /// Path to the file
        file: String,
    },
    /// Count words in a file
    Words {
        /// Path to the file
        file: String,
    },
    /// Show line and word counts together
    Stats {
        /// Path to the file
        file: String,
    },
}

fn read_file(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error reading {path}: {e}");
        std::process::exit(1);
    })
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Lines { file } => {
            let n = read_file(&file).lines().count();
            println!("{n}");
        }
        Commands::Words { file } => {
            let n = read_file(&file).split_whitespace().count();
            println!("{n}");
        }
        Commands::Stats { file } => {
            let content = read_file(&file);
            let lines = content.lines().count();
            let words = content.split_whitespace().count();
            let bytes = content.len();
            println!("{lines} lines  {words} words  {bytes} bytes  {file}");
        }
    }
}
