use rayon::prelude::*;

advent_of_code::solution!(3);

struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    points: Vec<(usize, usize)>,
}

impl Grid {
    pub fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(|l| l.trim().as_bytes()).collect();
        let height = lines.len();
        let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);

        let mut cells = vec![false; width * height];
        let mut points = Vec::new();
        for (y, l) in lines.iter().enumerate() {
            for (x, &c) in l.iter().enumerate() {
                if c == b'#' {
                    cells[y * width + x] = true;
                    points.push((x, y));
                }
            }
        }

        Self {
            width,
            height,
            cells,
            points,
        }
    }

    #[inline]
    fn contains(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.cells[y * self.width + x]
    }
    pub fn count_squares(&self) -> usize {
        self.points
            .iter()
            .enumerate()
            .fold(0usize, |acc, (i, &(x, y))| {
                acc + self.points[i + 1..]
                    .iter()
                    .take_while(|&&(_, oy)| oy == y)
                    .filter(|&&(ox, _)| {
                        let size = ox - x;
                        self.contains(x, y + size) && self.contains(x + size, y + size)
                    })
                    .count()
            })
    }
    pub fn count_rotated_squares(&self) -> usize {
        self.points
            .par_iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let last_row = y + x;
                self.points[i + 1..]
                    .iter()
                    .take_while(|&&(_, oy)| oy <= last_row)
                    .filter(|&&(ox, _)| ox > x)
                    .filter(|&&(ox, oy)| {
                        let dx = ox - x;
                        let dy = oy - y;
                        self.contains(x - dy, y + dx) && self.contains(ox - dy, oy + dx)
                    })
                    .count()
            })
            .sum::<usize>()
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    Grid::parse(input).count_squares().into()
}

pub fn part_two(input: &str) -> Option<usize> {
    Grid::parse(input).count_rotated_squares().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_large_multi_square() {
        let input = r#"#####
#####
#####
#####
#####"#;
        assert_eq!(part_one(input), Some(30));
    }
    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_examples() {
        // (example file part, expected squares), in the order the puzzle lists them
        let cases = [
            (3, 1),
            (4, 1),
            (5, 1),
            (6, 1),
            (7, 2),
            (8, 2),
            (9, 2),
            (10, 2),
            (11, 5),
        ];
        for (part, expected) in cases {
            let input = advent_of_code::template::read_file_part("examples", DAY, part);
            assert_eq!(part_one(&input), Some(expected), "03-{part}.txt:\n{input}");
        }
    }

    #[test]
    fn test_part_two_rotated_examples() {
        let cases = [(3, 1), (12, 1), (13, 1), (14, 1), (15, 6), (16, 6), (6, 5)];
        for (part, expected) in cases {
            let input = advent_of_code::template::read_file_part("examples", DAY, part);
            assert_eq!(part_two(&input), Some(expected), "03-{part}.txt:\n{input}");
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(196));
    }
}
