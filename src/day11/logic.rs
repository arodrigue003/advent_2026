use crate::day11::models::Operation;

pub fn solve_part_one(operations: &[Operation]) -> i64 {
    let mut acc = 2026;
    for operation in operations {
        acc = operation.evaluate(acc);
    }

    acc
}

pub fn solve_part_two(_operations: &[Operation]) -> u32 {
    0
}
