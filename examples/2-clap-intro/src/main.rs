// Lesson 1.1 — Using clap for argument parsing
// Demonstrates: clap derive API, named flags, boolean flags, help generation.

use clap::Parser;

#[derive(Parser)]
#[command(name = "clap-intro", about = "Count lines and words in a file")]
struct Args {
    /// Path to the file to analyze
    file: String,

    /// Print verbose statistics
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file).unwrap_or_else(|e| {
        eprintln!("Error reading {}: {e}", args.file);
        std::process::exit(1);
    });

    let lines = content.lines().count();
    let words = content.split_whitespace().count();

    println!("File:  {}", args.file);
    println!("Lines: {lines}");
    println!("Words: {words}");

    if args.verbose {
        let bytes = content.len();
        let chars = content.chars().count();
        println!("Bytes: {bytes}");
        println!("Chars: {chars}");
    }
}
