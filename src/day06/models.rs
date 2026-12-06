#[derive(Debug, Eq, PartialEq)]
pub struct Connection {
    pub node: u32,
    pub neighbors: Vec<u32>
}

