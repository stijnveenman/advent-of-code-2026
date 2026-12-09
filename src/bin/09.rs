use std::collections::HashMap;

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

// ideally we don't alloc here
fn neighbours(p: (usize, usize), grid: &Grid) -> Vec<(usize, usize)> {
    let width = grid.first().unwrap().len();
    let height = grid.len();

    dbg!(width, height);

    (p.0.saturating_sub(1)..=(p.0 + 1).clamp(0, width - 1))
        .filter(|x| *x != p.0)
        .map(|x| (x, p.1))
        .merge(
            (p.1.saturating_sub(1)..=(p.1 + 1).clamp(0, height - 1))
                .filter(|y| *y != p.1)
                .map(|y| (p.0, y)),
        )
        .collect_vec()
}

fn get(x: usize, y: usize, grid: &Grid) -> Option<char> {
    grid.get(y).and_then(|line| line.get(x).cloned())
}

fn check(x: usize, y: usize, grid: &Grid) {
    if get(x, y, grid).is_none_or(|c| c != '.') {
        return;
    }

    let c = match (
        get(x.wrapping_sub(1), y, grid),
        get(x.wrapping_add(1), y, grid),
        get(x, y.wrapping_sub(1), grid),
        get(x, y.wrapping_add(1), grid),
    ) {
        (None, Some('.'), None, Some('.')) => 'F',
        p => panic!("{:?}", p),
    };

    dbg!(c);
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = parse(input);
    render(&grid);

    check(0, 0, &grid);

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
