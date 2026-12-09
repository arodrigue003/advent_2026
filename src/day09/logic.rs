use crate::day09::models::{Mainboard, Trace};
use std::collections::VecDeque;

pub fn solve_part_one(mainboard: &mut Mainboard) -> usize {
    // println!("{mainboard}");

    // First add obvious values to corners
    if mainboard.get(1, 1) == Trace::Damaged {
        mainboard.set(1, 1, Trace::TopLeft);
    }
    if mainboard.get(1, mainboard.width - 2) == Trace::Damaged {
        mainboard.set(1, mainboard.width - 2, Trace::TopRight);
    }
    if mainboard.get(mainboard.height - 2, 1) == Trace::Damaged {
        mainboard.set(mainboard.height - 2, 1, Trace::BottomLeft);
    }
    if mainboard.get(mainboard.height - 2, mainboard.width - 2) == Trace::Damaged {
        mainboard.set(
            mainboard.height - 2,
            mainboard.width - 2,
            Trace::BottomRight,
        );
    }

    // Now add every interesting location to the list of location we will visit
    let mut to_check = VecDeque::new();
    for line in 1..mainboard.height - 1 {
        for col in 1..mainboard.width - 1 {
            if mainboard.get(line, col) != Trace::Damaged {
                to_check.push_back((line, col))
            }
        }
    }

    // Look for thing we can update while we can
    while let Some((line, col)) = to_check.pop_front() {
        let trace = mainboard.get(line, col);

        match trace {
            // If it is already filled with something, we might want to look at our neighbors if
            // they are damaged
            Trace::Obstruction
            | Trace::Vertical
            | Trace::Horizontal
            | Trace::BottomRight
            | Trace::BottomLeft
            | Trace::TopRight
            | Trace::TopLeft => {
                if mainboard.get(line - 1, col) == Trace::Damaged {
                    to_check.push_back((line - 1, col));
                }
                if mainboard.get(line, col - 1) == Trace::Damaged {
                    to_check.push_back((line, col - 1));
                }
                if mainboard.get(line + 1, col) == Trace::Damaged {
                    to_check.push_back((line + 1, col));
                }
                if mainboard.get(line, col + 1) == Trace::Damaged {
                    to_check.push_back((line, col + 1));
                }
            }
            // If it damaged, check if we can fill it
            Trace::Damaged => {
                if let Some(trace) = mainboard.try_determinate_trace(line, col) {
                    mainboard.set(line, col, trace);
                    to_check.push_back((line, col));
                }
            }
        }
    }

    // println!("{mainboard}");
    mainboard.get_print_cost()
}

pub fn solve_part_two(_data: &Mainboard) -> u32 {
    0
}
