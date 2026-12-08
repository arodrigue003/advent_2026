use nom::bytes::tag;
use nom::character::complete::{alpha1, i64, line_ending, space1};
use nom::combinator::{map, opt};
use nom::sequence::delimited;
use nom::{IResult, Parser};

use crate::day08::models::Parameters;

fn parse_seed(input: &str) -> IResult<&str, Vec<char>> {
    map(
        delimited((tag("Seed:"), space1), alpha1, opt(line_ending)),
        |val: &str| val.chars().collect(),
    )
    .parse(input)
}

fn parse_start(input: &str) -> IResult<&str, i64> {
    delimited((tag("Password start:"), space1), i64, opt(line_ending)).parse(input)
}

fn parse_length(input: &str) -> IResult<&str, i64> {
    delimited((tag("Password length:"), space1), i64, opt(line_ending)).parse(input)
}

fn parse_parameters(input: &str) -> IResult<&str, Parameters> {
    map(
        (parse_seed, parse_start, parse_length),
        |(seed, start, length)| Parameters {
            seed,
            start,
            length,
        },
    )
    .parse(input)
}

pub fn parse_input(input: String) -> Parameters {
    let (res, parameters) = parse_parameters.parse(&input).unwrap();
    if !res.is_empty() {
        panic!("Unable to fully parse the input: {}", res);
    }

    parameters
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_seed() {
        assert_eq!(
            parse_seed("Seed: azerty").unwrap(),
            ("", vec!['a', 'z', 'e', 'r', 't', 'y'])
        )
    }

    #[test]
    fn test_parse_start() {
        assert_eq!(parse_start("Password start: 1458").unwrap(), ("", 1458))
    }

    #[test]
    fn test_parse_length() {
        assert_eq!(parse_length("Password length: 16").unwrap(), ("", 16))
    }

    #[test]
    fn test_parse_parameters() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(
            parse_parameters(input).unwrap(),
            (
                "",
                Parameters {
                    seed: vec!['a', 'b', 'c', 'd', 'e'],
                    start: 60,
                    length: 8,
                }
            )
        )
    }
}
