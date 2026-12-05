advent_of_code::solution!(4);

fn fits_period(barcode: &[u8], period: usize) -> bool {
    let mut instructions = vec![b'?'; period];

    barcode.iter().enumerate().all(|(i, &color)| {
        if color == b'?' {
            return true;
        }
        let slot = &mut instructions[i % period];
        if *slot == b'?' {
            *slot = color;
            true
        } else {
            *slot == color
        }
    })
}

fn solve_instruction(line: &str) -> usize {
    let barcode = line.trim_end().as_bytes();

    (1..=barcode.len())
        .find(|&period| fits_period(barcode, period))
        .expect("input should not be empty")
}

pub fn part_one(input: &str) -> Option<usize> {
    input.lines().map(solve_instruction).sum::<usize>().into()
}

pub fn part_two(input: &str) -> Option<usize> {
    solve_instruction(&input.replace("\n", "")).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wildcard() {
        assert_eq!(solve_instruction("???"), 1);
    }

    #[test]
    fn test_single() {
        assert_eq!(solve_instruction("?r?"), 1);
    }

    #[test]
    fn test_double() {
        assert_eq!(solve_instruction("?rb"), 2);
    }

    #[test]
    fn test_repeating() {
        assert_eq!(solve_instruction("rgbrgbrgbr"), 3);
    }

    #[test]
    fn test_leading_wildcard() {
        assert_eq!(solve_instruction("?rv"), 2);
    }

    #[test]
    fn test_four() {
        assert_eq!(solve_instruction("??bg?v??"), 4);
    }

    #[test]
    fn test_five() {
        assert_eq!(solve_instruction("o??v???y"), 5);
    }

    #[test]
    fn test_single_known() {
        assert_eq!(solve_instruction("??b?????"), 1);
    }

    #[test]
    fn test_wildcard_in_middle() {
        assert_eq!(solve_instruction("r?b"), 3);
    }

    #[test]
    #[ignore]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
