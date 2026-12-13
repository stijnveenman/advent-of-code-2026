use core::panic;
use std::{
    collections::{BTreeSet, VecDeque},
    ops::Add,
    vec::Vec,
};

use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

advent_of_code::solution!(12, 1);

type Grid = Vec<Vec<char>>;
type Point = (isize, isize);
type Rooms = FxHashMap<char, Grid>;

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

fn parse_room(input: &str) -> (char, Grid, Grid) {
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

    (room_name, recursive, mundane)
}

fn get(point: &Point, grid: &Grid) -> Option<char> {
    if point.0 < 0 || point.1 < 0 {
        return None;
    }

    grid.get(point.1.cast_unsigned())
        .and_then(|line| line.get(point.0.cast_unsigned()).cloned())
}

fn add(point: &Point, x: isize, y: isize) -> Point {
    (point.0.add(x), point.1.add(y))
}

fn grid_points(grid: &Grid) -> impl Iterator<Item = Point> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, line)| (0..line.len()).map(move |x| (x as isize, y as isize)))
}

fn points(width: usize, height: usize) -> impl Iterator<Item = Point> {
    (0..height).flat_map(move |y| (0..width).map(move |x| (x as isize, y as isize)))
}

fn parse(input: &str) -> (Rooms, Rooms) {
    let mut recursive = Rooms::default();
    let mut mundane = Rooms::default();

    for (name, r, m) in input.split("\n\n\n").map(parse_room) {
        recursive.insert(name, r);
        mundane.insert(name, m);
    }

    (recursive, mundane)
}

fn reversve(point: &Point) -> Point {
    (-point.0, -point.1)
}

/// a from direction; ie the point (1, 0) is coming in from the left, moving right
/// to an array of (direction, length)
type RoomConnections = FxHashMap<(isize, isize), Vec<((isize, isize), usize)>>;
type Connections = FxHashMap<char, RoomConnections>;

#[allow(dead_code)]
fn render_connections(connections: &RoomConnections) {
    for c in connections {
        println!("from {:?}: ", c.0);

        for c in c.1 {
            println!("\t{:?} -> {}", c.0, c.1);
        }
    }
}

fn find_connections(room: &Grid) -> RoomConnections {
    let size = (room.len() - 1) as isize;

    // println!("\n--- {c} ---");
    // println!("-- {size} --");
    // render(room);

    let mut connections = RoomConnections::default();

    for combination in [
        ((1, 0), (0, size / 2)),     // from left
        ((-1, 0), (size, size / 2)), // from right
        ((0, 1), (size / 2, 0)),     // from top
        ((0, -1), (size / 2, size)), // from bottom
    ]
    .iter()
    .combinations(2)
    {
        let [a, b] = combination.as_array().unwrap();

        if let Some(path) = find_basic_path(&a.1, &b.1, room) {
            let v = connections.entry(a.0).or_insert(vec![]);
            v.push((reversve(&b.0), path));

            let v = connections.entry(b.0).or_insert(vec![]);
            v.push((reversve(&a.0), path));
        }
    }

    connections
}

fn find_basic_path(start: &Point, end: &Point, grid: &Grid) -> Option<usize> {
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

fn assert_connection(start: &Point, room: &Grid, connections: &Connections) {
    let mut stack = VecDeque::from([(*start, (0, 1))]);
    let mut visisted = FxHashSet::default();
    visisted.insert((*start, (0, 1)));

    println!("-- {start:?} --");

    while let Some((current, direction)) = stack.pop_back() {
        println!("{current:?} - {direction:?}");

        if let Some(c) = get(&current, room) {
            let connections = connections.get(&c).unwrap();
            let Some(connections) = connections.get(&direction) else {
                continue;
            };
            for n in connections {
                let next = add(&current, direction.0, direction.1);
                if visisted.contains(&(next, n.0)) {
                    continue;
                }

                stack.push_back((next, n.0));
                visisted.insert((next, n.0));
            }
        } else {
            let next = add(&current, direction.0, direction.1);
            println!("next: {next:?}");
            panic!("test");
        }
    }
}

fn assert_connections(room: &Grid, connections: &Connections) {
    for x in 0..room.len() {
        assert_connection(&(x as isize, 0), room, connections);
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let (recursive, mundane) = parse(input);
    // let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

    let connections: Connections = mundane
        .into_iter()
        .map(|(c, room)| (c, find_connections(&room)))
        .collect();

    for room in &connections {
        println!("--- {} ---", room.0);
        render_connections(room.1);

        assert_connections(recursive.get(room.0).unwrap(), &connections);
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
