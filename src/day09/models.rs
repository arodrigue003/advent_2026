use std::fmt::{Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Direction {
    Top,
    Right,
    Bottom,
    Left,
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

    pub fn get_matching_trace(
        points_up: Option<bool>,
        points_right: Option<bool>,
        points_bot: Option<bool>,
        points_left: Option<bool>,
    ) -> Option<Trace> {
        match (points_up, points_right, points_bot, points_left) {
            // Cases where we don't have the choice because we know we can't have T or crosses.
            (Some(true), _, Some(true), _) => Some(Trace::Vertical),
            (_, Some(true), _, Some(true)) => Some(Trace::Horizontal),
            (Some(true), Some(true), _, _) => Some(Trace::TopRight),
            (_, Some(true), Some(true), _) => Some(Trace::BottomRight),
            (_, _, Some(true), Some(true)) => Some(Trace::BottomLeft),
            (Some(true), _, _, Some(true)) => Some(Trace::TopLeft),
            // Cases where two side are locked
            (Some(false), _, Some(false), _) => Some(Trace::Horizontal),
            (_, Some(false), _, Some(false)) => Some(Trace::Vertical),
            (Some(false), Some(false), _, _) => Some(Trace::BottomLeft),
            (_, Some(false), Some(false), _) => Some(Trace::TopLeft),
            (_, _, Some(false), Some(false)) => Some(Trace::TopRight),
            (Some(false), _, _, Some(false)) => Some(Trace::BottomRight),
            // We can't because we have to many possibilities or not enough.
            // We don't check for dead here and consider the input is correctly formated
            _ => None,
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

    /// Try to determinate the trace that was here if it is 100% certain of its value
    pub fn try_determinate_trace(&self, line: usize, col: usize) -> Option<Trace> {
        Trace::get_matching_trace(
            self.get(line + 1, col).points_up(),
            self.get(line, col - 1).points_right(),
            self.get(line - 1, col).points_down(),
            self.get(line, col + 1).points_left(),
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
