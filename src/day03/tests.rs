use crate::common::{test_part_one_common, test_part_two_common};
use crate::day03::Day03;

static INPUT_EXAMPLE_1: &str = include_str!("../../input_examples/day03");
static INPUT_EXAMPLE_2: &str = include_str!("../../input_examples/day03_02");

#[test]
fn test_part_one() {
    test_part_one_common(Day03::default(), INPUT_EXAMPLE_1, 5);
}

#[test]
fn test_part_two() {
    test_part_two_common(Day03::default(), INPUT_EXAMPLE_2, 6);
}
