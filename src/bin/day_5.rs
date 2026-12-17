use std::{collections::HashSet, fs::File, io::BufRead, io::BufReader};

enum Command {
    Append(i64),
    Octal,
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Backspace,
}

fn parse_command(token: &str) -> Command {
    let inner = token.trim_start_matches('[').trim_end_matches(']');

    if inner == "oct" {
        return Command::Octal;
    }
    if inner == "bksp" {
        return Command::Backspace;
    }
    if let Some(rest) = inner.strip_prefix('*') {
        return Command::Multiply(rest.parse().expect("bad multiply arg"));
    }
    if let Some(rest) = inner.strip_prefix('/') {
        return Command::Divide(rest.parse().expect("bad divide arg"));
    }
    if let Some((a, b)) = inner.split_once("->") {
        return Command::Replace(
            a.parse().expect("bad replace lhs"),
            b.parse().expect("bad replace rhs"),
        );
    }

    Command::Append(inner.parse().expect("bad append digit"))
}

fn apply(value: i64, command: &Command) -> i64 {
    match command {
        Command::Append(d) => {
            if value == 0 {
                *d
            } else {
                value * 10 + d
            }
        }
        Command::Octal => format!("{:o}", value).parse().expect("bad octal digits"),
        Command::Multiply(a) => value * a,
        Command::Divide(a) => value / a,
        Command::Replace(a, b) => {
            let a_char = std::char::from_digit(*a as u32, 10).expect("bad replace digit");
            let b_char = std::char::from_digit(*b as u32, 10).expect("bad replace digit");
            let replaced: String = value
                .to_string()
                .chars()
                .map(|c| if c == a_char { b_char } else { c })
                .collect();
            replaced.parse().expect("bad replace result")
        }
        Command::Backspace => {
            let s = value.to_string();
            if s.len() <= 1 {
                0
            } else {
                s[..s.len() - 1].parse().expect("bad backspace result")
            }
        }
    }
}

fn reachable_sum_part1(buttons: &[Command], max_presses: usize) -> i64 {
    let mut seen: HashSet<i64> = HashSet::from([0]);
    let mut frontier: HashSet<i64> = HashSet::from([0]);

    for _ in 0..max_presses {
        let mut next_frontier: HashSet<i64> = HashSet::new();
        for &value in &frontier {
            for command in buttons {
                let new_value = apply(value, command);
                if value % 10000 == value {
                    seen.insert(new_value);
                    next_frontier.insert(new_value);
                }
            }
        }
        frontier = next_frontier;
    }

    seen.into_iter().sum()
}

fn reachable_sum_part2(buttons: &[Command]) -> i64 {
    let mut seen: HashSet<i64> = HashSet::from([0]);
    let mut frontier: Vec<i64> = vec![0];

    while !frontier.is_empty() {
        let mut next_frontier: Vec<i64> = Vec::new();
        for &value in &frontier {
            for command in buttons {
                let new_value = apply(value, command);
                if new_value <= 9999 && seen.insert(new_value) {
                    next_frontier.push(new_value);
                }
            }
        }
        frontier = next_frontier;
    }

    seen.into_iter().sum()
}

fn main() {
    let file = File::open("./input/day5_5.txt").expect("Cannot open day5");
    let mut reader = BufReader::new(file);

    let mut commands = String::new();
    reader
        .read_line(&mut commands)
        .expect("Cannot read the line of commands");

    let buttons: Vec<Command> = commands.split_whitespace().map(parse_command).collect();

    //let part1 = reachable_sum_part1(&buttons, 3);
    //println!("{part1}");

    let part2 = reachable_sum_part2(&buttons);
    println!("{part2}");
}
