# Lab 3: Organizing Code with Modules

In this lab you will split your CLI into a module that contains the business logic, keeping `main.rs` as a thin entry point responsible only for parsing and dispatching.

## Learning Objectives

By the end of this lab, you will be able to:

- Create a module in a separate file with `mod`
- Declare public functions and types with `pub`
- Call module functions from `main.rs`
- Understand when to use `lib.rs` vs a named module file

## Prerequisites

- Completed Lab 2
- Rust toolchain installed

## Key Concepts

- **`mod parser;`**: Tells the compiler to look for `src/parser.rs` (or `src/parser/mod.rs`)
- **`pub`**: Makes a function, struct, or field visible outside its module
- **`pub struct`**: The struct name is public, but its fields are still private unless also marked `pub`
- **Module boundary**: Everything inside a module is private by default — opt-in with `pub`

## Lab Exercises

### Exercise 1: Create a Module File

Create `src/parser.rs`:

```rust
pub struct FileStats {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

pub fn analyze(content: &str) -> FileStats {
    FileStats {
        lines: content.lines().count(),
        words: content.split_whitespace().count(),
        bytes: content.len(),
    }
}
```

### Exercise 2: Declare the Module in main.rs

```rust
mod parser;
```

This must appear at the top of `main.rs`, before any `use` statements that reference the module.

### Exercise 3: Call the Module from main.rs

```rust
let content = std::fs::read_to_string(&args.file).unwrap();
let stats = parser::analyze(&content);

println!("Lines: {}", stats.lines);
println!("Words: {}", stats.words);
println!("Bytes: {}", stats.bytes);
```

### Exercise 4: Run the Example

```bash
cargo run -p modules -- Cargo.toml
```

### Exercise 5: Use with a `use` Import

Instead of writing `parser::analyze`, you can bring the function into scope:

```rust
use parser::analyze;

let stats = analyze(&content);
```

## Challenge

1. Add a `count_non_empty_lines` function to the module and include the result in the output.
2. Add a second module `reporter.rs` that takes a `FileStats` and formats it as a table.
3. Move the error-handling for file reading into a function in `parser.rs`.

## Summary

In this lab, you learned how to:
- Create a module with `mod` and a separate `.rs` file
- Control visibility with `pub` on structs, fields, and functions
- Keep `main.rs` free of business logic

## Next Steps

Continue to [Lab 4: Multi-Subcommand Design](./lab-4.md) to build a CLI with multiple distinct commands.
