use itertools::Itertools;

advent_of_code::solution!(10);

type Grid = Vec<Vec<char>>;

#[allow(dead_code)]
fn render(grid: &Grid) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
}

fn parse(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

fn get(point: &(usize, usize), grid: &Grid) -> Option<char> {
    grid.get(point.1)
        .and_then(|line| line.get(point.0).cloned())
}

fn points(grid: &Grid) -> impl Iterator<Item = (usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(y, line)| (0..line.len()).map(move |x| (x, y)))
}

fn solve_region(input: &str) -> usize {
    let grid = parse(input);

    render(&grid);

    for point in points(&grid) {
        if get(&point, &grid).is_some_and(|c| c == '@') {
            dbg!(point);
        }
    }

    0
}

pub fn part_one(input: &str) -> Option<usize> {
    let inputs = input.split("\n\n").collect_vec();

    Some(inputs.into_iter().map(solve_region).product())
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(28));
    }

    #[test]
    fn test_part_one_two() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(36));
    }

    #[test]
    fn test_part_one_three() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(48));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
