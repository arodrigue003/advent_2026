pub fn parse_input(input: String) -> Vec<i32> {
    input
        .chars()
        .filter_map(|char| match char {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => None,
        })
        .collect()
}
