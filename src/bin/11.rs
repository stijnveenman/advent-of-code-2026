use std::{cmp::Ordering, collections::BTreeMap};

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

fn build_sections(lines: &[Line]) -> BTreeMap<isize, (isize, isize)> {
    // any key marks the start of it's range, the value is the function to calculate the result, so
    // for any point, find the previous point and use that function
    let mut map = BTreeMap::from([(isize::MIN, (1, 0))]);

    for line in lines {
        let iter = match line.1 {
            None => map.range_mut(..),
            Some(Condition(from, Ordering::Less)) => {
                if !map.contains_key(&from) {
                    let point = map.range(..from).next_back().unwrap();
                    map.insert(from, *point.1);
                }

                map.range_mut(..from)
            }
            Some(Condition(from, Ordering::Greater)) => {
                let from = from + 1;
                if !map.contains_key(&from) {
                    let point = map.range(..from).next_back().unwrap();
                    map.insert(from, *point.1);
                }

                for i in map.range_mut(from..) {
                    println!("{line:?} {}", i.0);
                }

                map.range_mut(from..)
            }
            _ => panic!(),
        };

        let n = normalise(&line.0);
        for i in iter {
            *i.1 = merge(*i.1, n);
        }
    }

    map
}

fn build_split(lines: &[Line]) {
    let mut current_sections = Vec::from([((None, None), (1isize, 0isize))]);
    let mut new_sections = Vec::from([*current_sections.first().unwrap()]);
    new_sections.clear();

    for line in lines {
        let normalized = normalise(&line.0);

        println!("\n{line:?}");

        for section in current_sections.iter_mut() {
            let merged = merge(section.1, normalized);

            dbg!(section.1.0);

            match line.1 {
                None => {
                    section.1 = merged;
                    section.0.0 = section.0.0.map(|s| solve_normalized(normalized, s));
                    section.0.1 = section.0.1.map(|s| solve_normalized(normalized, s));
                }
                Some(Condition(at, ordering)) => match ordering {
                    Ordering::Equal => panic!(),
                    Ordering::Greater => {
                        dbg!(&section);
                        section.0.0 = Some(section.0.0.unwrap_or(isize::MIN).max(at));
                        dbg!(&section);

                        section.1 = merged;
                        section.0.0 = section.0.0.map(|s| solve_normalized(normalized, s));
                        section.0.1 = section.0.1.map(|s| solve_normalized(normalized, s));
                        dbg!(section);
                    }
                    Ordering::Less => {
                        dbg!(&section);

                        // if section.0.0.is_some_and(|s| s > at) {
                        //     continue;
                        // }

                        section.0.1 = Some(section.0.1.unwrap_or(isize::MAX).min(at));
                        dbg!(&section);

                        section.1 = merged;
                        section.0.0 = section.0.0.map(|s| solve_normalized(normalized, s));
                        section.0.1 = section.0.1.map(|s| solve_normalized(normalized, s));
                        dbg!(section);
                    }
                },
            };
        }

        current_sections.extend(new_sections);
        new_sections = Vec::new();
    }

    let v = current_sections
        .iter()
        .map(|section| (&section.0, solve_normalized(section.1, 2026)))
        .collect_vec();
    dbg!(&v, v.len());
}

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);
    // let map = build_sections(&input);

    let accumulator = solve_with(2026, &input);

    // let function = map.range(..2026).next_back().unwrap();
    // assert_eq!(solve_normalized(*function.1, 2026), accumulator);

    todo!();
    Some(accumulator)
}

pub fn part_two(input: &str) -> Option<usize> {
    let input = parse(input);

    let sections = build_split(&input);

    None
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
