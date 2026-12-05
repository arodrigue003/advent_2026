use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::char;
use nom::character::complete::{line_ending, space1, u32};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::{delimited, terminated};
use nom::{IResult, Parser};

use crate::day05::models::Button;

// Parse [0-9]
pub fn parse_append(input: &str) -> IResult<&str, Button> {
    delimited(char('['), u32, char(']'))
        .map(Button::Append)
        .parse(input)
}

// Parse [*0-9]
fn parse_multiply(input: &str) -> IResult<&str, Button> {
    delimited(tag("[*"), u32, char(']'))
        .map(Button::Multiply)
        .parse(input)
}

// Parse [/0-9]
fn parse_divide(input: &str) -> IResult<&str, Button> {
    delimited(tag("[/"), u32, char(']'))
        .map(Button::Divide)
        .parse(input)
}

// Parse [0-9->0-9]
fn parse_replace(input: &str) -> IResult<&str, Button> {
    map(
        (char('['), u32, tag("->"), u32, char(']')),
        |(_, a, _, b, _)| Button::Replace(a, b),
    )
    .parse(input)
}

// Parse [oct]
fn parse_oct(input: &str) -> IResult<&str, Button> {
    map(tag("[oct]"), |_| Button::Octal).parse(input)
}

// Parse [bksp]
fn parse_bksp(input: &str) -> IResult<&str, Button> {
    map(tag("[bksp]"), |_| Button::Bksp).parse(input)
}

pub fn parse_button(input: &str) -> IResult<&str, Button> {
    alt((
        parse_append,
        parse_multiply,
        parse_divide,
        parse_replace,
        parse_oct,
        parse_bksp,
    ))
    .parse(input)
}

pub fn parse_input(input: String) -> Vec<Button> {
    let (res, rotations) = terminated(separated_list1(space1, parse_button), line_ending)
        .parse(&input)
        .unwrap();
    if !res.is_empty() {
        panic!("Unable to fully parse the input: {}", res);
    }

    rotations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_append() {
        assert_eq!(parse_append("[8]").unwrap(), ("", Button::Append(8)));
    }

    #[test]
    fn test_parse_multiply() {
        assert_eq!(parse_multiply("[*8]").unwrap(), ("", Button::Multiply(8)));
    }

    #[test]
    fn test_parse_divide() {
        assert_eq!(parse_divide("[/8]").unwrap(), ("", Button::Divide(8)));
    }

    #[test]
    fn test_parse_replace() {
        assert_eq!(
            parse_replace("[4->8]").unwrap(),
            ("", Button::Replace(4, 8))
        );
    }

    #[test]
    fn test_parse_oct() {
        assert_eq!(parse_oct("[oct]").unwrap(), ("", Button::Octal));
    }

    #[test]
    fn test_parse_bksp() {
        assert_eq!(parse_bksp("[bksp]").unwrap(), ("", Button::Bksp));
    }

    #[test]
    fn test_parse_button() {
        assert_eq!(parse_button("[8]").unwrap(), ("", Button::Append(8)));
        assert_eq!(parse_button("[*8]").unwrap(), ("", Button::Multiply(8)));
        assert_eq!(parse_button("[/8]").unwrap(), ("", Button::Divide(8)));
        assert_eq!(parse_button("[4->8]").unwrap(), ("", Button::Replace(4, 8)));
        assert_eq!(parse_button("[oct]").unwrap(), ("", Button::Octal));
        assert_eq!(parse_button("[bksp]").unwrap(), ("", Button::Bksp));
    }
}
