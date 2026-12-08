use rapidhash::{HashMapExt, RapidHashMap};

use crate::day07::models::Instruction;

pub fn solve_part_one(lines: &RapidHashMap<String, Instruction>) -> i128 {
    let mut cache = RapidHashMap::new();
    let coordinates = get_coordinate("SHOVEL", lines, &mut cache);
    println!("{:?}", coordinates);
    coordinates.0 as i128 * 10_000_000 + coordinates.1 as i128
}

pub fn solve_part_two(_lines: &RapidHashMap<String, Instruction>) -> i128 {
    // let mut cache = RapidHashMap::new();
    // let coordinates = get_coordinate("X", lines, &mut cache);
    // println!("{:?}", coordinates);
    0
}

fn get_coordinate<'a>(
    target: &'a str,
    lines: &'a RapidHashMap<String, Instruction>,
    cache: &mut RapidHashMap<&'a str, (i32, i32)>,
) -> (i32, i32) {
    // Check if the value is already known
    if let Some(coordinates) = cache.get(target) {
        return *coordinates;
    }

    // Get the operation of this target. We assume it exists or else it is broken
    let instruction = lines.get(target).unwrap();
    let coordinates = match instruction {
        Instruction::At(x, y) => (*x, *y),
        Instruction::Offset(x, y, other) => {
            let other_coordinates = get_coordinate(other, lines, cache);
            (other_coordinates.0 + x, other_coordinates.1 + y)
        }
        Instruction::Between(first, second) => {
            let first_coordinates = get_coordinate(first, lines, cache);
            let second_coordinates = get_coordinate(second, lines, cache);
            (
                (first_coordinates.0 + second_coordinates.0) / 2,
                (first_coordinates.1 + second_coordinates.1) / 2,
            )
        }
    };

    // Update the cache
    cache.insert(target, coordinates);

    coordinates
}
