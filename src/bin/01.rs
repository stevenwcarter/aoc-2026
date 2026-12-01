use hashbrown::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    let mut counts: HashMap<u32, u32> = input
        .lines()
        .map(|l| str::parse::<u32>(l).expect("expected a number"))
        .fold(HashMap::new(), |mut acc, n| {
            *acc.entry(n).or_insert(0) += 1;
            acc
        });

    let result = (0..3).fold(1u32, |mut acc, _| {
        let max_key = counts
            .iter()
            .max_by_key(|entry| entry.1)
            .map(|(k, _v)| k)
            .copied()
            .expect("should find a max key");
        acc *= max_key;
        counts.remove(&max_key);
        acc
    });

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut counts: HashMap<u32, u32> = input
        .lines()
        .map(|l| str::parse::<u32>(l).expect("expected a number"))
        .fold(HashMap::new(), |mut acc, n| {
            *acc.entry(n).or_insert(0) += 1;
            acc
        });

    let result = (0..3).fold(1u32, |mut acc, _| {
        let max_key = counts
            .iter()
            .min_by_key(|entry| entry.1)
            .map(|(k, _v)| k)
            .copied()
            .expect("should find a max key");
        acc *= max_key;
        counts.remove(&max_key);
        acc
    });

    Some(result)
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
        assert_eq!(result, Some(193050));
    }
}
