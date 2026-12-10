use core::panic;
use std::vec;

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

#[allow(dead_code)]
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

fn set(point: &(usize, usize), c: char, grid: &mut Grid) {
    if let Some(p) = grid.get_mut(point.1).and_then(|line| line.get_mut(point.0)) {
        *p = c;
    }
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

fn get_shape(point: &(usize, usize), connections: &[((usize, usize), bool)]) -> char {
    debug_assert_eq!(connections.len(), 2);

    let left = add(point, -1, 0);
    let right = add(point, 1, 0);
    let up = add(point, 0, -1);
    let down = add(point, 0, 1);

    let has = |p: (usize, usize)| connections.iter().any(|p2| p == p2.0);

    // if *point == (1, 3) {
    //     dbg!(has(left), has(right), has(up), has(down));
    // }

    if has(left) && has(right) {
        return '-';
    } else if has(up) && has(down) {
        return '|';
    } else if has(right) && has(down) {
        return 'F';
    } else if has(left) && has(down) {
        return '7';
    } else if has(right) && has(up) {
        return 'L';
    } else if has(left) && has(up) {
        return 'J';
    }

    panic!("shape unknown for point {point:?} with {connections:?}");

    // match (a, b) {
    //     ((0, -1), (0, 1)) => '|',
    //     ((-1, 0), (1, 0)) => '-',
    //     ((1, 0), (0, 1)) => 'F',
    //     ((1, 0), (0, -1)) => 'L',
    //     ((-1, 0), (0, 1)) => '7',
    //     ((-1, 0), (0, -1)) => 'J',
    //     p => panic!("point: {point:?}: {:?} unknown", p),
    // }
}

fn get_point_connections(
    point: &(usize, usize),
    grid: &mut Grid,
) -> Option<Vec<((usize, usize), bool)>> {
    if get(point, grid).is_none_or(|c| c != '.') {
        return None;
    }

    let (nbs, _) = neighbours(point, grid);

    let connections = nbs
        .into_iter()
        .filter_map(|nb| {
            let (nbs, required) = neighbours(&nb, grid);

            if !nbs.contains(point) {
                return None;
            }

            Some((nb, required))
        })
        .collect_vec();

    Some(connections)
}

fn check(point: &(usize, usize), grid: &mut Grid, changes: &mut Vec<(usize, usize)>) -> bool {
    let Some(mut connections) = get_point_connections(point, grid) else {
        return true;
    };

    if connections.len() < 2 {
        return false;
    }

    if connections.len() > 2 {
        connections = connections.into_iter().filter(|f| f.1).collect_vec();
    }

    if connections.len() < 2 {
        return true;
    }

    if connections.len() > 2 {
        return false;
    }

    let shape = get_shape(point, &connections);
    set(point, shape, grid);
    changes.push(*point);

    check_from(point, grid, changes)
}

fn check_from(point: &(usize, usize), grid: &mut Grid, changes: &mut Vec<(usize, usize)>) -> bool {
    for p in [
        add(point, -1, 0),
        add(point, 1, 0),
        add(point, 0, -1),
        add(point, 0, 1),
    ] {
        if !check(&p, grid, changes) {
            return false;
        }
    }

    true
}

fn repair(grid: &mut Grid, changes: &mut Vec<(usize, usize)>) -> bool {
    for y in 0..grid.len() {
        for x in 0..grid.first().unwrap().len() {
            if !check(&(x, y), grid, changes) {
                return false;
            }
        }
    }

    true
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut grid = parse(input);

    repair(&mut grid, &mut Vec::new());

    let result = print_cost(&grid);

    Some(result)
}

fn loop_length(point: &(usize, usize), grid: &Grid, loop_size: usize) -> Option<usize> {
    let mut length = 0;

    let mut previous = *point;
    let mut current = *point;
    loop {
        if get(&current, grid) == Some('.') {
            return None;
        }

        let next = neighbours(&current, grid)
            .0
            .into_iter()
            .find(|p| *p != current && *p != previous)?;
        previous = current;
        current = next;
        length += 1;

        // sanity check
        if length > (loop_size) {
            println!("----");
            render(grid);
            assert!(
                length <= loop_size,
                "length {} < loop loop_size {}",
                length,
                loop_size
            );
        }

        if current == *point {
            return Some(length);
        }
    }
}

fn close_loop(grid: &mut Grid, loop_size: usize, changes: &mut Vec<(usize, usize)>) -> bool {
    for y in 0..grid.len() {
        for x in 0..grid.first().unwrap().len() {
            let point = (x, y);
            let Some(connections) = get_point_connections(&point, grid) else {
                continue;
            };

            // TODO:
            // this is actually the optimal search. as these severely limit options. we should look
            // from any required changes. this also reduced the chance of finding solutions with
            // multiple loops
            let required = connections.iter().filter(|f| f.1).count();
            if required == 0 {
                continue;
            }

            let head = changes.len();
            println!("{head}");
            for combo in connections.into_iter().combinations(2) {
                if combo.iter().filter(|f| f.1).count() != required {
                    continue;
                }

                let shape = get_shape(&point, &combo);
                set(&point, shape, grid);
                changes.push(point);

                if !check_from(&point, grid, changes) {
                    while changes.len() > head {
                        set(&changes.pop().unwrap(), '.', grid);
                    }

                    continue;
                }

                if loop_length(&point, grid, loop_size).is_some_and(|length| length != loop_size) {
                    while changes.len() > (head) {
                        set(&changes.pop().unwrap(), '.', grid);
                    }

                    continue;
                }

                if close_loop(grid, loop_size, changes) {
                    return true;
                }

                while changes.len() > (head) {
                    set(&changes.pop().unwrap(), '.', grid);
                }
            }

            return false;
        }
    }

    loop_length(&(0, 1), grid, loop_size).is_some_and(|length| length == loop_size)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut grid = parse(input);

    repair(&mut grid, &mut Vec::default());

    let loop_size = grid
        .iter()
        .map(|line| line.iter().filter(|c| **c != '#').count())
        .sum();

    // the grid contains a lot of 'small' sections. each of which we should solve individually
    // first, before moving to the next section
    render(&grid);

    assert!(
        close_loop(&mut grid, loop_size, &mut Vec::default()),
        "failed to close loop"
    );
    let result = print_cost(&grid);
    // dbg!(loop_length(&(0, 0), &grid));

    Some(result)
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
        assert_eq!(result, Some(662985));
    }

    #[test]
    fn test_part_two_large() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(2663193));
    }
}
