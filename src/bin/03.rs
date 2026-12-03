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

fn calculate_points(
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
) -> Option<((usize, usize), (usize, usize))> {
    let dx = x2 - x1;
    let dy = y2 - y1;

    let x3 = x1.checked_sub(dy)?;
    let y3 = y1.checked_add(dx)?;

    let x4 = x2.checked_sub(dy)?;
    let y4 = y2.checked_add(dx)?;

    Some(((x3, y3), (x4, y4)))
}

fn is_tree(lines: &[&[u8]], x: usize, y: usize) -> bool {
    lines
        .get(y)
        .is_some_and(|line| line.get(x).is_some_and(|c| *c == b'#'))
}

pub fn part_two(input: &str) -> Option<usize> {
    // println!("{input}");
    let lines = input.lines().map(|l| l.as_bytes()).collect_vec();
    let mut count = 0;

    for y1 in 0..lines.len() {
        let line = lines[y1];

        for x1 in 0..line.len() {
            // x1 + y1 = left top corner
            if line[x1] != b'#' {
                continue;
            }

            for y2 in (y1)..lines.len() {
                for x2 in (x1 + 1)..line.len() {
                    // x2 + y2 = right top corner
                    if lines[y2][x2] != b'#' {
                        continue;
                    }

                    let Some(((x3, y3), (x4, y4))) = calculate_points(x1, y1, x2, y2) else {
                        continue;
                    };

                    if is_tree(&lines, x3, y3) && is_tree(&lines, x4, y4) {
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count)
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
