# Lab 1: Your First CLI in Rust

In this lab you will write a Rust program that accepts a filename from the command line, reads the file, and reports basic statistics — without using any external libraries.

## Learning Objectives

By the end of this lab, you will be able to:

- Accept command-line arguments using `std::env::args`
- Read a file using `std::fs::read_to_string`
- Handle basic errors without panicking
- Print formatted output to stdout and stderr

## Prerequisites

- Rust toolchain installed (`rustup`, `cargo`)
- A text editor or IDE with Rust Analyzer

## Key Concepts

- **`std::env::args()`**: Returns an iterator over the program's arguments; index 0 is the binary name
- **`std::fs::read_to_string`**: Reads an entire file into a `String`, returning `io::Error` on failure
- **`eprintln!`**: Writes to stderr — the right place for error messages
- **`std::process::exit(1)`**: Terminates the process with a non-zero status code to signal failure

## Lab Exercises

### Exercise 1: Collect Arguments

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("{args:?}");
}
```

Run with `cargo run -- myfile.txt` and observe the output.

### Exercise 2: Require a Filename Argument

```rust
if args.len() < 2 {
    eprintln!("Usage: first-cli <file>");
    std::process::exit(1);
}
let path = &args[1];
```

### Exercise 3: Read the File

```rust
let content = std::fs::read_to_string(path).unwrap_or_else(|e| {
    eprintln!("Error reading {path}: {e}");
    std::process::exit(1);
});
```

### Exercise 4: Count Lines and Words

```rust
let lines = content.lines().count();
let words = content.split_whitespace().count();
println!("{lines} lines  {words} words  {path}");
```

### Exercise 5: Run the Example

```bash
cargo run -p first-cli -- Cargo.toml
```

## Challenge

1. Add byte count to the output (`content.len()`).
2. Accept multiple filenames and print stats for each.
3. Print a total line if more than one file is given, like the real `wc` command.

## Summary

In this lab, you learned how to:
- Read program arguments from `std::env::args`
- Open and read a file with `std::fs::read_to_string`
- Exit with a helpful error message when input is invalid

## Next Steps

Continue to [Lab 2: Using clap for Argument Parsing](./lab-2.md) to replace manual argument handling with a full-featured CLI framework.
