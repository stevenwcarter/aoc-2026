use std::collections::VecDeque;

use pathfinding::kuhn_munkres::kuhn_munkres_min;
use pathfinding::matrix::Matrix;
use pathfinding::prelude::astar;

advent_of_code::solution!(10);

const UNREACHABLE: i64 = i64::MAX;

fn distances(grid: &[&[u8]], start: (usize, usize)) -> Vec<Vec<Option<i64>>> {
    let mut dist = vec![vec![None; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some(((r, c), d)) = queue.pop_front() {
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) else {
                continue;
            };
            let open = grid
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|&t| t != b'#');
            if open && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back(((nr, nc), d + 1));
            }
        }
    }
    dist
}

fn min_instructions(region: &str) -> Option<i64> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let find = |tile: u8| -> Vec<(usize, usize)> {
        grid.iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter(move |&(_, &t)| t == tile)
                    .map(move |(c, _)| (r, c))
            })
            .collect()
    };
    let (robots, shelters) = (find(b'@'), find(b'S'));

    let costs = Matrix::from_rows(robots.iter().map(|&robot| {
        let dist = distances(&grid, robot);
        shelters
            .iter()
            .map(|&(r, c)| dist[r][c].unwrap_or(UNREACHABLE))
            .collect::<Vec<_>>()
    }))
    .ok()?;
    let (total, _) = kuhn_munkres_min(&costs);
    (total < UNREACHABLE).then_some(total)
}

pub fn part_one(input: &str) -> Option<usize> {
    input
        .split("\n\n")
        .filter(|region| !region.trim().is_empty())
        .map(|region| min_instructions(region).map(|n| n as usize))
        .product()
}

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// One robot's area, with its tiles renumbered `0..len`.
struct Area {
    /// `next[tile][dir]`: where a robot on `tile` ends up after a broadcast of `dir`.
    next: Vec<[u16; 4]>,
    prev: Vec<[Vec<u16>; 4]>,
    start: u16,
    shelter: u16,
}

impl Area {
    fn new(grid: &[&[u8]], robot: (usize, usize)) -> Option<Self> {
        let open = |r: usize, c: usize| {
            grid.get(r)
                .and_then(|row| row.get(c))
                .is_some_and(|&t| t != b'#')
        };
        let step = |(r, c): (usize, usize), (dr, dc): (isize, isize)| {
            let (nr, nc) = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
            open(nr, nc).then_some((nr, nc))
        };

        // Flood fill to number the tiles this robot can reach.
        let mut ids = std::collections::HashMap::from([(robot, 0u16)]);
        let mut tiles = vec![robot];
        let mut i = 0;
        while i < tiles.len() {
            for dir in DIRS {
                if let Some(pos) = step(tiles[i], dir)
                    && !ids.contains_key(&pos)
                {
                    ids.insert(pos, u16::try_from(tiles.len()).ok()?);
                    tiles.push(pos);
                }
            }
            i += 1;
        }

        let next: Vec<[u16; 4]> = tiles
            .iter()
            .map(|&pos| DIRS.map(|dir| ids[&step(pos, dir).unwrap_or(pos)]))
            .collect();
        let mut prev = vec![[const { Vec::new() }; 4]; tiles.len()];
        for (tile, moves) in next.iter().enumerate() {
            for (dir, &to) in moves.iter().enumerate() {
                prev[to as usize][dir].push(tile as u16);
            }
        }
        let mut shelters = tiles.iter().filter(|&&(r, c)| grid[r][c] == b'S');
        let shelter = ids[shelters.next()?];

        let alone = shelters.next().is_none()
            && tiles
                .iter()
                .all(|&(r, c)| (r, c) == robot || grid[r][c] != b'@');
        alone.then_some(Self {
            next,
            prev,
            start: 0,
            shelter,
        })
    }
}

/// Exact number of broadcasts needed to park just robots `a` and `b`, from every pair of
/// tiles, indexed by `tile_a * b.next.len() + tile_b`. Found by BFS backwards from the goal.
fn pair_distances(a: &Area, b: &Area) -> Vec<u32> {
    let width = b.next.len();
    let mut dist = vec![u32::MAX; a.next.len() * width];
    let goal = (a.shelter, b.shelter);
    dist[goal.0 as usize * width + goal.1 as usize] = 0;
    let mut queue = VecDeque::from([goal]);
    while let Some((ta, tb)) = queue.pop_front() {
        let d = dist[ta as usize * width + tb as usize];
        for dir in 0..4 {
            for &pa in &a.prev[ta as usize][dir] {
                for &pb in &b.prev[tb as usize][dir] {
                    let slot = &mut dist[pa as usize * width + pb as usize];
                    if *slot == u32::MAX {
                        *slot = d + 1;
                        queue.push_back((pa, pb));
                    }
                }
            }
        }
    }
    dist
}

/// Fewest broadcast instructions that leave every robot of a region on its shelter.
///
/// A* over the combined position of all robots.
fn min_broadcasts(region: &str) -> Option<u32> {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let mut areas = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, _) in row.iter().enumerate().filter(|&(_, &t)| t == b'@') {
            areas.push(Area::new(&grid, (r, c))?);
        }
    }
    if areas.len() == 1 {
        // Pair a lone robot with itself so the search below still applies.
        let dist = pair_distances(&areas[0], &areas[0]);
        let start = areas[0].start as usize;
        return Some(dist[start * areas[0].next.len() + start]).filter(|&d| d != u32::MAX);
    }

    let mut pairs = Vec::new();
    for i in 0..areas.len() {
        for j in i + 1..areas.len() {
            pairs.push((
                i,
                j,
                areas[j].next.len(),
                pair_distances(&areas[i], &areas[j]),
            ));
        }
    }
    let heuristic = |state: &Vec<u16>| {
        pairs
            .iter()
            .map(|(i, j, width, dist)| dist[state[*i] as usize * width + state[*j] as usize])
            .max()
            .unwrap_or(0)
    };

    let start: Vec<u16> = areas.iter().map(|area| area.start).collect();
    if heuristic(&start) == u32::MAX {
        return None;
    }
    let (_, cost) = astar(
        &start,
        |state| {
            let state = state.clone();
            let areas = &areas;
            (0..4).map(move |dir| {
                let moved = state
                    .iter()
                    .zip(areas)
                    .map(|(&tile, area)| area.next[tile as usize][dir]);
                (moved.collect::<Vec<u16>>(), 1)
            })
        },
        heuristic,
        |state| {
            state
                .iter()
                .zip(&areas)
                .all(|(&tile, area)| tile == area.shelter)
        },
    )?;
    Some(cost)
}

pub fn part_two(input: &str) -> Option<usize> {
    input
        .split("\n\n")
        .filter(|region| !region.trim().is_empty())
        .map(|region| min_broadcasts(region).map(|n| n as usize))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
