use std::{
    collections::{BTreeSet, VecDeque},
    ops::Rem,
    result,
    vec::Vec,
};

use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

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

#[allow(dead_code)]
fn render(grid: &Grid) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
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

fn expand(room: &Grid, rooms: &Rooms) -> Grid {
    let mut new_grid = Vec::new();

    for row in room {
        let c = row.iter().map(|c| &rooms.get(c).unwrap().1).collect_vec();

        for i in 0..c.first().unwrap().len() {
            let n = c.iter().flat_map(|c| &c[i]).copied().collect_vec();
            new_grid.push(n);
        }
    }

    new_grid
}

fn find_path(start: &Point, end: &Point, grid: &Grid) -> Option<usize> {
    let mut stack = BTreeSet::from([(0, *start)]);
    let mut visisted = FxHashSet::default();
    visisted.insert(*start);

    while let Some((cost, current)) = stack.pop_first() {
        for n in neighbours(&current, grid) {
            if visisted.contains(&n) {
                continue;
            }

            if n == *end {
                return Some(cost + 1);
            }

            if get(&n, grid).is_some_and(|c| c == '.') {
                stack.insert((cost + 1, n));
                visisted.insert(n);
            }
        }
    }

    None
}

fn find_connections(c: char, rooms: &Rooms) {
    println!("\n--- {c} ---");
    let room = expand(&rooms.get(&c).unwrap().0, rooms);

    let size = room.len() - 1;
    println!("-- {size} --");

    // render(&room);

    let left = (0, size / 2);
    let right = (size, size / 2);

    dbg!(left, right);
    dbg!(find_path(&left, &right, &room));
}

pub fn part_one(input: &str) -> Option<u64> {
    let rooms = parse(input);
    // let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

    for room in rooms.keys() {
        find_connections(*room, &rooms);
    }

    // for (c, room) in rooms {
    //     dbg!(c);
    //     let mundane = room.1;
    //
    //     // rooms can only be entered and exited from left, top, right, or bottom
    //     for x in 0..scale {
    //         if get(&(x, 0), &mundane).is_none_or(|c| c != '#') {
    //             assert_eq!(x, scale / 2)
    //         }
    //         if get(&(x, scale - 1), &mundane).is_none_or(|c| c != '#') {
    //             assert_eq!(x, scale / 2)
    //         }
    //     }
    //
    //     for y in 0..scale {
    //         if get(&(0, y), &mundane).is_none_or(|c| c != '#') {
    //             assert_eq!(y, scale / 2)
    //         }
    //         if get(&(scale - 1, y), &mundane).is_none_or(|c| c != '#') {
    //             assert_eq!(y, scale / 2)
    //         }
    //     }
    // }
    //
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
