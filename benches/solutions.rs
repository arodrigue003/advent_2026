use std::fs;
use std::path::Path;

use advent_2026::day01::Day01;
use advent_2026::day02::Day02;
use advent_2026::day03::Day03;
use advent_2026::day04::Day04;
use advent_2026::day05::Day05;
use advent_2026::day06::Day06;
use advent_2026::day07::Day07;
use advent_2026::day08::Day08;
use advent_2026::day09::Day09;
use advent_2026::day10::Day10;
use advent_2026::day11::Day11;
use advent_2026::day12::Day12;
use advent_2026::models::AdventSolution;
use criterion::{criterion_group, criterion_main, BatchSize, Criterion};

fn load_input(day: usize) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        root.join(format!("inputs/day{day:02}")),
        root.join(format!("input_examples/day{day:02}")),
    ];

    for path in candidates {
        if let Ok(data) = fs::read_to_string(&path) {
            if !data.is_empty() {
                return data;
            }
        }
    }

    String::new()
}

fn bench_solution<S>(c: &mut Criterion, name: &str, input: &str)
where
    S: AdventSolution + Default,
{
    let mut group = c.benchmark_group(name);

    // The input clone and solution construction are setup, so they are not
    // included in the measured parse time.
    group.bench_function("parse", |b| {
        b.iter_batched(
            || (S::default(), input.to_owned()),
            |(mut solution, data)| {
                solution.parse(data);
                std::hint::black_box(solution);
            },
            BatchSize::SmallInput,
        );
    });

    // Prepare the solution once for the part 1 and part 2 benchmarks.
    let mut solution = S::default();
    solution.parse(input.to_owned());

    group.bench_function("prepare", |b| {
        b.iter(|| solution.prepare());
    });

    group.bench_function("part_1", |b| {
        b.iter(|| std::hint::black_box(solution.solve_part_one()));
    });

    group.bench_function("part_2", |b| {
        b.iter(|| std::hint::black_box(solution.solve_part_two()));
    });

    group.finish();
}

macro_rules! bench_day {
    ($name:ident, $ty:ty, $day:literal) => {
        fn $name(c: &mut Criterion) {
            let input = load_input($day);
            bench_solution::<$ty>(c, stringify!($name), &input);
        }
    };
}

bench_day!(day01, Day01, 1);
bench_day!(day02, Day02, 2);
bench_day!(day03, Day03, 3);
bench_day!(day04, Day04, 4);
bench_day!(day05, Day05, 5);
bench_day!(day06, Day06, 6);
bench_day!(day07, Day07, 7);
bench_day!(day08, Day08, 8);
bench_day!(day09, Day09, 9);
bench_day!(day10, Day10, 10);
bench_day!(day11, Day11, 11);
bench_day!(day12, Day12, 12);

criterion_group!(
    benches, day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12,
);
criterion_main!(benches);
