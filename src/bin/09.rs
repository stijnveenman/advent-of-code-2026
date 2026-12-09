use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(9);

fn trace_cost(c: char) -> usize {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' => 0,
        '.' => 0,
        c => panic!("trace {c} unknown"),
    }
}

fn render(grid: &Vec<Vec<char>>) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
}

fn print_cost(grid: &Vec<Vec<char>>) -> usize {
    let mut cost = 0;

    for (y, line) in grid.iter().enumerate() {
        for (x, c) in line.iter().enumerate() {
            let factor = 1 + y + (x * 1000);

            cost += trace_cost(*c) * factor
        }
    }

    cost
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = parse(input);
    render(&grid);

    None
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_onelarge() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_print_time() {
        let grid = parse(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        let result = print_cost(&grid);
        assert_eq!(result, 50104);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
