advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<usize> {
    let mut counts = [0usize; 1000];
    let mut maxis = [0, 0, 0];

    input.lines().for_each(|l| {
        let num = l.parse::<usize>().unwrap();

        counts[num] += 1;

        if counts[num] > counts[maxis[0]] && !maxis.contains(&num) {
            maxis[0] = num;
        }

        if maxis[0] != num {
            return;
        }

        if counts[maxis[0]] > counts[maxis[1]] {
            maxis.swap(0, 1);
        }

        if counts[maxis[1]] > counts[maxis[2]] {
            maxis.swap(1, 2);
        }
    });

    Some(maxis.iter().product())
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
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
