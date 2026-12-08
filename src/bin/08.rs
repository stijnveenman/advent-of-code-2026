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

    let mut len = seed.len();
    let mut i = 1;
    loop {
        if len > start + length {
            break;
        }

        len += i;
        i += 1;
    }
    dbg!(len, i);

    let to_final = i + i;

    let mut i = 1;

    loop {
        if password.len() > start + length {
            break;
        }

        let from = i - 1;
        let to = from + i;
        let section = password[from..to].chars().rev().join("");
        println!("{section}");
        password.write_str(&section).unwrap();

        i += 1;
    }

    println!("{}", &password[0..to_final]);
    Some(password[(start - 1)..(start - 1) + length].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").unwrap().1;
    let start = fast_usize(lines.next().unwrap().split_once(": ").unwrap().1) + 100000000000000;
    let length = fast_usize(lines.next().unwrap().split_once(": ").unwrap().1);

    let mut len = seed.len();
    let mut i = 1;
    loop {
        if len > start + length {
            break;
        }

        len += i;
        i += 1;
    }
    dbg!(len, i);

    let to_final = i + i;
    // everything after to_final we don't actually need to calculate. as all info for the final
    // password comes from everything before this number. we do need to combine i - 1 and i to have
    // all information and map correctly

    let mut password = String::new();
    password.push_str(seed);

    let mut i = 1;

    loop {
        if password.len() > to_final {
            break;
        }

        let from = i - 1;
        let to = from + i;
        let section = password[from..to].chars().rev().join("");
        password.write_str(&section).unwrap();

        i += 1;
        println!("{i} - {}", password.len());
    }

    todo!();
    Some(password[(start - 1)..(start - 1) + length].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed ".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
