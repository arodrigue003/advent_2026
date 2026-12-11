use std::cmp::Ordering;
use std::collections::hash_map::Entry::{Occupied, Vacant};
use std::collections::{BinaryHeap, VecDeque};

use rapidhash::{HashMapExt, RapidHashMap};

use crate::day10::models::{Area, Map, Tile};

fn get_neighbors(node: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    [
        (node.0 - 1, node.1), // Up
        (node.0, node.1 - 1), // Left
        (node.0 + 1, node.1), // Bottom
        (node.0, node.1 + 1), // Right
    ]
    .into_iter()
}

// Inspired from petgraph

/// An astar implementation that work with maps without creating the graph
pub fn astar(area: &Area) -> Option<usize> {
    // The open Set
    let mut visit_next = BinaryHeap::new();
    // A node -> (f, h, g) mapping
    // We put scores on a vec for later reasons
    let mut scores = RapidHashMap::new();

    // Set starting conditions
    let zero_score = 0;
    // g is the known score
    let g = zero_score;
    // h is the estimate score
    let h = area.end.1 - area.start.1 + area.end.0 - area.start.0;
    // f is the total
    let f = g + h;
    scores.insert(area.start, (f, h, g));
    visit_next.push(MinScored((f, h, g), area.start));

    while let Some(MinScored((f, h, g), node)) = visit_next.pop() {
        if node == area.end {
            // We can do this here because there is a single path
            return Some(scores.get(&node).unwrap().2);
        }

        match scores.entry(node) {
            Occupied(mut entry) => {
                let (_, _, old_g) = *entry.get();
                // The node has already been expanded with a better cost.
                if old_g < g {
                    continue;
                }
                // NOTE: Because there's no closed set, we don't know if we expanded this node.
                // if old_g = g we may be re-expanding this node, but won't insert new neigbours.
                entry.insert((f, h, g));
            }
            Vacant(entry) => {
                entry.insert((f, h, g));
            }
        }

        for next in get_neighbors(node) {
            // Don't go here if it is a wall
            if area.grid[next.0][next.1] == Tile::Wall {
                continue;
            }

            // Actual cost
            let neigh_g = g + 1;
            // Estimated cost
            let neigh_h = area.end.1 - next.1 + area.end.0 - next.0;
            // Total cost
            let neigh_f = neigh_g + neigh_h;
            let neigh_score = (neigh_f, neigh_h, neigh_g);

            match scores.entry(next) {
                Occupied(mut entry) => {
                    let (_, _, old_neigh_g) = *entry.get();
                    if neigh_g >= old_neigh_g {
                        // New cost isn't better
                        continue;
                    }
                    entry.insert(neigh_score);
                }
                Vacant(entry) => {
                    entry.insert(neigh_score);
                }
            }

            visit_next.push(MinScored(neigh_score, next));
        }
    }

    None
}

#[allow(dead_code)]
pub fn estimate_cost_manhattan(map: &Map, position: &[(usize, usize)]) -> usize {
    map.areas
        .iter()
        .enumerate()
        .map(|(pos, area)| area.end.1 - position[pos].1 + area.end.0 - position[pos].0)
        .max()
        .unwrap()
}

#[allow(dead_code)]
pub fn estimate_cost(distances: &[Vec<Vec<usize>>], positions: &[(usize, usize)]) -> usize {
    distances
        .iter()
        .enumerate()
        .map(|(pos, distance)| distance[positions[pos].0][positions[pos].1])
        .max()
        .unwrap()
}

pub fn is_goal(map: &Map, positions: &[(usize, usize)]) -> bool {
    map.areas
        .iter()
        .enumerate()
        .all(|(pos, area)| area.end.1 == positions[pos].1 && area.end.0 == positions[pos].0)
}

fn get_multi_neighbor(
    map: &Map,
    node: &[(usize, usize)],
    d_line: isize,
    d_col: isize,
) -> Vec<(usize, usize)> {
    node.iter()
        .zip(&map.areas)
        .map(|(&(line, col), area)| {
            let next = (
                (line as isize + d_line) as usize,
                (col as isize + d_col) as usize,
            );
            if area.grid[next.0][next.1] == Tile::Wall {
                (line, col) // blocked, don't move
            } else {
                next
            }
        })
        .collect()
}

fn get_multi_neighbors<'a>(
    map: &'a Map,
    node: &'a [(usize, usize)],
) -> impl Iterator<Item = Vec<(usize, usize)>> + 'a {
    [
        get_multi_neighbor(map, node, -1, 0), // Up
        get_multi_neighbor(map, node, 0, -1), // Left
        get_multi_neighbor(map, node, 1, 0),  // Bottom
        get_multi_neighbor(map, node, 0, 1),  // Right
    ]
    .into_iter()
}

pub fn compute_distances(area: &Area) -> Vec<Vec<usize>> {
    // Create the distance matrix
    let mut distances = vec![vec![usize::MAX; area.width]; area.height];
    distances[area.end.0][area.end.1] = 0;

    let mut queue = VecDeque::new();
    queue.push_back(area.end);

    while let Some(node) = queue.pop_front() {
        let distance = distances[node.0][node.1];
        for next in get_neighbors(node) {
            // Don't go here if it is a wall
            if area.grid[next.0][next.1] == Tile::Wall {
                continue;
            }

            if distances[next.0][next.1] == usize::MAX {
                distances[next.0][next.1] = distance + 1;
                queue.push_back(next)
            }
        }
    }

    distances
}

/// A "parallel" astar version on a map instead of an area
pub fn parallel_astar(map: &Map) -> Option<usize> {
    // Precompute distances with bfs
    let distances: Vec<Vec<Vec<usize>>> = map
        .areas
        .iter()
        .map(compute_distances)
        .collect();

    // The open Set
    let mut visit_next = BinaryHeap::new();
    // A node -> (f, h, g) mapping
    // We put scores on a vec for later reasons
    let mut scores = RapidHashMap::new();

    // Create the start position
    let start: Vec<_> = map.areas.iter().map(|area| area.start).collect();

    // Set starting conditions
    let zero_score = 0;
    // g is the known score
    let g = zero_score;
    // h is the estimate score
    let h = estimate_cost(&distances, &start);
    // f is the total
    let f = g + h;
    scores.insert(start.clone(), (f, h, g));
    visit_next.push(MinScored((f, h, g), start));

    while let Some(MinScored((f, h, g), node)) = visit_next.pop() {
        if is_goal(map, &node) {
            println!("{}", scores.len());

            // We can do this here because there is a single path
            return Some(scores.get(&node).unwrap().2);
        }

        match scores.entry(node.clone()) {
            Occupied(mut entry) => {
                let (_, _, old_g) = *entry.get();
                // The node has already been expanded with a better cost.
                if old_g < g {
                    continue;
                }
                // NOTE: Because there's no closed set, we don't know if we expanded this node.
                // if old_g = g we may be re-expanding this node, but won't insert new neigbours.
                entry.insert((f, h, g));
            }
            Vacant(entry) => {
                entry.insert((f, h, g));
            }
        }

        for next in get_multi_neighbors(map, &node) {
            // If we did not move, skip it
            if next == node {
                continue;
            }

            // Actual cost
            let neigh_g = g + 1;
            // Estimated cost
            let neigh_h = estimate_cost(&distances, &next);
            // Total cost
            let neigh_f = neigh_g + neigh_h;
            let neigh_score = (neigh_f, neigh_h, neigh_g);

            match scores.entry(next.clone()) {
                Occupied(mut entry) => {
                    let (_, _, old_neigh_g) = *entry.get();
                    if neigh_g >= old_neigh_g {
                        // New cost isn't better
                        continue;
                    }
                    entry.insert(neigh_score);
                }
                Vacant(entry) => {
                    entry.insert(neigh_score);
                }
            }

            visit_next.push(MinScored(neigh_score, next));
        }
    }

    None
}

// Imported from petgraph

/// `MinScored<K, T>` holds a score `K` and a scored object `T` in
/// a pair for use with a `BinaryHeap`.
///
/// `MinScored` compares in reverse order by the score, so that we can
/// use `BinaryHeap` as a min-heap to extract the score-value pair with the
/// least score.
///
/// **Note:** `MinScored` implements a total order (`Ord`), so that it is
/// possible to use float types as scores.
#[derive(Copy, Clone, Debug)]
pub struct MinScored<K, T>(pub K, pub T);

impl<K: PartialOrd, T> PartialEq for MinScored<K, T> {
    #[inline]
    fn eq(&self, other: &MinScored<K, T>) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: PartialOrd, T> Eq for MinScored<K, T> {}

impl<K: PartialOrd, T> PartialOrd for MinScored<K, T> {
    #[inline]
    fn partial_cmp(&self, other: &MinScored<K, T>) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: PartialOrd, T> Ord for MinScored<K, T> {
    #[inline]
    fn cmp(&self, other: &MinScored<K, T>) -> Ordering {
        let a = &self.0;
        let b = &other.0;
        if a == b {
            Ordering::Equal
        } else if a < b {
            Ordering::Greater
        } else if a > b {
            Ordering::Less
        } else if a.ne(a) && b.ne(b) {
            // these are the NaN cases
            Ordering::Equal
        } else if a.ne(a) {
            // Order NaN less, so that it is last in the MinScore order
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
}
