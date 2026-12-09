// datactl — Graded Project
//
// A Rust CLI tool for data engineering tasks supporting:
//   read    — load a CSV or JSON file and show row count + column names
//   summary — compute per-column aggregate statistics
//   filter  — print rows where a column matches a value
//   export  — convert between CSV and JSON formats

mod export;
mod reader;
mod stats;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "datactl",
    about = "Command-line tool for data engineering tasks",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Load a file and display row count and column names
    Read {
        /// Path to a CSV or JSON file
        file: PathBuf,
    },
    /// Compute per-column aggregate statistics
    Summary {
        /// Path to a CSV or JSON file
        file: PathBuf,
    },
    /// Print rows where a column matches a value
    Filter {
        /// Path to a CSV or JSON file
        file: PathBuf,

        /// Column name to filter on
        #[arg(long)]
        column: String,

        /// Value to match
        #[arg(long)]
        value: String,
    },
    /// Export data to a different format
    Export {
        /// Path to a CSV or JSON file
        file: PathBuf,

        /// Output format
        #[arg(long, value_enum, default_value = "csv")]
        format: ExportFormat,

        /// Output file path (defaults to stdout)
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

#[derive(ValueEnum, Clone)]
enum ExportFormat {
    Csv,
    Json,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Read { file } => {
            let dataset = reader::load(&file)?;
            println!("File:    {}", file.display());
            println!("Rows:    {}", dataset.row_count());
            println!("Columns: {}", dataset.headers.len());
            println!();
            for (i, header) in dataset.headers.iter().enumerate() {
                println!("  [{i}] {header}");
            }
        }

        Commands::Summary { file } => {
            let dataset = reader::load(&file)?;
            println!("Summary for: {}", file.display());
            println!("Rows: {}\n", dataset.row_count());
            stats::print_summary(&dataset)?;
        }

        Commands::Filter {
            file,
            column,
            value,
        } => {
            let dataset = reader::load(&file)?;
            let rows = stats::filter_rows(&dataset, &column, &value)?;
            println!("{}", dataset.headers.join(","));
            for row in rows {
                println!("{}", row.join(","));
            }
        }

        Commands::Export {
            file,
            format,
            output,
        } => {
            let dataset = reader::load(&file)?;
            match format {
                ExportFormat::Csv => export::to_csv(&dataset, output.as_deref())?,
                ExportFormat::Json => export::to_json(&dataset, output.as_deref())?,
            }
        }
    }

    Ok(())
}
