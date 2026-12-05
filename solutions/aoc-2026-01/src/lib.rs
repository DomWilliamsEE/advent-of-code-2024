use common::prelude::*;
use std::cmp::Reverse;

pub struct Day01_2026;

impl Solution for Day01_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => {
                let counts = input.lines().map(|s| s.parse::<u64>().unwrap()).counts();
                let top = counts
                    .into_iter()
                    .sorted_unstable_by_key(|(_, n)| Reverse(*n))
                    .take(3);
                top.map(|(i, _)| i).product::<u64>() as i64
            }
            PartNumber::Part2 => {
                let counts = input.lines().map(|s| s.parse::<u64>().unwrap()).counts();
                let top = counts
                    .into_iter()
                    .sorted_unstable_by_key(|(_, n)| *n)
                    .take(3);
                top.map(|(i, _)| i).product::<u64>() as i64
            }
        }
    }
}

solution!(
    Day01_2026,
    [
        example_part1(
            186276,
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        ),
        solution_part1(Some(64195560)),
        solution_part2(Some(294123312)),
    ]
);

#[test]
fn test_build_2026_01() {}

// -----
