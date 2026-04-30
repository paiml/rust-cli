# Lab 7: Logging

In this lab you will add structured logging to your CLI using the `log` facade and `env_logger`, making your tool's behavior observable without hard-coding print statements.

## Learning Objectives

By the end of this lab, you will be able to:

- Initialize `env_logger` at program startup
- Use `log::info!`, `log::warn!`, `log::debug!`, and `log::error!`
- Control log verbosity with the `RUST_LOG` environment variable
- Distinguish between user-facing output (stdout) and diagnostic logging (stderr)

## Prerequisites

- Completed Lab 6
- Add these dependencies:
  ```toml
  log = "0.4"
  env_logger = "0.11"
  ```

## Key Concepts

- **`log` crate**: A logging facade — it defines the macros, but not the output format
- **`env_logger`**: An implementation that reads `RUST_LOG` and writes formatted records to stderr
- **Log levels (lowest to highest)**: `error`, `warn`, `info`, `debug`, `trace`
- **`RUST_LOG=info`**: Show info, warn, and error. `RUST_LOG=debug` shows everything.
- **stdout vs stderr**: Program output goes to stdout; diagnostic/log messages go to stderr

## Lab Exercises

### Exercise 1: Initialize env_logger

Call this at the very beginning of `main`, before any logging:

```rust
fn main() {
    env_logger::init();
    // ...
}
```

### Exercise 2: Log at Different Levels

```rust
use log::{debug, error, info, warn};

info!("Starting to process file: {path}");
debug!("File size: {} bytes", content.len());
warn!("Skipping comment line {i}: {line}");
error!("Failed to open {path}: {e}");
```

### Exercise 3: Run with Different Log Levels

```bash
# No logging (default)
cargo run -p logging -- Cargo.toml

# Info and above
RUST_LOG=info cargo run -p logging -- Cargo.toml

# Everything including debug
RUST_LOG=debug cargo run -p logging -- Cargo.toml

# Only errors
RUST_LOG=error cargo run -p logging -- Cargo.toml
```

### Exercise 4: Use Logging for Skipped Items

When processing a data file, log skipped rows at `debug` level and unexpected values at `warn`:

```rust
fn process_line(i: usize, line: &str) -> Option<String> {
    if line.trim().is_empty() {
        debug!("Line {i}: skipping empty");
        return None;
    }
    if line.starts_with('#') {
        warn!("Line {i}: skipping comment: {line}");
        return None;
    }
    Some(line.to_uppercase())
}
```

### Exercise 5: Run the Example

```bash
cargo run -p logging -- Cargo.toml
RUST_LOG=debug cargo run -p logging -- Cargo.toml
```

## Challenge

1. Add `RUST_LOG=logging=debug` (module-specific logging) and explain the difference.
2. Log the total processing time using `std::time::Instant`.
3. Change the log format to include timestamps with `env_logger::Builder`.

## Summary

In this lab, you learned how to:
- Initialize `env_logger` to activate the `log` macros
- Choose the right level (`error`, `warn`, `info`, `debug`) for each message
- Control verbosity at runtime with `RUST_LOG` without recompiling
- Keep user-facing output separate from diagnostic logging

## Next Steps

Continue to [Lab 8: Error Handling](./lab-8.md) to replace panics with structured errors using `anyhow`.
