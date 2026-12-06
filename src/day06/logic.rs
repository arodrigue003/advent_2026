use crate::day06::models::{Connection, PreparedDay06};
use petgraph::algo::{astar, dijkstra};
use petgraph::graph::{NodeIndex, UnGraph};
#[allow(unused_imports)]
use petgraph::dot::Dot;
use petgraph::Graph;
use rapidhash::{HashMapExt, RapidHashMap, RapidHashSet};

const TEST_FIRST_NODE_COORDS: [(i32, i32); 3] = [(11, 20), (10, 22), (12, 20)];
const REAL_FIRST_NODE_COORDS: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];
const TEST_TARGET_NODE: u32 = 7;
const REAL_TARGET_NODE: u32 = 2026;

pub fn prepare(connections: &[Connection]) -> PreparedDay06 {
    // Create an undirected graph

    // 1. Compute how many nodes will be required
    let node_count = connections
        .iter()
        .flat_map(|connection| std::iter::once(&connection.node).chain(connection.neighbors.iter()))
        .max()
        .unwrap()
        .to_owned();

    // 2. Create the graph
    let mut graph: UnGraph<u32, i32> = Graph::new_undirected();

    // 3. Create graph nodes
    let nodes: Vec<_> = (0..=node_count)
        .into_iter()
        .map(|node| graph.add_node(node))
        .collect();

    for connection in connections {
        let node = nodes[connection.node as usize];
        for neighbor in &connection.neighbors {
            let neighbor = nodes[*neighbor as usize];
            graph.add_edge(node, neighbor, 1);
        }
    }

    // Display the graph
    // println!("{:?}", Dot::with_config(&graph, &[]));

    // 1. Look for corners (theses are the node with exactly two neighbors
    let corners: Vec<_> = nodes
        .iter()
        .filter(|node| graph.neighbors(**node).count() == 2)
        .copied()
        .collect();

    // 2. Ensure that we have exactly 4 corners
    assert_eq!(corners.len(), 4, "The grid must have four corners");

    // 3. Compute the distance of every corner to every other nodes of the graph
    let corner_distances: Vec<RapidHashMap<NodeIndex, i32>> = corners
        .iter()
        .map(|corner| {
            dijkstra(&graph, *corner, None, |_| 1)
                .into_iter()
                .collect()
        })
        .collect();

    // 4. Get the maximal distance between 2 corner
    let mut max_distance = 0;
    for distances in &corner_distances {
        for corner in &corners {
            if distances[corner] > max_distance {
                max_distance = distances[corner];
            }
        }
    }

    PreparedDay06 {
        graph,
        nodes,
        corners,
        corner_distances,
        max_distance,
        is_test: connections.len() < 100,
    }
}

pub fn solve_part_one(prepared: &PreparedDay06) -> u32 {
    let middle_distance = prepared.max_distance / 2;

    // The middle is the only node that is at max_distance / 2 of each edge
    let mut candidates: RapidHashMap<_, i32> = RapidHashMap::new();
    for distances in &prepared.corner_distances {
        for (node, dist) in distances {
            if *dist == middle_distance {
                *candidates.entry(*node).or_default() += 1;
            }
        }
    }

    let middle = candidates
        .iter()
        .find(|(_, repetition)| **repetition == 4)
        .unwrap()
        .0;
    *prepared.graph.node_weight(*middle).unwrap()
}

pub fn solve_part_two(prepared: &PreparedDay06) -> u32 {
    let middle_distance = prepared.max_distance / 2;
    let (first_node_coords, target_node) = if prepared.is_test {
        (TEST_FIRST_NODE_COORDS, TEST_TARGET_NODE)
    } else {
        (REAL_FIRST_NODE_COORDS, REAL_TARGET_NODE)
    };

    // Part 2
    // 1. Locate borders

    // 1.1. Compute borders
    let mut borders: Vec<RapidHashSet<_>> = vec![];
    for i in 0..4 {
        for j in i..4 {
            if prepared.corner_distances[i][&prepared.corners[j]] == middle_distance {
                borders.push(
                    astar(
                        &prepared.graph,
                        prepared.corners[i],
                        |finish| finish == prepared.corners[j],
                        |_| 1,
                        |_| 0,
                    )
                    .unwrap()
                    .1
                    .into_iter()
                    .collect(),
                );
            }
        }
    }
    assert_eq!(borders.len(), 4, "The grid must have four borders");

    // 1.2. Compute distance matrix for the three given points
    let first_distances: Vec<_> = (1..=3)
        .into_iter()
        .map(|node| dijkstra(&prepared.graph, prepared.nodes[node], None, |_| 1))
        .collect();

    // Offsets of node 2 and node 3 relative to node 1
    let (x1, y1) = first_node_coords[0];
    let (x2, y2) = first_node_coords[1];
    let (x3, y3) = first_node_coords[2];
    let dx2 = x2 - x1;
    let dy2 = y2 - y1;
    let dx3 = x3 - x1;
    let dy3 = y3 - y1;

    // 1.3. For each border look for the closest point from each known node to determinate border pos
    // If top border is at x from 1, it is at x+dx2 from 2 and at x+dx3 from 3.
    // If left border is at x from 1, it is at x+dy2 from 2 and at x+dy3 from 3.
    // If bot border is at x from 1, it is at x-dx2 from 2 and at x-dx3 from 3.
    // If right border is at x from 1, it is at x-dy2 from 2 and at x-dy3 from 3.
    let mut x_min = (0, i32::MAX);
    let mut x_max = (0, i32::MAX);
    let mut y_min = (0, i32::MAX);
    let mut y_max = (0, i32::MAX);
    for (i, border) in borders.iter().enumerate() {
        let n1_distance = border
            .iter()
            .map(|node| first_distances[0][node])
            .min()
            .unwrap();
        let n2_distance = border
            .iter()
            .map(|node| first_distances[1][node])
            .min()
            .unwrap();
        let n3_distance = border
            .iter()
            .map(|node| first_distances[2][node])
            .min()
            .unwrap();
        if n2_distance == n1_distance + dx2 && n3_distance == n1_distance + dx3 {
            // top
            x_min = (i, x1 - n1_distance);
        } else if n2_distance == n1_distance + dy2 && n3_distance == n1_distance + dy3 {
            // left
            y_min = (i, y1 - n1_distance);
        } else if n2_distance == n1_distance - dx2 && n3_distance == n1_distance - dx3 {
            // bot
            x_max = (i, x1 + n1_distance);
        } else if n2_distance == n1_distance - dy2 && n3_distance == n1_distance - dy3 {
            // right
            y_max = (i, y1 + n1_distance);
        }
    }
    assert_ne!(x_min.1, i32::MAX, "unable to find top border");
    assert_ne!(x_max.1, i32::MAX, "unable to find bot border");
    assert_ne!(y_min.1, i32::MAX, "unable to find left border");
    assert_ne!(y_max.1, i32::MAX, "unable to find right border");

    // 2. Compute the position of corners
    let top_left = (
        borders[x_min.0]
            .intersection(&borders[y_min.0])
            .next()
            .unwrap(),
        (x_min.1, y_min.1),
    );
    let top_right = (
        borders[x_min.0]
            .intersection(&borders[y_max.0])
            .next()
            .unwrap(),
        (x_min.1, y_max.1),
    );
    let bot_left = (
        borders[x_max.0]
            .intersection(&borders[y_min.0])
            .next()
            .unwrap(),
        (x_max.1, y_min.1),
    );
    let bot_right = (
        borders[x_max.0]
            .intersection(&borders[y_max.0])
            .next()
            .unwrap(),
        (x_max.1, y_max.1),
    );

    // 3. Triangulate target
    let target_index = prepared.nodes[target_node as usize];
    let mut candidates: RapidHashMap<_, i32> = RapidHashMap::new();
    let corners_with_distance = vec![top_left, top_right, bot_left, bot_right];
    for (corner, coordinate) in corners_with_distance {
        let corner_index = prepared
            .corners
            .iter()
            .position(|n| n == corner)
            .unwrap();
        let distance = &prepared.corner_distances[corner_index];
        let distance_to_target = distance[&target_index];

        if distance_to_target == 0 {
            // A diamond with a radius of 0 is only the point itself
            *candidates.entry(coordinate).or_default() += 1;
        } else {
            // Now create the list of position where the target could be at this distance
            for i in 0..distance_to_target {
                // 1. Top right diagonal
                *candidates
                    .entry((coordinate.0 - distance_to_target + i, coordinate.1 + i))
                    .or_default() += 1;
                // 2. Bot right diagonal
                *candidates
                    .entry((coordinate.0 + i, coordinate.1 + distance_to_target - i))
                    .or_default() += 1;
                // 3. Bot left diagonal
                *candidates
                    .entry((coordinate.0 + distance_to_target - i, coordinate.1 - i))
                    .or_default() += 1;
                // 4. top left diagonal
                *candidates
                    .entry((coordinate.0 - i, coordinate.1 - distance_to_target + i))
                    .or_default() += 1;
            }
        }
    }
    // points that are present for times are possible
    let matches: Vec<_> = candidates
        .into_iter()
        .filter(|(_, rep)| *rep == 4)
        .map(|(pos, _)| pos)
        .collect();
    assert_eq!(matches.len(), 1, "Unable to triangulate target");
    let (x, y) = matches[0];
    (10_000 * x + y) as u32
}
