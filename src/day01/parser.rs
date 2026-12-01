pub fn parse_input(input: String) -> Vec<i32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}
