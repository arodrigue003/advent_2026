fn get_barcode_minimum_cost(barcode: &[Option<i8>]) -> usize {
    let mut buffer = barcode.to_owned();
    'outer: for i in 1..=barcode.len() {
        buffer.clone_from_slice(barcode);
        for (pos, char) in barcode.iter().enumerate() {
            // We have a joker, we don't care of it's value
            let Some(char) = char else { continue };

            // If our buffer is a joker, update it and continue
            let past = buffer[pos % i];
            if let Some(past) = past {
                if past != *char {
                    // This repetition does not work to print the label, try next one
                    continue 'outer;
                }
            } else {
                // Update the buffer for later
                buffer[pos % i] = Some(*char);
            }
        }
        // If we are here, this mean our arrangement work. Update the total and test next
        // one.
        return i;
    }

    unreachable!()
}

pub fn solve_part_one(barcodes: &[Vec<Option<i8>>]) -> usize {
    let mut total = 0;

    for barcode in barcodes {
        total += get_barcode_minimum_cost(barcode);
    }
    total
}

pub fn solve_part_two(data: &[Vec<Option<i8>>]) -> usize {
    // Create the new barcode
    let barcode: Vec<_> = data
        .iter()
        .flat_map(|barcode| barcode.iter())
        .cloned()
        .collect();
    get_barcode_minimum_cost(&barcode)
}
