use petgraph::graph::{NodeIndex, UnGraph};
use rapidhash::RapidHashMap;

#[derive(Debug, Eq, PartialEq)]
pub struct Connection {
    pub node: u32,
    pub neighbors: Vec<u32>,
}

pub struct PreparedDay06 {
    pub graph: UnGraph<u32, i32>,
    pub nodes: Vec<NodeIndex>,
    pub corners: Vec<NodeIndex>,
    pub corner_distances: Vec<RapidHashMap<NodeIndex, i32>>,
    pub max_distance: i32,
    pub is_test: bool,
}
