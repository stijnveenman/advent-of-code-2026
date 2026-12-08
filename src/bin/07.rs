use std::{
    collections::{HashMap, HashSet},
    ops::Div,
};

use itertools::Itertools;
use petgraph::{
    dot::{Config, Dot},
    graph::{EdgeIndex, NodeIndex, UnGraph},
    visit::EdgeRef,
};
use rustc_hash::FxHashMap;

advent_of_code::solution!(7, 2);

#[derive(Debug)]
enum Instruction<'a> {
    Position((isize, isize)),
    From(&'a str, (isize, isize)),
    Between(&'a str, &'a str),
    Equal(&'a str),
}

fn parse_coords(input: &str) -> (isize, isize) {
    let (left, right) = input.split_once(",").unwrap();

    (left.parse().unwrap(), right.parse().unwrap())
}

fn parse(input: &str) -> Vec<(&'_ str, Instruction<'_>)> {
    input
        .lines()
        .map(|line| {
            let (from, line) = line.split_once(" ").unwrap();

            let instruction = match line {
                s if s.starts_with("is at") => {
                    let coords = parse_coords(s.strip_prefix("is at ").unwrap());

                    Instruction::Position(coords)
                }
                s if s.contains("from") => {
                    let mut iter = line.split(" ");
                    iter.next();

                    let coords = parse_coords(iter.next().unwrap());
                    iter.next();

                    let from = iter.next().unwrap();

                    Instruction::From(from, coords)
                }
                s if s.contains("between") => {
                    let mut iter = line.split(" ");
                    iter.next();
                    iter.next();

                    let from = iter.next().unwrap();
                    iter.next();
                    let to = iter.next().unwrap();

                    Instruction::Between(from, to)
                }
                _ => panic!(),
            };

            (from, instruction)
        })
        .collect_vec()
}

fn add(lhs: (isize, isize), rhs: (isize, isize)) -> (isize, isize) {
    (lhs.0 + rhs.0, lhs.1 + rhs.1)
}

type Graph<'a> = FxHashMap<&'a str, Instruction<'a>>;
fn solve_for(graph: &Graph, node: &str) -> (isize, isize) {
    match graph.get(node) {
        Some(node) => match node {
            Instruction::Position(pos) => *pos,
            Instruction::From(from, diff) => add(solve_for(graph, from), *diff),
            Instruction::Between(left, right) => {
                let left = solve_for(graph, left);
                let right = solve_for(graph, right);

                ((left.0 + right.0).div(2), (left.1 + right.1).div(2))
            }
            Instruction::Equal(_) => panic!(),
        },
        None => {
            // dbg!(node);
            // dbg!(graph.get("BH"));
            // let infer = graph
            //     .iter()
            //     .find(|ins| matches!(ins.1, Instruction::Between(lhs, _) if *dbg!(lhs )== node))
            //     .expect("expect a between for infer");
            // dbg!(node, infer);
            todo!()
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let graph = parse(input).into_iter().collect();

    let result = solve_for(&graph, "SHOVEL");

    Some(format!("{},{}", result.0, result.1))
}

fn render_graph(
    instructions: Vec<(&str, Instruction<'_>)>,
    solved: &FxHashMap<&str, (isize, isize)>,
) {
    let mut graph = UnGraph::new_undirected();
    let mut nodes: HashMap<&str, NodeIndex, _> = HashMap::new();
    let mut edges: HashMap<EdgeIndex, usize> = HashMap::new();

    for (index, (from, instruction)) in instructions.iter().enumerate() {
        let from = *nodes
            .entry(from)
            .or_insert_with_key(|key| graph.add_node(key.to_owned()));

        match instruction {
            Instruction::Position(_) => {}
            Instruction::Equal(to) => {
                let left = *nodes
                    .entry(to)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));

                let edge = graph.add_edge(from, left, index);
                edges.insert(edge, 1);
            }

            Instruction::From(to, _) => {
                let left = *nodes
                    .entry(to)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));

                let edge = graph.add_edge(from, left, index);
                edges.insert(edge, 2);
            }
            Instruction::Between(left, right) => {
                let left = *nodes
                    .entry(left)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));
                let right = *nodes
                    .entry(right)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));

                let edge = graph.add_edge(left, from, index);
                edges.insert(edge, 3);
                let edge = graph.add_edge(from, right, index);
                edges.insert(edge, 3);
            }
        }
    }

    println!(
        "graph {{ overlap=\"scale\" {:?} }}",
        Dot::with_attr_getters(
            &graph,
            &[Config::GraphContentOnly],
            &|_, edge| match edges.get(&edge.id()).unwrap() {
                1 => "color=blue",  // equal
                2 => "color=green", // from
                3 => "color=red",   // between
                _ => "",
            }
            .to_string(),
            &|_, (_, f)| if solved.contains_key(f) {
                "color=blue".to_string()
            } else {
                "".to_string()
            },
        )
    );
}

#[allow(clippy::single_match)]
pub fn part_two(input: &str) -> Option<String> {
    let mut instructions = parse(input);

    let mut solves: FxHashMap<&str, (isize, isize)> = FxHashMap::default();

    // let betweens = instructions
    //     .iter()
    //     .filter_map(|f| {
    //         if let Instruction::Between(left, right) = f.1 {
    //             return Some(HashSet::from([left, f.0, right]));
    //         }
    //         None
    //     })
    //     .collect_vec();
    //
    // for combo in betweens.into_iter().combinations(2) {
    //     let [lhs, rhs] = combo.as_array().unwrap();
    //
    //     let intersect = lhs.intersection(rhs).collect_vec();
    //
    //     if intersect.len() == 2 {
    //         let difference = lhs.symmetric_difference(rhs).collect_vec();
    //         // eprintln!(
    //         //     "\n{}\n{}\n{}",
    //         //     lhs.iter().join(","),
    //         //     rhs.iter().join(","),
    //         //     difference.iter().join(",")
    //         // );
    //         instructions.push((
    //             difference.first().unwrap(),
    //             Instruction::Equal(difference.get(1).unwrap()),
    //         ));
    //         dbg!(difference.first().unwrap(), difference.get(1).unwrap());
    //     }
    // }

    let betweens = instructions
        .iter()
        .filter_map(|f| {
            if let Instruction::Between(left, right) = f.1 {
                return Some(vec![left, f.0, right]);
            }
            None
        })
        .collect_vec();

    for (i, first) in betweens.iter().enumerate() {
        let Some(second) = betweens[i + 1..].iter().find(|f| first.get(1) == f.get(1)) else {
            continue;
        };

        let lhs: HashSet<&str> = HashSet::from_iter(first.iter().cloned());
        let rhs: HashSet<&str> = HashSet::from_iter(second.iter().cloned());

        let difference = lhs.symmetric_difference(&rhs).collect_vec();

        // dbg!();
        // dbg!(first, second, &difference);
        instructions.push((
            difference.first().unwrap(),
            Instruction::Equal(difference.get(1).unwrap()),
        ));
    }

    for between in &betweens {
        let [left, from, right] = between.as_array().unwrap();

        let left_targets = instructions
            .iter()
            .filter_map(|f| match f {
                (from, Instruction::From(to, diff)) if from == left => Some((from, to, diff)),
                (from, Instruction::From(to, diff)) if to == left => Some((to, from, diff)),
                _ => None,
            })
            .collect_vec();

        let right_targets = instructions
            .iter()
            .filter_map(|f| match f {
                (from, Instruction::From(to, diff)) if from == right => Some((from, to, diff)),
                (from, Instruction::From(to, diff)) if to == right => Some((to, from, diff)),
                _ => None,
            })
            .collect_vec();

        let Some(matching_targets) = left_targets
            .into_iter()
            .merge(right_targets)
            .combinations(2)
            .find(|combo| {
                let [left, right] = combo.as_array().unwrap();
                let left = left.2;
                let right = right.2;

                left.0 == -right.0 && left.1 == -right.1
            })
        else {
            continue;
        };

        let [left, right] = matching_targets
            .into_iter()
            .map(|t| t.1)
            .collect_array()
            .unwrap();

        let Some(to) = instructions
            .iter()
            .find_map(|instruction| match instruction {
                (to, Instruction::Between(n_left, n_right))
                    if left == n_left && right == n_right =>
                {
                    Some(to)
                }
                (to, Instruction::Between(n_right, n_left))
                    if left == n_left && right == n_right =>
                {
                    Some(to)
                }
                _ => None,
            })
        else {
            continue;
        };

        instructions.push((from, Instruction::Equal(to)));
        // if !left_tos.is_empty() && !right_tos.is_empty() {
        //     eprintln!();
        //     dbg!(left_tos, right_tos);
        // }

        // if *from == "BHRJJ" {
        //     dbg!(left_targets, right_targets);
        // }
    }

    loop {
        let mut progress = false;

        for (from, instruction) in &instructions {
            match instruction {
                Instruction::Position(position) => {
                    if !solves.contains_key(from) {
                        solves.insert(from, *position);
                        progress = true;
                    }
                }
                Instruction::From(to, diff) => {
                    if !solves.contains_key(from)
                        && let Some(to) = solves.get(to)
                    {
                        solves.insert(from, add(*to, *diff));
                        progress = true;
                    }

                    if !solves.contains_key(to)
                        && let Some(from) = solves.get(from)
                    {
                        solves.insert(to, add(*from, (-diff.0, -diff.1)));
                        progress = true;
                    }
                }
                Instruction::Equal(to) => match (solves.get(from), solves.get(to)) {
                    (Some(from), None) => {
                        solves.insert(to, *from);
                        progress = true;
                    }
                    (None, Some(to)) => {
                        solves.insert(from, *to);
                        progress = true;
                    }
                    _ => {}
                },
                Instruction::Between(left, right) => {
                    match (solves.get(from), solves.get(left), solves.get(right)) {
                        (None, Some(left), Some(right)) => {
                            solves.insert(
                                from,
                                ((left.0 + right.0).div(2), (left.1 + right.1).div(2)),
                            );
                            progress = true;
                        }
                        (Some(from), Some(left), None) => {
                            let delta = (from.0 - left.0, from.1 - left.1);
                            solves.insert(right, add(*from, delta));
                            progress = true;
                        }
                        (Some(from), None, Some(right)) => {
                            let delta = (right.0 - from.0, right.1 - from.1);
                            solves.insert(left, add(*from, (-delta.0, -delta.1)));
                            progress = true;
                        }
                        _ => continue,
                    }

                    let from = solves.get(from).unwrap();
                    let left = solves.get(left).unwrap();
                    let right = solves.get(right).unwrap();

                    assert_eq!(
                        ((left.0 + right.0).div(2), (left.1 + right.1).div(2)),
                        *from
                    );
                }
            }
        }

        if !progress {
            break;
        }
    }

    // solves
    //     .iter()
    //     .for_each(|f| println!("{} - {},{}", f.0, f.1.0, f.1.1));

    eprintln!("\nSolved {}", solves.len());
    eprintln!("QDFJQ: {:?}", solves.get("QDFJQ"));
    eprintln!("BH: {:?}", solves.get("BH"));
    eprintln!("CFBNGG: {:?}", solves.get("CFBNGG"));
    eprintln!("X: {:?}", solves.get("X"));

    render_graph(instructions, &solves);
    todo!();

    // solves
    //     .get("X")
    //     .map(|result| format!("{},{}", result.0, result.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    // #[test]
    // fn test_part_two() {
    //     let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    //     assert_eq!(result, None);
    // }
}
