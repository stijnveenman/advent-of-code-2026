use std::{cmp::Ordering, fmt::Debug};

use itertools::Itertools;
use rustc_hash::FxHashSet;

advent_of_code::solution!(11, 2);

enum Insruction {
    AccPlus(isize),
    MinusAcc(isize),
}

struct Condition(isize, Ordering);

struct Line(Insruction, Option<Condition>);

impl Debug for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Insruction::AccPlus(i) => write!(f, "acc   + {i:<5}")?,
            Insruction::MinusAcc(i) => write!(f, "{i:<5} - acc  ")?,
        };

        if let Some(c) = &self.1 {
            write!(
                f,
                "{} {:<5}",
                if c.1 == Ordering::Greater { '>' } else { '<' },
                c.0
            )?;
        } else {
            write!(f, "       ")?;
        }

        Ok(())
    }
}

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

fn solve_with(mut accumulator: isize, input: &[Line]) -> isize {
    // println!("\n{accumulator}");
    for line in input {
        // print!("{accumulator:<5} = {:?} = ", line);
        let Line(instruction, condition) = line;

        if let Some(condition) = condition
            && accumulator.cmp(&condition.0) != condition.1
        {
            // println!("x");
            continue;
        }

        accumulator = match instruction {
            Insruction::AccPlus(i) => accumulator + i,
            Insruction::MinusAcc(i) => i - accumulator,
        };

        // println!("{accumulator}");
    }
    accumulator
}

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);

    let accumulator = solve_with(2026, &input);

    Some(accumulator)
}

impl Insruction {
    fn backsolve(&self, accumulator: isize) -> isize {
        match self {
            Insruction::AccPlus(i) => accumulator - i,
            Insruction::MinusAcc(i) => -(accumulator - i),
        }
    }
}

fn backsolve(accumulator: isize, input: &[Line], set: &mut FxHashSet<isize>) {
    if input.is_empty() {
        set.insert(accumulator);
        // println!(" --> {accumulator}");
        return;
    }

    let current = &input[input.len() - 1];
    let next = &input[0..input.iter().len() - 1];

    match &current.1 {
        Some(condition) => match condition.1 {
            Ordering::Less => {
                let n = current.0.backsolve(accumulator);
                if n < condition.0 {
                    // println!("c {accumulator:<5} = {current:?} = {n}");

                    debug_assert_eq!(solve_with(n, std::slice::from_ref(current)), accumulator);

                    backsolve(n, next, set);
                };

                if accumulator >= condition.0 {
                    // println!("b {accumulator:<5} = {current:?} = {accumulator}");

                    debug_assert_eq!(
                        solve_with(accumulator, std::slice::from_ref(current)),
                        accumulator
                    );

                    backsolve(accumulator, next, set);
                }
            }
            Ordering::Greater => {
                let n = current.0.backsolve(accumulator);
                if n > condition.0 {
                    // println!("c {accumulator:<5} = {current:?} = {n}");

                    debug_assert_eq!(solve_with(n, std::slice::from_ref(current)), accumulator);

                    backsolve(n, next, set);
                }

                if accumulator <= condition.0 {
                    // println!("b {accumulator:<5} = {current:?} = {accumulator}");

                    debug_assert_eq!(
                        solve_with(accumulator, std::slice::from_ref(current)),
                        accumulator
                    );

                    backsolve(accumulator, next, set);
                }
            }
            Ordering::Equal => panic!(),
        },
        None => {
            let accumulator = current.0.backsolve(accumulator);

            // println!("= {accumulator:<5} = {current:?} = {accumulator}");

            backsolve(accumulator, next, set)
        }
    }
}

pub fn part_two(input: &str) -> Option<usize> {
    let input = parse(input);

    let mut solutions = FxHashSet::default();
    backsolve(2026, &input, &mut solutions);

    if cfg!(test) {
        for s in &solutions {
            let result = solve_with(*s, &input);
            assert_eq!(result, 2026, "{s} did not solve to 2026 but {result}");
        }
    }

    Some(solutions.len())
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
}
