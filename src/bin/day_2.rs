use std::{collections::HashMap, fs};

fn main() {
    let program = fs::read_to_string("./input/day2_2.txt")
        .expect("no program")
        .trim()
        .to_string();

    // prob not good to pass ownership and return new but seems to work, for the first star you just
    // need not to rearrange the program input given
    let rearranged = rearrange(program);
    println!("{}", rearranged);
    let distances = prepare();

    day2(distances, rearranged);
}

fn rearrange(program: String) -> String {
    let program = program.as_bytes();
    let mut counter = HashMap::new();

    for &b in program {
        *counter.entry(b).or_insert(0usize) += 1usize;
    }

    let mut res = vec![b'r'; *counter.get(&b'r').unwrap_or(&0usize)];
    let mut v = vec![b'v'; *counter.get(&b'v').unwrap_or(&0usize)];
    let mut b = vec![b'b'; *counter.get(&b'b').unwrap_or(&0usize)];
    let mut g = vec![b'g'; *counter.get(&b'g').unwrap_or(&0usize)];
    let mut y = vec![b'y'; *counter.get(&b'y').unwrap_or(&0usize)];
    let mut o = vec![b'o'; *counter.get(&b'o').unwrap_or(&0usize)];

    res.append(&mut v);
    res.append(&mut b);
    res.append(&mut g);
    res.append(&mut y);
    res.append(&mut o);

    String::from_utf8(res).expect("something wrong in the rearrangement")
}

fn day2(distances: HashMap<(u8, u8), usize>, program: String) {
    let program = program.as_bytes();
    let mut res = 0;

    let mut curr = 'r' as u8;

    for &b in program {
        let dist = match distances.get(&(curr, b)) {
            Some(a) => a,
            None => &(0 as usize),
        };
        res += dist;
        curr = b;
    }

    println!("{res}");
}

fn prepare() -> HashMap<(u8, u8), usize> {
    let binding = String::from("roygbvroygbv");
    let waypoints = binding.as_bytes();
    let mut distances = HashMap::new();

    for i in 0..waypoints.len() {
        for j in (i + 1)..waypoints.len() {
            distances.insert((waypoints[i], waypoints[j]), j - i);
            if waypoints[i] == waypoints[j] {
                break;
            }
        }
    }

    distances
}
