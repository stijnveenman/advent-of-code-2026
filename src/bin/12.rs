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

fn reverse(point: &Point) -> Point {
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

fn expand(room: &Grid, rooms: &Rooms) -> Grid {
    let mut new_grid = Vec::new();

    for row in room {
        let c = row.iter().map(|c| rooms.get(c).unwrap()).collect_vec();

        for i in 0..c.first().unwrap().len() {
            let n = c.iter().flat_map(|c| &c[i]).copied().collect_vec();
            new_grid.push(n);
        }
    }

    new_grid
}

fn assert_connections(room: &Grid, connections: &Connections) {
    let size = (room.len()) as isize;
    for i in 0..room.len() {
        // left edge moving right
        assert_connection(&(-1, i as isize), (1, 0), room, connections);
        // right edge moving left
        assert_connection(&(size, i as isize), (-1, 0), room, connections);

        // top edge moving down
        assert_connection(&(i as isize, -1), (0, 1), room, connections);
        // bottm edge moving up
        assert_connection(&(i as isize, size), (0, -1), room, connections);
    }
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
                return Some(cost);
            }

            if get(&n, grid).is_some_and(|c| c == '.') {
                stack.insert((cost + 1, n));
                visisted.insert(n);
            }
        }
    }

    None
}

fn assert_connection(start: &Point, direction: Point, room: &Grid, connections: &Connections) {
    let mut stack = VecDeque::from([(*start, direction)]);
    let mut visisted = FxHashSet::default();
    visisted.insert((*start, direction));

    let size = (room.len()) as isize;

    // println!("start {start:?} from {direction:?}");
    while let Some((current, direction)) = stack.pop_back() {
        let current = add(&current, direction.0, direction.1);
        if let Some(c) = get(&current, room) {
            // println!("{c} - {current:?} - {direction:?}");

            let connections = connections.get(&c).unwrap();
            let Some(connections) = connections.get(&direction) else {
                continue;
            };
            for n in connections {
                if visisted.contains(&(current, n.0)) {
                    continue;
                }

                // println!("\t{current:?} - {:?}", n.0);

                stack.push_back((current, n.0));
                visisted.insert((current, n.0));
            }
        } else {
            assert!(
                current.0 == size / 2 || current.1 == size / 2,
                "expected point {current:?} to be in the middle on x or y, size {size}"
            );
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
        let rev = reverse(&a.0);
        let start = add(&a.1, rev.0, rev.1);

        let rev = reverse(&b.0);
        let end = add(&b.1, rev.0, rev.1);

        if let Some(path) = find_basic_path(&start, &end, room) {
            let v = connections.entry(a.0).or_insert(vec![]);
            v.push((reverse(&b.0), path));

            let v = connections.entry(b.0).or_insert(vec![]);
            v.push((reverse(&a.0), path));
        }
    }

    connections
}

fn find_linked_connections(room: &Grid, connections: &Connections) -> RoomConnections {
    let size = (room.len() - 1) as isize;

    let mut room_connections = RoomConnections::default();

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
        let rev = reverse(&a.0);
        let start = add(&a.1, rev.0, rev.1);

        let rev = reverse(&b.0);
        let end = add(&b.1, rev.0, rev.1);

        if let Some(path) = find_linked_path(&start, a.0, &end, room, connections) {
            let v = room_connections.entry(a.0).or_insert(vec![]);
            v.push((reverse(&b.0), path));

            let v = room_connections.entry(b.0).or_insert(vec![]);
            v.push((reverse(&a.0), path));
        }
    }

    room_connections
}

fn find_linked_path(
    start: &Point,
    direction: Point,
    end: &Point,
    grid: &Grid,
    connections: &Connections,
) -> Option<usize> {
    let mut stack = BTreeSet::from([(0, *start, direction)]);

    while let Some((cost, current, direction)) = stack.pop_first() {
        let current = add(&current, direction.0, direction.1);
        if current == *end {
            return Some(cost);
        }

        let Some(c) = get(&current, grid) else {
            continue;
        };

        let connections = connections.get(&c).unwrap();

        let Some(connections) = connections.get(&direction) else {
            continue;
        };

        for (n, n_cost) in connections {
            stack.insert((cost + n_cost, current, *n));
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<usize> {
    let (recursive, mundane) = parse(input);
    // let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

    let mut connections: Connections = mundane
        .iter()
        .map(|(c, room)| (*c, find_connections(room)))
        .collect();

    for _ in 0..=8 {
        if cfg!(debug_assertions) {
            for room in &connections {
                assert_connections(recursive.get(room.0).unwrap(), &connections);
            }
        }

        connections = recursive
            .iter()
            .map(|(c, room)| (*c, find_linked_connections(room, &connections)))
            .collect();
    }

    let room_connections = connections.get(&'T').unwrap();

    let from_left = room_connections.get(&(1, 0)).unwrap();

    from_left
        .iter()
        .find(|path| path.0 == (1, 0))
        .map(|path| path.1 - 1) // don't count starting square
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }

    #[test]
    fn test_linked_path() {
        let (recursive, mundane) = parse(&advent_of_code::template::read_file("examples", DAY));
        // let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

        let connections: Connections = mundane
            .iter()
            .map(|(c, room)| (*c, find_connections(room)))
            .collect();

        for room in &connections {
            assert_connections(recursive.get(room.0).unwrap(), &connections);
        }

        let path = find_linked_path(
            &(-1, 2),
            (1, 0),
            &(5, 2),
            recursive.get(&'T').unwrap(),
            &connections,
        );

        // test input doesn't count S
        assert_eq!(path, Some(41));
    }

    #[test]
    fn test_find_linked_connections() {
        let (recursive, mundane) = parse(&advent_of_code::template::read_file("examples", DAY));
        // let scale = rooms.iter().next().unwrap().1.0.first().unwrap().len();

        let connections: Connections = mundane
            .iter()
            .map(|(c, room)| (*c, find_connections(room)))
            .collect();

        for room in &connections {
            assert_connections(recursive.get(room.0).unwrap(), &connections);
        }

        let room_connections = find_linked_connections(recursive.get(&'T').unwrap(), &connections);
        dbg!(&room_connections);

        let from_left = room_connections.get(&(1, 0)).unwrap();

        let to_right = from_left
            .iter()
            .find(|path| path.0 == (1, 0))
            .map(|path| path.1);

        // test input doesn't count S
        assert_eq!(to_right, Some(40 + 1));
    }

    #[test]
    fn test_assumption() {
        let (mut recursive, mundane) = parse(&advent_of_code::template::read_file("examples", DAY));

        let mut connections: Connections = mundane
            .iter()
            .map(|(c, room)| (*c, find_connections(room)))
            .collect();

        connections = recursive
            .iter()
            .map(|(c, room)| (*c, find_linked_connections(room, &connections)))
            .collect();

        let t = recursive.get_mut(&'T').unwrap();
        t[2] = vec!['T', 'T', 'T', 'T', 'T'];

        let path = find_linked_path(
            &(-1, 2),
            (1, 0),
            &(5, 2),
            recursive.get(&'T').unwrap(),
            &connections,
        );

        // test input doesn't count S
        assert_eq!(path, Some(41 * 5));
    }
}
