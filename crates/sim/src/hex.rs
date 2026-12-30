//! The grid of hexagons: columns and rows, with every odd row half a hex further right.
//!
//! A hex is 1 across its flats, points up and down. Positions have x to the right and y downwards.

use std::ops::{Add, Mul, Sub};

/// Rows are this far apart.
pub const ROW: f32 = 0.866_025_4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

impl Pos {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn distance(self, to: Self) -> f32 {
        (to - self).length()
    }
    pub fn dot(self, with: Self) -> f32 {
        self.x * with.x + self.y * with.y
    }
    pub fn lerp(self, to: Self, t: f32) -> Self {
        self + (to - self) * t
    }
    /// The same direction with length 1, or straight down for no direction at all.
    pub fn unit(self) -> Self {
        let l = self.length();
        if l > 1e-6 { self * (1.0 / l) } else { Self::new(0.0, 1.0) }
    }
    /// A quarter turn.
    pub fn across(self) -> Self {
        Self::new(-self.y, self.x)
    }
}

impl Add for Pos {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Pos {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Pos {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self::new(self.x * k, self.y * k)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hex {
    pub col: i32,
    pub row: i32,
}

impl Hex {
    pub const fn new(col: i32, row: i32) -> Self {
        Self { col, row }
    }

    pub fn centre(self) -> Pos {
        Pos::new(self.col as f32 + 0.5 * (self.row & 1) as f32, self.row as f32 * ROW)
    }

    /// The six around it, clockwise from the right.
    pub fn neighbours(self) -> [Self; 6] {
        let odd = self.row & 1;
        let at = |c, r| Self::new(self.col + c, self.row + r);
        [at(1, 0), at(odd, 1), at(odd - 1, 1), at(-1, 0), at(odd - 1, -1), at(odd, -1)]
    }

    /// The hex a position lies in.
    pub fn at(p: Pos) -> Self {
        let guess = (p.y / ROW).round() as i32;
        let mut best = (f32::MAX, Self::new(0, 0));
        for row in guess - 1..=guess + 1 {
            let col = (p.x - 0.5 * (row & 1) as f32).round() as i32;
            let hex = Self::new(col, row);
            let d = hex.centre().distance(p);
            if d < best.0 {
                best = (d, hex);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_one_away() {
        for row in 0..4 {
            let hex = Hex::new(3, row);
            for n in hex.neighbours() {
                assert!((n.centre().distance(hex.centre()) - 1.0).abs() < 1e-4);
                assert!(n.neighbours().contains(&hex));
            }
        }
    }

    #[test]
    fn a_position_finds_its_hex() {
        for row in 0..6 {
            for col in 0..6 {
                let hex = Hex::new(col, row);
                for (dx, dy) in [(0.0, 0.0), (0.4, 0.1), (-0.4, 0.1), (0.1, 0.45), (-0.1, -0.45)] {
                    assert_eq!(Hex::at(hex.centre() + Pos::new(dx, dy)), hex);
                }
            }
        }
    }
}
