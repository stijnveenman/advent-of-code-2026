use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashSet},
};

use itertools::Itertools;

advent_of_code::solution!(11, 2);

#[derive(Debug)]
enum Insruction {
    AccPlus(isize),
    MinusAcc(isize),
}

#[derive(Debug)]
struct Condition(isize, Ordering);

#[derive(Debug)]
struct Line(Insruction, Option<Condition>);

fn parse(input: &str) -> Vec<Line> {
    input
        .lines()
        .map(|line| {
            let mut line = line.strip_prefix("acc = ").unwrap().split(" if ");

            let ins = line.next().unwrap();

            let ins = if let Some(i) = ins.strip_prefix("acc + ") {
                Insruction::AccPlus(i.parse().unwrap())
            } else {
                Insruction::MinusAcc(ins.strip_suffix(" - acc").unwrap().parse().unwrap())
            };

            let condition = line.next().map(|condition| {
                let condition = condition.strip_prefix("acc ").unwrap();

                let ord = if condition.starts_with("<") {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };

                let i = condition[2..].parse().unwrap();

                Condition(i, ord)
            });

            Line(ins, condition)
        })
        .collect_vec()
}

fn merge(lhs: (isize, isize), rhs: (isize, isize)) -> (isize, isize) {
    let lhs = (lhs.0 * rhs.0, lhs.1 * rhs.0);
    (lhs.0, lhs.1 + rhs.1)
}

fn normalise(line: &Insruction) -> (isize, isize) {
    match line {
        Insruction::AccPlus(acc) => (1, *acc),
        Insruction::MinusAcc(acc) => (-1, *acc),
    }
}

fn solve_normalized(lhs: (isize, isize), accumulator: isize) -> isize {
    lhs.0 * accumulator + lhs.1
}

fn backsolve_normalized(lhs: (isize, isize), accumulator: isize) -> isize {
    (lhs.0 * accumulator) - (lhs.0 * lhs.1)
}

fn solve_with(mut accumulator: isize, input: &[Line]) -> isize {
    println!("\n<-- {accumulator} -->");
    for line in input {
        let Line(instruction, condition) = line;

        if let Some(condition) = condition
            && accumulator.cmp(&condition.0) != condition.1
        {
            println!("dd {line:?}");
            continue;
        }

        accumulator = match instruction {
            Insruction::AccPlus(i) => accumulator + i,
            Insruction::MinusAcc(i) => i - accumulator,
        };

        println!("{accumulator}");
    }
    accumulator
}

fn merge_range(item: isize, map: &mut BTreeMap<isize, isize>) {
    if let Some((from, to)) = map.range(..=(item + 1)).next_back() {
        let from = *from;
        let to = *to;

        if (from..=to).contains(&item) {
            return;
        }

        if to == item - 1 {
            map.remove(&from);
            map.insert(from, item);
            return;
        }

        if from == item + 1 {
            map.remove(&from);
            map.insert(item, to);
            return;
        }
    };

    map.insert(item, item);
}

fn count_options(lines: &[Line]) -> usize {
    let mut options = BTreeSet::from([2026isize]);
    let mut next_options = BTreeSet::new();
    let mut ranges = BTreeMap::default();

    for (line_idx, line) in lines.iter().enumerate().rev() {
        let normalized = normalise(&line.0);
        ranges.clear();

        match line.1 {
            Some(Condition(at, ord)) => match ord {
                Ordering::Equal => todo!(),
                Ordering::Less => {
                    for i in &options {
                        if *i < at {
                            next_options.insert(backsolve_normalized(normalized, *i));

                            merge_range(backsolve_normalized(normalized, *i), &mut ranges);
                            continue;
                        }

                        let next = backsolve_normalized(normalized, *i);
                        if next <= at {
                            next_options.insert(next);

                            merge_range(next, &mut ranges);
                        }
                        next_options.insert(*i);
                        merge_range(*i, &mut ranges);
                    }
                }
                Ordering::Greater => {
                    for i in &options {
                        if *i > at {
                            next_options.insert(backsolve_normalized(normalized, *i));
                            merge_range(backsolve_normalized(normalized, *i), &mut ranges);
                            continue;
                        }

                        let next = backsolve_normalized(normalized, *i);
                        if next >= at {
                            next_options.insert(next);

                            merge_range(next, &mut ranges);
                        }
                        next_options.insert(*i);
                        merge_range(*i, &mut ranges);
                    }
                }
            },
            None => {
                for i in &options {
                    next_options.insert(backsolve_normalized(normalized, *i));
                }
            }
        }

        std::mem::swap(&mut options, &mut next_options);
        next_options.clear();

        println!("{line_idx} - {}", options.len());
    }

    dbg!(&ranges, ranges.len());
    options.len()
}

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);
    // let map = build_sections(&input);

    let accumulator = solve_with(2026, &input);

    // let function = map.range(..2026).next_back().unwrap();
    // assert_eq!(solve_normalized(*function.1, 2026), accumulator);

    Some(accumulator)
}

pub fn part_two(input: &str) -> Option<usize> {
    let input = parse(input);

    solve_with(423, &input);

    println!("\ninput");
    let sections = count_options(&input);

    todo!();

    Some(sections)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }

    #[test]
    fn test_normalise_merge() {
        // an input without any if
        let input = advent_of_code::template::read_file("examples", DAY)
            .lines()
            .map(|line| line.split("if").next().unwrap().trim())
            .join("\n");

        let input = parse(&input);

        let normalized = input
            .iter()
            .fold((1, 0), |lhs, rhs| merge(lhs, normalise(&rhs.0)));

        let result = solve_normalized(normalized, 2026);

        assert_eq!(result, solve_with(2026, &input));

        dbg!(normalized);
        assert_eq!(backsolve_normalized(normalized, result), 2026);
    }
}
