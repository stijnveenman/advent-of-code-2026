use cfg_block::cfg_block;
use std::{
    collections::{
        HashMap, HashSet,
        hash_map::Entry::{Occupied, Vacant},
    },
    vec::Vec,
};

use advent_of_code::fast_usize;
use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap};

advent_of_code::solution!(6);

type Map = HashMap<usize, Vec<usize>, FxBuildHasher>;

cfg_block! {
    #[cfg(test)] {
        const PTARGET: usize = 7;

        const P1: (isize, isize) = (11, 20);
        const P2: (isize, isize) = (10, 22);
    }
    #[cfg(not(test))] {
        const PTARGET: usize = 2026;

        const P1: (isize, isize) = (47, 30);
        const P2: (isize, isize) = (29, 59);
    }
}

fn parse(input: &str) -> Map {
    let mut map: Map = FxHashMap::default();

    for line in input.lines() {
        let (from, to) = line.split_once("-").unwrap();

        let from = fast_usize(from);
        let to = to.split(",").map(fast_usize).collect_vec();

        for to in &to {
            match map.entry(*to) {
                Vacant(vacant_entry) => {
                    vacant_entry.insert(vec![from]);
                }
                Occupied(mut occupied_entry) => {
                    occupied_entry.get_mut().push(from);
                }
            }
        }

        match map.entry(from) {
            Vacant(vacant_entry) => {
                vacant_entry.insert(to);
            }
            Occupied(mut occupied_entry) => {
                occupied_entry.get_mut().extend(to);
            }
        }
    }

    map
}

fn find_corners(map: &Map) -> Vec<usize> {
    map.iter()
        .filter(|to| to.1.len() == 2)
        .map(|to| *to.0)
        .collect_vec()
}

fn trace_edge(map: &Map, corner: usize) -> Vec<usize> {
    let mut edge = vec![corner];

    loop {
        let current = edge[edge.len() - 1];
        let previous = edge.get(edge.len().wrapping_sub(2));

        for next in map.get(&current).unwrap() {
            if Some(next) == previous {
                continue;
            }

            match map
                .get(next)
                .unwrap()
                .iter()
                .filter(|f| **f != current)
                .count()
            {
                1 => {
                    edge.push(*next);
                    return edge;
                }
                2 => {
                    edge.push(*next);
                    break;
                }
                _ => {}
            }
        }
    }
}

fn fill(map: &Map, set: &mut FxHashMap<usize, usize>, point: usize, depth: usize) {
    if depth == 0 {
        return;
    }

    for next in map.get(&point).unwrap() {
        if set.get(next).is_some_and(|d| *d >= depth) {
            continue;
        }

        set.insert(*next, depth);

        fill(map, set, *next, depth - 1);
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let map = parse(input);

    let corners = find_corners(&map);

    let edge1 = trace_edge(&map, *corners.first().unwrap());
    let edge2 = trace_edge(
        &map,
        *corners
            .iter()
            .find(|c| Some(*c) != edge1.first() && Some(*c) != edge1.last())
            .unwrap(),
    );
    // technically, in some cases edge 2 might not overlap with edge 1, in which case we already
    // used all corners
    // ideally, edge 2 should always be the opposite edge of edge1
    let edge3 = trace_edge(
        &map,
        *corners
            .iter()
            .filter(|c| Some(*c) != edge1.first() && Some(*c) != edge1.last())
            .find(|c| Some(*c) != edge2.first() && Some(*c) != edge2.last())
            .unwrap(),
    );

    debug_assert_eq!(edge1.len(), edge2.len());
    debug_assert_eq!(edge1.len(), edge3.len());
    debug_assert_eq!(edge1.len() % 2, 1);
    debug_assert_eq!(edge2.len() % 2, 1);

    let depth = edge1.len() / 2;

    let mut set1 = FxHashMap::default();
    fill(&map, &mut set1, *edge1.get(depth).unwrap(), depth);
    let set1 = set1.into_keys().collect::<HashSet<usize>>();

    let mut set2 = FxHashMap::default();
    fill(&map, &mut set2, *edge2.get(depth).unwrap(), depth);
    let set2 = set2.into_keys().collect::<HashSet<usize>>();

    let mut set3 = FxHashMap::default();
    fill(&map, &mut set3, *edge3.get(depth).unwrap(), depth);
    let set3 = set3.into_keys().collect::<HashSet<usize>>();

    debug_assert_eq!(set1.len(), set2.len());
    debug_assert_eq!(set1.len(), set3.len());

    set1.iter()
        .find(|k| set2.contains(k) && set3.contains(k))
        .cloned()
}

pub fn part_two(input: &str) -> Option<String> {
    let map = parse(input);

    let corners = find_corners(&map);

    let mut previous: Option<Vec<usize>> = None;
    let mut edge = trace_edge(&map, *corners.first().unwrap());

    let mut p1: Option<(isize, isize)> = None;
    let mut p2: Option<(isize, isize)> = None;
    let mut ptarget: Option<(isize, isize)> = None;

    for row in 0..edge.len() {
        let next = edge
            .iter()
            .enumerate()
            .map(|(i, val)| {
                map.get(val)
                    .unwrap()
                    .iter()
                    .find(|c| {
                        !edge[i.saturating_sub(1)..(i + 2).clamp(0, edge.len())].contains(c)
                            && previous.as_ref().is_none_or(|row| row[i] != **c)
                    })
                    .cloned()
            })
            .collect::<Option<Vec<usize>>>();

        for (col, val) in edge.iter().enumerate() {
            let row = row as isize;
            let col = col as isize;
            match val {
                1 => p1 = Some((row, col)),
                2 => p2 = Some((row, col)),
                p if *p == PTARGET => ptarget = Some((row, col)),
                _ => {}
            }
        }

        match next {
            Some(next) => {
                previous = Some(edge);
                edge = next;
            }
            None => break,
        }
    }

    let p1 = p1.unwrap();
    let p2 = p2.unwrap();
    let ptarget = ptarget.unwrap();

    let dcol = p1.1 - p2.1;
    let drow = p1.0 - p2.0;

    let real_dcol = P1.1 - P2.1;
    let real_drow = P1.0 - P2.0;

    let col_step = real_dcol / dcol;
    let row_step = real_drow / drow;

    let col_dtarget = p2.1 - ptarget.1;
    let row_dtarget = p2.0 - ptarget.0;

    let col = P2.1 - (col_dtarget * col_step);
    let row = P2.0 - (row_dtarget * row_step);

    Some(format!("{},{}", row, col))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_string()));
    }
}
