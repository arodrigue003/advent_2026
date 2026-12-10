use std::fmt::{Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Tile {
    Floor,
    Wall,
}

impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Floor => write!(f, " "),
            Tile::Wall => write!(f, "█"),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Area {
    pub grid: Vec<Vec<Tile>>,
    pub start: (usize, usize),
    pub end: (usize, usize),
    pub width: usize,
    pub height: usize,
}

impl Display for Area {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for (y, line) in self.grid.iter().enumerate() {
            for (x, tile) in line.iter().enumerate() {
                if self.start.0 == x && self.start.1 == y {
                    write!(f, "@")?;
                } else if self.end.0 == x && self.end.1 == y {
                    write!(f, "S")?;
                } else {
                    write!(f, "{tile}")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Map {
    pub areas: Vec<Area>,
}

impl Map {
    pub fn new(
        grid: Vec<Vec<Tile>>,
        starts: Vec<(usize, usize)>,
        ends: Vec<(usize, usize)>,
    ) -> Self {
        // Compute height
        let height = grid.len();

        // We need to create a many areas as there are starts and ends
        let mut areas: Vec<Area> = vec![];

        // Boundaries can be computed thanks to start positions
        let starts_cols: Vec<_> = starts.iter().map(|(_, col)| *col - 1).collect();
        let end_cols: Vec<_> = ends.iter().map(|(_, col)| col + 2).collect();

        // Now create each area
        for i in 0..starts_cols.len() {
            let mut area = vec![];
            for line in &grid {
                area.push(line[starts_cols[i]..end_cols[i]].to_vec());
            }
            // Rebase start position (line stays the same
            let start = (starts[i].0, starts[i].1 - starts_cols[i]);
            let end = (ends[i].0, ends[i].1 - starts_cols[i]);
            // Compute width
            let width = end_cols[i] - starts_cols[i];

            areas.push(Area {
                grid: area,
                start,
                end,
                width,
                height,
            });
        }

        Self { areas }
    }
}

impl Display for Map {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for area in &self.areas {
            writeln!(f, "{area}")?;
        }

        Ok(())
    }
}
