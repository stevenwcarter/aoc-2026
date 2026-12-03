use hashbrown::HashSet;

advent_of_code::solution!(3);

fn count_squares(grid: &HashSet<(usize, usize)>) -> usize {
    grid.iter().fold(0usize, |acc, &(x, y)| {
        //find possible larger squares so we don't double count
        acc + grid
            .iter()
            .filter(|&(ox, oy)| y == *oy && *ox > x)
            .filter(|(ox, _)| {
                let size = ox - x;
                grid.contains(&(x, y + size)) && grid.contains(&(x + size, y + size))
            })
            .count()
    })
}
fn count_squares_2(grid: &HashSet<(usize, usize)>) -> usize {
    let straight_count = count_squares(grid);
    straight_count
        + grid.iter().fold(0usize, |acc, &(x, y)| {
            // only address the "top right" corner, then iterate over where the other
            // corners would have to be
            acc + grid
                .iter()
                .filter(|&(ox, oy)| *oy > y && *ox > x)
                .filter(|(ox, oy)| {
                    let x_size = ox - x;
                    let y_size = oy - y;
                    let lower_left = (x + y_size, y + x_size);
                    let lower_right = (lower_left.0 + x_size, lower_left.1 + y_size);
                    grid.contains(&lower_left) && grid.contains(&lower_right)
                })
                .count()
        })
}

fn parse_grid(input: &str) -> HashSet<(usize, usize)> {
    let mut grid: HashSet<(usize, usize)> = HashSet::new();
    input.lines().enumerate().for_each(|(y, l)| {
        l.trim().bytes().enumerate().for_each(|(x, c)| {
            if c == b'#' {
                grid.insert((x, y));
            }
        });
    });

    grid
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = parse_grid(input);
    count_squares(&grid).into()
}

pub fn part_two(input: &str) -> Option<usize> {
    let grid = parse_grid(input);
    count_squares_2(&grid).into()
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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(196));
    }
}
