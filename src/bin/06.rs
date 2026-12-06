use std::fmt;

use hashbrown::{HashMap, HashSet};
use itertools::iproduct;

advent_of_code::solution!(6);

const ANCHORS: [(u32, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];
const TARGET: u32 = 2026;

#[derive(Debug, Clone)]
pub struct Light(u32, HashSet<u32>);

impl Light {
    pub fn parse(line: &str) -> Self {
        let (light, remainder) = line.split_once("-").expect("Must have a dash");
        let light = str::parse::<u32>(light).expect("must be a number");
        let connections = remainder
            .split(",")
            .map(|n| str::parse::<u32>(n).expect("must be a number"))
            .collect();

        Self(light, connections)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn plus(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    fn minus(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// One of the 8 ways a square grid can be rotated and flipped.
#[derive(Debug, Clone, Copy)]
pub struct Orientation {
    swap_axes: bool,
    flip_x: bool,
    flip_y: bool,
}

impl Orientation {
    pub fn all() -> impl Iterator<Item = Self> {
        iproduct!([false, true], [false, true], [false, true]).map(|(swap_axes, flip_x, flip_y)| {
            Self {
                swap_axes,
                flip_x,
                flip_y,
            }
        })
    }

    pub fn apply(&self, point: Point) -> Point {
        let (x, y) = if self.swap_axes {
            (point.y, point.x)
        } else {
            (point.x, point.y)
        };

        Point::new(
            if self.flip_x { -x } else { x },
            if self.flip_y { -y } else { y },
        )
    }
}

/// An orientation plus a translation: maps local grid positions onto the field
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    orientation: Orientation,
    offset: Point,
}

impl Placement {
    /// The placement with the given orientation that moves `local` onto `target`.
    fn anchored(orientation: Orientation, local: Point, target: Point) -> Self {
        Self {
            orientation,
            offset: target.minus(orientation.apply(local)),
        }
    }

    pub fn apply(&self, point: Point) -> Point {
        self.orientation.apply(point).plus(self.offset)
    }

    /// Finds the placement that moves every `(local, target)` pair into position.
    pub fn find(anchors: &[(Point, Point)]) -> Option<Self> {
        let (&(local, target), _) = anchors.split_first()?;

        Orientation::all()
            .map(|orientation| Self::anchored(orientation, local, target))
            .find(|placement| {
                anchors
                    .iter()
                    .all(|&(local, target)| placement.apply(local) == target)
            })
    }
}

#[derive(Debug, Clone)]
pub struct LightGrid {
    connections: HashMap<u32, HashSet<u32>>,
}

impl LightGrid {
    pub fn parse(input: &str) -> Self {
        let connections = input
            .trim_end()
            .lines()
            .map(Light::parse)
            .flat_map(|Light(id, neighbors)| {
                neighbors
                    .into_iter()
                    .flat_map(move |neighbor| [(id, neighbor), (neighbor, id)])
            })
            .fold(
                HashMap::<u32, HashSet<u32>>::new(),
                |mut connections, (from, to)| {
                    connections.entry(from).or_default().insert(to);
                    connections
                },
            );

        Self { connections }
    }

    /// Number of lights along one side of the square.
    fn side(&self) -> usize {
        self.connections.len().isqrt()
    }

    fn neighbor_count(&self, light: u32) -> usize {
        self.connections[&light].len()
    }

    fn corners(&self) -> impl Iterator<Item = u32> + '_ {
        self.connections
            .keys()
            .copied()
            .filter(|&light| self.neighbor_count(light) == 2)
    }

    /// Breadth-first distance (in wires) from `start` to every light.
    fn distances_from(&self, start: u32) -> HashMap<u32, i64> {
        let mut distances = HashMap::new();
        distances.insert(start, 0);
        let mut frontier = vec![start];
        let mut depth = 0;

        while !frontier.is_empty() {
            depth += 1;
            frontier = frontier
                .iter()
                .flat_map(|light| self.connections[light].iter().copied())
                .filter(|&light| {
                    let unseen = !distances.contains_key(&light);
                    if unseen {
                        distances.insert(light, depth);
                    }
                    unseen
                })
                .collect();
        }

        distances
    }

    /// The light in the middle: the only one that can reach every other light
    /// within `side - 1` wires.
    pub fn center(&self) -> Option<u32> {
        let radius = i64::try_from(self.side()).ok()? - 1;

        self.connections
            .keys()
            .copied()
            .filter(|&light| self.neighbor_count(light) == 4)
            .find(|&light| {
                self.distances_from(light)
                    .values()
                    .all(|&distance| distance <= radius)
            })
    }

    /// Untangles the grid into local coordinates, in an arbitrary orientation.
    ///
    /// One corner becomes the origin and an adjacent corner sits at `(span, 0)`.
    /// A light at `(x, y)` is `x + y` wires from the first and `(span - x) + y`
    /// from the second, which is enough to solve for both coordinates.
    pub fn layout(&self) -> Option<HashMap<u32, Point>> {
        let span = i64::try_from(self.side()).ok()? - 1;

        let origin = self.corners().min()?;
        let from_origin = self.distances_from(origin);

        let x_corner = self
            .corners()
            .filter(|corner| from_origin[corner] == span)
            .min()?;
        let from_x_corner = self.distances_from(x_corner);

        Some(
            from_origin
                .iter()
                .map(|(&light, &distance)| {
                    let y = (distance + from_x_corner[&light] - span) / 2;
                    (light, Point::new(distance - y, y))
                })
                .collect(),
        )
    }

    /// Find `target` once the orientation is solved
    pub fn locate(&self, anchors: &[(u32, Point)], target: u32) -> Option<Point> {
        let layout = self.layout()?;

        let anchors = anchors
            .iter()
            .map(|&(light, position)| Some((*layout.get(&light)?, position)))
            .collect::<Option<Vec<_>>>()?;

        Placement::find(&anchors).map(|placement| placement.apply(layout[&target]))
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    LightGrid::parse(input).center()
}

pub fn part_two(input: &str) -> Option<Point> {
    LightGrid::parse(input).locate(&ANCHORS, TARGET)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let anchors = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];

        let result = LightGrid::parse(&input).locate(&anchors, 7);
        assert_eq!(result, Some(Point::new(12, 22)));
    }
}
