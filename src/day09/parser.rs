use crate::day09::models::Mainboard;

pub fn parse_input(input: String) -> Mainboard {
    Mainboard::new(
        input
            .lines()
            .map(|line| line.chars().map(From::from).collect())
            .collect(),
    )
}
