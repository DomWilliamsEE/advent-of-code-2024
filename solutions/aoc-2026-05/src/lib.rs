use common::prelude::*;
use std::collections::HashMap;
use std::fmt::{Debug, Display, Formatter};

pub struct Day05_2026;

impl Solution for Day05_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => explore(&parse(input), 3),
            PartNumber::Part2 => explore_until_max_digits(&parse(input), 4),
        }
    }
}

solution!(
    Day05_2026,
    [
        example_part1(4268, "[9] [*9] [/2] [1->9] [oct] [bksp]"),
        solution_part1(Some(17847)),
        example_part2(35332647, "[9] [*9] [/2] [1->9] [oct] [bksp]"),
        solution_part2(Some(44938430)),
    ]
);

#[test]
fn test_build_2026_05() {}

// -----

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace { src: u8, dst: u8 },
    Octal,
    Backspace,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|s| {
            let txt = s.trim_matches(&['[', ']']);
            if txt.starts_with('*') {
                Button::Multiply(txt[1..].parse().unwrap())
            } else if txt.starts_with('/') {
                Button::Divide(txt[1..].parse().unwrap())
            } else if txt.contains("->") {
                Button::Replace {
                    src: txt[0..1].parse().unwrap(),
                    dst: txt[3..].parse().unwrap(),
                }
            } else if txt == "oct" {
                Button::Octal
            } else if txt == "bksp" {
                Button::Backspace
            } else {
                Button::Append(txt.parse().unwrap())
            }
        })
        .collect()
}

fn apply_button(display: &str, button: Button) -> String {
    let cur_value = display.parse::<u64>().unwrap();
    match button {
        Button::Append(i) if cur_value == 0 => i.to_string(),
        Button::Append(i) => {
            let mut out = display.to_string();
            out.push_str(&i.to_string());
            out
        }
        Button::Multiply(i) => (cur_value * i as u64).to_string(),
        Button::Divide(i) => (cur_value / i as u64).to_string(),
        Button::Replace { src, dst } => {
            let src = src.to_string();
            let dst = dst.to_string();
            display.replace(&src, &dst)
        }
        Button::Octal => {
            format!("{cur_value:o}")
        }
        Button::Backspace => {
            let mut str = Vec::from(display.to_string());
            str.pop();

            if str.is_empty() {
                "0".to_string()
            } else {
                String::from_utf8(str).unwrap()
            }
        }
    }
}

impl Debug for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}
impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(i) => write!(f, "[{i}]"),
            Button::Multiply(i) => write!(f, "[*{i}]"),
            Button::Divide(i) => write!(f, "[/{i}]"),
            Button::Replace { src, dst } => write!(f, "[{src}->{dst}]"),
            Button::Octal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn explore(buttons: &[Button], depth: usize) -> i64 {
    fn recurse(
        all_buttons: &[Button],
        cur_buttons: &mut Vec<Button>,
        display: &str,
        depth_remaining: usize,
        record: &mut HashMap<u64, Box<[Button]>>,
    ) {
        if depth_remaining == 0 {
            return;
        }

        // println!("eval buttons {cur_buttons:?} at depth {depth_remaining}: {display:?}");

        for &button in all_buttons {
            cur_buttons.push(button);
            let new_display = apply_button(display, button);
            record.insert(
                new_display.parse().unwrap(),
                cur_buttons.iter().copied().collect(),
            );

            recurse(
                all_buttons,
                cur_buttons,
                &new_display,
                depth_remaining - 1,
                record,
            );
            cur_buttons.pop();
        }
    }

    let mut record = HashMap::new();
    recurse(buttons, &mut vec![], "0", depth, &mut record);

    for (i, buttons) in record.iter().sorted_unstable_by_key(|(i, _)| **i) {
        println!("{i:<4}: {}", buttons.iter().join(", "));
    }
    record.keys().sum::<u64>() as i64
}

fn explore_until_max_digits(buttons: &[Button], max_digits: usize) -> i64 {
    fn recurse(
        all_buttons: &[Button],
        cur_buttons: &mut Vec<Button>,
        display: &str,
        max_digits: usize,
        record: &mut HashMap<u64, Box<[Button]>>,
        cache: &mut HashMap<(String, Button), String>,
    ) {
        // println!("eval buttons {cur_buttons:?}: {display:?}");

        for &button in all_buttons {
            // if already seen this display value with same button, skip recursing further

            let cache_key = (display.to_string(), button);
            if cache.contains_key(&cache_key) {
                // println!("got from cache {res}");
            } else {
                cur_buttons.push(button);
                let new_val = apply_button(display, button);

                let new_display = if new_val.len() <= max_digits {
                    &new_val
                } else {
                    display
                };

                record.insert(
                    new_display.parse().unwrap(),
                    cur_buttons.iter().copied().collect(),
                );
                cache.insert(cache_key, new_display.to_string());

                if new_display != display {
                    recurse(
                        all_buttons,
                        cur_buttons,
                        &new_display,
                        max_digits,
                        record,
                        cache,
                    );
                }
                cur_buttons.pop();
            }
        }
    }

    let mut record = HashMap::new();
    let mut cache = HashMap::new();
    recurse(
        buttons,
        &mut vec![],
        "0",
        max_digits,
        &mut record,
        &mut cache,
    );

    for (i, buttons) in record.iter().sorted_unstable_by_key(|(i, _)| **i) {
        println!("{i:<4}: {} buttons", buttons.len());
        // println!("{i:<4}: {}", buttons.iter().join(", "));
    }
    record.keys().sum::<u64>() as i64
}
