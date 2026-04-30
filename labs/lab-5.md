# Lab 5: Complex Argument Types

In this lab you will use clap's type system to accept enum values, optional output paths, and numeric limits — the patterns most common in data engineering tools.

## Learning Objectives

By the end of this lab, you will be able to:

- Define a `ValueEnum` for fixed-choice arguments like `--format csv|json`
- Declare optional arguments with `Option<T>`
- Write output to a file or stdout based on an `Option<PathBuf>`
- Limit processed rows with `--limit`

## Prerequisites

- Completed Lab 4
- `clap = { version = "4", features = ["derive"] }` in `Cargo.toml`

## Key Concepts

- **`ValueEnum`**: Derive trait that makes an enum usable as a clap argument value; generates validation and help text
- **`Option<PathBuf>`**: `--output` is absent by default (stdout); present when the user supplies a path
- **`Box<dyn Write>`**: A trait object that lets you write to either stdout or a file with the same code
- **`limit.min(len)`**: Safe upper-bound clamping — never panic on user-supplied slice indices

## Lab Exercises

### Exercise 1: Define a ValueEnum

```rust
use clap::ValueEnum;

#[derive(ValueEnum, Clone)]
enum OutputFormat {
    Text,
    Json,
}
```

Use it in an argument struct:

```rust
#[arg(long, value_enum, default_value = "text")]
format: OutputFormat,
```

Clap will accept `--format text` or `--format json` and reject anything else.

### Exercise 2: Optional Output Path

```rust
#[arg(long)]
output: Option<PathBuf>,
```

When absent, `output` is `None`; when present, it contains the user-supplied path.

### Exercise 3: Write to File or Stdout

```rust
use std::io::Write;

let mut writer: Box<dyn Write> = match args.output {
    Some(path) => Box::new(std::fs::File::create(&path).unwrap()),
    None       => Box::new(std::io::stdout()),
};

writeln!(writer, "{}", content)?;
```

### Exercise 4: Limit the Number of Lines

```rust
#[arg(long)]
limit: Option<usize>,

// In the handler:
let lines: Vec<&str> = content.lines().collect();
let end = args.limit.unwrap_or(lines.len()).min(lines.len());
let selected = &lines[..end];
```

### Exercise 5: Run the Example

```bash
cargo run -p complex-args -- Cargo.toml
cargo run -p complex-args -- Cargo.toml --limit 5
cargo run -p complex-args -- Cargo.toml --format json
cargo run -p complex-args -- Cargo.toml --format json --output out.json
```

## Challenge

1. Add `--skip N` to skip the first N lines before applying `--limit`.
2. Add a `Tsv` variant to `OutputFormat` and produce tab-separated output.
3. When `--output` is provided, print `"Wrote N lines to <path>"` to stderr after writing.

## Summary

In this lab, you learned how to:
- Use `ValueEnum` for fixed-choice `--format` arguments
- Represent optional flags as `Option<T>` and branch on `None` vs `Some`
- Write to stdout or a file with `Box<dyn Write>`
- Cap output size safely with `--limit`

## Next Steps

Continue to [Lab 6: Environment Variables](./lab-6.md) to configure your tool with environment variables alongside CLI flags.
