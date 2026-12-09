mod logic;
mod models;
mod parser;

#[cfg(test)]
mod tests;

use crate::day06::logic::{prepare, solve_part_one, solve_part_two};
use crate::day06::models::{Connection, PreparedDay06};
use crate::day06::parser::parse_input;
use crate::models::AdventSolution;

#[derive(Default)]
pub struct Day06 {
    parsed_data: Option<Vec<Connection>>,
    prepared_data: Option<PreparedDay06>,
}

impl AdventSolution for Day06 {
    fn parse(&mut self, _data: String) {
        self.parsed_data = Some(parse_input(_data));
    }

    fn prepare(&mut self) {
        self.prepared_data = Some(prepare(self.parsed_data.as_ref().unwrap()));
    }

    fn solve_part_one(&mut self) -> i128 {
        solve_part_one(self.prepared_data.as_ref().unwrap()) as i128
    }

    fn solve_part_two(&mut self) -> i128 {
        solve_part_two(self.prepared_data.as_ref().unwrap()) as i128
    }
}
