use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader},
};

fn main() -> io::Result<()> {
    let file = File::open("./input/day1_1.txt")?;
    let reader = BufReader::new(file);

    let numbers: Vec<i32> = reader
        .lines()
        .map(|line| {
            line?
                .trim()
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        })
        .collect::<io::Result<_>>()?;

    println!("{}", day_1(numbers));

    Ok(())
}

fn day_1(numbers: Vec<i32>) -> i32 {
    let n = numbers.len();

    let mut elements = HashMap::new();

    for num in &numbers {
        *elements.entry(num).or_insert(0) += 1;
    }

    let mut occur = vec![vec![]; n + 1];

    for (&k, &v) in &elements {
        occur[v].push(k);
    }

    let mut res = 1;
    let mut remaining = 3;

    // rev the iterator for the first star and that's it. Bucket Sorting
    for i in 0..=n {
        if occur[i].is_empty() {
            continue;
        }

        for &&num in &occur[i] {
            if remaining == 0 {
                return res;
            }

            res *= num;
            remaining -= 1;
        }
    }

    0
}
