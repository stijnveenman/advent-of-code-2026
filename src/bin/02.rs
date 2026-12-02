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

pub fn part_one(input: &str) -> Option<usize> {
    let mut index = 1;
    let mut distance = 0;

    for c in input.trim().chars() {
        let mut next_index = index_of(c);

        if next_index <= index {
            next_index += 6;
        }

        distance += next_index - index;
        index = next_index % 6;
    }

    Some(distance)
}

pub fn part_two(_input: &str) -> Option<usize> {
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
