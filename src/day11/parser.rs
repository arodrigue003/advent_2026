use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{char, i64, line_ending, space1};
use nom::combinator::{map, opt};
use nom::multi::many1;
use nom::sequence::preceded;
use nom::{IResult, Parser};

use crate::day11::models::{
    Comparison, ComparisonOperator, Instruction, Operand, Operation, Operator,
};

fn parse_operand(input: &str) -> IResult<&str, Operand> {
    alt((
        map(tag("acc"), |_| Operand::Acc),
        map(i64, Operand::Constant),
    ))
    .parse(input)
}

fn parse_operator(input: &str) -> IResult<&str, Operator> {
    alt((
        map(char('+'), |_| Operator::Addition),
        map(char('-'), |_| Operator::Substraction),
    ))
    .parse(input)
}

fn parse_comparison_operator(input: &str) -> IResult<&str, ComparisonOperator> {
    alt((
        map(char('>'), |_| ComparisonOperator::Superior),
        map(char('<'), |_| ComparisonOperator::Inferior),
    ))
    .parse(input)
}

fn parse_comparison(input: &str) -> IResult<&str, Comparison> {
    map(
        (
            parse_operand,
            space1,
            parse_comparison_operator,
            space1,
            parse_operand,
        ),
        |(left, _, comparison_operator, _, right)| Comparison {
            left,
            comparison_operator,
            right,
        },
    )
    .parse(input)
}

fn parse_condition(input: &str) -> IResult<&str, Comparison> {
    preceded((space1, tag("if"), space1), parse_comparison).parse(input)
}

fn parse_operation(input: &str) -> IResult<&str, Operation> {
    map(
        (parse_operand, space1, parse_operator, space1, parse_operand),
        |(left, _, operator, _, right)| Operation {
            left,
            operator,
            right,
        },
    )
    .parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    map(
        (
            tag("acc"),
            space1,
            char('='),
            space1,
            parse_operation,
            opt(parse_condition),
            opt(line_ending),
        ),
        |(_, _, _, _, operation, condition, _)| Instruction {
            operation,
            condition,
        },
    )
    .parse(input)
}

pub fn parse_input(input: String) -> Vec<Instruction> {
    let (res, instructions) = many1(parse_instruction).parse(&input).unwrap();
    if !res.is_empty() {
        panic!("Unable to fully parse the input: {}", res);
    }

    instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_operand() {
        assert_eq!(parse_operand("acc").unwrap(), ("", Operand::Acc));
        assert_eq!(parse_operand("-42").unwrap(), ("", Operand::Constant(-42)));
        assert_eq!(
            parse_operand("1538").unwrap(),
            ("", Operand::Constant(1538))
        );
    }

    #[test]
    fn test_parse_operator() {
        assert_eq!(parse_operator("+").unwrap(), ("", Operator::Addition));
        assert_eq!(parse_operator("-").unwrap(), ("", Operator::Substraction));
    }

    #[test]
    fn test_parse_comparison() {
        assert_eq!(
            parse_comparison("acc < 460").unwrap(),
            (
                "",
                Comparison {
                    left: Operand::Acc,
                    comparison_operator: ComparisonOperator::Inferior,
                    right: Operand::Constant(460),
                }
            )
        );
    }

    #[test]
    fn test_parse_operation() {
        assert_eq!(
            parse_operation("acc + 48").unwrap(),
            (
                "",
                Operation {
                    left: Operand::Acc,
                    operator: Operator::Addition,
                    right: Operand::Constant(48),
                }
            )
        );
        assert_eq!(
            parse_operation("1538 - acc").unwrap(),
            (
                "",
                Operation {
                    left: Operand::Constant(1538),
                    operator: Operator::Substraction,
                    right: Operand::Acc,
                }
            )
        );
        assert_eq!(
            parse_operation("acc + -8").unwrap(),
            (
                "",
                Operation {
                    left: Operand::Acc,
                    operator: Operator::Addition,
                    right: Operand::Constant(-8),
                }
            )
        );
    }

    #[test]
    fn test_parse_instruction() {
        assert_eq!(
            parse_instruction("acc = acc + 48 if acc < 460").unwrap(),
            (
                "",
                Instruction {
                    operation: Operation {
                        left: Operand::Acc,
                        operator: Operator::Addition,
                        right: Operand::Constant(48),
                    },
                    condition: Some(Comparison {
                        left: Operand::Acc,
                        comparison_operator: ComparisonOperator::Inferior,
                        right: Operand::Constant(460),
                    }),
                }
            )
        );
        assert_eq!(
            parse_instruction("acc = 1538 - acc").unwrap(),
            (
                "",
                Instruction {
                    operation: Operation {
                        left: Operand::Constant(1538),
                        operator: Operator::Substraction,
                        right: Operand::Acc,
                    },
                    condition: None,
                }
            )
        );
        assert_eq!(
            parse_instruction("acc = acc + -8 if acc > 1554").unwrap(),
            (
                "",
                Instruction {
                    operation: Operation {
                        left: Operand::Acc,
                        operator: Operator::Addition,
                        right: Operand::Constant(-8),
                    },
                    condition: Some(Comparison {
                        left: Operand::Acc,
                        comparison_operator: ComparisonOperator::Superior,
                        right: Operand::Constant(1554),
                    }),
                }
            )
        );
    }
}
