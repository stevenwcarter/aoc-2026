advent_of_code::solution!(7);
use std::fmt;

#[derive(Debug, Clone, Copy, Hash, PartialEq, PartialOrd, Ord, Eq)]
pub struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    pub fn parse(input: &str) -> Self {
        let (x, y) = input.split_once(",").expect("must contain comma");

        let x = str::parse::<i32>(x).expect("invalid number");
        let y = str::parse::<i32>(y).expect("invalid number");

        Self { x, y }
    }

    pub fn midpoint(&self, other: &Self) -> Self {
        let x = (self.x + other.x) / 2;
        let y = (self.y + other.y) / 2;

        Coord { x, y }
    }

    pub fn offset(&self, offset: &Self) -> Self {
        let x = self.x + offset.x;
        let y = self.y + offset.y;

        Coord { x, y }
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

// A is at 10606,13707
// B is +17,-161 from A
// C is -91,+60 from D
// E is at 10379,13888
// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
// D is between E and B

#[derive(Debug)]
enum Instruction<'a> {
    Position(&'a str, Coord),
    Relative(&'a str, &'a str, Coord),
    Between(&'a str, &'a str, &'a str),
}

use Instruction::*;
use hashbrown::HashMap;

impl<'a> Instruction<'a> {
    pub fn parse(input: &'a str) -> Self {
        let (ident, remainder) = input
            .trim_end()
            .split_once(" is ")
            .expect("invalid instruction");

        match &remainder[0..1] {
            // at
            "a" => Position(ident, Coord::parse(&remainder[3..])),
            // between
            "b" => {
                let (a, b) = &remainder[8..].split_once(" and ").expect("invalid between");
                Between(ident, a, b)
            }
            _ => {
                let parts: Vec<&str> = remainder.split(" ").collect();
                let coord = Coord::parse(parts.first().expect("should have coordinate"));
                let relative_base = parts.get(2).expect("missing identifier");

                Relative(ident, relative_base, coord)
            }
        }
    }
}

struct Solver<'a> {
    pub instruction_map: HashMap<&'a str, Instruction<'a>>,
}

fn find_position(
    instruction_map: &HashMap<&str, Instruction>,
    positions: &mut HashMap<&str, Coord>,
    ident: &str,
) -> Option<Coord> {
    if let Some(coord) = positions.get(ident) {
        return Some(*coord);
    }

    let instruction = instruction_map.get(ident).expect("missing instruction");

    match instruction.clone() {
        Between(_, a, b) => {
            let a = find_position(instruction_map, positions, a).expect("did not find coord");
            let b = find_position(instruction_map, positions, b).expect("did not find coord");

            Some(a.midpoint(&b))
        }
        Position(_, position) => Some(*position),
        Relative(_, other, offset) => {
            let a =
                find_position(instruction_map, positions, other).expect("did not find position");

            Some(a.offset(offset))
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let instructions: Vec<Instruction> = input.trim_end().lines().map(Instruction::parse).collect();

    let mut positions: HashMap<&str, Coord> = HashMap::new();

    let instruction_map = instructions.into_iter().fold(HashMap::new(), |mut acc, i| {
        match i {
            Between(a, _, _) => acc.insert(a, i),
            Relative(a, _, _) => acc.insert(a, i),
            Position(a, _) => acc.insert(a, i),
        };

        acc
    });

    let position =
        find_position(&instruction_map, &mut positions, "SHOVEL").expect("could not solve");

    Some(format!("{position}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions: Vec<Instruction> = input.trim_end().lines().map(Instruction::parse).collect();

    let mut positions: HashMap<&str, Coord> = HashMap::new();

    let instruction_map = instructions.into_iter().fold(HashMap::new(), |mut acc, i| {
        match i {
            Between(a, _, _) => acc.insert(a, i),
            Relative(a, _, _) => acc.insert(a, i),
            Position(a, _) => acc.insert(a, i),
        };

        acc
    });

    find_position(&instruction_map, &mut positions, "SHOVEL").expect("could not solve");

    todo!();
    // find_giant_x(positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("10185,13797"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), None);
    }
}

