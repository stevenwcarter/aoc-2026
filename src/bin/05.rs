use atoi_simd::parse_pos;
use hashbrown::HashSet;
advent_of_code::solution!(5);

const SCREEN_MAX: usize = 9999;

fn to_octal(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        result += (n & 7) * place;
        place *= 10;
        n >>= 3;
    }

    result
}

fn replace_digit(mut n: usize, a: usize, b: usize) -> usize {
    if n == 0 {
        return if a == 0 { b } else { 0 };
    }

    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let digit = n % 10;
        result += if digit == a { b } else { digit } * place;
        place *= 10;
        n /= 10;
    }

    result
}

pub enum Instruction {
    Octal,
    Backspace,
    Digit(u8),
    Multiply(u8),
    Replace(u8, u8),
    Divide(u8),
}

impl Instruction {
    pub fn parse(input: &str) -> Self {
        let len = input.len();
        let inner = &input[1..len - 1];
        if inner.eq("oct") {
            Self::Octal
        } else if inner.eq("bksp") {
            Self::Backspace
        } else if let Some((a, b)) = inner.split_once("->") {
            let a = parse_pos::<u8, false>(a.as_bytes()).expect("should be a number");
            let b = parse_pos::<u8, false>(b.as_bytes()).expect("should be a number");
            Self::Replace(a, b)
        } else {
            match &inner[0..1] {
                "*" => Self::Multiply(parse_pos::<u8, false>(&inner[1..].as_bytes()).unwrap()),
                "/" => Self::Divide(parse_pos::<u8, false>(&inner[1..].as_bytes()).unwrap()),
                _ => Self::Digit(parse_pos::<u8, false>(inner.as_bytes()).unwrap()),
            }
        }
    }

    pub fn apply(&self, value: usize, max: usize) -> usize {
        let next = match *self {
            Instruction::Octal => to_octal(value),
            Instruction::Backspace => value / 10,
            Instruction::Digit(d) => {
                let mut shift = 10;
                while shift <= d as usize {
                    shift *= 10;
                }
                value * shift + d as usize
            }
            Instruction::Multiply(d) => value * d as usize,
            Instruction::Replace(a, b) => replace_digit(value, a as usize, b as usize),
            Instruction::Divide(d) => value / d as usize,
        };

        if next > max { value } else { next }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input.split_whitespace().map(Instruction::parse).collect()
}

pub fn part_one(input: &str) -> Option<usize> {
    let instructions = parse(input);

    let mut seen: HashSet<usize> = HashSet::from([0]);
    let mut frontier = vec![0usize];
    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for &value in &frontier {
            for instruction in &instructions {
                let next = instruction.apply(value, usize::MAX);
                if seen.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<usize> {
    let instructions = parse(input);

    let mut seen = vec![false; SCREEN_MAX as usize + 1];
    let mut stack = vec![0usize];
    seen[0] = true;
    while let Some(value) = stack.pop() {
        for instruction in &instructions {
            let next = instruction.apply(value as usize, SCREEN_MAX);
            if !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        }
    }

    Some(
        seen.iter()
            .enumerate()
            .filter(|&(_, &reached)| reached)
            .map(|(value, _)| value)
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply() {
        assert_eq!(Instruction::Digit(3).apply(0, SCREEN_MAX), 3);
        assert_eq!(Instruction::Digit(3).apply(3, SCREEN_MAX), 33);
        assert_eq!(Instruction::Multiply(11).apply(123, SCREEN_MAX), 1353);
        assert_eq!(Instruction::Divide(7).apply(118, SCREEN_MAX), 16);
        assert_eq!(Instruction::Replace(1, 8).apply(101, SCREEN_MAX), 808);
        assert_eq!(Instruction::Replace(0, 8).apply(0, SCREEN_MAX), 8);
        assert_eq!(Instruction::Octal.apply(123, SCREEN_MAX), 173);
        assert_eq!(Instruction::Octal.apply(173, SCREEN_MAX), 255);
        assert_eq!(Instruction::Backspace.apply(26, SCREEN_MAX), 2);
        assert_eq!(Instruction::Backspace.apply(2, SCREEN_MAX), 0);
        assert_eq!(Instruction::Multiply(2).apply(4096, SCREEN_MAX), 8192);
        assert_eq!(Instruction::Multiply(2).apply(8192, SCREEN_MAX), 8192);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
