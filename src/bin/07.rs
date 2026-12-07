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
            // relative
            _ => {
                let parts: Vec<&str> = remainder.split(" ").collect();
                let coord = Coord::parse(parts.first().expect("should have coordinate"));
                let relative_base = parts.get(2).expect("missing identifier");

                Relative(ident, relative_base, coord)
            }
        }
    }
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

    match instruction {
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

    solve_for(&instructions, "X").map(|position| format!("{position}"))
}

/// Gauss-Jordan elimination
///
/// - `A is at x,y`          =>  A = (x, y)
/// - `A is dx,dy from B`    =>  A - B = (dx, dy)
/// - `A is between B and C` => 2A - B - C = (0, 0)
///
/// Disclaimer: this is an AI-derived solution, I don't care to build linear algebra solvers
fn solve_for(instructions: &[Instruction], target: &str) -> Option<Coord> {
    const EPS: f64 = 1e-9;

    let mut ids: HashMap<&str, usize> = HashMap::new();
    for instruction in instructions {
        let names = match *instruction {
            Position(a, _) => [a, a, a],
            Relative(a, b, _) => [a, b, b],
            Between(a, b, c) => [a, b, c],
        };
        for name in names {
            let next = ids.len();
            ids.entry(name).or_insert(next);
        }
    }

    let n = ids.len();
    let target = *ids.get(target)?;

    // columns 0..n are coefficients, n is the x right-hand side, n + 1 is y
    let mut rows: Vec<Vec<f64>> = instructions
        .iter()
        .map(|instruction| {
            let mut row = vec![0.0; n + 2];
            match *instruction {
                Position(a, at) => {
                    row[ids[a]] += 1.0;
                    row[n] = at.x as f64;
                    row[n + 1] = at.y as f64;
                }
                Relative(a, b, offset) => {
                    row[ids[a]] += 1.0;
                    row[ids[b]] -= 1.0;
                    row[n] = offset.x as f64;
                    row[n + 1] = offset.y as f64;
                }
                Between(a, b, c) => {
                    row[ids[a]] += 2.0;
                    row[ids[b]] -= 1.0;
                    row[ids[c]] -= 1.0;
                }
            }
            row
        })
        .collect();

    let mut rank = 0;
    let mut target_row = None;
    for col in 0..n {
        let Some(pivot) = (rank..rows.len())
            .filter(|&r| rows[r][col].abs() > EPS)
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()))
        else {
            continue;
        };
        rows.swap(rank, pivot);

        let scale = rows[rank][col];
        rows[rank].iter_mut().for_each(|v| *v /= scale);

        let pivot_row = std::mem::take(&mut rows[rank]);
        for (r, row) in rows.iter_mut().enumerate() {
            let factor = if r == rank { 0.0 } else { row[col] };
            if factor.abs() > EPS {
                row.iter_mut()
                    .zip(&pivot_row)
                    .for_each(|(v, p)| *v -= factor * p);
                row[col] = 0.0;
            }
        }
        rows[rank] = pivot_row;

        if col == target {
            target_row = Some(rank);
        }
        rank += 1;
    }

    let row = &rows[target_row?];

    Some(Coord {
        x: row[n].round() as i32,
        y: row[n + 1].round() as i32,
    })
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
