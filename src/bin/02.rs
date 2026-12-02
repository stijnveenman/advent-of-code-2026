advent_of_code::solution!(2);

// const SEQUENCE: &str = "roygbv";

fn index_of(c: char) -> usize {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        c => panic!("{} unknown", c),
    }
}

fn distance_between(from: usize, mut to: usize) -> usize {
    if to <= from {
        to += 6;
    }

    to - from
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut index = 1;
    let mut distance = 0;

    for c in input.trim().chars() {
        let next_index = index_of(c);

        distance += distance_between(index, next_index);
        index = next_index;
    }

    Some(distance)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut counts = [0usize; 7];
    for c in input.trim().chars() {
        counts[index_of(c)] += 1;
    }

    let mut index = 1;
    let mut distance = 0;

    loop {
        while counts[index] > 0 {
            distance += 6;
            counts[index] -= 1;
        }

        let next = {
            let mut next = index;
            loop {
                next -= 1;

                if next == 0 {
                    next = 6;
                }

                if counts[next] > 0 || next == index {
                    break;
                }
            }

            if next == index {
                break;
            }

            next
        };

        distance += distance_between(index, next);
        counts[next] -= 1;
        index = next;
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
