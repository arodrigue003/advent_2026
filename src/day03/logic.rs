use colored::Colorize;
use rapidhash::RapidHashSet;

pub fn solve_part_one(grid: &RapidHashSet<(i32, i32)>) -> u32 {
    let max_y = grid.iter().map(|p| p.1).max().unwrap();
    grid.iter()
        .flat_map(|p1| {
            (p1.1 + 1..=max_y).map(|y| {
                let offset = y - p1.1;
                if grid.contains(&(p1.0, p1.1 + offset))
                    && grid.contains(&(p1.0 + offset, p1.1 + offset))
                    && grid.contains(&(p1.0 + offset, p1.1))
                {
                    1
                } else {
                    0
                }
            })
        })
        .sum::<u32>()
}

pub fn solve_part_two(grid: &RapidHashSet<(i32, i32)>) -> u32 {
    let mut grid_vec: Vec<_> = grid.iter().collect();
    grid_vec.sort();
    let grid_vec = &grid_vec;
    let len = grid.len();
    (0..len)
        .into_iter()
        .flat_map(|i1| {
            (i1 + 1..len).into_iter().map(move |i2| {
                let p1 = grid_vec[i1];
                let p2 = grid_vec[i2];

                if p2.1 > p1.1 {
                    return 0;
                }

                let x_offset = p2.0 - p1.0;
                let y_offset = p2.1 - p1.1;
                let p3 = (p2.0 + y_offset, p2.1 - x_offset);
                let p4 = (p3.0 - x_offset, p3.1 - y_offset);

                // display_square(p1, p2, &p3, &p4, grid);

                if grid.contains(&p3) && grid.contains(&p4) {
                    1
                } else {
                    0
                }
            })
        })
        .sum::<u32>()
}

#[allow(dead_code)]
fn display_square(
    p1: &(i32, i32),
    p2: &(i32, i32),
    p3: &(i32, i32),
    p4: &(i32, i32),
    grid: &RapidHashSet<(i32, i32)>,
) {
    if p3.0 < 0 || p3.1 < 0 || p4.0 < 0 || p4.1 < 0 {
        return;
    }

    println!("{:?},{:?},{:?},{:?}", p1, p2, p3, p4);

    let x_max = p1.0.max(p2.0).max(p3.0).max(p4.0);
    let y_max = p1.1.max(p2.1).max(p3.1).max(p4.1);

    for x in 0..=x_max {
        for y in 0..=y_max {
            if p1.0 == x && p1.1 == y || p2.0 == x && p2.1 == y {
                print!("{}", "#".blue())
            } else if p3.0 == x && p3.1 == y {
                if grid.contains(p3) {
                    print!("{}", "#".red())
                } else {
                    print!("#")
                }
            } else if p4.0 == x && p4.1 == y {
                if grid.contains(p4) {
                    print!("{}", "#".red())
                } else {
                    print!("#")
                }
            } else {
                print!(".")
            }
        }
        println!();
    }
}
