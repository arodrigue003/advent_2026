use std::cmp::Ordering;
use std::collections::hash_map::Entry::{Occupied, Vacant};
use std::collections::BinaryHeap;

use rapidhash::{HashMapExt, RapidHashMap};

use crate::day10::models::{Area, Tile};

fn get_neighbors(
    node: (usize, usize),
    height: usize,
    width: usize,
) -> impl Iterator<Item = (usize, usize)> {
    (0..4).filter_map(move |i| match i {
        0 if node.0 > 0 => Some((node.0 - 1, node.1)), // Left
        1 if node.1 > 0 => Some((node.0, node.1 - 1)), // Up
        2 if node.0 + 1 < width => Some((node.0 + 1, node.1)), // Right
        3 if node.1 + 1 < height => Some((node.0, node.1 + 1)), // Bot
        _ => None,
    })
}

// Inspired from petgraph

/// An astar implementation that work for corruption maps that return the score map
pub fn astar(map: &Area) -> Option<usize> {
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
    let h = map.end.1 - map.start.1 + map.end.0 - map.start.0;
    // f is the total
    let f = g + h;
    scores.insert(map.start, (f, h, g));
    visit_next.push(MinScored((f, h, g), map.start));

    while let Some(MinScored((f, h, g), node)) = visit_next.pop() {
        if node == map.end {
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

        for next in get_neighbors(node, map.height, map.height) {
            // Don't go here if the bit is damaged
            if map.grid[next.1][next.0] == Tile::Wall {
                continue;
            }

            // Actual cost
            let neigh_g = g + 1;
            // Estimated cost
            let neigh_h = map.end.1 - next.1 + map.end.0 - next.0;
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
