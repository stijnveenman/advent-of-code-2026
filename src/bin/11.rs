use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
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

fn insert_range(start: isize, end: isize, ranges: &mut BTreeMap<isize, isize>) {
    if let Some(range) = ranges.range(..=end + 1).next_back() {
        let range = (*range.0, *range.1);
        if (range.0..=range.1).contains(&(start - 1)) || (range.0..=range.1).contains(&(end + 1)) {
            ranges.remove(&range.0);
            ranges.insert(range.0.min(start), range.1.max(end));
            return;
        }
    }

    ranges.insert(start, end);
}

#[allow(clippy::type_complexity)]
/// at it included in left range
fn split_range(
    start: isize,
    end: isize,
    at: isize,
) -> (Option<(isize, isize)>, Option<(isize, isize)>) {
    if end <= at {
        return (Some((start, end)), None);
    }

    if start > at {
        return (None, Some((start, end)));
    }

    (Some((start, at)), Some((at + 1, end)))
}

fn count_merged(lines: &[Line]) -> isize {
    let mut ranges = BTreeMap::from([(2026isize, 2026isize)]);
    let mut next_ranges = BTreeMap::default();

    for line in lines.iter().rev() {
        let normalized = normalise(&line.0);
        println!("\n{line:?}");
        dbg!(&ranges);

        match line.1 {
            Some(Condition(at, ord)) => match ord {
                Ordering::Equal => todo!(),
                Ordering::Less => {
                    for (start, end) in &ranges {
                        if *end < at {
                            let next_start = backsolve_normalized(normalized, *start);
                            let next_end = backsolve_normalized(normalized, *end);
                            next_ranges.insert(next_start, next_end);
                            continue;
                        }

                        next_ranges.insert(*start, *end);

                        let next_start = backsolve_normalized(normalized, *start);
                        let next_end = backsolve_normalized(normalized, *end);

                        // TODO: split
                        if next_start <= at && next_end <= at {
                            next_ranges.insert(next_start, next_end);
                        }
                    }
                }
                Ordering::Greater => {
                    for (start, end) in &ranges {
                        if *start > at {
                            let next_start = backsolve_normalized(normalized, *start);
                            let next_end = backsolve_normalized(normalized, *end);
                            next_ranges.insert(next_start, next_end);
                            continue;
                        }

                        next_ranges.insert(*start, *end);

                        let next_start = backsolve_normalized(normalized, *start);
                        let next_end = backsolve_normalized(normalized, *end);

                        // TODO: split
                        if next_start >= at && next_end >= at {
                            next_ranges.insert(next_start, next_end);
                        }
                    }
                }
            },
            None => {
                for (start, end) in &ranges {
                    next_ranges.insert(
                        backsolve_normalized(normalized, *start),
                        backsolve_normalized(normalized, *end),
                    );
                }
            }
        }

        std::mem::swap(&mut ranges, &mut next_ranges);
        next_ranges.clear();
    }

    dbg!(&ranges);
    ranges.iter().map(|(start, end)| (end + 1) - start).sum()
}

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);
    // let map = build_sections(&input);

    let accumulator = solve_with(2026, &input);

    // let function = map.range(..2026).next_back().unwrap();
    // assert_eq!(solve_normalized(*function.1, 2026), accumulator);

    Some(accumulator)
}

pub fn part_two(input: &str) -> Option<isize> {
    let input = parse(input);

    todo!();
    let sections = count_merged(&input);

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
