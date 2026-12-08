use std::fmt::Write;

use advent_of_code::fast_usize;
use itertools::Itertools;

advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").unwrap().1;
    let start = fast_usize(lines.next().unwrap().split_once(": ").unwrap().1);
    let length = fast_usize(lines.next().unwrap().split_once(": ").unwrap().1);

    let mut password = String::with_capacity(start + length);
    password.push_str(seed);

    let mut i = 1;

    loop {
        if password.len() > start + length {
            break;
        }

        let from = i - 1;
        let to = from + i;
        let section = password[from..to].chars().rev().join("");
        password.write_str(&section).unwrap();

        i += 1;
    }

    Some(password[(start - 1)..(start - 1) + length].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
