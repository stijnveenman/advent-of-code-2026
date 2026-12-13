use std::{ops::Rem, result, vec::Vec};

use itertools::Itertools;
use rustc_hash::FxHashMap;

advent_of_code::solution!(12, 1);

type Grid = Vec<Vec<char>>;
type Point = (usize, usize);
/// (recursive, mundane)
type Room = (Grid, Grid);
type Rooms = FxHashMap<char, Room>;

const NEIGHBOUR_OFFSETS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
fn neighbours(point: &Point, grid: &Grid) -> impl Iterator<Item = Point> {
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

fn get(point: &Point, grid: &Grid) -> Option<char> {
    grid.get(point.1)
        .and_then(|line| line.get(point.0).cloned())
}

fn add(point: &Point, x: isize, y: isize) -> Point {
    (
        point.0.wrapping_add_signed(x),
        point.1.wrapping_add_signed(y),
    )
}

fn grid_points(grid: &Grid) -> impl Iterator<Item = Point> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, line)| (0..line.len()).map(move |x| (x, y)))
}

fn points(width: usize, height: usize) -> impl Iterator<Item = Point> {
    (0..height).flat_map(move |y| (0..width).map(move |x| (x, y)))
}

fn parse(input: &str) -> Rooms {
    input.split("\n\n\n").map(parse_room).collect()
}

fn recursive(point: &Point, scale: usize, depth: u32, rooms: &Rooms) -> char {
    let pscale = scale.pow(depth);

    let prev_point = (point.0.rem(scale), point.1.rem(scale));
    let room_point = (point.0 / scale, point.1 / scale);

    // dbg!(point, prev_point, pscale);

    if depth == 1 {
        let room = rooms.get(&'T').unwrap();

        let final_room = get(&room_point, &room.0).unwrap();
        let final_room = rooms.get(&final_room).unwrap();

        get(&prev_point, &final_room.0).unwrap()
    } else {
        let next_room = recursive(&room_point, scale, depth - 1, rooms);
        let next_room = rooms.get(&next_room).unwrap();

        get(&prev_point, &next_room.0).unwrap()
    }
}

fn mundane(point: &Point, scale: usize, depth: u32, rooms: &Rooms) -> char {
    let prev_point = (point.0.rem(scale), point.1.rem(scale));

    let final_room = recursive(point, scale, depth, rooms);
    return final_room;
    let final_room = rooms.get(&final_room).unwrap();

    get(&prev_point, &final_room.1).unwrap()
}

fn lookup(point: &Point, scale: usize, rooms: &Rooms) -> char {
    let t = rooms.get(&'T').unwrap();

    let room = get(&(point.0 / scale, point.1 / scale), &t.0).unwrap();

    let room_grid = rooms.get(&room).unwrap();
    get(&(point.0.rem(scale), point.1.rem(scale)), &room_grid.1).unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse(input);
    let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

    for point in points(40, 40) {
        let c = mundane(&point, scale, 2, &rooms);
        print!("{c}");
        if point.0 == 39 {
            println!();
        }
    }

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
