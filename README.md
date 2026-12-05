# Solution timings

Advent of code 2025 solutions (every time is displayed in microseconds):

| Day | Parse time | Prep time | Part 1 time | Part 2 time | Tot time |
|-----|------------|-----------|-------------|-------------|----------|
|     |            |           |             |             |          |

# Benchmarks

Criterion benchmarks cover the `parse`, `prepare`, `part_1`, and `part_2` stages of every day.

```sh
cargo bench                   # every day and stage
cargo bench -- day05          # one day
cargo bench -- day05/part_1   # one stage
```

Each benchmark uses `inputs/dayXX` when it exists and is non-empty, falling back to
`input_examples/dayXX`. HTML reports are written to `target/criterion/report/index.html`.

# Parsing methods

| day | input example                       | parsing |
|-----|-------------------------------------|---------|
| 05  | `[9] [*9] [/2] [1->9] [oct] [bksp]` | nom     |
