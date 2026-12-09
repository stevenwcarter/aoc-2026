advent_of_code::solution!(9);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Coord {
    x: usize,
    y: usize,
}

impl Coord {
    pub fn from(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Component {
    DownRight,
    UpRight,
    DownLeft,
    UpLeft,
    Horizontal,
    Vertical,
    Unknown,
    Obstruction,
}

impl Component {
    pub fn parse(c: u8) -> Self {
        match c {
            b'.' => Self::Unknown,
            b'7' => Self::DownLeft,
            b'F' => Self::DownRight,
            b'L' => Self::UpRight,
            b'J' => Self::UpLeft,
            b'-' => Self::Horizontal,
            b'|' => Self::Vertical,
            b'#' => Self::Obstruction,
            _ => unreachable!("Invalid character {c}"),
        }
    }

    pub fn cost(&self) -> usize {
        match self {
            Self::DownRight => 5,
            Self::UpRight => 11,
            Self::DownLeft => 7,
            Self::UpLeft => 13,
            Self::Horizontal => 3,
            Self::Vertical => 2,
            Self::Unknown => 0,
            Self::Obstruction => 0,
        }
    }

    pub fn display(&self) -> char {
        match self {
            Self::DownRight => 'F',
            Self::UpRight => 'L',
            Self::DownLeft => '7',
            Self::UpLeft => 'J',
            Self::Horizontal => '-',
            Self::Vertical => '|',
            Self::Unknown => '.',
            Self::Obstruction => '#',
        }
    }

    /// Whether this component has an arm pointing in `dir` (0 = up, 1 = down, 2 = left, 3 = right).
    pub fn connects(&self, dir: usize) -> bool {
        matches!(
            (self, dir),
            (Self::Vertical | Self::UpLeft | Self::UpRight, 0)
                | (Self::Vertical | Self::DownLeft | Self::DownRight, 1)
                | (Self::Horizontal | Self::UpLeft | Self::DownLeft, 2)
                | (Self::Horizontal | Self::UpRight | Self::DownRight, 3)
        )
    }
}

#[derive(Debug, Clone)]
pub struct Board {
    grid: Vec<Component>,
    width: usize,
    height: usize,
}

impl Board {
    pub fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input
            .trim_end()
            .lines()
            .map(|l| l.trim().as_bytes())
            .collect();
        let height = lines.len();
        let width = lines.iter().map(|l| l.len()).max().unwrap_or(0);

        let mut grid = vec![Component::Unknown; width * height];
        for (y, l) in lines.iter().enumerate() {
            for (x, &c) in l.iter().enumerate() {
                let pos = y * width + x;
                let component_type = Component::parse(c);
                grid[pos] = component_type;
            }
        }

        Self {
            width,
            height,
            grid,
        }
    }

    pub fn solve_component(&self, coord: Coord) -> Option<Component> {
        let component = self.get(coord)?;
        if component != Component::Unknown {
            return Some(component);
        }

        // 0 1 2 3
        // U D L R
        let Coord { x, y } = coord;
        let neighbors = [
            (y > 0).then(|| Coord::from(x, y - 1)),
            (y + 1 < self.height).then(|| Coord::from(x, y + 1)),
            (x > 0).then(|| Coord::from(x - 1, y)),
            (x + 1 < self.width).then(|| Coord::from(x + 1, y)),
        ];

        // required: a known neighbor has an arm pointing at this tile.
        // possible: required, or the neighbor is still unknown.
        // Edges, obstructions, and known neighbors pointing elsewhere are neither.
        let mut required = [false; 4];
        let mut possible = [false; 4];
        for (dir, neighbor) in neighbors.into_iter().enumerate() {
            let Some(neighbor) = neighbor.and_then(|c| self.get(c)) else {
                continue;
            };
            if neighbor == Component::Unknown {
                possible[dir] = true;
            } else if neighbor.connects(dir ^ 1) {
                required[dir] = true;
                possible[dir] = true;
            }
        }

        let required_count = required.iter().filter(|&&d| d).count();
        let possible_count = possible.iter().filter(|&&d| d).count();

        let directions = if required_count == 2 {
            // Both connections are already spoken for; unknown neighbors can't connect here.
            required
        } else if required_count < 2 && possible_count == 2 {
            // Only two directions are left, so both must be used.
            possible
        } else {
            return Some(Component::Unknown);
        };

        let component = match directions {
            [true, true, false, false] => Component::Vertical,
            [false, false, true, true] => Component::Horizontal,
            [true, false, true, false] => Component::UpLeft,
            [true, false, false, true] => Component::UpRight,
            [false, true, true, false] => Component::DownLeft,
            [false, true, false, true] => Component::DownRight,
            _ => Component::Unknown,
        };

        Some(component)
    }

    pub fn get(&self, coord: Coord) -> Option<Component> {
        let pos = coord.y * self.width + coord.x;
        self.grid.get(pos).copied()
    }

    pub fn build_cost(&self) -> Option<usize> {
        let mut total_cost = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.get(Coord::from(x, y)).unwrap();
                let cost = c.cost();
                let position_factor = 1 + (x * 1000) + y;

                total_cost += cost * position_factor;
            }
        }

        Some(total_cost)
    }

    pub fn solve_components(&mut self) {
        let mut has_changes = true;

        while has_changes {
            has_changes = false;

            for y in 0..self.height {
                for x in 0..self.width {
                    let coord = Coord::from(x, y);
                    let current = self.get(coord);
                    if current == Some(Component::Unknown) {
                        let new = self.solve_component(coord);
                        if new != current && new.is_some() {
                            self.grid[y * self.width + x] = new.unwrap();
                            has_changes = true;
                        }
                    }
                }
            }
        }
    }

    pub fn print(&self) {
        let mut message = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                message.push(self.get(Coord::from(x, y)).unwrap().display());
            }
            message.push('\n');
        }

        println!("{message}");
    }
}

const NONE: u32 = u32::MAX;
const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

enum Undo {
    Edge(u32),
    End(u32, u32),
}

/// Part 2 solver. Works on the edges between tiles rather than the tiles themselves:
/// every edge is on/off/unknown, every trace tile needs exactly two on edges, and an
/// edge may only close a loop if that loop covers the whole board.
struct Solver {
    width: usize,
    height: usize,
    obstruction: Vec<bool>,

    /// Edge ids for each cell, in U D L R order (NONE at the board boundary).
    cell_edges: Vec<[u32; 4]>,
    edge_cells: Vec<[u32; 2]>,
    state: Vec<u8>,
    on_deg: Vec<u8>,
    unknown_deg: Vec<u8>,

    /// For a cell at the end of a partial path: the cell at the other end.
    end: Vec<u32>,
    on_count: usize,
    trace_count: usize,
    trail: Vec<Undo>,
    queue: Vec<u32>,
}

impl Solver {
    fn new(board: &Board) -> Option<Self> {
        let (w, h) = (board.width, board.height);
        let n = w * h;
        let mut cell_edges = vec![[NONE; 4]; n];
        let mut edge_cells = vec![[NONE; 2]; 2 * n];
        let mut unknown_deg = vec![0u8; n];
        for y in 0..h {
            for x in 0..w {
                let c = y * w + x;
                if x + 1 < w {
                    let e = c;
                    cell_edges[c][3] = e as u32;
                    cell_edges[c + 1][2] = e as u32;
                    edge_cells[e] = [c as u32, (c + 1) as u32];
                    unknown_deg[c] += 1;
                    unknown_deg[c + 1] += 1;
                }
                if y + 1 < h {
                    let e = n + c;
                    cell_edges[c][1] = e as u32;
                    cell_edges[c + w][0] = e as u32;
                    edge_cells[e] = [c as u32, (c + w) as u32];
                    unknown_deg[c] += 1;
                    unknown_deg[c + w] += 1;
                }
            }
        }

        let obstruction: Vec<bool> = board
            .grid
            .iter()
            .map(|&c| c == Component::Obstruction)
            .collect();
        let trace_count = obstruction.iter().filter(|&&o| !o).count();

        let mut solver = Self {
            width: w,
            height: h,
            obstruction,
            cell_edges,
            edge_cells,
            state: vec![UNKNOWN; 2 * n],
            on_deg: vec![0; n],
            unknown_deg,
            end: (0..n as u32).collect(),
            on_count: 0,
            trace_count,
            trail: Vec::new(),
            queue: Vec::new(),
        };

        // Edge slots that fall off the right/bottom of the board don't exist.
        for e in 0..2 * n {
            if solver.edge_cells[e][0] == NONE {
                solver.state[e] = OFF;
            }
        }

        for c in 0..n {
            let component = board.grid[c];
            if component == Component::Unknown {
                continue;
            }
            for dir in 0..4 {
                let e = solver.cell_edges[c][dir];
                if component.connects(dir) {
                    if e == NONE || !solver.set(e, ON) {
                        return None;
                    }
                } else if e != NONE && !solver.set(e, OFF) {
                    return None;
                }
            }
        }
        solver.queue.extend(0..n as u32);
        solver.propagate().then_some(solver)
    }

    fn edge_between(&self, a: u32, b: u32) -> Option<u32> {
        let (lo, hi) = (a.min(b) as usize, a.max(b) as usize);
        if hi - lo == 1 && hi % self.width != 0 {
            Some(lo as u32)
        } else if hi - lo == self.width {
            Some((self.width * self.height + lo) as u32)
        } else {
            None
        }
    }

    fn set(&mut self, e: u32, value: u8) -> bool {
        let current = self.state[e as usize];
        if current != UNKNOWN {
            return current == value;
        }
        let [u, v] = self.edge_cells[e as usize];
        let (ui, vi) = (u as usize, v as usize);
        if value == ON && (self.on_deg[ui] == 2 || self.on_deg[vi] == 2) {
            return false;
        }

        self.state[e as usize] = value;
        self.trail.push(Undo::Edge(e));
        self.unknown_deg[ui] -= 1;
        self.unknown_deg[vi] -= 1;
        self.queue.push(u);
        self.queue.push(v);

        if value == ON {
            self.on_deg[ui] += 1;
            self.on_deg[vi] += 1;
            self.on_count += 1;

            let (a, b) = (self.end[ui], self.end[vi]);
            if a == v {
                // Closed a loop: only allowed if it is the one loop covering everything.
                return self.on_count == self.trace_count;
            }
            self.trail.push(Undo::End(a, self.end[a as usize]));
            self.trail.push(Undo::End(b, self.end[b as usize]));
            self.end[a as usize] = b;
            self.end[b as usize] = a;

            // Joining the two ends of this path would close a loop too early.
            if self.on_count + 1 != self.trace_count
                && let Some(closing) = self.edge_between(a, b)
                && self.state[closing as usize] == UNKNOWN
            {
                return self.set(closing, OFF);
            }
        }
        true
    }

    fn propagate(&mut self) -> bool {
        while let Some(c) = self.queue.pop() {
            let ci = c as usize;
            if self.obstruction[ci] {
                continue;
            }
            let (on, unknown) = (self.on_deg[ci], self.unknown_deg[ci]);
            if on > 2 || on + unknown < 2 {
                self.queue.clear();
                return false;
            }
            if unknown == 0 {
                continue;
            }
            let value = if on == 2 {
                OFF
            } else if on + unknown == 2 {
                ON
            } else {
                continue;
            };
            for e in self.cell_edges[ci] {
                if e != NONE && self.state[e as usize] == UNKNOWN && !self.set(e, value) {
                    self.queue.clear();
                    return false;
                }
            }
        }
        true
    }

    fn undo(&mut self, mark: usize) {
        while self.trail.len() > mark {
            match self.trail.pop().unwrap() {
                Undo::Edge(e) => {
                    let [u, v] = self.edge_cells[e as usize];
                    if self.state[e as usize] == ON {
                        self.on_deg[u as usize] -= 1;
                        self.on_deg[v as usize] -= 1;
                        self.on_count -= 1;
                    }
                    self.state[e as usize] = UNKNOWN;
                    self.unknown_deg[u as usize] += 1;
                    self.unknown_deg[v as usize] += 1;
                }
                Undo::End(c, old) => self.end[c as usize] = old,
            }
        }
    }

    fn assume(&mut self, e: u32, value: u8) -> bool {
        self.set(e, value) && self.propagate()
    }

    /// Try both values of every unknown edge; if one immediately contradicts, the
    /// other is forced.
    fn probe(&mut self) -> bool {
        let mut changed = true;
        while changed {
            changed = false;
            for e in 0..self.state.len() as u32 {
                if self.state[e as usize] != UNKNOWN {
                    continue;
                }
                for value in [ON, OFF] {
                    let mark = self.trail.len();
                    let ok = self.assume(e, value);
                    self.queue.clear();
                    self.undo(mark);
                    if !ok {
                        if !self.assume(e, ON + OFF - value) {
                            self.queue.clear();
                            return false;
                        }
                        changed = true;
                        break;
                    }
                }
            }
        }
        true
    }

    /// Backtracking search over whatever edges are still unknown.
    fn search(&mut self) -> bool {
        // (edge, trail mark before its first value was tried, tried both values?)
        let mut stack: Vec<(u32, usize, bool)> = Vec::new();
        let mut cursor = 0;
        loop {
            while cursor < self.state.len() && self.state[cursor] != UNKNOWN {
                cursor += 1;
            }
            if cursor == self.state.len() {
                return true;
            }
            let mut e = cursor as u32;
            let mut mark = self.trail.len();
            let mut value = ON;
            stack.push((e, mark, false));
            while !self.assume(e, value) {
                self.queue.clear();
                // Backtrack to the most recent decision with an untried value.
                loop {
                    let Some((pe, pmark, both)) = stack.pop() else {
                        return false;
                    };
                    self.undo(pmark);
                    if !both {
                        (e, mark, value) = (pe, pmark, OFF);
                        stack.push((e, mark, true));
                        break;
                    }
                }
                cursor = cursor.min(e as usize);
            }
        }
    }

    fn solve(&mut self) -> bool {
        self.probe() && self.search()
    }

    fn component(&self, cell: usize) -> Component {
        let dirs = self.cell_edges[cell].map(|e| e != NONE && self.state[e as usize] == ON);
        match dirs {
            [true, true, false, false] => Component::Vertical,
            [false, false, true, true] => Component::Horizontal,
            [true, false, true, false] => Component::UpLeft,
            [true, false, false, true] => Component::UpRight,
            [false, true, true, false] => Component::DownLeft,
            [false, true, false, true] => Component::DownRight,
            _ => Component::Unknown,
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut board = Board::parse(input);

    board.solve_components();
    // board.print();
    board.build_cost()
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut board = Board::parse(input);

    let mut solver = Solver::new(&board)?;
    if !solver.solve() {
        return None;
    }
    for cell in 0..board.grid.len() {
        if board.grid[cell] == Component::Unknown {
            board.grid[cell] = solver.component(cell);
        }
    }
    // board.print();
    board.build_cost()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_one_p2() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_one_p3() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(50104));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }

    #[test]
    fn test_part_two_p2() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2663193));
    }
}
