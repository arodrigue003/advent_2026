use std::ops::RangeInclusive;

use crate::day11::models::Instruction;

pub fn solve_part_one(instructions: &[Instruction]) -> i64 {
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.evaluate(acc);
    }

    acc
}

pub fn solve_part_two(instructions: &[Instruction]) -> i64 {
    let mut accs = vec![2026..=2026];

    for instruction in instructions.iter().rev() {
        let mut next = Vec::with_capacity(accs.len() * 2);
        for target in accs.into_iter() {
            next.extend(instruction.evaluate_backward(target));
        }
        accs = merge(next);
    }

    accs.iter()
        .map(|range| range.end() - range.start() + 1)
        .sum()
}

fn merge(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    ranges.sort_by_key(|range| *range.start());

    let mut merged: Vec<RangeInclusive<i64>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match merged.last_mut() {
            Some(last) if *range.start() <= last.end() + 1 => {
                if range.end() > last.end() {
                    *last = *last.start()..=*range.end();
                }
            }
            _ => merged.push(range),
        }
    }

    merged
}
