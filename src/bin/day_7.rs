use std::{
    collections::{HashMap, HashSet},
    fs,
};

enum Rule {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

struct Equation {
    terms: Vec<(String, f64)>,
    rhs_x: f64,
    rhs_y: f64,
}

fn main() {
    part1();
    part2();
}

fn part2() {
    let mut equations = parse_equations();
    let pivots = eliminate(&mut equations);
    let mut memo = HashMap::new();
    let (x, y) = resoudre_x("X", &equations, &pivots, &mut memo);

    println!("X is at : {x},{y}");
}

fn resoudre_x(
    name: &str,
    equations: &[Equation],
    pivots: &HashMap<String, usize>,
    memo: &mut HashMap<String, (f64, f64)>,
) -> (f64, f64) {
    if let Some(&val) = memo.get(name) {
        return val;
    }

    let Some(&row) = pivots.get(name) else {
        return (0.0, 0.0);
    };

    let equation = &equations[row];
    let (mut x, mut y) = (equation.rhs_x, equation.rhs_y);

    for (other_term, _) in &equation.terms {
        if other_term == name {
            continue;
        }

        let (ox, oy) = resoudre_x(&other_term, equations, pivots, memo);
        x -= ox;
        y -= oy;
    }

    memo.insert(name.to_string(), (x, y));
    (x, y)
}

fn eliminate(equations: &mut [Equation]) -> HashMap<String, usize> {
    // first i need to know for each variable which equation is currently using it
    let mut in_eq = HashMap::new();
    for (i, eq) in equations.iter().enumerate() {
        for (name, _) in &eq.terms {
            in_eq
                .entry(name.clone())
                .or_insert(HashSet::new())
                .insert(i);
        }
    }

    let mut used = vec![false; equations.len()];
    let mut pivots = HashMap::new();

    loop {
        // i should get the equation with the fewest terms
        let Some(equation_index) = (0..equations.len())
            .filter(|&i| !used[i] && !equations[i].terms.is_empty())
            .min_by_key(|&i| equations[i].terms.len())
        else {
            break;
        };

        // i should get the variable with the fewest equations
        let pivot = equations[equation_index]
            .terms
            .iter()
            .min_by_key(|(name, _)| in_eq[name].len())
            .map(|(name, _)| name.clone())
            .unwrap();

        // his coefficient should be 1 now
        let c = coeff(&equations[equation_index], &pivot);
        for (_, v) in equations[equation_index].terms.iter_mut() {
            *v /= c;
        }
        equations[equation_index].rhs_x /= c;
        equations[equation_index].rhs_y /= c;

        // the pivot should no longer exist in the other equations where he appears so i should set
        // it to 0 and add the other terms of the pivot equations to the other equations where the
        // he exists.

        let pivot_equation_terms = equations[equation_index].terms.clone();
        let (prx, pry) = (
            equations[equation_index].rhs_x,
            equations[equation_index].rhs_y,
        );

        for j in in_eq[&pivot].clone() {
            if j == equation_index || used[j] {
                continue;
            }

            let f = coeff(&equations[j], &pivot);
            if f == 0.0 {
                continue;
            }

            for (name, v) in &pivot_equation_terms {
                let new = coeff(&equations[j], name) - f * v;
                set_coeff(&mut equations[j], name, new, j, &mut in_eq);
            }
            equations[j].rhs_x -= f * prx;
            equations[j].rhs_y -= f * pry;
        }

        used[equation_index] = true;
        pivots.insert(pivot, equation_index);
    }

    pivots
}

fn set_coeff(
    equation: &mut Equation,
    name: &String,
    new: f64,
    j: usize,
    in_eq: &mut HashMap<String, HashSet<usize>>,
) {
    let pos = equation.terms.iter().position(|(n, _)| n == name);

    if new == 0.0 {
        if let Some(p) = pos {
            equation.terms.remove(p);
            in_eq.get_mut(name).unwrap().remove(&j);
        }
        return;
    }

    match pos {
        Some(p) => equation.terms[p].1 = new,
        None => {
            equation.terms.push((name.to_string(), new));
            in_eq.entry(name.to_string()).or_default().insert(j);
        }
    }
}

fn coeff(equation: &Equation, pivot_name: &str) -> f64 {
    for (term_name, coefficient) in &equation.terms {
        if term_name == pivot_name {
            return *coefficient;
        }
    }

    0.0
}

fn parse_equations() -> Vec<Equation> {
    let input = fs::read_to_string("./input/day7_7.txt").expect("Cannot open day 7");

    let mut equations = vec![];

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("expected ' is '");

        let mut equation = Equation {
            terms: vec![],
            rhs_x: 0.,
            rhs_y: 0.,
        };

        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').expect("expected x,y");

            equation.terms.push((name.to_string(), 1.));
            equation.rhs_x = x.parse().expect("bad x");
            equation.rhs_y = y.parse().expect("bad y");
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").expect("expected 'a and b'");
            equation.terms.push((name.to_string(), 2.));
            equation.terms.push((a.to_string(), -1.));
            equation.terms.push((b.to_string(), -1.));
        } else {
            let (offset, from) = rest.split_once(" from ").expect("expected 'dx,dy from n'");
            let (dx, dy) = offset.split_once(',').expect("expected dx,dy");
            equation.terms.push((name.to_string(), 1.));
            equation.terms.push((from.to_string(), -1.));
            equation.rhs_x = dx.parse().expect("bad dx");
            equation.rhs_y = dy.parse().expect("bad dy");
        }

        equations.push(equation);
    }
    equations
}

fn part1() {
    let input = fs::read_to_string("./input/day7_7.txt").expect("Cannot open day 7");

    let mut rules: HashMap<String, Rule> = HashMap::new();

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("expected ' is '");

        let rule = if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').expect("expected x,y");
            Rule::At(x.parse().expect("bad x"), y.parse().expect("bad y"))
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").expect("expected 'a and b'");
            Rule::Between(a.to_string(), b.to_string())
        } else {
            let (offset, from) = rest.split_once(" from ").expect("expected 'dx,dy from n'");
            let (dx, dy) = offset.split_once(',').expect("expected dx,dy");
            Rule::From(
                dx.parse().expect("bad dx"),
                dy.parse().expect("bad dy"),
                from.to_string(),
            )
        };

        rules.insert(name.to_string(), rule);
    }

    let mut known: HashMap<String, (i64, i64)> = HashMap::new();
    let (x, y) = resolve("SHOVEL", &rules, &mut known);

    println!("part 1: {x},{y}");
}

fn resolve(
    name: &str,
    rules: &HashMap<String, Rule>,
    known: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if let Some(&pos) = known.get(name) {
        return pos;
    }

    let pos = match rules.get(name).expect("unknown location") {
        Rule::At(x, y) => (*x, *y),
        Rule::From(dx, dy, from) => {
            let (x, y) = resolve(from, rules, known);
            (x + dx, y + dy)
        }
        Rule::Between(a, b) => {
            let (ax, ay) = resolve(a, rules, known);
            let (bx, by) = resolve(b, rules, known);
            ((ax + bx) / 2, (ay + by) / 2)
        }
    };

    known.insert(name.to_string(), pos);
    pos
}
