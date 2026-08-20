# Wolfram Elementary Automata

A small one-day Rust project that generates Wolfram Elementary Cellular Automata in the terminal.

## Usage
cargo run -- <rule> <rows> <columns> <random>

Example:

cargo run -- 30 80 80 false

Arguments:

- rule: Rule number (0–255)
- rows: Number of rows
- columns: Number of columns
- random: Use a random first row (true/false)

The program supports both a single centred starting cell and a randomly generated starting row.

Built as a small Rust learning excercise
