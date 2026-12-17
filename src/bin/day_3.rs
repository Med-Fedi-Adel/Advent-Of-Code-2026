use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let file = File::open("./input/day3_3.txt").expect("Cannot open day3");
    let reader = BufReader::new(file);

    let mut grid: Vec<Vec<u8>> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Cannot read line");
        grid.push(line.into_bytes());
    }

    let m = grid.len();
    let n = grid[0].len();

    println!("m: {m}, n:{n}");

    //day3(grid, m, n);
    day3_part2(grid, m, n);
}

fn day3_part2(farm: Vec<Vec<u8>>, m: usize, n: usize) {
    let mut trees = Vec::new();

    for i in 0..m {
        for j in 0..n {
            if farm[i][j] == b'#' {
                trees.push((i as i32, j as i32));
            }
        }
    }

    let tree_set: HashSet<(i32, i32)> = trees.iter().copied().collect();
    let mut squares = HashSet::new();

    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let (x1, y1) = trees[i];
            let (x2, y2) = trees[j];

            let (dx, dy) = (x2 - x1, y2 - y1);

            // these are the perpendicular vectors for a segment of the square
            // and with them i can detect the other two points
            // that can complete the full square

            let rotations = [(-dy, dx), (dy, -dx)];

            for (vx, vy) in rotations {
                let c = (x1 + vx, y1 + vy);
                let d = (x2 + vx, y2 + vy);

                if tree_set.contains(&c) && tree_set.contains(&d) {
                    let mut square = [(x1, y1), (x2, y2), c, d];
                    square.sort_unstable();
                    squares.insert(square);
                }
            }
        }
    }

    println!("{}", squares.len());
}

fn day3(farm: Vec<Vec<u8>>, m: usize, n: usize) {
    let mut res = 0;

    for x in 0..m {
        for y in 0..n {
            if farm[x][y] == b'#' {
                let (mut x1, mut y1) = (x + 1, y + 1);

                while x1 < m && y1 < n {
                    if farm[x1][y1] == b'#' && farm[x][y1] == b'#' && farm[x1][y] == b'#' {
                        res += 1;
                    }

                    x1 += 1;
                    y1 += 1;
                }
            }
        }
    }

    println!("{res}");
}
