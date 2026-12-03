use itertools::Itertools;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<usize> {
    let lines = input.lines().map(|l| l.as_bytes()).collect_vec();
    let mut count = 0;

    for x1 in 0..lines.len() {
        let line = lines[x1];

        for y1 in 0..line.len() {
            // x1 + y1 = left top corner
            if line[y1] != b'#' {
                continue;
            }

            for y2 in (y1 + 1)..line.len() {
                // x1 + y2 = right top corner
                if line[y2] != b'#' {
                    continue;
                }

                dbg!((x1, y1, y2));
                for x2 in (x1 + 1)..lines.len() {
                    dbg!(x2);
                    let line2 = lines[x2];

                    if line2[y1] == b'#' && line2[y2] == b'#' {
                        dbg!((x1, x2, y1, y2));
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_part_one(part: u8) -> Option<usize> {
        part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, part,
        ))
    }

    #[test]
    fn test_part_one() {
        assert_eq!(run_part_one(1), Some(1));
        assert_eq!(run_part_one(2), Some(1));
        assert_eq!(run_part_one(3), Some(1));
        assert_eq!(run_part_one(4), Some(1));

        assert_eq!(run_part_one(5), Some(4));

        assert_eq!(run_part_one(6), Some(5));

        assert_eq!(run_part_one(7), Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
