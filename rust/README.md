# Advent of Code

My solutions to [Advent of Code](https://adventofcode.com/) challenges in Rust.

## Structure

Each year (`2015`–`2025`) is a member of a single Cargo workspace (`advent-2015`, `advent-2016`, etc.), with each day compiled as a standalone binary and orchestrated via [tinsel](https://github.com/jtdowney/tinsel).

## Running Solutions

```bash
# Run a specific day for a year (fetches input if missing, builds, and runs)
tinsel run 5 --year 2024

# Run the latest day for the latest year
tinsel run

# Benchmark a solution with hyperfine
tinsel bench 5 --year 2024

# Download puzzle input only
tinsel fetch 5 --year 2024
```

## Development

Repository-wide commands are available through [just](https://github.com/casey/just):

```bash
just fmt      # Format all code
just clippy   # Run linter
just test     # Run all tests
```
