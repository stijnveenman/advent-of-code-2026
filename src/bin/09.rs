use itertools::Itertools;

advent_of_code::solution!(9);

fn render(grid: &Vec<Vec<char>>) {
    for line in grid {
        println!("{}", line.iter().join(""));
    }
}

fn print_cost(grid: &Vec<Vec<char>>) -> usize {
    0
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = parse(input);
    render(&grid);

    None
}

pub fn part_two(input: &str) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_onelarge() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_print_time() {
        let grid = parse(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        let result = print_cost(&grid);
        assert_eq!(result, 50104);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
