use common::prelude::*;
use glam::{ivec2, DVec2, IVec2};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

pub struct Day07_2026;

impl Solution for Day07_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => fmt(find("SHOVEL", &parse(input))),
            PartNumber::Part2 => fmt(find("X", &parse(input))),
        }
    }
}

fn fmt(v: IVec2) -> String {
    format!("{},{}", v.x, v.y)
}

solution!(
    Day07_2026,
    [
        example_part1(
            "10185,13797",
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
        ),
        solution_part1(Some("10495,13511")),
        example_part2(
            "-5,-5",
            "A is at 0,0
A is between SHOVEL and X
SHOVEL is 10,10 from X"
        ),
        solution_part2(Some("14259,14236")),
    ]
);

#[test]
fn test_build_2026_07() {}

// -----

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Position {
    Known(IVec2),
    Offset(IVec2, String),
    Between(String, String),
    DerivedFromBetween(String, String),
}

impl PartialOrd for Position {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Position {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_known = matches!(self, Position::Known(_));
        let other_known = matches!(other, Position::Known(_));

        (!self_known).cmp(&(!other_known))
    }
}

fn parse(input: &str) -> HashMap<String, Vec<Position>> {
    let mut facts = vec![];

    for s in input.lines() {
        let (target, pos) = s.split_once(' ').unwrap();

        let pos = if pos.contains("is at") {
            let (x, y) = pos.rsplit_once(' ').unwrap().1.split_once(',').unwrap();
            Position::Known(ivec2(x.parse().unwrap(), y.parse().unwrap()))
        } else if pos.contains("between") {
            let mut it = pos.split_whitespace().skip(2);
            let a = it.next().unwrap();
            let b = it.skip(1).next().unwrap();
            Position::Between(a.into(), b.into())
        } else {
            let mut it = pos.split_whitespace();
            let offset = it.nth(1).unwrap();
            let from = it.last().unwrap();

            let (x, y) = offset.split_once(',').unwrap();
            Position::Offset(ivec2(x.parse().unwrap(), y.parse().unwrap()), from.into())
        };

        if let Position::Offset(offset, from) = &pos {
            facts.push((from.clone(), Position::Offset(-offset, target.to_string())));
        } else if let Position::Between(a, b) = &pos {
            facts.push((
                a.clone(),
                Position::DerivedFromBetween(target.to_string(), b.clone()),
            ));
            facts.push((
                b.clone(),
                Position::DerivedFromBetween(target.to_string(), a.clone()),
            ));
        }

        facts.push((target.to_string(), pos));
    }
    facts.into_iter().into_group_map()
}

type Row = (HashMap<String, f64>, DVec2);

fn build_rows(names: &HashSet<String>, facts: &HashMap<String, Vec<Position>>) -> Vec<Row> {
    let mut rows = vec![];

    for name in names {
        for p in facts.get(name).into_iter().flatten() {
            let mut coeffs = HashMap::new();
            let value = match p {
                Position::Known(v) => {
                    coeffs.insert(name.clone(), 1.0);
                    v.as_dvec2()
                }
                Position::Offset(d, from) => {
                    coeffs.insert(name.clone(), 1.0);
                    coeffs.insert(from.clone(), -1.0);
                    d.as_dvec2()
                }
                Position::Between(a, b) => {
                    coeffs.insert(name.clone(), 2.0);
                    coeffs.insert(a.clone(), -1.0);
                    coeffs.insert(b.clone(), -1.0);
                    DVec2::ZERO
                }
                Position::DerivedFromBetween(a, b) => {
                    coeffs.insert(name.clone(), 1.0);
                    coeffs.insert(a.clone(), -2.0);
                    coeffs.insert(b.clone(), 1.0);
                    DVec2::ZERO
                }
            };
            rows.push((coeffs, value));
        }
    }

    rows
}

fn solve(mut rows: Vec<Row>) -> HashMap<String, DVec2> {
    let mut deferred: Vec<(String, Row)> = vec![];

    while !rows.is_empty() {
        let i = (0..rows.len()).min_by_key(|&i| rows[i].0.len()).unwrap();
        let (coeffs, value) = rows.swap_remove(i);
        let var = coeffs.keys().next().unwrap().clone();
        let b = coeffs[&var];
        println!("solving for {var} with {} rows left", rows.len());

        for (other_coeffs, other_value) in rows.iter_mut() {
            let Some(&a) = other_coeffs.get(&var) else {
                continue;
            };

            let mut new_coeffs = HashMap::new();
            for (n, k) in other_coeffs.iter() {
                new_coeffs.insert(n.clone(), k * b);
            }
            for (n, k) in coeffs.iter() {
                *new_coeffs.entry(n.clone()).or_default() -= k * a;
            }
            new_coeffs.retain(|_, k| *k != 0.0);

            *other_coeffs = new_coeffs;
            *other_value = *other_value * b - value * a;
        }

        rows.retain(|(coeffs, value)| !coeffs.is_empty());

        deferred.push((var, (coeffs, value)));
    }

    let mut solved: HashMap<String, DVec2> = HashMap::new();
    for (var, (coeffs, value)) in deferred.into_iter().rev() {
        let c = coeffs[&var];
        let mut rest = value;
        for (n, k) in coeffs.iter() {
            if *n != var {
                let other = solved.get(n).copied().unwrap_or(DVec2::ZERO);
                rest -= other * *k;
            }
        }

        solved.insert(var, rest / c);
    }

    solved
}

fn find(target: &str, facts: &HashMap<String, Vec<Position>>) -> IVec2 {
    let mut group: HashSet<String> = HashSet::new();
    let mut stack = vec![target.to_string()];
    while let Some(n) = stack.pop() {
        if !group.insert(n.clone()) {
            continue;
        }
        for p in facts.get(&n).into_iter().flatten() {
            match p {
                Position::Known(_) => {}
                Position::Offset(_, from) => stack.push(from.clone()),
                Position::Between(a, b) => {
                    stack.push(a.clone());
                    stack.push(b.clone());
                }
                Position::DerivedFromBetween(a, b) => {
                    stack.push(a.clone());
                    stack.push(b.clone());
                }
            }
        }
    }

    println!("{} needed", group.len());
    let solved = solve(build_rows(&group, facts));

    let p = solved[target];
    println!("{target} = {p}");
    p.round().as_ivec2()
}
