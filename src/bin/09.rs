use core::panic;
use std::{collections::VecDeque, vec};

use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

advent_of_code::solution!(9);

type Grid = Vec<Vec<char>>;
type Point = (usize, usize);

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

fn get(point: &Point, grid: &Grid) -> Option<char> {
    grid.get(point.1)
        .and_then(|line| line.get(point.0).cloned())
}

fn set(point: &Point, c: char, grid: &mut Grid) {
    if let Some(p) = grid.get_mut(point.1).and_then(|line| line.get_mut(point.0)) {
        *p = c;
    }
}

fn add(point: &Point, x: isize, y: isize) -> (usize, usize) {
    (
        point.0.wrapping_add_signed(x),
        point.1.wrapping_add_signed(y),
    )
}

fn neighbours(point: &Point, grid: &Grid) -> (Vec<(usize, usize)>, bool) {
    let Some(current) = get(point, grid) else {
        return (vec![], false);
    };

    let mut vec = match current {
        '.' | 'x' => vec![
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

    (vec, current != '.' && current != '#' && current != 'x')
}

fn get_shape(point: &Point, connections: &[((usize, usize), bool)]) -> char {
    debug_assert_eq!(connections.len(), 2);

    let left = add(point, -1, 0);
    let right = add(point, 1, 0);
    let up = add(point, 0, -1);
    let down = add(point, 0, 1);

    let has = |p: Point| connections.iter().any(|p2| p == p2.0);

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

fn get_point_connections(point: &Point, grid: &mut Grid) -> Option<Vec<(Point, bool)>> {
    if get(point, grid).is_none_or(|c| c != '.' && c != 'x') {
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

fn check(point: &Point, grid: &mut Grid, changes: &mut Vec<(usize, usize)>) -> bool {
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

fn check_from(point: &Point, grid: &mut Grid, changes: &mut Vec<(usize, usize)>) -> bool {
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

fn repair(grid: &mut Grid, changes: &mut Vec<Point>) -> bool {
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

fn loop_length(point: &Point, grid: &Grid, loop_size: usize) -> Option<usize> {
    let mut length = 0;

    let mut previous = *point;
    let mut current = *point;
    loop {
        let c = get(&current, grid);
        if c == Some('.') || c == Some('x') {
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

fn close_loop(grid: &mut Grid, loop_size: usize, changes: &mut Vec<Point>) -> bool {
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

fn solve_section(
    point: &Point,
    grid: &mut Grid,
    section: &FxHashSet<Point>,
    changes: &mut Vec<Point>,
    solutions: &mut Vec<FxHashMap<Point, char>>,
) {
    let Some(connections) = get_point_connections(point, grid) else {
        return;
    };

    let required = connections.iter().filter(|f| f.1).count();
    // if required == 0 {
    //     panic!("{point:?}");
    //     return;
    // }

    let head = changes.len();

    for combo in connections.into_iter().combinations(2) {
        if combo.iter().filter(|f| f.1).count() != required {
            continue;
        }

        let shape = get_shape(point, &combo);
        set(point, shape, grid);
        changes.push(*point);

        if !check_from(point, grid, changes) {
            while changes.len() > head {
                set(&changes.pop().unwrap(), 'x', grid);
            }

            continue;
        }

        if let Some(next) = section
            .iter()
            .find(|p| get(p, grid).is_some_and(|c| c == 'x'))
        {
            solve_section(next, grid, section, changes, solutions);
        } else {
            let solution: FxHashMap<Point, char> = section
                .iter()
                .map(|p| (*p, get(p, grid).unwrap()))
                .collect();

            solutions.push(solution);
        }

        while changes.len() > head {
            set(&changes.pop().unwrap(), 'x', grid);
        }
    }

    while changes.len() > head {
        set(&changes.pop().unwrap(), 'x', grid);
    }
}

fn floodfill(point: &Point, grid: &mut Grid) -> FxHashSet<(usize, usize)> {
    let mut deq = VecDeque::from([*point]);
    let mut visited = FxHashSet::default();

    while let Some(point) = deq.pop_back() {
        for point in neighbours(&point, grid).0 {
            if get(&point, grid).is_none_or(|c| c != '.') {
                continue;
            }

            set(&point, 'x', grid);

            deq.push_back(point);
            visited.insert(point);
        }
    }

    visited
}

fn find_sections(grid: &mut Grid) -> Vec<FxHashSet<Point>> {
    let mut sections = Vec::default();
    for x in 0..grid.first().unwrap().len() {
        for y in 0..grid.len() {
            if get(&(x, y), grid).unwrap() == '.' {
                let section = floodfill(&(x, y), grid);
                sections.push(section);
            }
        }
    }

    sections
}

fn solve_sections(grid: &mut Grid, loop_size: usize) -> Vec<Vec<FxHashMap<Point, char>>> {
    let sections = find_sections(grid);

    let mut sections = sections
        .into_iter()
        .map(|section| {
            let mut solutions = Vec::default();
            solve_section(
                section.iter().next().unwrap(),
                grid,
                &section,
                &mut Vec::default(),
                &mut solutions,
            );

            debug_assert!(!solutions.is_empty());
            solutions
        })
        .sorted_by_key(|k| -(k.len() as isize))
        .collect_vec();

    if sections.len() > 1 {
        for section in &mut sections {
            prune_section_loop(grid, section, loop_size);
        }
    }

    sections
}

fn set_solution(grid: &mut Grid, section: &FxHashMap<Point, char>) {
    for (point, c) in section {
        set(point, *c, grid);
    }
}

fn solve_with_sections(
    grid: &mut Grid,
    sections: &[Vec<FxHashMap<Point, char>>],
    loop_size: usize,
) -> bool {
    let solutions = &sections[0];
    let remaining = &sections[1..];

    for solution in solutions {
        set_solution(grid, solution);

        if remaining.is_empty() {
            if loop_length(&(0, 1), grid, loop_size).is_some_and(|length| length == loop_size) {
                return true;
            }
        } else {
            if !section_starts_loop(grid, solution, loop_size)
                && solve_with_sections(grid, remaining, loop_size)
            {
                return true;
            }
        }
    }

    false
}

fn section_starts_loop(grid: &Grid, solution: &FxHashMap<Point, char>, loop_size: usize) -> bool {
    for p in solution.keys() {
        if loop_length(p, grid, loop_size).is_some() {
            return true;
        }
    }

    false
}

fn prune_section_loop(
    grid: &mut Grid,
    section: &mut Vec<FxHashMap<Point, char>>,
    loop_size: usize,
) {
    let mut i = 0;
    section.retain(|solution| {
        set_solution(grid, solution);

        if section_starts_loop(grid, solution, loop_size) {
            i += 1;
            return false;
        }

        true
    });

    for p in section
        .first()
        .expect("should always retain 1 solution")
        .keys()
    {
        set(p, 'x', grid);
    }
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut grid = parse(input);

    repair(&mut grid, &mut Vec::default());

    let loop_size = grid
        .iter()
        .map(|line| line.iter().filter(|c| **c != '#').count())
        .sum();

    // render(&grid);

    // TODO: if search time is still to big, look at preemptively finding loops from sections
    let mut sections = solve_sections(&mut grid, loop_size);

    sections.retain(|section| {
        if section.len() == 1 {
            set_solution(&mut grid, section.first().unwrap());
            return false;
        }
        true
    });

    assert!(solve_with_sections(&mut grid, &sections, loop_size));

    Some(print_cost(&grid))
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
