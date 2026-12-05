use std::{collections::BTreeSet, fmt::Write};

use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Debug)]
enum Button {
    Digit(char),
    Mult(usize),
    Div(usize),
    Replace(char, char),
    Oct,
    Bksp,
}

fn fast_usize(str: &str) -> usize {
    let mut result = 0;

    for c in str.chars() {
        result *= 10;
        result += (c as usize) - ('0' as usize);
    }

    result
}

impl Button {
    fn click(&self, s: &mut String) {
        match self {
            Button::Digit(c) => {
                s.write_char(*c).unwrap();
                if s.starts_with("0") {
                    s.remove(0);
                }
            }
            Button::Mult(d) => {
                let num = fast_usize(s) * d;
                s.clear();
                write!(s, "{}", num).unwrap();
            }
            Button::Div(d) => {
                let num = fast_usize(s) / d;
                s.clear();
                write!(s, "{}", num).unwrap();
            }
            Button::Replace(a, b) => {
                for c in unsafe { s.as_bytes_mut() } {
                    if *c == (*a as u8) {
                        *c = *b as u8;
                    }
                }
            }
            Button::Oct => {
                let num = fast_usize(s);
                s.clear();
                write!(s, "{:o}", num).unwrap();
            }
            Button::Bksp => {
                s.remove(s.len() - 1);
                if s.is_empty() {
                    s.write_char('0').unwrap();
                }
            }
        }
    }
}

fn click_n(buttons: &[Button], s: String, n: usize, set: &mut BTreeSet<usize>) {
    if n == 0 {
        return;
    }

    for button in buttons {
        let mut s = s.clone();
        button.click(&mut s);

        set.insert(fast_usize(&s));
        click_n(buttons, s, n - 1, set);
    }
}

fn parse(input: &str) -> Vec<Button> {
    let input = input.trim_end_matches("\n");
    input
        .split(" ")
        .map(|line| {
            let line = line.strip_circumfix("[", "]").unwrap();

            match line {
                "bksp" => Button::Bksp,
                "oct" => Button::Oct,
                digit if digit.starts_with("*") => Button::Mult(digit[1..].parse().unwrap()),
                digit if digit.starts_with("/") => Button::Div(digit[1..].parse().unwrap()),
                digit if digit.contains("->") => {
                    Button::Replace(digit.chars().next().unwrap(), digit.chars().last().unwrap())
                }

                digit => Button::Digit(digit.chars().next().unwrap()),
            }
        })
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<usize> {
    let buttons = parse(input);

    let s = "0".to_string();
    let mut set = BTreeSet::new();

    click_n(&buttons, s, 3, &mut set);

    Some(set.iter().sum())
}

fn click_x(buttons: &[Button], s: String, set: &mut BTreeSet<usize>) {
    for button in buttons {
        let mut s = s.clone();
        button.click(&mut s);

        if s.len() > 4 {
            continue;
        }

        let num = fast_usize(&s);
        if set.contains(&num) {
            continue;
        }

        set.insert(num);
        click_x(buttons, s, set);
    }
}

pub fn part_two(input: &str) -> Option<usize> {
    let buttons = parse(input);

    let s = "0".to_string();
    let mut set = BTreeSet::new();

    click_x(&buttons, s, &mut set);

    Some(set.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_9_oct() {
        let mut s = "0".to_string();
        Button::Digit('9').click(&mut s);
        assert_eq!(s, "9");
        Button::Oct.click(&mut s);
        assert_eq!(s, "11");
        Button::Bksp.click(&mut s);
        assert_eq!(s, "1");
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
