# Rust CLI Tools for Data Engineering

This repository contains hands-on examples and labs for building command-line tools with Rust for data engineering tasks. A Coursera course from Pragmatic AI Labs.

## Contents

This repository has example projects in [./examples](./examples) and hands-on labs in [./labs](./labs). Make sure you have the [Rust toolchain](https://rustup.rs) installed.

This repository is *Codespaces ready* and set as a template repository. You can open it directly in a GitHub Codespace — Rust, rust-analyzer, and all extensions are pre-installed.

[![Open in GitHub Codespaces](https://github.com/codespaces/badge.svg)](https://codespaces.new?hide_repo_select=true&ref=main)

## Labs

Complete these hands-on labs to reinforce your learning:

| Lab | Topic | Example |
|-----|-------|---------|
| [Lab 1: Your First CLI in Rust](./labs/lab-1.md) | std::env args, reading files, basic error handling | [examples/1-first-cli](./examples/1-first-cli/) |
| [Lab 2: Using clap for Argument Parsing](./labs/lab-2.md) | clap derive API, named flags, help generation | [examples/2-clap-intro](./examples/2-clap-intro/) |
| [Lab 3: Organizing Code with Modules](./labs/lab-3.md) | mod, pub, separating business logic from main | [examples/3-modules](./examples/3-modules/) |
| [Lab 4: Multi-Subcommand CLI Design](./labs/lab-4.md) | Subcommand derive, dispatch with match | [examples/4-subcommands](./examples/4-subcommands/) |
| [Lab 5: Complex Argument Types](./labs/lab-5.md) | ValueEnum, Option<PathBuf>, --limit, Box<dyn Write> | [examples/5-complex-args](./examples/5-complex-args/) |
| [Lab 6: Environment Variables](./labs/lab-6.md) | #[arg(env)], layered config, directory filtering | [examples/6-env-vars](./examples/6-env-vars/) |
| [Lab 7: Logging](./labs/lab-7.md) | env_logger, RUST_LOG, info/warn/debug/error | [examples/7-logging](./examples/7-logging/) |
| [Lab 8: Error Handling with anyhow](./labs/lab-8.md) | anyhow::Result, ?, bail!, ensure!, with_context | [examples/8-error-handling](./examples/8-error-handling/) |

## Course Outline

### Module 1: CLI Foundations

#### Lesson 1.1 — Your First CLI in Rust
- [Reading command-line arguments with std::env](./examples/1-first-cli/)
- Setting up the Rust toolchain and development environment
- Accepting files as input and handling basic errors

#### Lesson 1.2 — Modules and Dependencies
- [Splitting logic into modules](./examples/3-modules/)
- Using lib.rs and named module files
- Navigating crates.io and adding dependencies

### Module 2: Building Production-Ready CLIs

#### Lesson 2.1 — Subcommands and Advanced Arguments
- [Multi-subcommand design with clap](./examples/4-subcommands/)
- [ValueEnum, optional paths, and --limit](./examples/5-complex-args/)
- [Environment variable configuration](./examples/6-env-vars/)
- Subcommand design patterns for data workflows

#### Lesson 2.2 — Packaging and Distribution
- Creating a publishable Rust package
- Releasing to crates.io
- Containerizing a Rust CLI with Docker

#### Lesson 2.3 — Logging and Error Handling
- [Structured logging with env_logger](./examples/7-logging/)
- [Error propagation with anyhow](./examples/8-error-handling/)
- Replacing panics with user-friendly error messages

### Module 3: Course Conclusion

Wrapping up the course and next steps in the Rust for Data Engineering specialization.

## Graded Project: datactl

Build **datactl** — a Rust CLI tool for data engineering tasks that reads CSV and JSON files and supports these subcommands:

- `read <file>` — load a CSV or JSON file and show row count and column names
- `summary <file>` — compute per-column aggregate statistics (count, min, max)
- `filter <file> --column <name> --value <val>` — print rows where the column matches the value
- `export <file> --format csv|json [--output <path>]` — convert between CSV and JSON formats

A starter implementation is in [datactl/](./datactl/).

```bash
# Build
cargo build -p datactl

# Read a file
cargo run -p datactl -- read data.csv

# Summarize statistics
cargo run -p datactl -- summary data.csv

# Filter rows
cargo run -p datactl -- filter data.csv --column region --value west

# Export to JSON
cargo run -p datactl -- export data.csv --format json --output data.json

# Export to stdout
cargo run -p datactl -- export data.json --format csv
```

## Local Setup

1. Install the Rust toolchain:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone this repository:
   ```bash
   git clone https://github.com/alfredodeza/rust-cli.git
   cd rust-cli
   ```

3. Build the entire workspace:
   ```bash
   cargo build --workspace
   ```

4. Run an example:
   ```bash
   cargo run -p first-cli -- Cargo.toml
   ```

5. Run a subcommand example:
   ```bash
   cargo run -p subcommands -- stats Cargo.toml
   ```

## Key Crates

| Crate | Purpose |
|---|---|
| [clap](https://crates.io/crates/clap) | CLI argument parsing with the derive API |
| [serde](https://crates.io/crates/serde) / [serde_json](https://crates.io/crates/serde_json) | JSON serialization and deserialization |
| [csv](https://crates.io/crates/csv) | CSV reading and writing |
| [anyhow](https://crates.io/crates/anyhow) | Ergonomic error propagation |
| [log](https://crates.io/crates/log) / [env_logger](https://crates.io/crates/env_logger) | Structured logging controlled by RUST_LOG |

## Resources

- [clap documentation](https://docs.rs/clap)
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [anyhow documentation](https://docs.rs/anyhow)
- [env_logger documentation](https://docs.rs/env_logger)

**Coursera Courses**

- [Rust for Data Engineering Specialization](https://www.coursera.org/specializations/rust-for-data-engineering)
- [MLOps Machine Learning Operations Specialization](https://www.coursera.org/specializations/mlops-machine-learning-duke)
- [Linux and Bash for Data Engineering](https://www.coursera.org/learn/linux-and-bash-for-data-engineering-duke)
