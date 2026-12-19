use hashbrown::HashMap;
use pathfinding::prelude::dijkstra_all;

advent_of_code::solution!(12, 1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coord {
    pub x: isize,
    pub y: isize,
}

impl Coord {
    pub fn from(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    fn neighbours(&self) -> [Coord; 4] {
        [
            Coord::from(self.x, self.y - 1),
            Coord::from(self.x + 1, self.y),
            Coord::from(self.x, self.y + 1),
            Coord::from(self.x - 1, self.y),
        ]
    }
}

trait Grid<T> {
    fn get(&self, coord: &Coord) -> T;
    fn parse(input: &str) -> Self;
}

#[derive(Debug, Clone)]
struct RecursiveGrid {
    pub cells: Vec<char>,
    pub width: usize,
}

impl Grid<char> for RecursiveGrid {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().unwrap().trim_end().chars().count();

        let cells = input
            .lines()
            .flat_map(|l| l.chars().collect::<Vec<char>>())
            .collect();

        Self { cells, width }
    }

    fn get(&self, coord: &Coord) -> char {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get(index).unwrap()
    }
}

#[derive(Debug, Clone)]
struct MundaneGrid {
    // true is wall
    pub cells: Vec<bool>,
    pub width: usize,
}

impl Grid<bool> for MundaneGrid {
    fn parse(input: &str) -> Self {
        let width = input.lines().next().unwrap().trim_end().chars().count();

        let cells = input
            .lines()
            .flat_map(|l| l.chars().map(|c| c == '#').collect::<Vec<bool>>())
            .collect();

        Self { cells, width }
    }

    fn get(&self, coord: &Coord) -> bool {
        let index = ((coord.y * self.width as isize) + coord.x) as usize;
        *self.cells.get(index).unwrap()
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

struct RoomMapper {
    map: HashMap<char, Room>,
    cell_width: usize,
    recursion: u8,
}

impl RoomMapper {
    fn parse(input: &str, recursion: u8) -> Self {
        let rooms: Vec<Room> = input.split("\n\n\n").map(Room::parse).collect();

        let map: HashMap<char, Room> = rooms.into_iter().fold(HashMap::new(), |mut acc, r| {
            acc.insert(r.label, r);
            acc
        });

        let cell_width = map.get(&'T').unwrap().mundane.width;

        Self {
            map,
            cell_width,
            recursion,
        }
    }

    /// Fewest steps from the leftmost to the rightmost column.
    ///
    /// Works bottom-up: every room is first reduced to its doorways and the distances between
    /// them, then each expansion level is solved once per room type by searching a grid of the
    /// already-reduced blocks one level down.
    fn shortest_path(&self) -> Option<usize> {
        let mut blocks: HashMap<char, Block> = self
            .map
            .iter()
            .map(|(label, room)| (*label, Block::mundane(&room.mundane)))
            .collect();
        let mut size = self.cell_width;

        for _ in 0..=self.recursion {
            blocks = self
                .map
                .iter()
                .map(|(label, room)| (*label, Block::compose(&room.recursive, &blocks, size)))
                .collect();
            size *= self.cell_width;
        }

        let root = &blocks[&'T'];
        root.ports
            .iter()
            .enumerate()
            .filter(|(_, (side, _))| *side == Side::West)
            .flat_map(|(i, _)| root.links[i].iter())
            .filter(|(j, _)| root.ports[*j].0 == Side::East)
            .map(|(_, steps)| *steps)
            .min()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Side::North => Side::South,
            Side::East => Side::West,
            Side::South => Side::North,
            Side::West => Side::East,
        }
    }
}

/// A doorway on the edge of a block: which side it is on and how far along that side
type Port = (Side, usize);

/// A fully expanded room boiled down to the doorways on its outer edge and the fewest steps
/// between them. Doorways that lead to no other doorway are dropped, since a route entering
/// through one could only come straight back out.
#[derive(Debug, Clone, Default)]
struct Block {
    ports: Vec<Port>,
    index: HashMap<Port, usize>,
    /// for each port, the other ports reachable from it as (port index, steps)
    links: Vec<Vec<(usize, usize)>>,
}

impl Block {
    fn new(candidates: Vec<Port>, links: Vec<Vec<(usize, usize)>>) -> Self {
        let mut remap = vec![None; candidates.len()];
        let mut ports = Vec::new();
        for (i, port) in candidates.iter().enumerate() {
            if !links[i].is_empty() {
                remap[i] = Some(ports.len());
                ports.push(*port);
            }
        }

        let index = ports.iter().enumerate().map(|(i, p)| (*p, i)).collect();
        let links = links
            .into_iter()
            .filter(|l| !l.is_empty())
            .map(|l| {
                l.into_iter()
                    .filter_map(|(j, steps)| remap[j].map(|j| (j, steps)))
                    .collect()
            })
            .collect();

        Self {
            ports,
            index,
            links,
        }
    }

    /// A single room in mundane mode
    fn mundane(grid: &MundaneGrid) -> Self {
        let n = grid.width as isize;
        let last = n - 1;
        let open = |c: &Coord| c.x >= 0 && c.y >= 0 && c.x < n && c.y < n && !grid.get(c);

        let mut candidates = Vec::new();
        let mut cells = Vec::new();
        for i in 0..n {
            for (side, cell) in [
                (Side::North, Coord::from(i, 0)),
                (Side::East, Coord::from(last, i)),
                (Side::South, Coord::from(i, last)),
                (Side::West, Coord::from(0, i)),
            ] {
                if open(&cell) {
                    candidates.push((side, i as usize));
                    cells.push(cell);
                }
            }
        }

        let links = cells
            .iter()
            .enumerate()
            .map(|(i, start)| {
                let reached = dijkstra_all(start, |c| {
                    c.neighbours()
                        .into_iter()
                        .filter(|c| open(c))
                        .map(|c| (c, 1))
                });
                cells
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .filter_map(|(j, cell)| {
                        if cell == start {
                            Some((j, 0))
                        } else {
                            reached.get(cell).map(|(_, steps)| (j, *steps))
                        }
                    })
                    .collect()
            })
            .collect();

        Self::new(candidates, links)
    }

    /// A room deployed in recursive mode, built from the blocks one level down.
    ///
    /// `children` holds the block for every room type at the level below and `child_size` is
    /// the side length of one of those blocks in final map cells.
    fn compose(grid: &RecursiveGrid, children: &HashMap<char, Block>, child_size: usize) -> Self {
        let n = grid.width;
        let child = |x: usize, y: usize| &children[&grid.get(&Coord::from(x as isize, y as isize))];

        // a node is one doorway of one child block: (child x, child y, port index)
        type Node = (usize, usize, usize);
        let successors = |&(x, y, p): &Node| -> Vec<(Node, usize)> {
            let block = child(x, y);
            let mut next: Vec<(Node, usize)> = block.links[p]
                .iter()
                .map(|&(q, steps)| ((x, y, q), steps))
                .collect();

            // step through the doorway into the matching doorway of the adjacent child
            let (side, offset) = block.ports[p];
            let neighbour = match side {
                Side::North => y.checked_sub(1).map(|y| (x, y)),
                Side::East => (x + 1 < n).then_some((x + 1, y)),
                Side::South => (y + 1 < n).then_some((x, y + 1)),
                Side::West => x.checked_sub(1).map(|x| (x, y)),
            };
            if let Some((nx, ny)) = neighbour
                && let Some(&q) = child(nx, ny).index.get(&(side.opposite(), offset))
            {
                next.push(((nx, ny, q), 1));
            }
            next
        };

        let mut candidates = Vec::new();
        let mut nodes: Vec<Node> = Vec::new();
        for i in 0..n {
            for (side, x, y) in [
                (Side::North, i, 0),
                (Side::East, n - 1, i),
                (Side::South, i, n - 1),
                (Side::West, 0, i),
            ] {
                let block = child(x, y);
                for (p, (port_side, offset)) in block.ports.iter().enumerate() {
                    if *port_side == side {
                        candidates.push((side, i * child_size + offset));
                        nodes.push((x, y, p));
                    }
                }
            }
        }

        let links = nodes
            .iter()
            .enumerate()
            .map(|(i, start)| {
                let reached = dijkstra_all(start, successors);
                nodes
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .filter_map(|(j, node)| reached.get(node).map(|(_, steps)| (j, *steps)))
                    .collect()
            })
            .collect();

        Self::new(candidates, links)
    }
}

// SOLVERS

pub fn part_one(input: &str) -> Option<usize> {
    RoomMapper::parse(input, 8).shortest_path()
}

// TESTS

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19_472_200));
    }

    #[test]
    fn test_shortest_path_no_expansion() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let mapper = RoomMapper::parse(&input, 0);
        assert_eq!(mapper.shortest_path(), Some(40));
    }
}
