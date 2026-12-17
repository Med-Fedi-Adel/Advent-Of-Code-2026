use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let file = File::open("./input/day4_4.txt").expect("Cannot open day4");
    let reader = BufReader::new(file);

    let mut barcodes: Vec<Vec<u8>> = Vec::new();
    let mut max_len = 0;
    for line in reader.lines() {
        let line = line.expect("Cannot read line").into_bytes();
        max_len = max_len.max(line.len());
        barcodes.push(line);
    }

    let single_barcode: Vec<u8> = barcodes.into_iter().flatten().collect();

    day4(&vec![single_barcode]);

    // first star
    //day4(&barcodes);
}

fn day4(barcodes: &Vec<Vec<u8>>) {
    let mut res = 0;
    for barcode in barcodes {
        res += min_instructions(barcode);
    }
    println!("{res}");
}

fn min_instructions(barcode: &Vec<u8>) -> i32 {
    let n = barcode.len();

    for k in 1..=n {
        let mut pattern = vec![None; k];
        let mut valid = true;

        for i in 0..n {
            if barcode[i] == b'?' {
                continue;
            }

            if let Some(val) = pattern[i % k] {
                if val != barcode[i] {
                    valid = false;
                    break;
                }
            } else {
                pattern[i % k] = Some(barcode[i]);
            }
        }

        if valid {
            return k as i32;
        }
    }

    0
}
