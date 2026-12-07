use std::{collections::HashMap, net::ToSocketAddrs, ops::Div};

use itertools::Itertools;
use petgraph::{
    dot::{Config, Dot},
    graph::{NodeIndex, UnGraph},
};
use rustc_hash::FxHashMap;

advent_of_code::solution!(7, 2);

#[derive(Debug)]
enum Instruction<'a> {
    Position((isize, isize)),
    From(&'a str, (isize, isize)),
    Between(&'a str, &'a str),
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

    for (index, (from, instruction)) in instructions.iter().enumerate() {
        let from = *nodes
            .entry(from)
            .or_insert_with_key(|key| graph.add_node(key.to_owned()));

        match instruction {
            Instruction::Position(_) => {}
            Instruction::From(to, _) => {
                let left = *nodes
                    .entry(to)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));

                graph.add_edge(from, left, index);
            }
            Instruction::Between(left, right) => {
                let left = *nodes
                    .entry(left)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));
                let right = *nodes
                    .entry(right)
                    .or_insert_with_key(|key| graph.add_node(key.to_owned()));

                graph.add_edge(left, from, index);
                graph.add_edge(from, right, index);
            }
        }
    }

    println!(
        "graph {{ overlap=\"scale\" {:?} }}",
        Dot::with_attr_getters(
            &graph,
            &[Config::GraphContentOnly],
            &|_, _| "minlen = 2".to_string(),
            &|_, (_, f)| if solved.contains_key(f) {
                "color=blue".to_string()
            } else {
                "".to_string()
            },
        )
    );
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = parse(input);

    let graph = parse(input);
    let mut solves: FxHashMap<&str, (isize, isize)> = FxHashMap::default();

    loop {
        let mut progress = false;

        for (from, instruction) in &graph {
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
                            let delta = (left.0 - from.0, left.1 - from.1);
                            dbg!(delta);
                            solves.insert(right, add(*from, delta));
                            progress = true;
                        }
                        (Some(from), None, Some(right)) => {
                            let delta = (right.0 - from.0, right.1 - from.1);
                            dbg!(delta);
                            solves.insert(left, add(*from, delta));
                            progress = true;
                        }
                        _ => {}
                    }
                }
            }
        }

        if !progress {
            break;
        }
    }

    render_graph(instructions, &solves);

    // solves
    //     .iter()
    //     .for_each(|f| println!("{} - {},{}", f.0, f.1.0, f.1.1));

    // println!("\nSolved {} in {} cycles", solves.len(), i);
    // println!("QDFJQ: {:?}", solves.get("QDFJQ"));
    // println!("BH: {:?}", solves.get("BH"));
    // println!("X: {:?}", solves.get("X"));

    todo!()
    // Some(format!("{},{}", result.0, result.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
