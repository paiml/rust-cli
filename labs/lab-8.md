# Lab 8: Error Handling with anyhow

In this lab you will replace `unwrap()` and `panic!` calls with structured error propagation using `anyhow`, producing clear error messages for users and clean code for maintainers.

## Learning Objectives

By the end of this lab, you will be able to:

- Use `anyhow::Result` as the return type for fallible functions
- Propagate errors with the `?` operator
- Add context to errors with `.with_context()`
- Use `bail!` and `ensure!` for early exits

## Prerequisites

- Completed Lab 7
- Add the dependency:
  ```toml
  anyhow = "1"
  ```

## Key Concepts

- **`anyhow::Result<T>`**: Shorthand for `Result<T, anyhow::Error>` — the error type can hold any error
- **`?` operator**: Propagates `Err` values up the call stack, converting the error type automatically
- **`.with_context(|| "message")`**: Wraps an existing error with additional context shown in the message
- **`bail!("message")`**: Returns an `Err` immediately — equivalent to `return Err(anyhow!("..."))`
- **`ensure!(condition, "message")`**: Returns `Err` if the condition is false

## Lab Exercises

### Exercise 1: Return anyhow::Result from main

```rust
use anyhow::Result;

fn main() -> Result<()> {
    // errors bubble up and are printed automatically
    Ok(())
}
```

When `main` returns `Err`, Rust prints the error and exits with status 1.

### Exercise 2: Add Context to IO Errors

```rust
use anyhow::Context;

let content = std::fs::read_to_string(&args.file)
    .with_context(|| format!("Could not read file: {}", args.file))?;
```

Without context, the error is just `"No such file or directory"`. With context, it becomes
`"Could not read file: data.csv: No such file or directory"`.

### Exercise 3: Parse a Config File Safely

```rust
use anyhow::{bail, ensure};

fn parse_config(content: &str) -> Result<Vec<(String, String)>> {
    let mut pairs = Vec::new();

    for (i, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }

        let Some((key, val)) = line.split_once('=') else {
            bail!("Line {}: expected key=value, got: {line:?}", i + 1);
        };

        ensure!(!key.trim().is_empty(), "Line {}: key cannot be empty", i + 1);

        pairs.push((key.trim().to_string(), val.trim().to_string()));
    }

    Ok(pairs)
}
```

### Exercise 4: Compose Errors Across Functions

```rust
fn main() -> Result<()> {
    let args = Args::parse();

    let content = std::fs::read_to_string(&args.file)
        .with_context(|| format!("Could not read {}", args.file))?;

    let config = parse_config(&content)
        .with_context(|| format!("Failed to parse config: {}", args.file))?;

    // ...
    Ok(())
}
```

### Exercise 5: Run the Example

Create a file `test.cfg`:

```
# This is a comment
host = localhost
port = 5432
```

```bash
cargo run -p error-handling -- test.cfg host
cargo run -p error-handling -- test.cfg missing_key
cargo run -p error-handling -- nonexistent.cfg host
```

## Challenge

1. Create a `AppError` enum with `thiserror` and compare it to `anyhow` for structured error variants.
2. Add a `--strict` flag that treats warnings (like missing columns) as fatal errors.
3. Replace all remaining `unwrap()` calls in the example with `?` or `bail!`.

## Summary

In this lab, you learned how to:
- Use `anyhow::Result` to make any function fallible without defining custom error types
- Propagate errors cleanly with `?`
- Add human-readable context with `.with_context()`
- Exit early with `bail!` and assert conditions with `ensure!`

## Next Steps

You're ready for the **Graded Project: datactl**. Use all the concepts from this course to build a complete data engineering CLI tool. See the project description in the [README](../README.md) and the starter code in [datactl/](../datactl/).
