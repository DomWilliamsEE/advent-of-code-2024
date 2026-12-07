use common::prelude::*;
use glam::{ivec2, uvec2, IVec2, UVec2};
use std::collections::{HashMap, HashSet};
use std::iter::{once, repeat_n};

pub struct Day06_2026;

impl Solution for Day06_2026 {
    fn solve(input: &str, part: PartNumber) -> impl Into<SolutionResult> {
        match part {
            PartNumber::Part1 => {
                let graph = Graph::new(input);
                let last_layer = graph.layers.last().unwrap();
                assert_eq!(last_layer.len(), 1);
                SolutionResult::Int(*last_layer.into_iter().next().unwrap() as i64)
            }
            PartNumber::Part2 => {
                let graph = Graph::new(input);
                let (constraints, dst) = if graph.connections.len() == 9 {
                    // example lol
                    (
                        [(1, uvec2(11, 20)), (2, uvec2(10, 22)), (3, uvec2(12, 20))],
                        7,
                    )
                } else {
                    (
                        [(1, uvec2(47, 30)), (2, uvec2(29, 59)), (3, uvec2(56, 35))],
                        2026,
                    )
                };
                let pos = graph.resolve_coordinates(&constraints, dst);
                SolutionResult::String(format!("{},{}", pos.x, pos.y))
            }
        }
    }
}

solution!(
    Day06_2026,
    [
        example_part1(
            6,
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        ),
        solution_part1(Some(1480)),
        example_part2(
            "12,22",
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        ),
        solution_part2(Some("38,37")),
    ]
);

#[test]
fn test_build_2026_06() {}

// -----

struct Graph {
    connections: HashMap<u64, Vec<u64>>,
    layers: Vec<HashSet<u64>>,
}

const OFFSETS: [IVec2; 4] = [ivec2(-1, 0), ivec2(0, 1), ivec2(1, 0), ivec2(0, -1)];
impl Graph {
    fn new(input: &str) -> Self {
        let mut graph = HashMap::new();

        for s in input.lines() {
            let (node, connections) = s.split_once('-').unwrap();
            let node = node.parse::<u64>().unwrap();
            for connection in connections.split(',').map(|s| s.parse::<u64>().unwrap()) {
                graph.entry(node).or_insert_with(Vec::new).push(connection);
                graph.entry(connection).or_insert_with(Vec::new).push(node);
            }
        }

        let layers = Self::calculate_layers(&graph);
        // println!("graph has {} nodes: {:#?}", graph.len(), graph);

        Self {
            connections: graph,
            layers,
        }
    }

    fn calculate_layers(connections: &HashMap<u64, Vec<u64>>) -> Vec<HashSet<u64>> {
        let mut layers = vec![];
        let mut connections = connections.clone();
        let mut corners = HashSet::new();

        loop {
            let outer = connections
                .iter()
                .filter_map(|(node, connections)| (connections.len() != 4).then_some(*node))
                .collect::<HashSet<_>>();

            if outer.is_empty() {
                break;
            }

            corners.extend(
                connections
                    .iter()
                    .filter_map(|(node, connections)| (connections.len() == 2).then_some(*node)),
            );

            connections.retain(|n, c| {
                c.retain(|c| !outer.contains(c));
                !outer.contains(n)
            });

            layers.push(outer);
        }

        println!("found {} layers", layers.len());
        if layers.len() < 10 {
            for (i, layer) in layers.iter().enumerate() {
                println!(" layer {i:02}: {layer:?}")
            }
        }
        layers
    }

    fn is_partial_layout_valid(&self, layout: &HashMap<u64, UVec2>) -> bool {
        let mut seen = HashSet::new();
        let pos_to_node = layout
            .iter()
            .map(|(k, v)| (*v, *k))
            .collect::<HashMap<_, _>>();

        for (node, pos) in layout {
            if !seen.insert(*pos) {
                // duplicate pos
                return false;
            }

            let actual_neighbours = OFFSETS
                .iter()
                .filter_map(|o| {
                    let pos = pos.checked_add_signed(*o)?;
                    pos_to_node.get(&pos).copied() //.map(|n| (*n, pos))
                })
                .collect_vec();

            let expected_neighbours = self.connections.get(node).expect("invalid node");

            for actual in actual_neighbours.iter() {
                if !expected_neighbours.contains(actual) {
                    // wrong neighbour
                    return false;
                }
            }

            let mut satisfied = [false; 4]; // parallel to OFFSETS
            for neighbour in expected_neighbours {
                let Some(neighbour_pos) = layout.get(neighbour) else {
                    // neighbour missing
                    continue;
                };

                let offset = neighbour_pos.as_ivec2() - pos.as_ivec2();
                let Some(idx) = OFFSETS.iter().position(|o| *o == offset) else {
                    // wrong offset
                    return false;
                };

                let sat = &mut satisfied[idx];
                if *sat {
                    // already filled by another node
                    return false;
                }

                *sat = true;
            }
        }

        // ensure its a ring
        let (min_x, max_x) = layout.values().map(|p| p.x).minmax().into_option().unwrap();
        let (min_y, max_y) = layout.values().map(|p| p.y).minmax().into_option().unwrap();
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        let expected_dim = self.connections.len().isqrt() as u32;
        if width > expected_dim || height > expected_dim {
            return false;
        }

        true
    }

    fn find_layer(&self, node: u64) -> usize {
        self.layers
            .iter()
            .position(|nodes| nodes.contains(&node))
            .unwrap()
    }

    fn print_layout(&self, layout: &HashMap<u64, UVec2>) {
        let (min_x, max_x) = layout.values().map(|p| p.x).minmax().into_option().unwrap();
        let (min_y, max_y) = layout.values().map(|p| p.y).minmax().into_option().unwrap();
        let max_len = layout.keys().map(|n| n.ilog10() as usize).max().unwrap() + 1;
        let placeholder = repeat_n('x', max_len).chain(once(' ')).collect::<String>();

        let vals = layout
            .iter()
            .map(|(k, v)| (*v, *k))
            .collect::<HashMap<_, _>>();

        let mut s = String::new();

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let pos = uvec2(x, y);
                if let Some(node) = vals.get(&pos) {
                    use std::fmt::Write;
                    write!(&mut s, "{:0width$} ", node, width = max_len).unwrap();
                } else {
                    s.push_str(&placeholder)
                }
            }

            s.push('\n');
        }

        println!("{s}");
    }

    fn can_place(&self, node: u64, pos: UVec2, layout: &HashMap<u64, UVec2>) -> bool {
        // more hashmap abuse
        if layout.values().any(|&p| p == pos) {
            return false;
        }
        self.connections[&node]
            .iter()
            .filter_map(|c| layout.get(c))
            .all(|p|
                // adjacent
                pos.x.abs_diff(p.x) + pos.y.abs_diff(p.y) == 1)
    }

    fn resolve_coordinates(&self, constraints: &[(u64, UVec2)], dest_node: u64) -> UVec2 {
        let mut layout = HashMap::new();

        // seed with layers with known values
        let seed_layers = constraints
            .iter()
            .map(|(n, _)| *n)
            .map(|n| (self.find_layer(n), n))
            .into_group_map();

        let all_layers = (0..self.layers.len())
            .sorted_unstable_by_key(|l| {
                (
                    !seed_layers.contains_key(l),
                    seed_layers
                        .keys()
                        .map(|s| ((*l as isize) - (*s as isize)).unsigned_abs())
                        .min()
                        .unwrap(),
                )
            })
            .collect_vec();

        dbg!(&all_layers, &seed_layers, &constraints);

        for layer in all_layers {
            if let Some(seed_nodes) = seed_layers.get(&layer) {
                layout.extend(
                    seed_nodes
                        .iter()
                        .filter_map(|n| constraints.iter().copied().find(|(cn, _)| *n == *cn)),
                );
            }

            println!("processing layer {layer}");

            fn recurse(layout: &mut HashMap<u64, UVec2>, graph: &Graph, layer: usize) -> bool {
                // check if layer is full

                // find next empty space in this layer
                let Some(next) = graph
                    .connections
                    .keys()
                    .copied()
                    .filter(|n| !layout.contains_key(n))
                    .max_by_key(|n| {
                        let placed = graph.connections[n]
                            .iter()
                            .filter(|nb| layout.contains_key(nb))
                            .count();
                        (placed, graph.connections[n].len())
                    })
                else {
                    println!("empty space not found");
                    return graph.is_partial_layout_valid(layout);
                };

                let connections = &graph.connections[&next];
                println!("next: {next:?} has connections {connections:?}");

                let already_connected_neighbour = connections
                    .iter()
                    .find_map(|n| layout.get(n).map(|pos| (*n, *pos)))
                    .expect("no existing connection");
                println!("already connected neighbour {already_connected_neighbour:?}");

                println!("layout currently {layout:?}");

                // so put it next to it
                for offset in OFFSETS {
                    let Some(candidate_pos) =
                        already_connected_neighbour.1.checked_add_signed(offset)
                    else {
                        // out of bounds
                        continue;
                    };

                    if !graph.can_place(next, candidate_pos, layout) {
                        continue;
                    }

                    // dew it
                    let prev = layout.insert(next, candidate_pos);

                    if graph.is_partial_layout_valid(layout) {
                        // only recurse if actually valid
                        println!("recurse from {already_connected_neighbour:?} to {next} at pos {candidate_pos}");
                        let result = recurse(layout, graph, layer);
                        if result {
                            return result;
                        }
                    }
                    // backtrack
                    println!("backtracking on {next} in layer {layer}");
                    match prev {
                        Some(prev) => layout.insert(next, prev),
                        None => layout.remove(&next),
                    };
                }

                false
            }

            let res = recurse(&mut layout, self, layer);
            if res {
                println!("solution!!")
            };

            assert!(self.is_partial_layout_valid(&layout));
            self.print_layout(&layout);
        }

        println!("all done");
        self.print_layout(&layout);
        layout[&dest_node]
    }
}

