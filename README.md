# Advent of Code 2026

Rust solutions, one day at a time.

## Layout

```
src/bin/dayNN.rs    solution for each day
inputs/dayNN.txt    puzzle input (gitignored)
template.rs         starting point for a new day
```

## Running

```
cargo run --release --bin day01
cargo test --bin day01
```

## New day

```
cp template.rs src/bin/day02.rs
```

Save the puzzle input as `inputs/day02.txt`. The input path comes from the binary's name, so the template needs no edits.
