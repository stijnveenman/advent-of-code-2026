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

fn astar(point: &(usize, usize), grid: &Grid) -> (usize, (usize, usize)) {
    let mut head: BTreeSet<PointDepth> = BTreeSet::from([(0, *point).into()]);
    let mut visited = FxHashSet::default();
    visited.insert(*point);

    while let Some(PointDepth(length, point)) = head.pop_first() {
        for n in neighbours(&point, grid) {
            if get(&n, grid).is_some_and(|c| c == 'S') {
                return (length + 1, n);
            }

            if !visited.contains(&n) {
                head.insert((length + 1, n).into());
                visited.insert(n);
            }
        }
    }

    panic!("astar failed")
}

fn cost(lhs: &(usize, usize), rhs: &(usize, usize)) -> usize {
    (lhs.0.max(rhs.0) - lhs.0.min(rhs.0)) + (lhs.1.max(rhs.1) - lhs.1.min(rhs.1))
}

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
/// (expected cost, robot positions, actual cost)
struct GroupCost(usize, usize, Vec<(usize, usize)>);

impl GroupCost {
    fn from(
        robots: Vec<(usize, usize)>,
        targets: &[(usize, usize)],
        actual_cost: usize,
    ) -> GroupCost {
        let cost = robots
            .iter()
            .zip(targets.iter())
            .map(|(a, b)| cost(a, b))
            .min()
            .unwrap();

        GroupCost(cost + actual_cost, actual_cost, robots)
    }
}

fn can_move_group(robots: &[(usize, usize)], grid: &Grid, x: isize, y: isize) -> bool {
    robots.iter().any(|robot| {
        let Some(c) = get(&add(robot, x, y), grid) else {
            return false;
        };

        c != '#'
    })
}

fn move_group(robots: &[(usize, usize)], grid: &Grid, x: isize, y: isize) -> Vec<(usize, usize)> {
    robots
        .iter()
        .map(|robot| {
            let next = add(robot, x, y);

            if get(&next, grid).is_some_and(|c| c != '#') {
                return next;
            }

            *robot
        })
        .collect_vec()
}

#[allow(dead_code)]
fn render_robots(robots: &[(usize, usize)]) {
    println!("{}", robots.iter().map(|r| format!("{r:?}")).join(","))
}

fn group_offsets(
    robots: &[(usize, usize)],
    grid: &Grid,
) -> impl Iterator<Item = &'static (isize, isize)> {
    NEIGHBOUR_OFFSETS
        .iter()
        .filter(|point| can_move_group(robots, grid, point.0, point.1))
}

fn dijkstra(robots: &[(usize, usize)], targets: &[(usize, usize)], grid: &Grid) -> usize {
    let mut head: BTreeSet<GroupCost> =
        BTreeSet::from([GroupCost::from(robots.to_vec(), targets, 0)]);

    while let Some(GroupCost(length, actual_cost, robots)) = head.pop_first() {
        for offset in group_offsets(&robots, grid) {
            let next = move_group(&robots, grid, offset.0, offset.1);

            if next == targets {
                return length + 1;
            }

            head.insert(GroupCost::from(next, targets, actual_cost + 1));
        }
    }

    panic!("dijkstra failed")
}

fn solve_region(input: &str) -> usize {
    let grid = parse(input);

    let robots = points(&grid)
        .filter(|point| get(point, &grid).is_some_and(|c| c == '@'))
        .collect_vec();

    robots.iter().map(|robot| astar(robot, &grid).0).sum()
}

fn solve_broadcast(input: &str) -> usize {
    let grid = parse(input);

    let robots = points(&grid)
        .filter(|point| get(point, &grid).is_some_and(|c| c == '@'))
        .collect_vec();

    let targets = robots
        .iter()
        .map(|robot| astar(robot, &grid).1)
        .collect_vec();

    dijkstra(&robots, &targets, &grid)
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
