use std::{cmp::Ordering, fmt::Debug};

use itertools::Itertools;

advent_of_code::solution!(11);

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
    println!("\n{accumulator}");
    for line in input {
        print!("{accumulator:<5} = {:?} = ", line);
        let Line(instruction, condition) = line;

        if let Some(condition) = condition
            && accumulator.cmp(&condition.0) != condition.1
        {
            println!("x");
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

pub fn part_one(input: &str) -> Option<isize> {
    let input = parse(input);

    let accumulator = solve_with(2026, &input);

    Some(accumulator)
}

pub fn part_two(input: &str) -> Option<isize> {
    let input = parse(input);

    solve_with(422, &input);
    solve_with(423, &input);
    solve_with(424, &input);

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
}
