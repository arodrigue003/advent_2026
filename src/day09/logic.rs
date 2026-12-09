use crate::day09::models::{Direction, Mainboard, Trace, TraceMatch};
use rapidhash::{HashMapExt, RapidHashMap};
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
            Trace::Damaged => match mainboard.try_determinate_trace(line, col) {
                TraceMatch::Some(trace) => {
                    mainboard.set(line, col, trace);
                    to_check.push_back((line, col));
                }
                TraceMatch::Impossible => {
                    panic!("No valid trace can be placed at ({line}, {col})");
                }
                TraceMatch::None => {}
            },
        }
    }

    println!("{mainboard}");
    mainboard.get_print_cost()
}

fn move_in_direction(line: usize, col: usize, direction: Direction) -> (usize, usize) {
    match direction {
        Direction::Top => (line - 1, col),
        Direction::Right => (line, col + 1),
        Direction::Bottom => (line + 1, col),
        Direction::Left => (line, col - 1),
    }
}

fn get_segment_other_end(
    start_position: (usize, usize),
    incoming_direction: Direction,
    mainboard: &Mainboard,
) -> (usize, usize) {
    let mut position = start_position.clone();
    let mut trace = mainboard.get(position.0, position.1);
    let mut direction = incoming_direction;

    loop {
        // Get the output direction of the trace
        direction = trace.get_output_direction(direction);

        // get the target of the move
        let target = move_in_direction(position.0, position.1, direction);

        // Get the trace at this target
        trace = mainboard.get(target.0, target.1);

        // If the trace is not intact, we found the end, return
        // We consider that it will always work, and we cannot see a trace that is not directed
        // toward us otherwise the processed data is broken.
        if !trace.is_intact() {
            return position;
        }

        // Update position
        position = target;
    }
}

pub fn solve_part_two(mainboard: &mut Mainboard) -> u32 {
    // We will first assign an id to each connected segment.
    // The easiest way to do that is to start from each remaining damage trace and look for
    // segment start from there

    let mut segments: RapidHashMap<(usize, usize), usize> = RapidHashMap::new();
    let mut segment_id = 0;
    for line in 1..mainboard.height - 1 {
        for col in 1..mainboard.width - 1 {
            if mainboard.get(line, col) == Trace::Damaged {
                // check top
                let trace = mainboard.get(line - 1, col);
                if trace.points_down() == Some(true) {
                    let other_end =
                        get_segment_other_end((line - 1, col), Direction::Top, mainboard);
                    if !segments.contains_key(&other_end) {
                        segments.insert((line - 1, col), segment_id);
                        segments.insert(other_end, segment_id);
                        segment_id += 1;
                    }
                }
                // check right
                let trace = mainboard.get(line, col + 1);
                if trace.points_left() == Some(true) {
                    let other_end =
                        get_segment_other_end((line, col + 1), Direction::Right, mainboard);
                    if !segments.contains_key(&other_end) {
                        segments.insert((line, col + 1), segment_id);
                        segments.insert(other_end, segment_id);
                        segment_id += 1;
                    }
                }
                // check bottom
                let trace = mainboard.get(line + 1, col);
                if trace.points_up() == Some(true) {
                    let other_end =
                        get_segment_other_end((line + 1, col), Direction::Bottom, mainboard);
                    if !segments.contains_key(&other_end) {
                        segments.insert((line + 1, col), segment_id);
                        segments.insert(other_end, segment_id);
                        segment_id += 1;
                    }
                }
                // check left
                let trace = mainboard.get(line, col - 1);
                if trace.points_right() == Some(true) {
                    let other_end =
                        get_segment_other_end((line, col - 1), Direction::Left, mainboard);
                    if !segments.contains_key(&other_end) {
                        segments.insert((line, col - 1), segment_id);
                        segments.insert(other_end, segment_id);
                        segment_id += 1;
                    }
                }
            }
        }
    }

    // We will now do two things alternatively...
    // First pass, check for segment extension that would break a segment.
    for ((line, col), segment_id) in segments.iter() {
        for direction in mainboard.get_segment_start_direction(*line, *col) {
            // Get the position of the damaged cell
            let position = move_in_direction(*line, *col, direction);

            // Get possible traces that we can put here
            let possible_traces = mainboard.get_possible_traces(position.0, position.1, direction);

            // For each of them, see if the resulting next position becomes broken, if yes exclude it
            let remaining_traces: Vec<_> = possible_traces
                .into_iter()
                .filter(|(trace, direction)| {
                    // First replace the cell with the trace
                    mainboard.set(position.0, position.1, *trace);

                    // Now check if the position after this trace becomes broken
                    let new_position = move_in_direction(position.0, position.1, *direction);
                    let is_possible = match mainboard
                        .try_determinate_trace(new_position.0, new_position.1)
                    {
                        TraceMatch::None => true,
                        TraceMatch::Some(new_trace) => {
                            // Only true if we did not close the segment.
                            // 1. Get trace output direction
                            let trace_direction = new_trace.get_output_direction(*direction);
                            // 2. Get the tile it points to
                            let test_position =
                                move_in_direction(new_position.0, new_position.1, trace_direction);
                            // 3. Check it is not our segment.
                            if let Some(other_segment_id) = segments.get(&test_position) {
                                other_segment_id != segment_id
                            } else {
                                true
                            }
                        }
                        TraceMatch::Impossible => false,
                    };

                    // Restore the cell
                    mainboard.set(position.0, position.1, Trace::Damaged);

                    // Return the value
                    is_possible
                })
                .collect();

            if remaining_traces.len() == 1 {
                println!("{}:{}=>{:?}", position.0, position.1, remaining_traces[0]);
            }
        }
    }

    // println!("{:?}", &segments);

    0
}
