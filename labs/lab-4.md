# Lab 4: Multi-Subcommand CLI Design

In this lab you will redesign your CLI to expose multiple subcommands using clap's `Subcommand` derive, dispatching each to a dedicated function.

## Learning Objectives

By the end of this lab, you will be able to:

- Define subcommands with `#[derive(Subcommand)]`
- Nest a `Commands` enum inside the root `Cli` struct
- Dispatch subcommands with a `match` block in `main`
- Give each subcommand its own arguments

## Prerequisites

- Completed Lab 3
- `clap = { version = "4", features = ["derive"] }` in `Cargo.toml`

## Key Concepts

- **`#[command(subcommand)]`**: Marks a field as the active subcommand; the enum variant determines which command runs
- **`#[derive(Subcommand)]`**: Applied to the enum of subcommands — each variant is one command
- **Per-variant arguments**: Fields inside an enum variant become arguments specific to that subcommand
- **`match cli.command { ... }`**: The idiomatic way to dispatch to subcommand logic

## Lab Exercises

### Exercise 1: Define the Root CLI

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "filestat", about = "File analysis tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
```

### Exercise 2: Define the Subcommands

```rust
#[derive(Subcommand)]
enum Commands {
    /// Count lines in a file
    Lines { file: String },
    /// Count words in a file
    Words { file: String },
    /// Show all statistics
    Stats { file: String },
}
```

Doc comments (`///`) become the help text shown by `--help`.

### Exercise 3: Dispatch in main

```rust
fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Lines { file } => {
            let n = std::fs::read_to_string(&file).unwrap().lines().count();
            println!("{n}");
        }
        Commands::Words { file } => {
            let n = std::fs::read_to_string(&file).unwrap().split_whitespace().count();
            println!("{n}");
        }
        Commands::Stats { file } => {
            let c = std::fs::read_to_string(&file).unwrap();
            println!("{} lines  {} words  {} bytes  {file}",
                c.lines().count(), c.split_whitespace().count(), c.len());
        }
    }
}
```

### Exercise 4: Test the Subcommands

```bash
cargo run -p subcommands -- lines Cargo.toml
cargo run -p subcommands -- words Cargo.toml
cargo run -p subcommands -- stats Cargo.toml
cargo run -p subcommands -- --help
cargo run -p subcommands -- lines --help
```

## Challenge

1. Add a `head` subcommand that prints the first N lines of a file with a `--lines` argument.
2. Refactor each match arm into its own function to keep `main` clean.
3. Add a global `--quiet` flag at the root `Cli` level that suppresses labels in output.

## Summary

In this lab, you learned how to:
- Define subcommands as enum variants with `#[derive(Subcommand)]`
- Attach per-subcommand arguments as enum fields
- Dispatch with a `match` block
- Read subcommand-specific help with `<subcommand> --help`

## Next Steps

Continue to [Lab 5: Complex Argument Types](./lab-5.md) to handle enums, optional paths, and numeric limits.
