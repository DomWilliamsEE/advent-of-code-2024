use common::prelude::*;
use std::collections::HashSet;
use std::iter::repeat_n;

pub struct Day04_2026;

impl Solution for Day04_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => input
                .lines()
                .map(|s| find_min_instruction_len_better(s))
                .sum::<usize>() as i64,
            PartNumber::Part2 => find_min_instruction_len_better(
                &input.lines().flat_map(|s| s.chars()).collect::<String>(),
            ) as i64,
        }
    }
}

solution!(
    Day04_2026,
    [
        example_part1(3, "rgbrgbrgbr"),
        example_part1(2, "?rv"),
        example_part1(5, "o??v???y"),
        example_part1(4, "?bg?v??"),
        example_part1(1, "?b?????"),
        example_part1(1, "??"),
        solution_part1(Some(7987)),
        example_part2(
            16,
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
        ),
        solution_part2(Some(1867)),
    ]
);

#[test]
fn test_build_2026_04() {}

// -----

fn check(barcode: &str, insn: &[char]) -> bool {
    let mut it = insn.iter().cycle();
    for expected in barcode.chars() {
        let actual = *it.next().unwrap();
        // println!("expect {expected} actual {actual}");
        if expected != actual && expected != '?' {
            return false;
        }
    }

    true
}

fn find_min_instruction_len(barcode: &str) -> usize {
    let uniqs = barcode
        .chars()
        .filter(|c| *c != '?')
        .collect::<HashSet<_>>();

    let missing_count = barcode.chars().filter(|c| *c == '?').count();

    // if missing_count == 0 {
    //     println!("{barcode} -> {:?}, {missing_count} => unique count", uniqs);
    //     return uniqs.len();
    // }

    if uniqs.is_empty() {
        println!("{barcode} -> {:?}, {missing_count} => 1", uniqs);
        return 1;
    }

    let candidates = (uniqs.len()..=barcode.len())
        .flat_map(|len| repeat_n(uniqs.iter().copied(), len).multi_cartesian_product());

    let mut best = usize::MAX;
    for c in candidates {
        let res = check(barcode, &c);
        if res {
            if c.len() < best {
                println!(" for {barcode} this worked as new best {c:?}");
            }
            best = best.min(c.len());
        }
    }

    println!("{barcode} -> {:?}, {missing_count} => {best}", uniqs);
    best
}

fn find_min_instruction_len_better(barcode: &str) -> usize {
    let chars = barcode.as_bytes();
    for len in 1..chars.len() {
        // check every multiple of len up to max len
        if (0..len).all(|start| {
            let mut cmp = None;
            chars.iter().skip(start).step_by(len).all(|x| {
                if *x == b'?' {
                    return true;
                }

                match cmp {
                    Some(c) => c == *x,
                    None => {
                        cmp = Some(*x);
                        true
                    }
                }
            })
        }) {
            return len;
        }
    }

    barcode.len()
}
