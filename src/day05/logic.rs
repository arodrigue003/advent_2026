use rapidhash::{HashSetExt, RapidHashSet};

use crate::day05::models::Button;

pub fn solve_part_one(buttons: &[Button]) -> u32 {
    let mut values = RapidHashSet::new();
    for b1 in buttons {
        for b2 in buttons {
            for b3 in buttons {
                let res = b3.apply_button(b2.apply_button(b1.apply_button(0)));
                values.insert(res);
            }
        }
    }

    values.iter().sum()
}

pub fn solve_part_two(buttons: &[Button]) -> usize {
    let mut cache = [false; 10_000];
    apply_button_with_cache(0, buttons, &mut cache);

    cache
        .iter()
        .enumerate()
        .filter_map(|(pos, found)| if *found { Some(pos) } else { None })
        .sum()
}

fn apply_button_with_cache(value: u32, buttons: &[Button], cache: &mut [bool; 10_000]) {
    for button in buttons {
        let res = button.apply_button(value);
        if res / 10_000 != 0 {
            // More than 4 digits
            continue;
        }

        if !cache[res as usize] {
            cache[res as usize] = true;
            apply_button_with_cache(res, buttons, cache);
        }
    }
}
