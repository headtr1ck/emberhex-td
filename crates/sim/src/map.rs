//! Maps, and the way through them.

use crate::hex::{Hex, Pos};

pub const COLS: i32 = 9;
pub const ROWS: i32 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Open ground: walkers cross it, towers stand on it and block it.
    Ground,
    /// Canyon floor: only for walkers.
    Path,
    /// Only for towers.
    Plateau,
    /// For nobody.
    Rock,
    /// For nobody, and it glows.
    Crystal,
    Entrance,
    Reactor,
}

impl Cell {
    pub fn walkable(self) -> bool {
        matches!(self, Self::Ground | Self::Path | Self::Entrance | Self::Reactor)
    }
    pub fn buildable(self) -> bool {
        matches!(self, Self::Ground | Self::Plateau)
    }
}

#[derive(Clone, Debug)]
pub struct Map {
    pub cells: Vec<Cell>,
    pub entrances: Vec<Hex>,
    /// For each entrance the hex beside it, outside of the field, under which they come out of the ground.
    pub tunnels: Vec<Hex>,
    /// The hex in front of the reactor, and all that it stands on: that one and the two behind it,
    /// as far as they are on the map. It is attacked wherever they reach it first.
    pub reactor: Hex,
    pub core: Vec<Hex>,
}

pub fn index(hex: Hex) -> Option<usize> {
    ((0..COLS).contains(&hex.col) && (0..ROWS).contains(&hex.row)).then(|| (hex.row * COLS + hex.col) as usize)
}

pub fn hex_of(index: usize) -> Hex {
    Hex::new(index as i32 % COLS, index as i32 / COLS)
}

impl Map {
    /// Reads a map drawn with `.` ground, `=` path, `^` plateau, `#` rock, `*` crystal, `S`
    /// entrance and `R` reactor.
    pub fn read(rows: &[&str; ROWS as usize]) -> Self {
        let mut cells = Vec::new();
        let mut entrances = Vec::new();
        let mut reactor = None;
        for (row, line) in rows.iter().enumerate() {
            assert_eq!(line.chars().count(), COLS as usize, "row {row} is {line:?}");
            for (col, c) in line.chars().enumerate() {
                let hex = Hex::new(col as i32, row as i32);
                cells.push(match c {
                    '.' => Cell::Ground,
                    '=' => Cell::Path,
                    '^' => Cell::Plateau,
                    '#' => Cell::Rock,
                    '*' => Cell::Crystal,
                    'S' => {
                        entrances.push(hex);
                        Cell::Entrance
                    }
                    'R' => {
                        reactor = Some(hex);
                        Cell::Reactor
                    }
                    _ => panic!("no such cell: {c}"),
                });
            }
        }
        let reactor: Hex = reactor.expect("a map needs a reactor");
        let below = |n: &Hex| n.row > reactor.row && index(*n).is_some();
        let core: Vec<Hex> = std::iter::once(reactor).chain(reactor.neighbours().into_iter().filter(below)).collect();
        for hex in &core {
            cells[index(*hex).unwrap()] = Cell::Reactor;
        }
        let mut map = Self { cells, entrances, tunnels: vec![], reactor, core };
        map.tunnels = map.entrances.iter().map(|e| map.tunnel(*e)).collect();
        map
    }

    /// Whether one can walk or build there, or something stands there.
    pub fn used(&self, hex: Hex) -> bool {
        !matches!(self.cell(hex), None | Some(Cell::Rock))
    }

    /// Where the way out of the ground lies that ends at this entrance: beside the field, and where one can see it.
    fn tunnel(&self, entrance: Hex) -> Hex {
        let from = entrance.centre();
        let middle = Pos::new(COLS as f32 / 2.0 - 0.25, from.y);
        let bottom = |way: Pos| from + way * (4.0 / 3.0);
        // no part of it may lie where one walks or builds
        let fields = |way: Pos| {
            (0..self.cells.len()).map(hex_of).filter(|h| self.used(*h) && h.centre().distance(bottom(way)) < 0.95).count() as f32
        };
        // nor may two of them grow into one
        let others = || self.entrances.iter().filter(|e| **e != entrance);
        let beside = |way: Pos| others().map(|e| (2.6 - bottom(way).distance(e.centre())).max(0.0) * 6.0).sum::<f32>();
        let bad = |hex: &Hex| {
            let way = hex.centre() - from;
            (from + way * 1.5).distance(middle) - way.y.abs() * 3.0 + fields(way) * 100.0 + beside(way)
        };
        let free = entrance.neighbours().into_iter().filter(|h| !self.used(*h));
        free.min_by(|a, b| bad(a).total_cmp(&bad(b))).unwrap_or(Hex::new(entrance.col, entrance.row - 1))
    }

    pub fn cell(&self, hex: Hex) -> Option<Cell> {
        index(hex).map(|i| self.cells[i])
    }

    /// The part of the reactor that is nearest.
    pub fn goal(&self, from: Pos) -> Pos {
        self.core.iter().map(|h| h.centre()).min_by(|a, b| a.distance(from).total_cmp(&b.distance(from))).unwrap()
    }

    /// Where towers can be walls, a maze can be built.
    pub fn is_open(&self) -> bool {
        self.cells.contains(&Cell::Ground)
    }
}

/// How far it is to the reactor from everywhere, and which way.
#[derive(Clone, Debug)]
pub struct Field {
    pub steps: Vec<Option<u16>>,
    next: Vec<Option<Hex>>,
}

impl Field {
    /// `blocked` says where towers stand.
    pub fn new(map: &Map, blocked: impl Fn(Hex) -> bool) -> Self {
        let mut steps = vec![None; map.cells.len()];
        let mut next = vec![None; map.cells.len()];
        let mut queue: std::collections::VecDeque<Hex> = map.core.iter().copied().collect();
        for hex in &map.core {
            steps[index(*hex).unwrap()] = Some(0);
        }
        while let Some(hex) = queue.pop_front() {
            let here = steps[index(hex).unwrap()].unwrap();
            for n in hex.neighbours() {
                let Some(i) = index(n) else { continue };
                if steps[i].is_none() && map.cells[i].walkable() && !blocked(n) {
                    steps[i] = Some(here + 1);
                    if map.cells[i] != Cell::Entrance {
                        queue.push_back(n);
                    }
                }
            }
        }
        // Among equally short ways, the one that points most directly at the reactor.
        for i in 0..steps.len() {
            let Some(s) = steps[i].filter(|s| *s > 0) else { continue };
            let from = hex_of(i);
            let goal = map.goal(from.centre());
            next[i] = from
                .neighbours()
                .into_iter()
                .filter(|n| index(*n).and_then(|j| steps[j]) == Some(s - 1))
                .filter(|n| map.cell(*n) != Some(Cell::Entrance))
                .min_by(|a, b| {
                    let off = |h: &Hex| h.centre().distance(goal);
                    off(a).total_cmp(&off(b))
                });
        }
        Self { steps, next }
    }

    pub fn next(&self, hex: Hex) -> Option<Hex> {
        index(hex).and_then(|i| self.next[i])
    }

    pub fn steps(&self, hex: Hex) -> Option<u16> {
        index(hex).and_then(|i| self.steps[i])
    }

    /// The whole way from a hex to the reactor, both included.
    pub fn way(&self, from: Hex) -> Vec<Hex> {
        let mut way = vec![from];
        let mut at = from;
        while let Some(n) = self.next(at) {
            way.push(n);
            at = n;
        }
        way
    }
}

/// Where a walker is that comes from one hex, crosses another and leaves for a third: a smooth
/// bend from edge to edge. Also the direction it faces.
pub fn bend(from: Hex, here: Hex, to: Hex, along: f32) -> (Pos, Pos) {
    let c = here.centre();
    let a = from.centre().lerp(c, 0.5);
    let b = c.lerp(to.centre(), 0.5);
    let t = along.clamp(0.0, 1.0);
    if from == to {
        // back where it came from: it goes in, turns on the spot and comes out again
        let way = (c - a).unit();
        let turn = ((t - 0.25) * 2.0).clamp(0.0, 1.0) * std::f32::consts::PI;
        let at = a.lerp(c, (t * std::f32::consts::PI).sin() * 0.6);
        return (at, way * turn.cos() + way.across() * turn.sin());
    }
    let at = a * ((1.0 - t) * (1.0 - t)) + c * (2.0 * t * (1.0 - t)) + b * (t * t);
    let way = (c - a) * (1.0 - t) + (b - c) * t;
    (at, way.unit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_has_no_breaks_wherever_it_turns() {
        let here = Hex::new(4, 4);
        let around = here.neighbours();
        for (from, to) in around.iter().flat_map(|a| around.iter().map(move |b| (*a, *b))) {
            let mut last = bend(from, here, to, 0.0);
            assert!(last.0.distance(from.centre().lerp(here.centre(), 0.5)) < 1e-4);
            for n in 1..=60 {
                let now = bend(from, here, to, n as f32 / 60.0);
                assert!(now.0.distance(last.0) < 0.05 && now.1.distance(last.1) < 0.25, "{from:?} {to:?} at {n}: {last:?} {now:?}");
                last = now;
            }
            assert!(last.0.distance(to.centre().lerp(here.centre(), 0.5)) < 1e-4);
        }
    }
}
