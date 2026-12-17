use std::fs;

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
const ALL: u8 = 15;
const DIRECTIONS: [u8; 4] = [UP, RIGHT, DOWN, LEFT];

enum Side {
    Blocked,
    Open,
    Forced,
}

fn main() {
    part1();
}

fn part1() {
    let mut grid = parse();
    fill_grid(&mut grid);
    let total_time = sum(&grid);

    println!("part 1: {}", total_time);
}

fn parse() -> Vec<Vec<u8>> {
    let input = fs::read_to_string("./day9_9.txt").expect("cannot open day9");

    let mut grid = vec![];

    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        grid.push(line.as_bytes().to_vec());
    }

    grid
}

fn sum(grid: &Vec<Vec<u8>>) -> u64 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut res = 0;
    for i in 0..m {
        for j in 0..n {
            if let Some((base_time, _)) = trace(grid[i][j]) {
                res += base_time * (1 + i as u64 + 1000 * j as u64);
            }
        }
    }
    res
}

fn fill_grid(grid: &mut Vec<Vec<u8>>) {
    let (m, n) = (grid.len(), grid[0].len());

    loop {
        let mut changed = false;

        for i in 0..m {
            for j in 0..n {
                if grid[i][j] != b'.' {
                    continue;
                }

                let mut blocked = 0u8;
                let mut must = 0u8;

                for dir in DIRECTIONS {
                    match classify(grid, i, j, dir) {
                        Side::Blocked => blocked |= dir,
                        Side::Forced => must |= dir,
                        Side::Open => {}
                    }
                }

                let can = ALL & !blocked;

                let shape = if must.count_ones() == 2 {
                    must
                } else if can.count_ones() == 2 {
                    can
                } else {
                    continue;
                };

                grid[i][j] = shape_of(shape);
                changed = true;
            }
        }

        if !changed {
            return;
        }
    }
}

fn classify(grid: &Vec<Vec<u8>>, i: usize, j: usize, dir: u8) -> Side {
    let Some(tile) = neighbour(grid, i, j, dir) else {
        return Side::Blocked;
    };

    let Some((_, mask)) = trace(tile) else {
        return if tile == b'.' {
            Side::Open
        } else {
            Side::Blocked
        };
    };

    if mask & opposite(dir) != 0 {
        Side::Forced
    } else {
        Side::Blocked
    }
}

fn opposite(dir: u8) -> u8 {
    if dir == UP {
        return DOWN;
    }

    if dir == DOWN {
        return UP;
    }

    if dir == LEFT {
        return RIGHT;
    }

    LEFT
}

fn shape_of(mask: u8) -> u8 {
    let tiles = [b'|', b'-', b'F', b'7', b'L', b'J'];

    for t in tiles {
        if let Some((_, candidate_mask)) = trace(t)
            && candidate_mask == mask
        {
            return t;
        }
    }

    0
}

fn neighbour(grid: &Vec<Vec<u8>>, i: usize, j: usize, dir: u8) -> Option<u8> {
    let (i, j) = match dir {
        UP => (i.checked_sub(1)?, j),
        DOWN => (i + 1, j),
        LEFT => (i, j.checked_sub(1)?),
        _ => (i, j + 1),
    };

    grid.get(i)?.get(j).copied()
}

fn trace(tile: u8) -> Option<(u64, u8)> {
    match tile {
        b'|' => Some((2, UP | DOWN)),
        b'-' => Some((3, LEFT | RIGHT)),
        b'F' => Some((5, DOWN | RIGHT)),
        b'7' => Some((7, DOWN | LEFT)),
        b'L' => Some((11, UP | RIGHT)),
        b'J' => Some((13, UP | LEFT)),
        _ => None,
    }
}
