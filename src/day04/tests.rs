use crate::common::{test_part_one_common, test_part_two_common};
use crate::day04::Day04;

static INPUT_EXAMPLE_01: &str = include_str!("../../input_examples/day04");
static INPUT_EXAMPLE_02: &str = include_str!("../../input_examples/day04_02");

#[test]
fn test_part_one() {
    test_part_one_common(Day04::default(), INPUT_EXAMPLE_01, 16);
}

#[test]
fn test_part_two() {
    test_part_two_common(Day04::default(), INPUT_EXAMPLE_02, 16);
}
