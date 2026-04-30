// Lesson 1.1 — Your First CLI in Rust
// Demonstrates: reading std::env args, opening a file, counting lines.

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: first-cli <file>");
        std::process::exit(1);
    }

    let path = &args[1];
    let content = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error reading {path}: {e}");
        std::process::exit(1);
    });

    let lines = content.lines().count();
    let words = content.split_whitespace().count();
    let bytes = content.len();

    println!("{lines} lines  {words} words  {bytes} bytes  {path}");
}
