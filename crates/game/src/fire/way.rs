//! The way of a shot that is there in a blink, and what shots of that sort are drawn with. Such a shot is one
//! thing that draws itself from its muzzle to what lingers, so that nothing in it can be out of step.

use bevy::prelude::*;

use crate::canvas::{Canvas, Look};

#[derive(Clone, Copy)]
pub struct Way {
    pub from: Vec3,
    pub to: Vec3,
    /// How far it swings out half way.
    pub bend: Vec3,
    /// How long it flies, in seconds.
    pub time: f32,
    /// What is a little different for each shot comes from this.
    pub luck: f32,
}

impl Way {
    /// It leaves this way, however far that is from where it goes, and comes round in one curve.
    pub fn leaves(self, out: Vec3) -> Self {
        let turn = self.from + out * (0.5 * self.long()).max(0.35);
        Self { bend: (turn - (self.from + self.to) * 0.5) * 0.5, ..self }
    }

    /// `part` of it done.
    pub fn at(&self, part: f32) -> Vec3 {
        self.from.lerp(self.to, part) + self.bend * (4.0 * part * (1.0 - part))
    }

    /// Where it points there.
    pub fn ahead(&self, part: f32) -> Vec3 {
        (self.to - self.from + self.bend * (4.0 - 8.0 * part)).normalize_or(Vec3::X)
    }

    pub fn long(&self) -> f32 {
        self.from.distance(self.to).max(0.1)
    }

    /// Whoever is there is hit on the side it comes from, and seen from above.
    pub fn hit(&self) -> Vec3 {
        self.to - self.ahead(1.0).with_y(0.0) * 0.10 + Vec3::Y * 0.06
    }

    /// From -1 to 1, another for each `n`, and the same in each frame.
    pub fn odd(&self, n: u32) -> f32 {
        ((self.luck * 91.7 + n as f32 * 12.9898).sin() * 43_758.547).fract()
    }
}

/// `k` times as bright, and as light should be.
pub fn lit(colour: LinearRgba, k: f32) -> LinearRgba {
    (colour * k).with_alpha(1.0)
}

/// 1 when it begins and 0 when it is over, and before.
pub fn fades(age: f32, life: f32) -> f32 {
    if (0.0..life).contains(&age) { (1.0 - age / life).powf(1.5) } else { 0.0 }
}

/// Fast at first, then slower: from 0 to 1.
pub fn bursts(part: f32) -> f32 {
    1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3)
}

/// So many drops that fly apart to the side of `way`, `wide` in radians: from `near` to `far` out.
pub fn fan(c: &mut Canvas, at: Vec3, way: Vec3, n: u32, wide: f32, (near, far): (f32, f32), width: f32, colour: LinearRgba) {
    let flat = way.with_y(0.0).normalize_or(Vec3::X);
    for i in 0..n {
        let side = if n > 1 { (i as f32 / (n - 1) as f32 - 0.5) * wide } else { 0.0 };
        let out = Quat::from_rotation_y(side) * flat;
        // (every other one is shorter)
        let far = if i % 2 == 0 { far } else { near + (far - near) * 0.65 };
        splinter(c, at + out * near, at + out * far, width, colour);
    }
}

/// Pointed at both ends, and widest nearer to the first.
pub fn splinter(c: &mut Canvas, from: Vec3, to: Vec3, width: f32, colour: LinearRgba) {
    let middle = from.lerp(to, 0.3);
    c.ray(middle, from, width, colour);
    c.ray(middle, to, width, colour);
}

/// Fire that comes out of a round mouth, so wide, which is there and points `out`: it fills that, and tongues of it
/// stand before it, the middle one `long`. What is still inside of it the barrel hides.
pub fn mouthful(
    c: &mut Canvas,
    at: Vec3,
    out: Vec3,
    (wide, long): (f32, f32),
    n: u32,
    luck: f32,
    (outer, inner): (LinearRgba, LinearRgba),
) {
    let (side, up) = super::round(out);
    c.lying(|c| {
        c.soft_face(at - out * 0.03, side * wide * 1.2, up * wide * 1.2, outer.mix(&inner, 0.5));
        for i in 0..n {
            let (sin, cos) = (i as f32 / n as f32 * std::f32::consts::TAU + luck * 9.0).sin_cos();
            let uneven = ((i as f32 + luck) * 5.3).sin();
            let way = out + (side * cos + up * sin) * (0.38 + 0.08 * uneven);
            c.ray(at - out * 0.10, at + way * long * (0.68 + 0.22 * uneven), wide * 0.7, outer);
        }
        splinter(c, at - out * 0.10, at + out * long, wide * 1.1, inner);
    });
}

/// A round of so many corners that faces the eye.
pub fn hoop(c: &mut Canvas, at: Vec3, radius: f32, corners: u32, turn: f32, width: f32, colour: LinearRgba) {
    let point = |i: u32| {
        let (y, x) = (turn + i as f32 / corners as f32 * std::f32::consts::TAU).sin_cos();
        at + c.facing(x, y) * radius
    };
    let points: Vec<Vec3> = (0..=corners).map(point).collect();
    points.windows(2).for_each(|p| c.line(true, p[0], p[1], width, colour, colour));
}

/// A puff of smoke, `age` seconds old: it swells, rises and thins.
pub fn puff(c: &mut Canvas, at: Vec3, size: f32, turn: f32, (age, life): (f32, f32), colour: LinearRgba) {
    if (0.0..life).contains(&age) {
        let part = age / life;
        // (it stands for a while before it thins)
        let there = (age * 30.0).min(1.0) * (1.0 - part * part);
        let look = if turn > 0.0 { Look::Smoke } else { Look::Smoke2 };
        let size = size * (0.55 + 0.45 * bursts(part * 1.5));
        c.stamp(false, look, at + Vec3::Y * (0.25 * age), size, turn * 3.0 + age * turn, colour.with_alpha(colour.alpha * there));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_begins_at_the_muzzle_and_ends_at_the_one_it_hits() {
        let way = Way { from: Vec3::Y, to: Vec3::new(3.0, 0.1, 1.0), bend: Vec3::Z * 0.4, time: 0.1, luck: 0.3 };
        assert!(way.at(0.0).distance(way.from) < 1e-5 && way.at(1.0).distance(way.to) < 1e-5);
        assert!(way.at(0.5).distance(way.from.midpoint(way.to) + way.bend) < 1e-5);
        for part in [0.0, 0.4, 0.99] {
            let step = way.at(part + 0.001) - way.at(part);
            assert!(step.normalize().dot(way.ahead(part)) > 0.999, "it points where it goes");
        }
        assert!((0..50).all(|n| way.odd(n).abs() <= 1.0 && way.odd(n) == way.odd(n)) && way.odd(1) != way.odd(2));
    }

    #[test]
    fn what_fades_is_nothing_before_and_after() {
        assert_eq!((fades(-0.01, 0.2), fades(0.0, 0.2), fades(0.2, 0.2)), (0.0, 1.0, 0.0));
        assert!(fades(0.05, 0.2) > fades(0.1, 0.2));
        assert_eq!((bursts(-1.0), bursts(1.0), bursts(2.0)), (0.0, 1.0, 1.0));
        assert_eq!(lit(LinearRgba::WHITE, 3.0), LinearRgba::new(3.0, 3.0, 3.0, 1.0));
    }
}
