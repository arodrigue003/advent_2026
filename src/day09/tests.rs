use crate::common::{test_part_one_common, test_part_two_common};
use crate::day09::Day09;

static INPUT_EXAMPLE_1: &str = include_str!("../../input_examples/day09_01");
static INPUT_EXAMPLE_2: &str = include_str!("../../input_examples/day09_02");

#[test]
fn test_part_one() {
    test_part_one_common(Day09::default(), INPUT_EXAMPLE_1, 290521);
    test_part_one_common(Day09::default(), INPUT_EXAMPLE_2, 1853455);
}

#[test]
fn test_part_two() {
    test_part_two_common(Day09::default(), INPUT_EXAMPLE_1, 662985);
    test_part_two_common(Day09::default(), INPUT_EXAMPLE_2, 2663193);
}
