use common::prelude::*;
use std::collections::HashSet;

pub struct Day03_2026;

impl Solution for Day03_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => count_rects(input, false),
            PartNumber::Part2 => count_rects(input, true),
        }
    }
}

solution!(
    Day03_2026,
    [
        example_part1(
            1,
            "#...#
.....
.....
.....
#...#"
        ),
        example_part1(
            1,
            "#.###
.##.#
##.##
.#.#.
.##.#"
        ),
        example_part1(
            1,
            ".....
.....
.##..
.##..
....."
        ),
        example_part1(
            5,
            "#.#.#
.....
#.#.#
.....
#.#.#"
        ),
        solution_part1(Some(275)),
        example_part2(
            1,
            ".#...
....#
.....
#....
...#."
        ),
        example_part2(
            1,
            "..#..
.....
#...#
.....
..#.."
        ),
        example_part2(
            1,
            "....#..
.......
#......
.......
......#
.......
..#...."
        ),
        solution_part2(Some(906)),
    ]
);

#[test]
fn test_build_2026_03() {}

// -----

#[derive(Debug)]
enum Cell {
    Tree,
    Ground,
}

struct TreeGrid {
    dim: usize,
    data: Vec<Cell>,
}

impl TreeGrid {
    fn new(input: &str) -> Self {
        let data = input
            .lines()
            .flat_map(|line| line.chars())
            .map(|c| match c {
                '#' => Cell::Tree,
                '.' => Cell::Ground,
                _ => unreachable!(),
            })
            .collect_vec();

        let sz = data.len().isqrt();
        assert_eq!(sz.pow(2), data.len());

        TreeGrid { dim: sz, data }
    }

    fn check(&self, candidate: &Candidate) -> Option<[usize; 4]> {
        let tl_idx = candidate.top_left_idx;

        let tr_idx = self.translate_hor(tl_idx, candidate.size, candidate.rotation)?;
        let bl_idx = self.translate_ver(tl_idx, candidate.size, candidate.rotation)?;
        let br_idx = self.translate_hor(bl_idx, candidate.size, candidate.rotation)?;

        let cells = [tl_idx, tr_idx, bl_idx, br_idx]
            .into_iter()
            .map(|i| self.data.get(i))
            .collect_vec();

        cells
            .iter()
            .all(|c| matches!(c, Some(Cell::Tree)))
            .then(|| {
                let mut indices = [tl_idx, tr_idx, bl_idx, br_idx];
                indices.sort_unstable();
                indices
            })
    }

    fn translate_hor(&self, idx: usize, n: usize, rotation: usize) -> Option<usize> {
        let dx = n as isize - rotation as isize;
        let dy = rotation as isize;
        self.translate_idx(idx, (dx, dy))
    }

    fn translate_ver(&self, idx: usize, n: usize, rotation: usize) -> Option<usize> {
        let dx = -(rotation as isize);
        let dy = n as isize - rotation as isize;
        self.translate_idx(idx, (dx, dy))
    }

    fn translate_idx(&self, idx: usize, (dx, dy): (isize, isize)) -> Option<usize> {
        let old_x = idx % self.dim;
        let old_y = idx / self.dim;

        let new_x = old_x.checked_add_signed(dx)?;
        let new_y = old_y.checked_add_signed(dy)?;
        if new_x >= self.dim || new_y >= self.dim {
            return None;
        }

        Some(new_x + (self.dim * new_y))
    }
}

#[derive(Debug)]
struct Candidate {
    top_left_idx: usize,
    size: usize,
    rotation: usize,
}

fn count_rects(input: &str, rotations: bool) -> i64 {
    let grid = TreeGrid::new(input);

    let mut done = HashSet::new();

    for i in 0..grid.data.len() {
        for sz in 1..=grid.dim {
            let rotation_range = if rotations { grid.dim } else { 0 };
            let candidates = (0..=rotation_range).map(|rotation| Candidate {
                top_left_idx: i,
                size: sz,
                rotation,
            });

            for candidate in candidates {
                if let Some(match_indices) = grid.check(&candidate) {
                    done.insert(match_indices);
                }
            }
        }
    }

    done.len() as i64
}
