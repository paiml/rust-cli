// Lesson 1.2 — Modules in Rust
// Demonstrates: splitting logic into a module, keeping main.rs as a thin entry point.

mod parser;

use clap::Parser;

#[derive(Parser)]
#[command(name = "modules", about = "File statistics using a parser module")]
struct Args {
    /// Path to the file to analyze
    file: String,
}

fn main() {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file).unwrap_or_else(|e| {
        eprintln!("Error reading {}: {e}", args.file);
        std::process::exit(1);
    });

    let stats = parser::analyze(&content);

    println!("File:             {}", args.file);
    println!("Lines:            {}", stats.lines);
    println!("Non-empty lines:  {}", stats.non_empty_lines);
    println!("Words:            {}", stats.words);
    println!("Bytes:            {}", stats.bytes);
}
