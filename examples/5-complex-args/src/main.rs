// Lesson 2.1 — Complex argument types and validation
// Demonstrates: ValueEnum, Option<PathBuf>, --limit, writing to file or stdout.

use clap::{Parser, ValueEnum};
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "complex-args",
    about = "Show file lines with output format control"
)]
struct Args {
    /// Path to the input file
    file: String,

    /// Output format
    #[arg(long, value_enum, default_value = "text")]
    format: OutputFormat,

    /// Maximum number of lines to print (default: all)
    #[arg(long)]
    limit: Option<usize>,

    /// Write output to this file instead of stdout
    #[arg(long)]
    output: Option<PathBuf>,
}

#[derive(ValueEnum, Clone)]
enum OutputFormat {
    Text,
    Json,
}

fn main() {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file).unwrap_or_else(|e| {
        eprintln!("Error reading {}: {e}", args.file);
        std::process::exit(1);
    });

    let lines: Vec<&str> = content.lines().collect();
    let limit = args.limit.unwrap_or(lines.len());
    let selected = &lines[..limit.min(lines.len())];

    let out_text = match args.format {
        OutputFormat::Text => selected.join("\n"),
        OutputFormat::Json => {
            let items: Vec<String> = selected
                .iter()
                .map(|l| format!("\"{}\"", l.replace('"', "\\\"")))
                .collect();
            format!("[{}]", items.join(", "))
        }
    };

    let mut writer: Box<dyn Write> = match args.output {
        Some(path) => {
            let f = std::fs::File::create(&path).unwrap_or_else(|e| {
                eprintln!("Cannot create output file: {e}");
                std::process::exit(1);
            });
            Box::new(f)
        }
        None => Box::new(io::stdout()),
    };

    writeln!(writer, "{out_text}").unwrap();
}
