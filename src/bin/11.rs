advent_of_code::solution!(11);

// acc = acc + 48 if acc < 460
// acc = 1538 - acc
// acc = 2109 - acc if acc > 1055
// acc = acc + 513
// acc = acc + -8 if acc > 1554
// acc = 3937 - acc
// acc = 4773 - acc if acc > 2385
// acc = acc + 1 if acc > 2380
// acc = 4765 - acc if acc < 2382
// acc = acc + -1 if acc < 2384
// acc = 4769 - acc if acc < 2385
// acc = acc + -359

#[derive(Debug, Copy, Clone)]
enum Operation {
    Plus,
    Minus,
}

#[derive(Debug, Copy, Clone)]
enum Value {
    Acc,
    Number(isize),
}

impl Value {
    fn parse(input: &str) -> Self {
        if input.contains("acc") {
            Self::Acc
        } else {
            Self::Number(str::parse::<isize>(input.trim()).expect("not a number"))
        }
    }

    fn value(&self, acc: isize) -> isize {
        match self {
            Value::Acc => acc,
            Value::Number(value) => *value,
        }
    }
}

// Restructured to always be lhs greater than rhs
#[derive(Debug, Copy, Clone)]
struct Conditional {
    lhs: Value,
    rhs: Value,
}

impl Conditional {
    fn parse(input: &str) -> Self {
        let reverse = input.contains("<");
        let input = input.replace(" < ", " ").replace(" > ", " ");
        let (left, right) = input.split_once(" ").expect("invalid conditional");

        let lhs = if reverse {
            Value::parse(right)
        } else {
            Value::parse(left)
        };
        let rhs = if reverse {
            Value::parse(left)
        } else {
            Value::parse(right)
        };

        Self { lhs, rhs }
    }
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
    lhs: Value,
    rhs: Value,
    operation: Operation,
    conditional: Option<Conditional>,
}

impl Instruction {
    fn parse(input: &str) -> Self {
        let input = input.trim_start_matches("acc = ");
        let operation = if input.contains(" + ") {
            Operation::Plus
        } else {
            Operation::Minus
        };

        let conditional = if input.contains(" if ") {
            let (_, conditional) = input.split_once(" if ").unwrap();
            Some(Conditional::parse(conditional))
        } else {
            None
        };

        let input = input.split(" if ").next().unwrap();

        let input = input.trim().replace(" + ", " ").replace(" - ", " ");

        let (lhs, rhs) = input.split_once(" ").expect("invalid operation");

        let lhs = Value::parse(lhs);
        let rhs = Value::parse(rhs);

        Self {
            operation,
            lhs,
            rhs,
            conditional,
        }
    }

    fn apply(&self, acc: isize) -> isize {
        if let Some(conditional) = self.conditional {
            if conditional.lhs.value(acc) <= conditional.rhs.value(acc) {
                return acc;
            }
        }

        match self.operation {
            Operation::Plus => self.lhs.value(acc) + self.rhs.value(acc),
            Operation::Minus => self.lhs.value(acc) - self.rhs.value(acc),
        }
    }
}

pub fn part_one(input: &str) -> Option<isize> {
    let instructions: Vec<Instruction> = input.lines().map(Instruction::parse).collect();

    instructions
        .iter()
        .fold(2026isize, |acc, instruction| instruction.apply(acc))
        .into()
}

/// not quite infinity, but close enough while preventing overflows
const INF: i128 = 1 << 100;

/// Ranges, each of which is currently
/// reached by `count` starting values.
#[derive(Debug, Copy, Clone)]
struct Range {
    lo: i128,
    hi: i128,
    count: i128,
}

impl Instruction {
    /// Splits `range` into the part the instruction applies to and the part
    /// it leaves alone.
    fn split(&self, range: Range) -> (Option<Range>, Option<Range>) {
        let clamp = |lo: i128, hi: i128| (lo <= hi).then_some(Range { lo, hi, ..range });

        match self.conditional {
            None => (Some(range), None),
            // acc > y
            Some(Conditional {
                lhs: Value::Acc,
                rhs: Value::Number(y),
            }) => {
                let y = y as i128;
                (
                    clamp(range.lo.max(y + 1), range.hi),
                    clamp(range.lo, range.hi.min(y)),
                )
            }
            // acc < y
            Some(Conditional {
                lhs: Value::Number(y),
                rhs: Value::Acc,
            }) => {
                let y = y as i128;
                (
                    clamp(range.lo, range.hi.min(y - 1)),
                    clamp(range.lo.max(y), range.hi),
                )
            }
            Some(other) => panic!("unsupported conditional: {other:?}"),
        }
    }

    /// Applies the instruction's operation to a whole range, ignoring the conditional.
    fn transform(&self, range: Range) -> Range {
        match (self.operation, self.lhs, self.rhs) {
            // acc + x shifts the range
            (Operation::Plus, Value::Acc, Value::Number(x))
            | (Operation::Plus, Value::Number(x), Value::Acc) => Range {
                lo: range.lo + x as i128,
                hi: range.hi + x as i128,
                ..range
            },
            // x - acc mirrors the range
            (Operation::Minus, Value::Number(x), Value::Acc) => Range {
                lo: x as i128 - range.hi,
                hi: x as i128 - range.lo,
                ..range
            },
            other => panic!("unsupported operation: {other:?}"),
        }
    }
}

/// Collapses possibly-overlapping ranges into sorted, disjoint ranges,
/// summing the counts wherever they overlap.
fn normalize(pieces: &[Range]) -> Vec<Range> {
    let mut deltas: std::collections::BTreeMap<i128, i128> = std::collections::BTreeMap::new();
    for piece in pieces {
        *deltas.entry(piece.lo).or_default() += piece.count;
        *deltas.entry(piece.hi + 1).or_default() -= piece.count;
    }

    let mut ranges = Vec::new();
    let mut count = 0;
    let mut start = 0;
    for (position, delta) in deltas {
        if delta == 0 {
            continue;
        }
        if count != 0 {
            ranges.push(Range {
                lo: start,
                hi: position - 1,
                count,
            });
        }
        count += delta;
        start = position;
    }

    ranges
}

pub fn part_two(input: &str) -> Option<isize> {
    let instructions: Vec<Instruction> = input.lines().map(Instruction::parse).collect();

    let mut ranges = vec![Range {
        lo: -INF,
        hi: INF,
        count: 1,
    }];

    for instruction in &instructions {
        let mut pieces = Vec::with_capacity(ranges.len() * 2);
        ranges.iter().for_each(|&range| {
            let (applies, unchanged) = instruction.split(range);
            pieces.extend(applies.map(|range| instruction.transform(range)));
            pieces.extend(unchanged);
        });
        ranges = normalize(&pieces);
    }

    let count = ranges
        .iter()
        .find(|range| range.lo <= 2026 && 2026 <= range.hi)
        .map_or(0, |range| range.count);

    isize::try_from(count).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
