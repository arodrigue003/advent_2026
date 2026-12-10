use crate::day10::models::{Map, Tile};

pub fn parse_input(input: String) -> Vec<Map> {
    // We use the fact that robots are at the top left of the grid to cut each map into multiple
    // areas

    let mut maps = vec![];

    let mut area_offset = 0;
    let mut grid: Vec<Vec<Tile>> = vec![];
    let mut starts: Vec<(usize, usize)> = vec![];
    let mut ends: Vec<(usize, usize)> = vec![];
    for (line_nbr, line) in input.lines().enumerate() {
        if line.len() <= 2 {
            // Empty line or just line ending characters, reset the area
            maps.push(Map::new(grid, starts, ends));

            area_offset = line_nbr + 1;
            grid = vec![];
            starts = vec![];
            ends = vec![];

            continue;
        }
        grid.push(
            line.chars()
                .enumerate()
                .map(|(col, char)| match char {
                    '#' => Tile::Wall,
                    '.' => Tile::Floor,
                    '@' => {
                        starts.push((line_nbr - area_offset, col));
                        Tile::Floor
                    }
                    'S' => {
                        ends.push((line_nbr - area_offset, col));
                        Tile::Floor
                    }
                    _ => unreachable!(),
                })
                .collect(),
        )
    }

    // Last area
    maps.push(Map::new(grid, starts, ends));

    maps
}
