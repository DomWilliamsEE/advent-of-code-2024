use common::prelude::*;

pub struct Day08_2026;

impl Solution for Day08_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => parse(input).solve_smarter(),
            PartNumber::Part2 => parse(input).oh_shit().solve_smarter(),
        }
    }
}

solution!(
    Day08_2026,
    [
        example_part1(
            "dceacbed",
            "Seed: abcde
Password start: 60
Password length: 8"
        ),
        solution_part1(Some("fqphvmkbmfbhvmfq")),
        example_part2(
            "edebcaac",
            "Seed: abcde
Password start: 60
Password length: 8"
        ),
        solution_part2(Some("mkbqphhbfmkbqpmv")),
    ]
);

#[test]
fn test_build_2026_08() {}

// -----

#[derive(Debug)]
struct Params {
    seed: String,
    offset: usize,
    len: usize,
}

fn parse(input: &str) -> Params {
    let mut it = input.lines().map(|s| s.split_once(':').unwrap().1.trim());
    Params {
        seed: it.next().unwrap().to_string(),
        offset: it.next().unwrap().parse().unwrap(),
        len: it.next().unwrap().parse().unwrap(),
    }
}

impl Params {
    fn solve_stupidly(&self) -> String {
        println!("params: {self:?}");

        let mut s = self.seed.clone();
        let mut step = 1;
        while s.len() < self.offset + self.len {
            let substr = (&s[step - 1..step - 1 + step])
                .chars()
                .rev()
                .collect::<String>();
            s.push_str(&substr);
            println!("after step {step}, {} added {substr:?}: {s}", s.len());
            step += 1;
        }

        s[self.offset - 1..self.offset - 1 + self.len].to_string()
    }

    fn calculate_at_index(&self, idx: usize) -> char {
        let mut cur = idx;
        let mut iterations = 1;

        loop {
            if cur <= self.seed.len() {
                // 1 indexed
                return self.seed.chars().nth(cur - 1).unwrap();
            }

            let step = ((2.0 * (cur - self.seed.len()) as f64).sqrt() + 0.5).floor() as usize;
            let end_idx = self.seed.len() + (step * (step + 1)) / 2;
            let new_idx = step + end_idx - cur;
            println!("iter {iterations}: idx {cur}, step {step}, end idx {end_idx} -> {new_idx}");
            cur = new_idx;

            iterations += 1;
        }
    }

    fn solve_smarter(&self) -> String {
        println!("params: {self:?}");
        (self.offset..self.offset + self.len)
            .map(|i| {
                let c = self.calculate_at_index(i);
                println!("found {i}: {c}");
                c
            })
            .collect()
    }

    fn oh_shit(mut self) -> Self {
        self.offset += 100000000000000;
        self
    }
}
