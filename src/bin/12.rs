advent_of_code::solution!(12, 1);

struct Coord {
    pub x: isize,
    pub y: isize,
}

impl Coord {
    pub fn from(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

trait Grid<T> {
    fn get(&self, coord: &Coord) -> T;
    fn set(&mut self, coord: &Coord, value: T);
    fn parse(input: &str) -> Self;
}

#[derive(Debug, Clone)]
struct RecursiveGrid {
    cells: Vec<char>,
    width: usize,
    height: usize,
}

impl Grid<char> for RecursiveGrid {
    fn parse(input: &str) -> Self {
        let height = input.trim().lines().count();
        let width = input.lines().next().unwrap().trim_end().chars().count();

        let cells = input
            .lines()
            .flat_map(|l| l.chars().collect::<Vec<char>>())
            .collect();

        Self {
            cells,
            width,
            height,
        }
    }

    fn get(&self, coord: &Coord) -> char {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get(index).unwrap()
    }

    fn set(&mut self, coord: &Coord, value: char) {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get_mut(index).expect("invalid value") = value;
    }
}

#[derive(Debug, Clone)]
struct MundaneGrid {
    // true is wall
    cells: Vec<bool>,
    width: usize,
    height: usize,
}

impl Grid<bool> for MundaneGrid {
    fn parse(input: &str) -> Self {
        let height = input.trim().lines().count();
        let width = input.lines().next().unwrap().trim_end().chars().count();

        let cells = input
            .lines()
            .flat_map(|l| l.chars().map(|c| c == '#').collect::<Vec<bool>>())
            .collect();

        Self {
            cells,
            width,
            height,
        }
    }

    fn get(&self, coord: &Coord) -> bool {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get(index).unwrap()
    }

    fn set(&mut self, coord: &Coord, value: bool) {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get_mut(index).expect("invalid value") = value;
    }
}

#[derive(Debug, Clone)]
struct Room {
    label: char,
    recursive: RecursiveGrid,
    mundane: MundaneGrid,
}

impl Room {
    fn parse(input: &str) -> Self {
        let parts: Vec<&str> = input.split("\n\n").collect();
        let label = parts.first().unwrap().chars().nth(6).expect("no label");

        let recursive = RecursiveGrid::parse(parts.get(1).unwrap());
        let mundane = MundaneGrid::parse(parts.get(2).unwrap());

        Self {
            label,
            recursive,
            mundane,
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let rooms: Vec<Room> = input.split("\n\n\n").map(Room::parse).collect();

    dbg!(&rooms);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
