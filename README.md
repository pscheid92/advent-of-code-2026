# Advent of Code 2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

## Layout

- `src/bin/dayNN.rs`: one binary per day, with `part1` and `part2` functions and tests against the puzzle's example.
- `src/lib.rs`: helpers shared between days.
- `inputs/dayNN.txt`: puzzle inputs, embedded at compile time with `include_str!`. They are not committed, so download your own from the puzzle page before building a day.

## Usage

Run a day:

```bash
cargo run --release --bin day01
```

Run a day's tests:

```bash
cargo test --bin day01
```

Run all tests:

```bash
cargo test
```

## Progress

| Day | Part 1 | Part 2 |
| --- | ------ | ------ |
| 01  | ✅     | ✅     |
| 02  | ✅     | ✅     |
