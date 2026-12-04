use std::fmt::Write;

advent_of_code::solution!(4);

fn validate_line(s: &mut str, input: &str) -> bool {
    let input = input.as_bytes();
    let s = unsafe { s.as_bytes_mut() };
    let s_len = s.len();

    for i in 0..input.len() {
        if s[i % s_len] == b'?' && input[i] != b'?' {
            s[i % s_len] = input[i];
        }

        if input[i] != b'?' && input[i] != s[i % s_len] {
            return false;
        }
    }

    true
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut result = 0;
    let mut s = String::new();

    for line in input.lines() {
        let line = line.trim();

        for i in 1..=line.len() {
            s.clear();
            s.write_str(&line[0..i]).unwrap();

            if validate_line(&mut s, line) {
                result += i;

                break;
            }
        }
    }

    Some(result)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut result = 0;
    let mut s = String::new();
    let input = input.replace("\n", "");

    for i in 1..=input.len() {
        s.clear();
        s.write_str(&input[0..i]).unwrap();

        if validate_line(&mut s, &input) {
            result += i;

            break;
        }
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_extra() {
        assert_eq!(part_one("foobar"), Some(6));
    }

    #[test]
    fn test_part_one_parts() {
        assert_eq!(part_one("rgbrgbrgbr"), Some(3));
        assert_eq!(part_one("?rv"), Some(2));
        assert_eq!(part_one("o??v???y"), Some(5));
        assert_eq!(part_one("??bg?v??"), Some(4));
        assert_eq!(part_one("??b?????"), Some(1));
        assert_eq!(part_one("???"), Some(1));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
