advent_of_code::solution!(2);

const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn solve_distance<W: AsRef<str>>(input: W) -> Option<usize> {
    let mut pos = 0; // start red
    let len = SEQUENCE.len();

    input
        .as_ref()
        .trim()
        .chars()
        .fold(0usize, |acc, c| {
            let position = SEQUENCE
                .iter()
                .position(|&l| l == c)
                .expect("Should be found in sequence");

            let interval = if position == pos {
                len
            } else {
                (position + len - pos) % len
            };

            pos = position;
            acc + interval
        })
        .into()
}

pub fn part_one(input: &str) -> Option<usize> {
    solve_distance(input)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_key(|&c| {
        if c == 'r' {
            0
        } else if let Some(idx) = SEQUENCE.iter().position(|&s| s == c) {
            SEQUENCE.len() - idx
        } else {
            usize::MAX
        }
    });

    let sorted: String = chars.iter().collect();

    solve_distance(sorted)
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
        assert_eq!(part_two("rybryb"), Some(32)); // rrbbyy
        assert_eq!(part_two("vrvbvg"), Some(33)); // rvvvbg
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
