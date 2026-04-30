# Lab 6: Environment Variables

In this lab you will configure your CLI tool using environment variables alongside command-line flags, following the pattern used by production data engineering tools.

## Learning Objectives

By the end of this lab, you will be able to:

- Bind a CLI argument to an environment variable with `#[arg(env = "VAR")]`
- Understand the precedence order: flag > env var > default
- Use `PathBuf` for directory arguments
- Filter directory listings by file extension

## Prerequisites

- Completed Lab 5

## Key Concepts

- **`#[arg(env = "VAR")]`**: clap reads the named env var when the flag is absent; the flag always takes priority
- **Precedence**: Explicit flag → env var → `default_value` — this layered model is idiomatic for data tools
- **`PathBuf`**: A typed, cross-platform file path; clap accepts the string and converts it automatically
- **`std::fs::read_dir`**: Returns an iterator of `DirEntry` items; use `.flatten()` to skip errors silently

## Lab Exercises

### Exercise 1: Add an env-backed Argument

```rust
use std::path::PathBuf;

#[arg(long, env = "DATA_DIR", default_value = ".")]
dir: PathBuf,
```

Test the three layers:

```bash
# default
cargo run -p env-vars

# env var
DATA_DIR=/tmp cargo run -p env-vars

# explicit flag overrides env var
DATA_DIR=/tmp cargo run -p env-vars -- --dir .
```

### Exercise 2: Filter by Extension

```rust
#[arg(long, env = "DATA_EXT")]
ext: Option<String>,
```

In the handler:

```rust
for entry in std::fs::read_dir(&args.dir).unwrap().flatten() {
    let path = entry.path();
    if !path.is_file() { continue; }

    if let Some(ref wanted) = args.ext {
        let actual = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if actual != wanted { continue; }
    }

    println!("{}", path.display());
}
```

### Exercise 3: Test with Environment Variables

```bash
# List only CSV files using the env var
DATA_EXT=csv cargo run -p env-vars

# List only JSON files using the flag
cargo run -p env-vars -- --ext json
```

### Exercise 4: Show Sizes

Add `--sizes` to toggle size display:

```rust
#[arg(long)]
sizes: bool,
```

```rust
if args.sizes {
    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
    println!("{:>10}  {}", size, path.display());
}
```

## Challenge

1. Add `DATA_FORMAT` as an env-backed `--format` argument using `ValueEnum`.
2. Sort the output by file size when `--sizes` is active.
3. Print the total size of all matched files at the end.

## Summary

In this lab, you learned how to:
- Bind CLI flags to environment variables with `#[arg(env = "VAR")]`
- Layer defaults: flag > env > hardcoded default
- Walk a directory and filter entries by extension
- Make tools configurable without modifying command lines

## Next Steps

Continue to [Lab 7: Logging](./lab-7.md) to add structured logging to your CLI with `env_logger`.
