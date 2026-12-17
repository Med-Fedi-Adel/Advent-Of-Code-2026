use core::panic;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fs,
};

const SIDE: usize = 19;
const INF: i64 = i64::MAX / 4;

const C: usize = SIDE / 2;
const W: (usize, (usize, usize)) = (0, (C, 0));
const N: (usize, (usize, usize)) = (1, (0, C));
const E: (usize, (usize, usize)) = (2, (C, SIDE - 1));
const S: (usize, (usize, usize)) = (3, (SIDE - 1, C));
const PORTS: &[(usize, (usize, usize)); 4] = &[W, N, E, S];

type Mat = [[i64; 4]; 4];

fn main() {
    let rooms = parse();
    let mat = derive(&rooms);

    let res = mat[W.0][E.0];
    println!("result : {res}");
}

fn derive(rooms: &HashMap<u8, Diagram>) -> Mat {
    let level_0 = build_level_0(&rooms);

    let mut cur = level_0;
    for _ in 1..=9 {
        let mut next: HashMap<u8, Mat> = HashMap::new();

        for (&name, diagram) in rooms {
            next.insert(name, compose(&cur, &diagram.recursive));
        }

        cur = next;
    }

    cur[&b'T']
}

fn compose(prev: &HashMap<u8, Mat>, recursive: &Vec<Vec<u8>>) -> Mat {
    let mut res = [[-1; 4]; 4];

    for p in PORTS {
        djk(p.0, p.1.0, p.1.1, recursive, &prev, &mut res);
    }

    res
}

fn djk(
    port: usize,
    i: usize,
    j: usize,
    recursive: &Vec<Vec<u8>>,
    prev: &HashMap<u8, Mat>,
    res: &mut Mat,
) {
    let mut dist = [[[INF; 4]; SIDE]; SIDE];
    dist[i][j][port] = 0;
    let mut b = BinaryHeap::new();
    b.push(Reverse((0, i, j, port)));

    while let Some(Reverse((d, u, v, p))) = b.pop() {
        let room = recursive[u][v];
        let room_port_distances = prev[&room];

        for next_p in PORTS {
            let travel_dist = room_port_distances[p][next_p.0];

            if travel_dist == INF {
                continue;
            }

            let dir = ports_to_dirs(next_p.0);
            let (nu, nv) = (u as i32 + dir.0, v as i32 + dir.1);

            if nu < 0 || nu == SIDE as i32 || nv < 0 || nv == SIDE as i32 {
                continue;
            }

            let (nu, nv) = (nu as usize, nv as usize);
            let new_dist = d + travel_dist + 1;

            if dist[nu][nv][opposite_port(next_p.0)] <= new_dist {
                continue;
            }

            dist[nu][nv][opposite_port(next_p.0)] = new_dist;
            b.push(Reverse((new_dist, nu, nv, opposite_port(next_p.0))));
        }
    }

    for q in PORTS {
        let (tu, tv) = (q.1.0, q.1.1);
        let inside_travel_distance = prev[&recursive[tu][tv]];

        let mut best = INF;
        for pp in PORTS {
            let arrive = dist[tu][tv][pp.0];
            let inside = inside_travel_distance[pp.0][q.0];

            if arrive >= INF || inside >= INF {
                continue;
            }

            best = best.min(arrive + inside);
        }

        res[port][q.0] = best;
    }
}

fn opposite_port(port: usize) -> usize {
    if port == W.0 {
        E.0
    } else if port == E.0 {
        W.0
    } else if port == N.0 {
        S.0
    } else if port == S.0 {
        N.0
    } else {
        panic!("Shouldn't have an opposite in here")
    }
}

fn ports_to_dirs(port: usize) -> (i32, i32) {
    if port == W.0 {
        (0, -1)
    } else if port == N.0 {
        (-1, 0)
    } else if port == E.0 {
        (0, 1)
    } else if port == S.0 {
        (1, 0)
    } else {
        panic!("Shouldn't reach this branch ")
    }
}

fn build_level_0(rooms: &HashMap<u8, Diagram>) -> HashMap<u8, Mat> {
    let mut res = HashMap::new();

    for (
        &room,
        Diagram {
            mundane,
            recursive: _,
        },
    ) in rooms
    {
        let mut distances = [[-1i64; 4]; 4];

        for i in 0..4 {
            distances[i][i] = 0;
        }

        for p in PORTS {
            if distances[p.0].iter().any(|&d| d == -1) {
                bfs(p.0, p.1.0, p.1.1, mundane, &mut distances);
            }
        }

        res.insert(room, distances);
    }

    res
}

fn bfs(port: usize, i: usize, j: usize, mundane: &Vec<Vec<u8>>, distances: &mut Mat) {
    let mut dist = vec![vec![INF; SIDE]; SIDE];
    let mut dq = VecDeque::new();
    dq.push_front((i, j, 0));
    dist[i][j] = 0;

    let dirs = &[(0i32, 1i32), (1, 0), (0, -1), (-1, 0)];

    while let Some((u, v, d)) = dq.pop_front() {
        for &(du, dv) in dirs {
            let (nu, nv) = (u as i32 + du, v as i32 + dv);
            if nu < 0 || nu == SIDE as i32 || nv < 0 || nv == SIDE as i32 {
                continue;
            }

            let (nu, nv) = (nu as usize, nv as usize);

            if mundane[nu][nv] == b'#' || dist[nu][nv] <= d + 1 {
                continue;
            }

            dist[nu][nv] = d + 1;
            dq.push_back((nu, nv, d + 1));
        }
    }

    for p in PORTS {
        let min_dist = dist[p.1.0][p.1.1];
        distances[port][p.0] = min_dist;
        distances[p.0][port] = min_dist;
    }
}

fn parse() -> HashMap<u8, Diagram> {
    let input = fs::read_to_string("./input/day12_12.txt").expect("Cannot open day 12");

    let mut lines = input.lines();

    let mut rooms: HashMap<u8, Diagram> = HashMap::new();

    while let Some(line) = lines.next() {
        if line.is_empty() {
            continue;
        }

        if line.contains("Room") {
            let t: Vec<&str> = line.split_whitespace().collect();
            let room_type = t[1].as_bytes()[1];

            let mut mundane_room = vec![];
            let mut recursive_room = vec![];

            lines.next();

            while let Some(room_line) = lines.next() {
                if room_line.is_empty() {
                    break;
                }

                recursive_room.push(room_line.as_bytes().to_vec());
            }

            while let Some(room_line) = lines.next() {
                if room_line.is_empty() {
                    break;
                }

                mundane_room.push(room_line.as_bytes().to_vec());
            }

            let room_diagram = Diagram {
                mundane: mundane_room,
                recursive: recursive_room,
            };

            rooms.insert(room_type, room_diagram);
        }
    }

    rooms
}

struct Diagram {
    mundane: Vec<Vec<u8>>,
    recursive: Vec<Vec<u8>>,
}
