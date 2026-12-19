use std::str::Lines;

use atoi_simd::parse_pos;

advent_of_code::solution!(8);

pub struct PasswordDefinition {
    pub input: Vec<char>,
    pub password_start: usize,
    pub length: usize,
}

fn get_value<'a>(iter: &'a mut Lines<'_>) -> &'a str {
    let next = unsafe { iter.next().unwrap_unchecked() };
    let position = unsafe { memchr::memchr(b':', next.as_bytes()).unwrap_unchecked() };
    &next[position + 2..]
}

fn find_step(offset: usize) -> (usize, usize) {
    let n = ((8 * offset + 1).isqrt() - 1) / 2;
    let k = offset - n * (n + 1) / 2;
    (n, k)
}

impl PasswordDefinition {
    pub fn parse(input: &str) -> Self {
        let mut iter = input.trim_end().lines();
        let seed = get_value(&mut iter).chars().collect();
        let password_start =
            parse_pos::<usize, false>(get_value(&mut iter).as_bytes()).expect("could not parse");
        let length =
            parse_pos::<usize, false>(get_value(&mut iter).as_bytes()).expect("could not parse");

        Self {
            input: seed,
            password_start,
            length,
        }
    }

    // generated:  abcdeacdedccaed
    // from step:  000001223334444
    pub fn get_index(&self, mut index: usize) -> char {
        let len = self.input.len();
        while index >= len {
            // find offset from seed
            let offset = index - len;
            // find step and offset
            let (n, k) = find_step(offset);
            // 0-based index, wrote in reverse, so index is `2n - k`
            index = 2 * n - k;
        }
        self.input[index]
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let generator = PasswordDefinition::parse(input);

    let start = generator.password_start - 1;
    (start..start + generator.length)
        .map(|i| generator.get_index(i))
        .collect::<String>()
        .into()
}

pub fn part_two(input: &str) -> Option<String> {
    let mut generator = PasswordDefinition::parse(input);
    generator.password_start += 100_000_000_000_000;

    // problem start is 1-based; get_index is 0-based.
    let start = generator.password_start - 1;
    (start..start + generator.length)
        .map(|i| generator.get_index(i))
        .collect::<String>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_index() {
        let input = "0123456789".chars().collect();
        let generator = PasswordDefinition {
            input,
            password_start: 60,
            length: 8,
        };

        let start = generator.password_start - 1;
        let end = start + generator.length;
        let password: String = (start..end).map(|i| generator.get_index(i)).collect();
        assert_eq!(password, "34120983");
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("dceacbed"));
    }

    #[test]
    fn test_part_one_contrived() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result.as_deref(), Some("34120983"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("edebcaac"));
    }
}
