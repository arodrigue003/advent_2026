use crate::day06::models::Connection;
use petgraph::algo::{astar, dijkstra};
#[allow(unused_imports)]
use petgraph::dot::Dot;
use petgraph::Graph;
use rapidhash::{HashMapExt, RapidHashMap, RapidHashSet};

const FIRST_NODE_COORDS: [(i32, i32); 3] = [
    (47, 30),
    (29, 59),
    (56, 35)
];

pub fn solve_part_one(connections: &[Connection]) -> u32 {
    // Create an undirected graph

    // 1. Compute how many nodes will be required
    let node_count = connections
        .iter()
        .flat_map(|connection| std::iter::once(&connection.node).chain(connection.neighbors.iter()))
        .max()
        .unwrap()
        .to_owned();

    // 2. Create the graph
    let mut graph = Graph::new_undirected();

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

    // Part 1
    // 1. Look for corners (theses are the node with exactly two neighbors
    let corners: Vec<_> = nodes
        .iter()
        .filter(|node| graph.neighbors(**node).count() == 2)
        .collect();

    // 2. Ensure that we have exactly 4 corners
    assert_eq!(corners.len(), 4, "The grid must have four corners");

    // 3. Compute the distance of every corner to every other nodes of the graph
    let corner_distances: Vec<_> = corners
        .iter()
        .map(|corner| dijkstra(&graph, **corner, None, |_| 1))
        .collect();

    // 4. Get the maximal distance between 2 corner, middle will be exactly at half this distance
    let mut max_distance = 0;
    for pos in 0..4 {
        for n2 in corners.iter() {
            if corner_distances[pos][*n2] > max_distance {
                max_distance = corner_distances[pos][*n2];
            }
        }
    }

    let middle_distance = max_distance / 2;

    // 5. We now know that the middle is the only node that is at max_distance / 2 of each edge
    let mut candidates: RapidHashMap<_, i32> = RapidHashMap::new();
    for pos in 0..4 {
        for (node, dist) in &corner_distances[pos] {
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
    let middle = *graph.node_weight(*middle).unwrap();
    println!("{middle}");

    // Part 2
    // 1. Locate borders

    // 1.1. Compute borders
    let mut borders: Vec<RapidHashSet<_>> = vec![];
    for i in 0..4 {
        for j in i..4 {
            if corner_distances[i][corners[j]] == middle_distance {
                borders.push(
                    astar(
                        &graph,
                        *corners[i],
                        |finish| finish == *corners[j],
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
        .map(|node| dijkstra(&graph, nodes[node], None, |_| 1))
        .collect();

    // 1.3. For each border look for the closest point from each known node to determinate border pos
    // If top border is at x from 1, it is at x-18 from 2 and at x+9 from 3.
    // If left border is at x from 1, it is at x+29 from 2 and at x+5 from 3.
    // If bot border is at x from 1, it is at x+18 from 2 and at x-9 from 3.
    // If right border is at x from 1, it is at x-29 from 2 and at x-5 from 3.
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
        if n2_distance == n1_distance - 18 && n3_distance == n1_distance + 9 {
            // top
            x_min = (i, 47 - n1_distance);
        } else if n2_distance == n1_distance + 29 && n3_distance == n1_distance + 5 {
            // left
            y_min = (i, 30 - n1_distance);
        } else if n2_distance == n1_distance + 18 && n3_distance == n1_distance - 9 {
            // bot
            x_max = (i, 47 + n1_distance);
        } else if n2_distance == n1_distance - 29 && n3_distance == n1_distance - 5 {
            // right
            y_max = (i, 30 + n1_distance);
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

    // 3. Triangulate 2026
    let mut candidates: RapidHashMap<_, i32> = RapidHashMap::new();
    let corners_with_distance = vec![top_left, top_right, bot_left, bot_right];
    for (corner, coordinate) in corners_with_distance {
        let distance = &corner_distances[corners.iter().position(|n| *n == corner).unwrap()];
        let distance_to_2026 = distance[&nodes[2026]];

            // Now create the list of position where 2026 could be at this distance
            for i in 0..distance_to_2026 {
                // 1. Top right diagonal
                *candidates
                    .entry((coordinate.0 - distance_to_2026 + i, coordinate.1 + i))
                    .or_default() += 1;
                // 2. Bot right diagonal
                *candidates
                    .entry((coordinate.0 + i, coordinate.1 + distance_to_2026 - i))
                    .or_default() += 1;
                // 3. Bot left diagonal
                *candidates
                    .entry((coordinate.0 + distance_to_2026 - i, coordinate.1 - i))
                    .or_default() += 1;
                // 4. top left diagonal
                *candidates
                    .entry((coordinate.0 - i, coordinate.1 - distance_to_2026 + i))
                    .or_default() += 1;
            }
    }
    // points that are present for times are possible
    let matches: Vec<_> = candidates
        .into_iter()
        .filter(|(_, rep)| *rep == 4)
        .map(|(pos, _)| pos)
        .collect();
    assert_eq!(matches.len(), 1, "Unable to triangulate 2026");
    println!("{:?}", &matches);

    0
}

pub fn solve_part_two(_data: &[Connection]) -> u32 {
    0
}
