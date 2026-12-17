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

struct Board {
    m: usize,
    n: usize,
    wall: Vec<bool>,
    total: usize,
}

impl Board {
    fn new(grid: &Vec<Vec<u8>>) -> Self {
        let (m, n) = (grid.len(), grid[0].len());
        let mut wall = vec![false; m * n];
        let mut counter = 0;
        for i in 0..m {
            for j in 0..n {
                if grid[i][j] == b'#' {
                    wall[i * n + j] = true;
                    counter += 1;
                }
            }
        }

        Self {
            m,
            n,
            wall,
            total: m * n - counter,
        }
    }

    fn step(&self, k: usize, dir: u8) -> Option<usize> {
        let (i, j) = (k / self.n, k % self.n);

        let (i, j) = match dir {
            UP => (i.checked_sub(1)?, j),
            DOWN => (i + 1, j),
            LEFT => (i, j.checked_sub(1)?),
            _ => (i, j + 1),
        };

        // then gives option on boolean checks
        (i < self.m && j < self.n).then(|| i * self.n + j)
    }
}

#[derive(Clone)]
struct State {
    known: Vec<u8>,
    banned: Vec<u8>,
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl State {
    fn new(board: &Board) -> Self {
        let (m, n) = (board.m, board.n);
        let mut banned = vec![0; m * n];

        for k in 0..m * n {
            if board.wall[k] {
                banned[k] = ALL;
                continue;
            }

            for dir in DIRECTIONS {
                if let Some(k) = board.step(k, dir)
                    && !board.wall[k]
                {
                    continue;
                }
                banned[k] |= dir;
            }
        }

        Self {
            known: vec![0; m * n],
            banned,
            parent: (0..m * n).into_iter().collect(),
            size: vec![1; m * n],
        }
    }

    fn find(&mut self, k: usize) -> usize {
        let mut node = k;
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }

        node
    }

    fn connect(&mut self, board: &Board, k: usize, dir: u8) -> bool {
        if board.wall[k] {
            return false;
        }

        if self.known[k] & dir != 0 {
            return true;
        }

        if self.banned[k] & dir != 0 {
            return false;
        }

        let neighbour = board.step(k, dir).unwrap();

        self.known[k] |= dir;
        self.known[neighbour] |= opposite(dir);

        if self.known[k].count_ones() > 2 || self.known[neighbour].count_ones() > 2 {
            return false;
        }

        let (mut pu, mut pv) = (self.find(k), self.find(neighbour));

        if pu == pv {
            return self.size[pu] == board.total;
        }

        if self.size[pu] < self.size[pv] {
            std::mem::swap(&mut pu, &mut pv);
        }

        self.parent[pv] = pu;
        self.size[pu] += self.size[pv];

        true
    }

    fn cut(&mut self, board: &Board, k: usize, dir: u8) -> bool {
        if self.banned[k] & dir != 0 {
            return true;
        }

        if self.known[k] & dir != 0 {
            return false;
        }

        self.banned[k] |= dir;

        if let Some(neighbour) = board.step(k, dir)
            && !board.wall[neighbour]
        {
            self.banned[neighbour] |= opposite(dir);
        }

        (ALL & !self.banned[k]).count_ones() >= 2
    }

    fn propagate(&mut self, board: &Board) -> bool {
        loop {
            let mut changed = false;

            for k in 0..self.known.len() {
                if board.wall[k] {
                    continue;
                }

                let known = self.known[k];
                let avail = ALL & !self.banned[k];
                let undecided = avail & !known;

                if known.count_ones() > 2 || avail.count_ones() < 2 {
                    return false;
                }

                if undecided == 0 {
                    continue;
                }

                if known.count_ones() == 2 {
                    for dir in DIRECTIONS {
                        if undecided & dir != 0 {
                            if !self.cut(board, k, dir) {
                                return false;
                            }
                            changed = true;
                        }
                    }
                } else if avail.count_ones() == 2 {
                    for dir in DIRECTIONS {
                        if undecided & dir != 0 {
                            if !self.connect(board, k, dir) {
                                return false;
                            }
                            changed = true;
                        }
                    }
                }
            }

            if !changed {
                return true;
            }
        }
    }
}

fn main() {
    part1();
    part2();
}

fn part2() {
    let grid = parse();
    let board = Board::new(&grid);
    let mut state = State::new(&board);

    fill_out(&board, &mut state, &grid);

    let solved = solve(&board, state).unwrap();

    let final_grid_card = convert_to_grid(&board, &solved);
    let res = sum(&final_grid_card);

    println!("par2 : {}", res);
}

fn convert_to_grid(board: &Board, state: &State) -> Vec<Vec<u8>> {
    let (m, n) = (board.m, board.n);
    let mut grid = vec![vec![b'.'; n]; m];

    for i in 0..m {
        for j in 0..n {
            let k = i * n + j;

            if board.wall[k] {
                grid[i][j] = b'#';
            } else {
                grid[i][j] = shape_of(state.known[k]);
            }
        }
    }

    grid
}

fn fill_out(board: &Board, state: &mut State, grid: &Vec<Vec<u8>>) -> bool {
    for k in 0..board.m * board.n {
        let Some((_, mask)) = trace(grid[k / board.n][k % board.n]) else {
            continue;
        };

        for dir in DIRECTIONS {
            let ok = if mask & dir != 0 {
                state.connect(board, k, dir)
            } else {
                state.cut(board, k, dir)
            };

            if !ok {
                return false;
            }
        }
    }

    true
}

fn solve(board: &Board, mut state: State) -> Option<State> {
    if !state.propagate(board) {
        return None;
    }

    let Some((k, dir)) = first_undecided(board, &state) else {
        return Some(state);
    };

    let mut connected = state.clone();

    if connected.connect(board, k, dir)
        && let Some(solved) = solve(board, connected)
    {
        return Some(solved);
    }

    if state.cut(board, k, dir)
        && let Some(solved) = solve(board, state)
    {
        return Some(solved);
    }

    None
}

fn first_undecided(board: &Board, state: &State) -> Option<(usize, u8)> {
    for k in 0..state.known.len() {
        if board.wall[k] || state.known[k].count_ones() == 2 {
            continue;
        }

        let undecided = ALL & !state.banned[k] & !state.known[k];

        if undecided != 0 {
            let dir = DIRECTIONS
                .iter()
                .find(|&&dir| undecided & dir != 0)
                .copied()
                .unwrap();

            return Some((k, dir));
        }
    }

    None
}

fn part1() {
    let mut grid = parse();
    fill_grid(&mut grid);
    let total_time = sum(&grid);

    println!("part 1: {}", total_time);
}

fn parse() -> Vec<Vec<u8>> {
    let input = fs::read_to_string("./input/day9_9.txt").expect("cannot open day9");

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
