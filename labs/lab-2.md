# Lab 2: Using clap for Argument Parsing

In this lab you will replace manual `std::env::args` handling with `clap`, Rust's most popular CLI framework, using the derive API to declare your arguments as a struct.

## Learning Objectives

By the end of this lab, you will be able to:

- Add `clap` as a dependency with the `derive` feature
- Declare CLI arguments using `#[derive(Parser)]`
- Define short and long flags with `#[arg(short, long)]`
- Use clap's auto-generated `--help` output

## Prerequisites

- Completed Lab 1
- Familiarity with Rust structs and derive macros

## Key Concepts

- **`clap` derive API**: Annotated structs become argument parsers at compile time — no boilerplate
- **`#[derive(Parser)]`**: The entry point; marks a struct as the root argument set
- **`#[arg(short, long)]`**: Generates both `-v` and `--verbose` flag variants automatically
- **`Args::parse()`**: Parses `std::env::args`, prints help or errors on bad input, and returns the struct

## Lab Exercises

### Exercise 1: Add the Dependency

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

### Exercise 2: Declare the Argument Struct

```rust
use clap::Parser;

#[derive(Parser)]
#[command(about = "Count lines and words in a file")]
struct Args {
    /// Path to the file
    file: String,

    /// Print verbose statistics
    #[arg(short, long)]
    verbose: bool,
}
```

Positional arguments (no `#[arg(long)]`) are required by default.

### Exercise 3: Parse and Use

```rust
fn main() {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file).unwrap_or_else(|e| {
        eprintln!("Error: {e}");
        std::process::exit(1);
    });

    println!("Lines: {}", content.lines().count());

    if args.verbose {
        println!("Words: {}", content.split_whitespace().count());
        println!("Bytes: {}", content.len());
    }
}
```

### Exercise 4: Test Help Generation

```bash
cargo run -p clap-intro -- --help
cargo run -p clap-intro -- Cargo.toml
cargo run -p clap-intro -- Cargo.toml --verbose
```

## Challenge

1. Add a `--count` flag that accepts `lines`, `words`, or `bytes` and prints only that stat.
2. Add a `--upper` flag that prints the file content converted to uppercase.
3. Make the `file` argument optional with a default of `"stdin"` and handle that case.

## Summary

In this lab, you learned how to:
- Add `clap` with the `derive` feature to `Cargo.toml`
- Define named and positional arguments as struct fields
- Generate `--help` output automatically
- Access parsed values as plain Rust types

## Next Steps

Continue to [Lab 3: Organizing Code with Modules](./lab-3.md) to split your CLI into a clean module structure.
