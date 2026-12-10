use std::collections::BTreeSet;

use itertools::Itertools;
use rustc_hash::FxHashSet;

advent_of_code::solution!(10);

const NEIGHBOUR_OFFSETS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

type Grid = Vec<Vec<char>>;

#[allow(dead_code)]
fn render(grid: &Grid) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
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

fn points(grid: &Grid) -> impl Iterator<Item = (usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, line)| (0..line.len()).map(move |x| (x, y)))
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PointDepth(usize, (usize, usize));

impl From<(usize, (usize, usize))> for PointDepth {
    fn from(val: (usize, (usize, usize))) -> Self {
        PointDepth(val.0, val.1)
    }
}

fn neighbours(point: &(usize, usize), grid: &Grid) -> impl Iterator<Item = (usize, usize)> {
    NEIGHBOUR_OFFSETS
        .iter()
        .map(|offset| add(point, offset.0, offset.1))
        .filter(|point| get(point, grid).is_some_and(|c| c == '.' || c == 'S'))
}

fn astar(point: &(usize, usize), grid: &Grid) -> usize {
    let mut head: BTreeSet<PointDepth> = BTreeSet::from([(0, *point).into()]);
    let mut visited = FxHashSet::default();
    visited.insert(*point);

    while let Some(PointDepth(length, point)) = head.pop_first() {
        for n in neighbours(&point, grid) {
            if get(&n, grid).is_some_and(|c| c == 'S') {
                return length + 1;
            }

            if !visited.contains(&n) {
                head.insert((length + 1, n).into());
                visited.insert(n);
            }
        }
    }

    panic!("astar failed")
}

fn solve_region(input: &str) -> usize {
    let grid = parse(input);

    let robots = points(&grid)
        .filter(|point| get(point, &grid).is_some_and(|c| c == '@'))
        .collect_vec();

    robots.iter().map(|robot| astar(robot, &grid)).sum()
}

fn solve_broadcast(input: &str) -> usize {
    let grid = parse(input);

    let robots = points(&grid)
        .filter(|point| get(point, &grid).is_some_and(|c| c == '@'))
        .collect_vec();

    robots.iter().map(|robot| astar(robot, &grid)).sum()
}

pub fn part_one(input: &str) -> Option<usize> {
    let inputs = input.split("\n\n").collect_vec();

    Some(inputs.into_iter().map(solve_region).product())
}

pub fn part_two(input: &str) -> Option<usize> {
    let inputs = input.split("\n\n").collect_vec();

    Some(inputs.into_iter().map(solve_broadcast).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(28));
    }

    #[test]
    fn test_part_one_two() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(36));
    }

    #[test]
    fn test_part_one_three() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(48));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two_one() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two_three() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(34));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21 * 16 * 34));
    }
}
