use hashbrown::HashSet;
advent_of_code::solution!(5);

const SCREEN_MAX: u64 = 9999;

fn to_octal(mut n: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        result += (n & 7) * place;
        place *= 10;
        n >>= 3;
    }

    result
}

fn replace_digit(mut n: u64, a: u64, b: u64) -> u64 {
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
            let a = str::parse::<u8>(a).expect("should be a number");
            let b = str::parse::<u8>(b).expect("should be a number");
            Self::Replace(a, b)
        } else {
            match &inner[0..1] {
                "*" => Self::Multiply(str::parse::<u8>(&inner[1..]).unwrap()),
                "/" => Self::Divide(str::parse::<u8>(&inner[1..]).unwrap()),
                _ => Self::Digit(str::parse::<u8>(inner).unwrap()),
            }
        }
    }

    pub fn apply(&self, value: u64, max: u64) -> u64 {
        let next = match *self {
            Instruction::Octal => to_octal(value),
            Instruction::Backspace => value / 10,
            Instruction::Digit(d) => {
                let mut shift = 10;
                while shift <= d as u64 {
                    shift *= 10;
                }
                value * shift + d as u64
            }
            Instruction::Multiply(d) => value * d as u64,
            Instruction::Replace(a, b) => replace_digit(value, a as u64, b as u64),
            Instruction::Divide(d) => value / d as u64,
        };

        if next > max { value } else { next }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input.split_whitespace().map(Instruction::parse).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let instructions = parse(input);

    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier = vec![0u64];
    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for &value in &frontier {
            for instruction in &instructions {
                let next = instruction.apply(value, u64::MAX);
                if seen.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions = parse(input);

    let mut seen = vec![false; SCREEN_MAX as usize + 1];
    let mut stack = vec![0u64];
    seen[0] = true;
    while let Some(value) = stack.pop() {
        for instruction in &instructions {
            let next = instruction.apply(value, SCREEN_MAX);
            if !seen[next as usize] {
                seen[next as usize] = true;
                stack.push(next);
            }
        }
    }

    Some(
        seen.iter()
            .enumerate()
            .filter(|&(_, &reached)| reached)
            .map(|(value, _)| value as u64)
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
