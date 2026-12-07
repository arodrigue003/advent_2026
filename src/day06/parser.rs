use nom::character::complete::{char, line_ending, u32};
use nom::combinator::{map, opt};
use nom::multi::{many1, separated_list1};
use nom::{IResult, Parser};

use crate::day06::models::Connection;

fn parse_connection(input: &str) -> IResult<&str, Connection> {
    map(
        (
            u32,
            char('-'),
            separated_list1(char(','), u32),
            opt(line_ending),
        ),
        |(node, _, neighbors, _)| Connection { node, neighbors },
    )
    .parse(input)
}

pub fn parse_input(input: String) -> Vec<Connection> {
    let (res, connections) = many1(parse_connection).parse(&input).unwrap();
    if !res.is_empty() {
        panic!("Unable to fully parse the input: {}", res);
    }

    connections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_connection() {
        assert_eq!(
            parse_connection("5-7,6,2").unwrap(),
            (
                "",
                Connection {
                    node: 5,
                    neighbors: vec![7, 6, 2],
                }
            )
        )
    }
}
