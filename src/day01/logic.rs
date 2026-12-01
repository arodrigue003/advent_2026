use std::collections::HashMap;

pub fn prepare(data: &[i32]) -> Vec<(i32, i32)> {
    let mut occurrences: HashMap<i32, i32> = HashMap::new();

    for id in data {
        *occurrences.entry(*id).or_default() += 1;
    }

    let mut occurrences: Vec<_> = occurrences
        .into_iter()
        .map(|(id, count)| (count, id))
        .collect();
    occurrences.sort();

    occurrences
}

pub fn solve_part_one(occurrences: &[(i32, i32)]) -> i32 {
    occurrences[occurrences.len() - 1].1
        * occurrences[occurrences.len() - 2].1
        * occurrences[occurrences.len() - 3].1
}

pub fn solve_part_two(occurrences: &[(i32, i32)]) -> i32 {
    occurrences[0].1 * occurrences[1].1 * occurrences[2].1
}
