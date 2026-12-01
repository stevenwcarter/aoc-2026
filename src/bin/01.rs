use hashbrown::HashMap;

advent_of_code::solution!(1);

fn parse_counts(input: &str) -> HashMap<u32, u32> {
    input
        .lines()
        .map(|l| str::parse::<u32>(l).expect("expected a number"))
        .fold(HashMap::new(), |mut acc, n| {
            *acc.entry(n).or_insert(0) += 1;
            acc
        })
}
fn ordered_by_counts(input: &str) -> Vec<u32> {
    let counts = parse_counts(input);

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    sorted.into_iter().map(|(&k, _v)| k).collect()
}

pub fn part_one(input: &str) -> Option<u32> {
    ordered_by_counts(input)
        .iter()
        .rev()
        .take(3)
        .product::<u32>()
        .into()
}

pub fn part_two(input: &str) -> Option<u32> {
    ordered_by_counts(input)
        .iter()
        .take(3)
        .product::<u32>()
        .into()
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
