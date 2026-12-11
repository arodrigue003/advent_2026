use rangemap::RangeInclusiveSet;

use crate::day11::models::Instruction;

pub fn solve_part_one(instructions: &[Instruction]) -> i64 {
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.evaluate(acc);
    }

    acc
}

pub fn solve_part_two(instructions: &[Instruction]) -> i64 {
    let mut accs = RangeInclusiveSet::new();
    accs.insert(2026..=2026);

    for instruction in instructions.iter().rev() {
        accs = accs
            .into_iter()
            .flat_map(|target| instruction.evaluate_backward(target))
            .collect();
    }

    accs.iter()
        .map(|range| range.end() - range.start() + 1)
        .sum()
}
