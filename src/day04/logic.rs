fn get_barcode_minimum_cost(barcode: &[i8]) -> usize {
    'outer: for i in 1..barcode.len() {
        for j in 0..i {
            let mut search = 0;
            let mut k = j;
            while k < barcode.len() {
                let value = barcode[k];
                search |= value;
                if value != 0 && search != value {
                    continue 'outer;
                }
                k += i;
            }
        }
        return i;
    }

    barcode.len()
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
        .flatten()
        .cloned()
        .collect();
    get_barcode_minimum_cost(&barcode)
}
