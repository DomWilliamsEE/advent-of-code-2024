use common::prelude::*;
use std::collections::VecDeque;

pub struct Day02_2026;

impl Solution for Day02_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => run_program(input.chars()),
            PartNumber::Part2 => find_longest_shuffle(input),
        }
    }
}

solution!(
    Day02_2026,
    [
        example_part1(16, "obbvb"),
        example_part1(11, "roygbv"),
        example_part1(30, "vbgyor"),
        example_part1(35, "vvvvvv"),
        solution_part1(Some(3798)),
        example_part2(32, "rybryb"),
        example_part2(33, "vrvbvg"),
        example_part2(55, "groovyyoyo"),
        example_part2(103, "roygbvroygbvroygbv"),
        solution_part2(Some(6313)),
    ]
);

#[test]
fn test_build_2026_02() {}

// -----

fn run_program(program: impl Iterator<Item = char>) -> i64 {
    let waypoints = WAYPOINTS.chars().cycle();

    let mut cursor = 0;
    let mut sum = 0;
    for next in program {
        let mut x = waypoints
            .clone()
            .skip(cursor)
            .position(|c| c == next)
            .unwrap();

        if x == 0 {
            x += 6;
        }
        cursor += x;
        sum += x as i64;
        // println!("find {next}: +{x} -> {sum} @ {cursor}")
    }

    sum
}

const WAYPOINTS: &'static str = "roygbv";

fn find_longest_shuffle(program: &str) -> i64 {
    let sorted = program
        .chars()
        .sorted_unstable_by_key(|c| {
            let idx = WAYPOINTS.chars().position(|x| *c == x).unwrap();
            // keep red first, otherwise reverse
            if idx > 0 {
                WAYPOINTS.len() - idx
            } else {
                idx
            }
        })
        .collect::<String>();
    dbg!(&sorted);

    run_program(sorted.chars())
}
