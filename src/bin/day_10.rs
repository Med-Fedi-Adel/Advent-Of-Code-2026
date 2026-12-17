use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs,
};

fn main() {
    let input = fs::read_to_string("./input/day10_10.txt").expect("Cannot open day 10");

    let mut part1 = 0usize;
    let mut part2 = 1i64;

    for (i, block) in input.split("\n\n").enumerate() {
        let grid: Vec<&[u8]> = block
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.as_bytes())
            .collect();

        if grid.is_empty() {
            continue;
        }

        let maze = Maze::new(&grid);

        let p1 = maze.part1();
        let p2 = maze.part2();
        println!("maze {}: part1 = {p1}, part2 = {p2}", i + 1);

        part1 += p1;
        part2 *= p2;
    }

    println!("part 1: {part1}");
    println!("part 2: {part2}");
}

struct Maze {
    /// next[d][cell] = cell reached by moving in direction d, or `cell` if blocked.
    next: [Vec<u16>; 4],
    /// Steps from a cell to the nearest 'S', ignoring other robots.
    dist: Vec<u32>,
    start: Vec<u16>,
}

impl Maze {
    fn new(grid: &[&[u8]]) -> Self {
        let m = grid.len();
        let n = grid.iter().map(|r| r.len()).max().unwrap();

        let at = |i: usize, j: usize| -> u8 { grid[i].get(j).copied().unwrap_or(b'#') };

        // Number the open cells so a whole state fits in u16s. Walls keep a
        // junk id; `next` only reads ids of neighbours it already know are open.
        let mut id = vec![0u16; m * n];
        let mut cells = Vec::new();
        for i in 0..m {
            for j in 0..n {
                if at(i, j) != b'#' {
                    id[i * n + j] = cells.len() as u16;
                    cells.push((i, j));
                }
            }
        }

        let dirs = [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)];
        let mut next = [
            vec![0u16; cells.len()],
            vec![0u16; cells.len()],
            vec![0u16; cells.len()],
            vec![0u16; cells.len()],
        ];

        let mut robots = Vec::new();
        let mut sinks = Vec::new();

        for (c, &(i, j)) in cells.iter().enumerate() {
            match at(i, j) {
                b'@' => robots.push(c as u16),
                b'S' => sinks.push(c as u16),
                _ => {}
            }

            for (d, &(di, dj)) in dirs.iter().enumerate() {
                let (u, v) = (i as i32 + di, j as i32 + dj);
                let blocked = u < 0
                    || u >= m as i32
                    || v < 0
                    || v >= n as i32
                    || at(u as usize, v as usize) == b'#';

                next[d][c] = if blocked {
                    c as u16
                } else {
                    id[u as usize * n + v as usize]
                };
            }
        }

        // Multi-source BFS from every 'S': an admissible lower bound on the
        // steps each robot still needs, since one move advances it by <= 1.
        let mut dist = vec![u32::MAX; cells.len()];
        let mut dq = VecDeque::new();
        for &s in &sinks {
            dist[s as usize] = 0;
            dq.push_back(s);
        }
        while let Some(c) = dq.pop_front() {
            for d in 0..4 {
                let u = next[d][c as usize];
                if u != c && dist[u as usize] == u32::MAX {
                    dist[u as usize] = dist[c as usize] + 1;
                    dq.push_back(u);
                }
            }
        }

        Maze {
            next,
            dist,
            start: robots,
        }
    }

    fn part1(&self) -> usize {
        self.start
            .iter()
            .map(|&c| self.dist[c as usize] as usize)
            .sum()
    }

    /// Remaining-cost lower bound: the robot with the furthest walk to an 'S'.
    fn heuristic(&self, s: &[u16]) -> u32 {
        s.iter().map(|&c| self.dist[c as usize]).max().unwrap()
    }

    fn step(&self, s: &[u16], d: usize) -> Vec<u16> {
        s.iter().map(|&c| self.next[d][c as usize]).collect()
    }

    /// Fewest moves until every robot stands on an 'S'.
    ///
    /// Each robot is sealed in its own sub-maze, but they all share one move
    /// word, so the search space is the full product of their positions --
    /// plain BFS over it exhausts 8 GB on the 12-robot maze. The heuristic is
    /// what makes this tractable; it is consistent (it drops by at most 1 per
    /// move), so the first time a state comes off the heap its cost is optimal.
    fn part2(&self) -> i64 {
        let mut g: HashMap<Vec<u16>, u32> = HashMap::new();
        let mut heap = BinaryHeap::new();

        g.insert(self.start.clone(), 0);
        heap.push(Reverse((self.heuristic(&self.start), self.start.clone())));

        while let Some(Reverse((f, s))) = heap.pop() {
            let gs = g[&s];
            let hs = self.heuristic(&s);

            // Stale queue entry superseded by a cheaper insertion.
            if gs + hs != f {
                continue;
            }
            if hs == 0 {
                return gs as i64;
            }

            for d in 0..4 {
                let ns = self.step(&s, d);
                let ng = gs + 1;

                match g.get(&ns) {
                    Some(&old) if old <= ng => continue,
                    _ => {}
                }

                let nf = ng + self.heuristic(&ns);
                g.insert(ns.clone(), ng);
                heap.push(Reverse((nf, ns)));
            }
        }

        panic!("no solution for this grid");
    }
}
