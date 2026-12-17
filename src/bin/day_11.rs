use std::fs;

fn main() {
    //part1();
    part2();
}

#[derive(Clone, Copy, Debug)]
enum Action {
    Add(i64),
    SubFrom(i64),
}

#[derive(Clone, Copy, Debug)]
enum Guard {
    Always,
    Lt(i64),
    Gt(i64),
}

#[derive(Clone, Copy, Debug)]
struct Op {
    action: Action,
    guard: Guard,
}

impl Op {
    fn new(line: &str) -> Self {
        let t: Vec<&str> = line.split_whitespace().collect();

        let mut guard = Guard::Always;
        if let Some(p) = t.iter().position(|&w| w == "if") {
            let y: i64 = t[p + 3].parse().unwrap();
            guard = if t[p + 2] == "<" {
                Guard::Lt(y)
            } else {
                Guard::Gt(y)
            };
        }

        let action = if t[2] == "acc" {
            Action::Add(t[4].parse::<i64>().unwrap())
        } else {
            Action::SubFrom(t[2].parse::<i64>().unwrap())
        };

        Self { guard, action }
    }

    fn apply(&self, acc: i64) -> i64 {
        match self.guard {
            Guard::Lt(y) if acc >= y => return acc,
            Guard::Gt(y) if acc <= y => return acc,
            _ => {}
        };

        match self.action {
            Action::Add(y) => return acc + y,
            Action::SubFrom(y) => return y - acc,
        }
    }

    fn preimage(&self, set: &[(i64, i64)]) -> Vec<(i64, i64)> {
        let via_action = match self.action {
            Action::Add(k) => shift(set, -k),
            Action::SubFrom(c) => reflect(set, c),
        };

        let mut res = clip(&via_action, guard_taken(self.guard));

        if let Some(window) = guard_skipped(self.guard) {
            res.extend(clip(set, window));
        }

        normalize(res)
    }
}

fn normalize(mut set: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    set.sort_unstable();

    let mut new_set: Vec<(i64, i64)> = vec![];

    for &(lo, hi) in &set {
        if lo > hi {
            continue;
        }

        if let Some((_, last_hi)) = new_set.last_mut()
            && lo <= *last_hi + 1i64
        {
            *last_hi = hi.max(*last_hi);
            continue;
        }

        new_set.push((lo, hi));
    }

    new_set
}

fn clip(set: &[(i64, i64)], window: (i64, i64)) -> Vec<(i64, i64)> {
    let mut new_set: Vec<(i64, i64)> = vec![];

    for &(lo, hi) in set {
        if lo > window.1 || hi < window.0 {
            continue;
        }

        new_set.push((lo.max(window.0), hi.min(window.1)));
    }

    new_set
}

const NEG_INF: i64 = i64::MIN / 4;
const POS_INF: i64 = i64::MAX / 4;

fn shift(set: &[(i64, i64)], d: i64) -> Vec<(i64, i64)> {
    let mut new_set = vec![];

    for &(lo, hi) in set {
        new_set.push((
            lo.saturating_add(d).clamp(NEG_INF, POS_INF),
            hi.saturating_add(d).clamp(NEG_INF, POS_INF),
        ));
    }

    new_set
}

fn reflect(set: &[(i64, i64)], c: i64) -> Vec<(i64, i64)> {
    let mut new_set = vec![];

    for &(lo, hi) in set.iter().rev() {
        new_set.push((
            c.saturating_sub(hi).clamp(NEG_INF, POS_INF),
            c.saturating_sub(lo).clamp(NEG_INF, POS_INF),
        ));
    }

    new_set
}

fn guard_taken(g: Guard) -> (i64, i64) {
    match g {
        Guard::Always => (NEG_INF, POS_INF),
        Guard::Lt(y) => (NEG_INF, y - 1),
        Guard::Gt(y) => (y + 1, POS_INF),
    }
}

fn guard_skipped(g: Guard) -> Option<(i64, i64)> {
    match g {
        Guard::Always => None,
        Guard::Lt(y) => Some((y, POS_INF)),
        Guard::Gt(y) => Some((NEG_INF, y)),
    }
}

fn count(set: &[(i64, i64)]) -> i64 {
    let mut res = 0;
    for &(lo, hi) in set {
        res += hi - lo + 1;
    }

    res
}

fn part2() {
    let input = fs::read_to_string("./input/day11_11.txt").expect("Cannot open day 11");

    let prog: Vec<Op> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| Op::new(l))
        .collect();

    let mut set = vec![(2026, 2026)];

    for op in prog.iter().rev() {
        set = op.preimage(&set);
    }

    println!("part2 .. : {}", count(&set));
}

fn part1() {
    let input = fs::read_to_string("./day11_11.txt").expect("Cannot open day 11");

    let mut acc: i64 = 504;

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let t: Vec<&str> = line.split_whitespace().collect();

        if let Some(p) = t.iter().position(|&w| w == "if") {
            let y: i64 = t[p + 3].parse().unwrap();
            let holds = if t[p + 2] == "<" { acc < y } else { acc > y };
            if !holds {
                continue;
            }
        }

        acc = if t[2] == "acc" {
            acc + t[4].parse::<i64>().unwrap()
        } else {
            t[2].parse::<i64>().unwrap() - acc
        };
    }

    println!("part 1: {acc}");
}
