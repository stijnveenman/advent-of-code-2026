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
    let s = start.min(end);
    let end = end.max(start);
    let start = s;
    if let Some(range) = ranges.range(..=end + 1).next_back() {
        let range = (*range.0, *range.1);
        if (range.0 - 1..=range.1 + 1).contains(&(start))
            || (range.0 - 1..=range.1 + 1).contains(&(end))
        {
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
    let s = start.min(end);
    let end = end.max(start);
    let start = s;

    if end <= at {
        return (Some((start, end)), None);
    }

    if start > at {
        return (None, Some((start, end)));
    }

    (Some((start, at)), Some((at + 1, end)))
}

fn count_merged(lines: &[Line]) -> BTreeMap<isize, isize> {
    let mut ranges = BTreeMap::from([(2026isize, 2026isize)]);
    let mut next_ranges = BTreeMap::default();

    for (index, line) in lines.iter().enumerate().rev() {
        let normalized = normalise(&line.0);
        // println!("\n{line:?}");
        // dbg!(&ranges);

        println!(
            "{} - {} actual ranges",
            index,
            ranges.iter().filter(|f| f.0 != f.1).count()
        );

        match line.1 {
            Some(Condition(at, ord)) => match ord {
                Ordering::Equal => todo!(),
                Ordering::Less => {
                    for (start, end) in &ranges {
                        // let (lower, upper) = split_range(*start, *end, at + 1);
                        //
                        // if let Some(lower) = lower {
                        //     let next_start = backsolve_normalized(normalized, lower.0);
                        //     let next_end = backsolve_normalized(normalized, lower.1);
                        //     insert_range(next_start, next_end, &mut next_ranges);
                        // }
                        //
                        // if let Some(upper) = upper {
                        //     insert_range(upper.0, upper.1, &mut next_ranges);
                        //
                        //     let next_start = backsolve_normalized(normalized, upper.0);
                        //     let next_end = backsolve_normalized(normalized, upper.1);
                        //
                        //     if let Some(next) = split_range(next_start, next_end, at).0 {
                        //         insert_range(next.0, next.1, &mut next_ranges);
                        //     }
                        // }

                        if *start < at {
                            let next_start = backsolve_normalized(normalized, *start);
                            let next_end = backsolve_normalized(normalized, *end);
                            next_ranges.insert(next_start, next_end);
                            continue;
                        }

                        next_ranges.insert(*start, *end);

                        let next_start = backsolve_normalized(normalized, *start);
                        let next_end = backsolve_normalized(normalized, *end);

                        if next_start <= at && next_end <= at {
                            next_ranges.insert(next_start, next_end);
                        }
                    }
                }
                Ordering::Greater => {
                    for (start, end) in &ranges {
                        let (lower, upper) = split_range(*start, *end, at);

                        if let Some(upper) = upper {
                            let next_start = backsolve_normalized(normalized, upper.0);
                            let next_end = backsolve_normalized(normalized, upper.1);
                            insert_range(next_start, next_end, &mut next_ranges);
                        }

                        if let Some(lower) = lower {
                            insert_range(lower.0, lower.1, &mut next_ranges);

                            let next_start = backsolve_normalized(normalized, lower.0);
                            let next_end = backsolve_normalized(normalized, lower.1);

                            if let Some(next) = split_range(next_start, next_end, at - 1).1 {
                                insert_range(next.0, next.1, &mut next_ranges);
                            }
                        }

                        // if *start > at {
                        //     let next_start = backsolve_normalized(normalized, *start);
                        //     let next_end = backsolve_normalized(normalized, *end);
                        //     next_ranges.insert(next_start, next_end);
                        //     continue;
                        // }
                        //
                        // next_ranges.insert(*start, *end);
                        //
                        // let next_start = backsolve_normalized(normalized, *start);
                        // let next_end = backsolve_normalized(normalized, *end);
                        //
                        // if next_start >= at && next_end >= at {
                        //     next_ranges.insert(next_start, next_end);
                        // }
                    }
                }
            },
            None => {
                for (start, end) in &ranges {
                    // next_ranges.insert(
                    //     backsolve_normalized(normalized, *start),
                    //     backsolve_normalized(normalized, *end),
                    // );

                    insert_range(
                        backsolve_normalized(normalized, *start),
                        backsolve_normalized(normalized, *end),
                        &mut next_ranges,
                    );
                }
            }
        }

        std::mem::swap(&mut ranges, &mut next_ranges);
        next_ranges.clear();
    }

    // dbg!(&ranges);
    ranges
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

    let sections = count_merged(&input);
    let result = sections.iter().map(|(start, end)| (end + 1) - start).sum();

    Some(result)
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
    fn test_part_two_check_missing() {
        let input = &advent_of_code::template::read_file("examples", DAY);
        let lines = parse(input);

        let sections = count_merged(&lines);

        let find = |f: isize| sections.iter().find(|s| (*s.0..=*s.1).contains(&f));

        assert!(find(412).is_some());
        assert!(find(415).is_some());
        assert!(find(416).is_some());
        assert!(find(421).is_some());
        assert!(find(422).is_some());
        assert!(find(423).is_some());
        assert!(find(424).is_some());
        assert!(find(429).is_some());
        assert!(find(430).is_some());
        assert!(find(433).is_some());
        assert!(find(438).is_some());
        assert!(find(441).is_some());
        assert!(find(442).is_some());
        assert!(find(447).is_some());
        assert!(find(448).is_some());
        assert!(find(449).is_some());
        assert!(find(450).is_some());
        assert!(find(455).is_some());
        assert!(find(456).is_some());
        assert!(find(459).is_some());
        assert!(find(460).is_some());
        assert!(find(463).is_some());
        assert!(find(464).is_some());
        assert!(find(469).is_some());
        assert!(find(470).is_some());
        assert!(find(471).is_some());
        assert!(find(472).is_some());
        assert!(find(477).is_some());
        assert!(find(478).is_some());
        assert!(find(481).is_some());
        assert!(find(486).is_some());
        assert!(find(489).is_some());
        assert!(find(490).is_some());
        assert!(find(495).is_some());
        assert!(find(496).is_some());
        assert!(find(497).is_some());
        assert!(find(498).is_some());
        assert!(find(503).is_some());
        assert!(find(504).is_some());
        assert!(find(507).is_some());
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
