use std::hash::{DefaultHasher, Hash, Hasher};

use crate::day08::models::Parameters;

/// Given a position in the expanded password, compute the size of the copy that created it.
/// To do that we now that:
/// * first seed_length chars are part of the seed.
/// * After that, bracket length does 1->2->3->4.
///
/// We can conclude that the bracket of size n is between `seed_length + (n-1)*n/2` and
/// `seed_length + n*(n+1)/2`.
///
/// The computed value is the result of solving the inequation n*(n+1)/2 >= pos with a seed_length
/// offset.
pub fn get_bracket_length(position: i64, parameters: &Parameters) -> i64 {
    // First remove seed_length for the bracket computation
    let offset = position - parameters.seed.len() as i64;

    if offset < 0 {
        return 0;
    }

    // Now compute n
    (1 + (1 + 8 * offset).isqrt()) / 2
}

/// Given a position in the expanded password, trace its value back to the seed.
///
/// To do that, we first determinate the size of the copy `n` that created this part of the world.
/// We now know that position was the `position - (n-1)*n/2 - seed_length` th char that was copied
/// during this operation.
///
/// We know that the copy of size n starts at offset n-1: first copy starts at 0, second one at 1...
/// Since copy is reversed the copy_offset position correspond to the `n - copy_offset - 1`
/// position in this copy buffer.
/// So position character is the copy of the character at `2n - copy_offset - 2`
pub fn get_value(position: i64, parameters: &Parameters) -> char {
    if position < parameters.seed.len() as i64 {
        return parameters.seed[position as usize];
    }

    // Compute copy size
    let n = get_bracket_length(position, parameters);

    // Get the offset of position in the copy
    let copy_offset = position - (n - 1) * n / 2 - parameters.seed.len() as i64;

    // Compute the source char position
    let source_char_position = 2 * n - copy_offset - 2;

    // return the value recursively
    get_value(source_char_position, parameters)
}

fn get_password(parameters: &Parameters) -> String {
    // Call get_value for each char we want to determinate, we start at 0 while first letter
    // is at offset 1 in the challenge, this explains the `-1`
    (parameters.start - 1..parameters.start + parameters.length - 1)
        .into_iter()
        .map(|position| get_value(position, parameters))
        .collect()
}

/// This is only used to have a testable value
fn calculate_hash<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

pub fn solve_part_one(parameters: &Parameters) -> u64 {
    let result = get_password(parameters);
    println!("Day 08 part 01 solution: {}", result);
    calculate_hash(&result)
}

pub fn solve_part_two(parameters: &Parameters) -> u64 {
    // Create a new parameter for this part
    let new_parameters = Parameters {
        seed: parameters.seed.clone(),
        start: parameters.start + 100_000_000_000_000,
        length: parameters.length,
    };
    let result = get_password(&new_parameters);
    println!("Day 08 part 02 solution: {}", result);
    calculate_hash(&result)
}

#[cfg(test)]
mod tests {
    use crate::day08::logic::get_bracket_length;
    use crate::day08::models::Parameters;

    #[test]
    fn bracket_boundaries() {
        let p = Parameters {
            seed: vec!['a', 'b', 'c', 'd', 'e'],
            start: 0,
            length: 0,
        };
        for (pos, expected) in [
            (5, 1),
            (6, 2),
            (7, 2),
            (8, 3),
            (10, 3),
            (11, 4),
            (14, 4),
            (15, 5),
            (19, 5),
            (20, 6),
            (25, 6),
            (26, 7),
            (32, 7),
            (33, 8),
            (40, 8),
            (41, 9),
            (49, 9),
            (50, 10),
            (59, 10),
            (60, 11),
            (70, 11),
        ] {
            assert_eq!(get_bracket_length(pos, &p), expected, "pos {pos}");
        }
        assert_eq!(get_bracket_length(0, &p), 0);
    }
}
