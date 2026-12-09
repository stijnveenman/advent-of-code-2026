use std::{collections::HashMap, vec};

use itertools::Itertools;

advent_of_code::solution!(9);

type Grid = Vec<Vec<char>>;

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

fn render(grid: &Grid) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
}

fn print_cost(grid: &Grid) -> usize {
    let mut cost = 0;

    for (y, line) in grid.iter().enumerate() {
        for (x, c) in line.iter().enumerate() {
            let factor = 1 + y + (x * 1000);

            cost += trace_cost(*c) * factor
        }
    }

    cost
}

fn parse(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

fn get(point: &(usize, usize), grid: &Grid) -> Option<char> {
    grid.get(point.1)
        .and_then(|line| line.get(point.0).cloned())
}

fn add(point: &(usize, usize), x: isize, y: isize) -> (usize, usize) {
    (
        point.0.wrapping_add_signed(x),
        point.1.wrapping_add_signed(y),
    )
}

fn neighbours(point: &(usize, usize), grid: &Grid) -> (Vec<(usize, usize)>, bool) {
    let Some(current) = get(point, grid) else {
        return (vec![], false);
    };

    let mut vec = match current {
        '.' => vec![
            add(point, -1, 0),
            add(point, 1, 0),
            add(point, 0, -1),
            add(point, 0, 1),
        ],
        '|' => vec![add(point, 0, -1), add(point, 0, 1)],
        '-' => vec![add(point, -1, 0), add(point, 1, 0)],
        'F' => vec![add(point, 1, 0), add(point, 0, 1)],
        'L' => vec![add(point, 1, 0), add(point, 0, -1)],
        '7' => vec![add(point, -1, 0), add(point, 0, 1)],
        'J' => vec![add(point, -1, 0), add(point, 0, -1)],
        '#' => vec![],
        c => panic!("{c} unknown"),
    };

    vec.retain(|point| get(point, grid).is_some_and(|c| c != '#'));

    (vec, current != '.' && current != '#')
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = parse(input);
    render(&grid);

    dbg!(neighbours(&(3, 1), &grid));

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
