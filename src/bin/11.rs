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
            continue;
        }

        accumulator = match instruction {
            Insruction::AccPlus(i) => accumulator + i,
            Insruction::MinusAcc(i) => i - accumulator,
        };
    }
    accumulator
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

    for line in lines.iter().rev() {
        let normalized = normalise(&line.0);

        match line.1 {
            Some(Condition(at, ord)) => match ord {
                Ordering::Equal => todo!(),
                Ordering::Less => {
                    for (start, end) in &ranges {
                        let (lower, upper) = split_range(*start, *end, at - 1);

                        if let Some(lower) = lower {
                            let next_start = backsolve_normalized(normalized, lower.0);
                            let next_end = backsolve_normalized(normalized, lower.1);

                            if let Some(next) = split_range(next_start, next_end, at - 1).0 {
                                insert_range(next.0, next.1, &mut next_ranges);
                            }
                        }

                        if let Some(upper) = upper {
                            insert_range(upper.0, upper.1, &mut next_ranges);

                            let next_start = backsolve_normalized(normalized, upper.0);
                            let next_end = backsolve_normalized(normalized, upper.1);

                            if let Some(next) = split_range(next_start, next_end, at - 1).0 {
                                insert_range(next.0, next.1, &mut next_ranges);
                            }
                        }
                    }
                }
                Ordering::Greater => {
                    for (start, end) in &ranges {
                        let (lower, upper) = split_range(*start, *end, at);

                        if let Some(upper) = upper {
                            let next_start = backsolve_normalized(normalized, upper.0);
                            let next_end = backsolve_normalized(normalized, upper.1);

                            if let Some(next) = split_range(next_start, next_end, at).1 {
                                insert_range(next.0, next.1, &mut next_ranges);
                            }
                        }

                        if let Some(lower) = lower {
                            insert_range(lower.0, lower.1, &mut next_ranges);

                            let next_start = backsolve_normalized(normalized, lower.0);
                            let next_end = backsolve_normalized(normalized, lower.1);

                            if let Some(next) = split_range(next_start, next_end, at).1 {
                                insert_range(next.0, next.1, &mut next_ranges);
                            }
                        }
                    }
                }
            },
            None => {
                for (start, end) in &ranges {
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

    ranges
}

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);

    let accumulator = solve_with(2026, &input);

    Some(accumulator)
}

pub fn part_two(input: &str) -> Option<isize> {
    let input = parse(input);

    let sections = count_merged(&input);
    let result = sections
        .iter()
        .map(|(start, end)| (end + 1) - start)
        .sum::<isize>();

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
}
