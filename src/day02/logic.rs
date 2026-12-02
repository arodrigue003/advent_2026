pub fn solve_part_one(data: &[i32]) -> i32 {
    data.iter()
        .fold((0, 0), |(pos, acc), target| {
            (*target, acc + (*target - pos - 1).rem_euclid(6) + 1)
        })
        .1
}

pub fn solve_part_two(data: &[i32]) -> i32 {
    let mut counts = [0; 6];
    for target in data {
        counts[*target as usize] += 1;
    }
    std::iter::once((0, &counts[0]))
        .chain(counts.iter().enumerate().skip(1).rev())
        .filter(|(_, count)| **count != 0)
        .fold((0, 0), |(pos, acc), (target, count)| {
            (
                target as i32,
                acc + 6 * (count - 1) + (target as i32 - pos - 1).rem_euclid(6) + 1,
            )
        })
        .1
}
