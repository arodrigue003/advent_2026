use crate::day10::astar::{astar, parallel_astar};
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

pub fn solve_part_two(maps: &[Map]) -> usize {
    maps.iter()
        .map(|map| parallel_astar(map).unwrap())
        .product()
}
