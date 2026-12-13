use std::vec::Vec;

use itertools::Itertools;
use rustc_hash::FxHashMap;

advent_of_code::solution!(12, 1);

type Grid = Vec<Vec<char>>;
/// (recursive, mundane)
type Room = (Grid, Grid);

const NEIGHBOUR_OFFSETS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
fn neighbours(point: &(usize, usize), grid: &Grid) -> impl Iterator<Item = (usize, usize)> {
    NEIGHBOUR_OFFSETS
        .iter()
        .map(|offset| add(point, offset.0, offset.1))
        .filter(|point| get(point, grid).is_some_and(|c| c == '.' || c == 'S'))
}

fn parse_room(input: &str) -> (char, Room) {
    let mut blocks = input.split("\n\n");

    let room_name = blocks
        .next()
        .unwrap()
        .strip_prefix("Room \"")
        .unwrap()
        .chars()
        .next()
        .unwrap();

    let recursive = blocks
        .next()
        .unwrap()
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    let mundane = blocks
        .next()
        .unwrap()
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    (room_name, (recursive, mundane))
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

fn parse(input: &str) -> FxHashMap<char, Room> {
    input.split("\n\n\n").map(parse_room).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse(input);
    dbg!(rooms);

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
