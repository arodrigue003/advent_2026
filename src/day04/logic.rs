fn get_barcode_minimum_cost(barcode: &[i8]) -> usize {
    'outer: for i in 1..=barcode.len() {
        for j in 0..i {
            let mut search = 0;
            // We will add values for each pos of our window
            for k in (j..barcode.len()).step_by(i) {
                search |= barcode[k];
                if search != 0 && barcode[k] != 0 && search != barcode[k] {
                    continue 'outer
                }
            }
        }
        return i
    }

    unreachable!()
}

pub fn solve_part_one(barcodes: &[Vec<i8>]) -> usize {
    let mut total = 0;

    for barcode in barcodes {
        total += get_barcode_minimum_cost(barcode);
    }
    total
}

pub fn solve_part_two(data: &[Vec<i8>]) -> usize {
    // Create the new barcode
    let barcode: Vec<_> = data
        .iter()
        .flat_map(|barcode| barcode.iter())
        .cloned()
        .collect();
    get_barcode_minimum_cost(&barcode)
}
