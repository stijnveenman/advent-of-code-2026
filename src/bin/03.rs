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

                let distance = y2 - y1;

                if let Some(line2) = lines.get(x1 + distance)
                    && line2[y1] == b'#'
                    && line2[y2] == b'#'
                {
                    count += 1;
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

    fn run_part_two(part: u8) -> Option<usize> {
        part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, part,
        ))
    }

    #[test]
    fn test_part_one() {
        assert_eq!(run_part_one(1), Some(1));
        assert_eq!(run_part_one(2), Some(1));
        assert_eq!(run_part_one(3), Some(1));
        assert_eq!(run_part_one(4), Some(1));

        assert_eq!(run_part_one(5), Some(2));

        assert_eq!(run_part_one(6), Some(5));

        assert_eq!(run_part_one(7), Some(30));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(run_part_two(8), Some(1));
        assert_eq!(run_part_two(1), Some(1));
        assert_eq!(run_part_two(9), Some(1));
        assert_eq!(run_part_two(10), Some(1));

        assert_eq!(run_part_two(11), Some(6));
        assert_eq!(run_part_two(12), Some(6));

        assert_eq!(run_part_two(13), Some(5));

        assert_eq!(run_part_two(14), Some(196));
    }
}
