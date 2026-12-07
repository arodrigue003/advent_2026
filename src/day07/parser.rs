use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::char;
use nom::character::complete::{alpha1, i32, line_ending, space1};
use nom::combinator::{map, opt};
use nom::multi::many1;
use nom::sequence::preceded;
use nom::{IResult, Parser};
use rapidhash::RapidHashMap;

use crate::day07::models::Instruction;

fn parse_at(input: &str) -> IResult<&str, Instruction> {
    map(
        preceded((tag("is at"), space1), (i32, char(','), i32)),
        |(first, _, second)| Instruction::At(first, second),
    )
    .parse(input)
}

fn parse_between(input: &str) -> IResult<&str, Instruction> {
    map(
        preceded((tag("is between"), space1), (alpha1, tag(" and "), alpha1)),
        |(first, _, second): (&str, _, &str)| {
            Instruction::Between(first.to_string(), second.to_string())
        },
    )
    .parse(input)
}

fn parse_offset(input: &str) -> IResult<&str, Instruction> {
    map(
        preceded(
            (tag("is"), space1),
            (i32, char(','), i32, tag(" from "), alpha1),
        ),
        |(first, _, second, _, position): (i32, _, i32, _, &str)| {
            Instruction::Offset(first, second, position.to_string())
        },
    )
    .parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    alt((parse_at, parse_offset, parse_between)).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, (String, Instruction)> {
    map(
        (alpha1, space1, parse_instruction, opt(line_ending)),
        |(position, _, instruction, _): (&str, _, Instruction, _)| {
            (position.to_string(), instruction)
        },
    )
    .parse(input)
}

pub fn parse_input(input: String) -> RapidHashMap<String, Instruction> {
    let (res, lines) = many1(parse_line).parse(&input).unwrap();
    if !res.is_empty() {
        panic!("Unable to fully parse the input: {}", res);
    }

    lines.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_at() {
        assert_eq!(
            parse_at("is at 10606,13707").unwrap(),
            ("", Instruction::At(10606, 13707))
        );
    }

    #[test]
    fn test_parse_between() {
        assert_eq!(
            parse_between("is between F and C").unwrap(),
            ("", Instruction::Between("F".to_string(), "C".to_string()))
        );
    }

    #[test]
    fn test_parse_offset() {
        assert_eq!(
            parse_offset("is +17,-161 from A").unwrap(),
            ("", Instruction::Offset(17, -161, "A".to_string()))
        );
    }

    #[test]
    fn test_parse_instruction() {
        assert_eq!(
            parse_instruction("is at 10606,13707").unwrap(),
            ("", Instruction::At(10606, 13707))
        );
        assert_eq!(
            parse_instruction("is between F and C").unwrap(),
            ("", Instruction::Between("F".to_string(), "C".to_string()))
        );
        assert_eq!(
            parse_instruction("is +17,-161 from A").unwrap(),
            ("", Instruction::Offset(17, -161, "A".to_string()))
        )
    }

    #[test]
    fn test_parse_line() {
        assert_eq!(
            parse_line("A is at 10606,13707").unwrap(),
            ("", ("A".to_string(), Instruction::At(10606, 13707)))
        );
        assert_eq!(
            parse_line("B is between F and C").unwrap(),
            (
                "",
                (
                    "B".to_string(),
                    Instruction::Between("F".to_string(), "C".to_string())
                )
            )
        );
        assert_eq!(
            parse_line("C is +17,-161 from A").unwrap(),
            (
                "",
                (
                    "C".to_string(),
                    Instruction::Offset(17, -161, "A".to_string())
                )
            )
        )
    }
}
