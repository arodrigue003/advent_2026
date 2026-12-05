pub fn parse_input(input: String) -> Vec<Vec<i8>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .filter_map(|char| match char {
                    'r' => Some(1),
                    'o' => Some(1 << 1),
                    'y' => Some(1 << 2),
                    'g' => Some(1 << 3),
                    'b' => Some(1 << 4),
                    'v' => Some(1 << 5),
                    '?' => Some(0),
                    _ => None,
                })
                .collect()
        })
        .collect()
}
