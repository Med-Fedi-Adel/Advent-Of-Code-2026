use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

fn parse_edges(lines: impl Iterator<Item = String>) -> HashMap<i64, Vec<i64>> {
    let mut adj: HashMap<i64, Vec<i64>> = HashMap::new();

    for line in lines {
        let (id, rest) = line.split_once('-').expect("expected `id-neighbors`");
        let id: i64 = id.parse().expect("bad light id");

        for neighbor in rest.split(',') {
            let neighbor: i64 = neighbor.parse().expect("bad neighbor id");
            adj.entry(id).or_default().push(neighbor);
            adj.entry(neighbor).or_default().push(id);
        }
    }

    for neighbors in adj.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    adj
}

fn bfs_distances(adj: &HashMap<i64, Vec<i64>>, start: i64) -> HashMap<i64, i64> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, d + 1);
                queue.push_back(v);
            }
        }
    }

    dist
}

fn middle_light(adj: &HashMap<i64, Vec<i64>>) -> i64 {
    let corners: Vec<i64> = adj
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| {
            println!("{id}");
            id
        })
        .collect();

    let a = corners[0];
    let dist_a = bfs_distances(adj, a);

    // 2 solutions can be possible either take all the 4 distances results from 4 bfs for the
    //   corners or take 2 adjacent corners and pickup the result using an axis based solution which
    //   is below. For the first one the middle node is the only node that will have the same common
    //   distance between the 4 corners.
    let &b = corners[1..]
        .iter()
        .min_by_key(|&&c| dist_a[&c])
        .expect("why there is not min corner ?");
    let dist_b = bfs_distances(adj, b);

    let side_u = dist_a[&b]; // length of the A-B side, minus 1
    let total = adj.len() as i64;
    let size_u = side_u + 1;
    let size_w = total / size_u;

    let w_mid = (size_w - 1) / 2;
    let u_mid = (size_u - 1) / 2;

    let mut res = 0;
    for &id in adj.keys() {
        let da = dist_a[&id];
        let db = dist_b[&id];
        let w = (da + db - side_u) / 2;
        let u = da - w;

        if id <= 3 {
            println!("id: {id} , u: {u}, w: {w}");
        }
        if w == w_mid && u == u_mid {
            res = id;
        }
    }

    // point 1 (47,30)
    let (u1, w1) = find_u_w(&dist_a, &dist_b, side_u, 1);
    // point 2 (29,59)
    let (u2, w2) = find_u_w(&dist_a, &dist_b, side_u, 2);
    // point 3 (56,35)
    let (u3, w3) = find_u_w(&dist_a, &dist_b, side_u, 3);

    let refs = [(u1, w1, 47, 30), (u2, w2, 29, 59), (u3, w3, 56, 35)];

    let (swap, sx, sy, ox, oy) = find_transform(&refs);

    let (u2026, w2026) = find_u_w(&dist_a, &dist_b, side_u, 2026);

    let (x, y) = (
        ox + sx * if swap { w2026 } else { u2026 },
        oy + sy * if swap { u2026 } else { w2026 },
    );

    println!("2026id , x: {x}, y: {y}");
    res
}

fn find_u_w(da: &HashMap<i64, i64>, db: &HashMap<i64, i64>, side_u: i64, id: i64) -> (i64, i64) {
    let da = da[&id];
    let db = db[&id];

    let w = (da + db - side_u) / 2;
    let u = da - w;

    (u, w)
}

fn find_transform(refs: &[(i64, i64, i64, i64); 3]) -> (bool, i64, i64, i64, i64) {
    for &swap in &[false, true] {
        for &sx in &[1, -1] {
            for &sy in &[1, -1] {
                let project = |u: i64, w: i64| -> (i64, i64) {
                    let (p, q) = if swap { (w, u) } else { (u, w) };
                    (sx * p, sy * q)
                };

                let (u0, w0, x0, y0) = refs[0];
                let (px0, py0) = project(u0, w0);
                let ox = x0 - px0;
                let oy = y0 - py0;

                let ok = refs.iter().all(|&(u, w, x, y)| {
                    let (px, py) = project(u, w);
                    px + ox == x && py + oy == y
                });

                if ok {
                    return (swap, sx, sy, ox, oy);
                }
            }
        }
    }
    (false, -1, -1, -1, -1)
}

fn main() {
    let file = File::open("./input/day6_6.txt").expect("Cannot open day6 input");
    let reader = BufReader::new(file);

    let lines = reader.lines().map(|line| line.expect("Cannot read line"));
    let adj = parse_edges(lines);

    println!("{}", middle_light(&adj));
}
