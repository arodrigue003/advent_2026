use crate::day10::astar::astar;
use crate::day10::models::Map;

pub fn solve_part_one(maps: &[Map]) -> usize {
    maps.iter()
        .map(|map| {
            map.areas
                .iter()
                .map(|area| astar(area).unwrap())
                .sum::<usize>()
        })
        .product()
}

pub fn solve_part_two(_maps: &[Map]) -> u32 {
    0
}
