use std::fmt::{Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Top => Direction::Bottom,
            Direction::Right => Direction::Left,
            Direction::Bottom => Direction::Top,
            Direction::Left => Direction::Right,
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TraceMatch {
    /// There is more than one trace that fits the known connections.
    None,
    /// No valid trace can fit the known connections.
    Impossible,
    /// Exactly one trace fits the known connections.
    Some(Trace),
}

impl Display for Trace {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '─',
            Trace::BottomRight => '┘',
            Trace::BottomLeft => '└',
            Trace::TopRight => '┐',
            Trace::TopLeft => '┌',
        };
        write!(f, "{char}")
    }
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            _ => unreachable!(),
        }
    }
}

impl Trace {
    /// Get the cost
    pub fn get_print_cost(&self) -> usize {
        match self {
            Trace::Obstruction | Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BottomRight => 13,
            Trace::BottomLeft => 11,
            Trace::TopRight => 7,
            Trace::TopLeft => 5,
        }
    }

    /// Determinate if the trace points down, return None if it is a damaged area
    pub fn points_down(&self) -> Option<bool> {
        match self {
            Trace::Vertical | Trace::TopRight | Trace::TopLeft => Some(true),
            Trace::Damaged => None,
            _ => Some(false),
        }
    }

    /// Determinate if the trace points up, return None if it is a damaged area
    pub fn points_up(&self) -> Option<bool> {
        match self {
            Trace::Vertical | Trace::BottomRight | Trace::BottomLeft => Some(true),
            Trace::Damaged => None,
            _ => Some(false),
        }
    }

    /// Determinate if the trace points right, return None if it is a damaged area
    pub fn points_right(&self) -> Option<bool> {
        match self {
            Trace::Horizontal | Trace::BottomLeft | Trace::TopLeft => Some(true),
            Trace::Damaged => None,
            _ => Some(false),
        }
    }

    /// Determinate if the trace points left, return None if it is a damaged area
    pub fn points_left(&self) -> Option<bool> {
        match self {
            Trace::Horizontal | Trace::BottomRight | Trace::TopRight => Some(true),
            Trace::Damaged => None,
            _ => Some(false),
        }
    }

    /// Determinate if the trace points in the requested direction, return None if it is a damaged area
    pub fn points(&self, direction: Direction) -> Option<bool> {
        match direction {
            Direction::Top => self.points_up(),
            Direction::Right => self.points_right(),
            Direction::Bottom => self.points_down(),
            Direction::Left => self.points_left(),
        }
    }

    pub fn get_matching_trace(
        points_up: Option<bool>,
        points_right: Option<bool>,
        points_down: Option<bool>,
        points_left: Option<bool>,
    ) -> TraceMatch {
        match (points_up, points_right, points_down, points_left) {
            // 3 or 4 forced connections cannot form a valid trace.
            (Some(true), Some(true), Some(true), _)
            | (Some(true), Some(true), _, Some(true))
            | (Some(true), _, Some(true), Some(true))
            | (_, Some(true), Some(true), Some(true)) => TraceMatch::Impossible,

            // Exactly 2 forced connections determine the trace.
            (Some(true), Some(true), _, _) => TraceMatch::Some(Trace::BottomLeft),
            (Some(true), _, Some(true), _) => TraceMatch::Some(Trace::Vertical),
            (Some(true), _, _, Some(true)) => TraceMatch::Some(Trace::BottomRight),
            (_, Some(true), Some(true), _) => TraceMatch::Some(Trace::TopLeft),
            (_, Some(true), _, Some(true)) => TraceMatch::Some(Trace::Horizontal),
            (_, _, Some(true), Some(true)) => TraceMatch::Some(Trace::TopRight),

            // 3 or 4 forced non-connections leave fewer than 2 possible connections.
            (Some(false), Some(false), Some(false), _)
            | (Some(false), Some(false), _, Some(false))
            | (Some(false), _, Some(false), Some(false))
            | (_, Some(false), Some(false), Some(false)) => TraceMatch::Impossible,

            // Exactly 2 forced non-connections determine the trace from the other 2 sides.
            (Some(false), Some(false), _, _) => TraceMatch::Some(Trace::TopRight),
            (Some(false), _, Some(false), _) => TraceMatch::Some(Trace::Horizontal),
            (Some(false), _, _, Some(false)) => TraceMatch::Some(Trace::TopLeft),
            (_, Some(false), Some(false), _) => TraceMatch::Some(Trace::BottomRight),
            (_, Some(false), _, Some(false)) => TraceMatch::Some(Trace::Vertical),
            (_, _, Some(false), Some(false)) => TraceMatch::Some(Trace::BottomLeft),

            // Not enough known sides to determine a unique trace.
            _ => TraceMatch::None,
        }
    }

    pub fn is_intact(&self) -> bool {
        match self {
            Trace::Obstruction | Trace::Damaged => false,
            Trace::Vertical
            | Trace::Horizontal
            | Trace::BottomRight
            | Trace::BottomLeft
            | Trace::TopRight
            | Trace::TopLeft => true,
        }
    }

    /// Returns the direction of travel after entering this trace from `direction`.
    ///
    /// `direction` is the direction of travel used to enter the tile, e.g.
    /// `Direction::Top` means the trace is being followed upwards.
    /// The trace is assumed to be intact.
    pub fn get_output_direction(&self, direction: Direction) -> Direction {
        match (self, direction) {
            // Straight traces.
            (Trace::Vertical, Direction::Top) => Direction::Top,
            (Trace::Vertical, Direction::Bottom) => Direction::Bottom,
            (Trace::Horizontal, Direction::Left) => Direction::Left,
            (Trace::Horizontal, Direction::Right) => Direction::Right,

            // TopLeft: connects bottom and right.
            (Trace::TopLeft, Direction::Top) => Direction::Right,
            (Trace::TopLeft, Direction::Left) => Direction::Bottom,

            // TopRight: connects bottom and left.
            (Trace::TopRight, Direction::Top) => Direction::Left,
            (Trace::TopRight, Direction::Right) => Direction::Bottom,

            // BottomLeft: connects top and right.
            (Trace::BottomLeft, Direction::Bottom) => Direction::Right,
            (Trace::BottomLeft, Direction::Left) => Direction::Top,

            // BottomRight: connects top and left.
            (Trace::BottomRight, Direction::Bottom) => Direction::Left,
            (Trace::BottomRight, Direction::Right) => Direction::Top,

            // Obstructions, damaged traces, or invalid turns cannot be reached
            // when following an intact trace.
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Mainboard {
    pub grid: Vec<Vec<Trace>>,
    pub width: usize,
    pub height: usize,
}

impl Mainboard {
    pub fn new(grid: Vec<Vec<Trace>>) -> Self {
        let width = grid[0].len();
        let height = grid.len();

        // Add a border to simplify further computation
        let grid: Vec<Vec<_>> = std::iter::once(vec![Trace::Obstruction; width + 2])
            .chain(grid.into_iter().map(|line| {
                std::iter::once(Trace::Obstruction)
                    .chain(line)
                    .chain(std::iter::once(Trace::Obstruction))
                    .collect()
            }))
            .chain(std::iter::once(vec![Trace::Obstruction; width + 2]))
            .collect();

        Self {
            grid,
            width: width + 2,
            height: height + 2,
        }
    }

    #[inline(always)]
    pub fn set(&mut self, line: usize, col: usize, value: Trace) {
        self.grid[line][col] = value;
    }

    #[inline(always)]
    pub fn get(&self, line: usize, col: usize) -> Trace {
        self.grid[line][col]
    }

    /// Get the directions from a segment start trace towards adjacent damaged tiles.
    ///
    /// The provided position is expected to be an intact trace at the start of
    /// a segment. A one-cell segment is adjacent to two damaged tiles, so this
    /// can return two directions.
    pub fn get_segment_start_direction(&self, line: usize, col: usize) -> Vec<Direction> {
        let trace = self.get(line, col);
        let mut directions = Vec::with_capacity(2);

        if trace.points_up() == Some(true) && self.get(line - 1, col) == Trace::Damaged {
            directions.push(Direction::Top);
        }
        if trace.points_right() == Some(true) && self.get(line, col + 1) == Trace::Damaged {
            directions.push(Direction::Right);
        }
        if trace.points_down() == Some(true) && self.get(line + 1, col) == Trace::Damaged {
            directions.push(Direction::Bottom);
        }
        if trace.points_left() == Some(true) && self.get(line, col - 1) == Trace::Damaged {
            directions.push(Direction::Left);
        }

        directions
    }

    /// Get every trace that can be placed at a damaged tile when entering it
    /// from `incoming_direction`, paired with the direction the trace exits in.
    ///
    /// `incoming_direction` is the direction of travel used to reach this tile.
    pub fn get_possible_traces(
        &self,
        line: usize,
        col: usize,
        incoming_direction: Direction,
    ) -> Vec<(Trace, Direction)> {
        let constraints = [
            (Direction::Top, self.get(line - 1, col).points_down()),
            (Direction::Right, self.get(line, col + 1).points_left()),
            (Direction::Bottom, self.get(line + 1, col).points_up()),
            (Direction::Left, self.get(line, col - 1).points_right()),
        ];

        let candidates = match incoming_direction {
            Direction::Top => [
                (Trace::Vertical, Direction::Top),
                (Trace::TopLeft, Direction::Right),
                (Trace::TopRight, Direction::Left),
            ],
            Direction::Right => [
                (Trace::Horizontal, Direction::Right),
                (Trace::TopRight, Direction::Bottom),
                (Trace::BottomRight, Direction::Top),
            ],
            Direction::Bottom => [
                (Trace::Vertical, Direction::Bottom),
                (Trace::BottomLeft, Direction::Right),
                (Trace::BottomRight, Direction::Left),
            ],
            Direction::Left => [
                (Trace::Horizontal, Direction::Left),
                (Trace::TopLeft, Direction::Bottom),
                (Trace::BottomLeft, Direction::Top),
            ],
        };

        candidates
            .into_iter()
            .filter(|(trace, _)| {
                constraints.iter().all(|(direction, constraint)| {
                    constraint.is_none() || trace.points(*direction) == *constraint
                })
            })
            .collect()
    }

    /// Try to determinate the trace that was here if it is 100% certain of its value
    pub fn try_determinate_trace(&self, line: usize, col: usize) -> TraceMatch {
        Trace::get_matching_trace(
            self.get(line - 1, col).points_down(),
            self.get(line, col + 1).points_left(),
            self.get(line + 1, col).points_up(),
            self.get(line, col - 1).points_right(),
        )
    }

    pub fn get_print_cost(&self) -> usize {
        let mut result = 0;
        for line in 1..self.height - 1 {
            for col in 1..self.width - 1 {
                let cost = self.get(line, col).get_print_cost();
                result += cost * (line + 1000 * (col - 1));
            }
        }

        result
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for line in &self.grid {
            for trace in line {
                write!(f, "{}", trace)?;
            }
            writeln!(f)?;
        }
        writeln!(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_possible_traces() {
        // Input grid:
        //
        //   #.#
        //   .?.
        //   #|#
        //
        // `?` marks the damaged tile under test. It is the `.` at input position
        // (1, 1), which becomes (2, 2) after the one-cell border is added.
        //
        // We enter it while travelling up (`Direction::Top`), so it is entered
        // from below and the only intact neighbour constraining it is the `|`
        // below. All three traces that connect downward are therefore possible:
        //   | -> keeps going up
        //   ┌ -> turns right
        //   ┐ -> turns left
        let mainboard = Mainboard::new(
            ["#.#", "...", "#|#"]
                .iter()
                .map(|row| row.chars().map(Trace::from).collect())
                .collect(),
        );

        assert_eq!(
            mainboard.get_possible_traces(2, 2, Direction::Top),
            vec![
                (Trace::Vertical, Direction::Top),
                (Trace::TopLeft, Direction::Right),
                (Trace::TopRight, Direction::Left),
            ]
        );
    }
}
