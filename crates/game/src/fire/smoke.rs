//! What bombs, rockets and mines have in common: the ribbon each draws behind it, rings of smoke, and the
//! ground that is thrown up where they land.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::round;
use crate::canvas::{Canvas, Look};
use crate::effects::*;

/// The colour of what is thrown up from the ground.
pub const EARTH: LinearRgba = LinearRgba::new(0.66, 0.44, 0.32, 1.0);
/// White smoke, as rockets leave it.
pub const WHITE: LinearRgba = LinearRgba::new(0.62, 0.60, 0.62, 0.80);
/// Black smoke of what burns badly.
pub const BLACK: LinearRgba = LinearRgba::new(0.035, 0.03, 0.035, 0.62);
/// Fire at its hottest.
pub const HOT: LinearRgba = LinearRgba::rgb(1.0, 0.74, 0.36);

/// One of the bands of which a trail is made.
#[derive(Clone, Copy, Debug)]
pub struct Strand {
    pub light: bool,
    /// How long each part of it is seen, in seconds.
    pub life: f32,
    /// How wide it is when it is new, and in the end.
    pub wide: (f32, f32),
    /// Its colour when it is new, and what that soon becomes.
    pub hot: LinearRgba,
    pub cold: LinearRgba,
    /// How far it drifts apart, and up.
    pub sway: f32,
    pub rise: f32,
    /// It winds round its way like a screw, this wide. (One the other way round is less than 0.)
    pub coil: f32,
    /// It is no band, but rings across the way, so far apart. Their `wide` is how wide they are.
    pub rings: f32,
}

impl Strand {
    pub fn smoke(life: f32, from: f32, to: f32, hot: LinearRgba, cold: LinearRgba) -> Self {
        Self { light: false, life, wide: (from, to), hot, cold, sway: 0.07, rise: 0.10, coil: 0.0, rings: 0.0 }
    }

    pub fn glow(life: f32, from: f32, hot: LinearRgba, cold: LinearRgba) -> Self {
        Self { light: true, life, wide: (from, from * 0.25), hot, cold, sway: 0.0, rise: 0.0, coil: 0.0, rings: 0.0 }
    }
}

struct Knot {
    at: Vec3,
    age: f32,
    /// How far along the way it is.
    along: f32,
}

/// So far apart are the points of a trail.
const GAP: f32 = 0.11;

/// The ribbon behind something that flies. It is there until its last part has faded.
pub struct Trail {
    strands: Vec<Strand>,
    knots: VecDeque<Knot>,
    /// Where it ends at whatever draws it.
    tip: Knot,
    seed: f32,
}

impl Trail {
    pub fn new(strands: Vec<Strand>, from: Vec3, seed: f32) -> Self {
        let knot = || Knot { at: from, age: 0.0, along: 0.0 };
        Self { strands, knots: VecDeque::from([knot()]), tip: knot(), seed }
    }

    /// It goes on to there.
    pub fn to(&mut self, at: Vec3) {
        let (from, age, along) = (self.tip.at, self.tip.age, self.tip.along);
        let far = from.distance(at);
        let before = self.knots.back().map_or(along, |k| k.along);
        let mut next = before + GAP;
        while next < along + far {
            let part = (next - along) / far;
            self.knots.push_back(Knot { at: from.lerp(at, part), age: age * (1.0 - part), along: next });
            next += GAP;
        }
        self.tip = Knot { at, age: 0.0, along: along + far };
    }

    /// Time goes by. Says whether there is still something of it.
    pub fn passes(&mut self, dt: f32) -> bool {
        let life = self.strands.iter().map(|s| s.life).fold(0.0, f32::max);
        self.knots.iter_mut().for_each(|k| k.age += dt);
        self.tip.age += dt;
        while self.knots.front().is_some_and(|k| k.age > life) {
            self.knots.pop_front();
        }
        self.tip.age < life
    }

    pub fn draw(&self, canvas: &mut Canvas) {
        for s in &self.strands {
            if s.rings > 0.0 {
                self.rings(canvas, s);
                continue;
            }
            let points: Vec<_> = self.knots.iter().chain([&self.tip]).filter(|k| k.age < s.life).map(|k| self.point(s, k)).collect();
            canvas.ribbon(s.light, &points);
        }
    }

    /// Rings that stay where it flew, and get wider and thinner.
    fn rings(&self, canvas: &mut Canvas, s: &Strand) {
        let every = (s.rings / GAP).round().max(1.0) as usize;
        for (a, b) in self.knots.iter().zip(self.knots.iter().skip(1)) {
            let n = (a.along / GAP).round() as usize;
            if n % every != every / 2 || a.age >= s.life {
                continue;
            }
            let t = a.age / s.life;
            let (side, up) = round((b.at - a.at).normalize_or(Vec3::Y));
            let wide = s.wide.0 + (s.wide.1 - s.wide.0) * (1.0 - (1.0 - t) * (1.0 - t));
            let colour = s.hot.mix(&s.cold, (t * 4.0).min(1.0));
            let colour = colour.with_alpha(colour.alpha * (1.0 - t));
            let point = |i: u32| {
                let (sin, cos) = (i as f32 / 14.0 * TAU).sin_cos();
                (a.at + (side * cos + up * sin) * wide, 0.05 + 0.04 * t, colour)
            };
            canvas.ribbon(s.light, &(0..=14).map(point).collect::<Vec<_>>());
        }
    }

    fn point(&self, s: &Strand, k: &Knot) -> (Vec3, f32, LinearRgba) {
        let (t, d, seed) = (k.age / s.life, k.along, self.seed);
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        let drift = Vec3::new(
            (d * 4.1 + seed).sin() + 0.5 * (d * 9.3 + seed * 2.0).sin(),
            0.6 * (d * 5.3 + seed * 3.0).sin(),
            (d * 3.7 + seed * 1.7).cos(),
        );
        let screw = Vec3::new((d * 7.5 + seed).cos(), 0.6 * (d * 7.5 + seed).sin(), (d * 7.5 + seed).sin());
        let at = k.at + drift * s.sway * eased + Vec3::Y * s.rise * eased + screw * s.coil * (t * 8.0).min(1.0);
        let wide = s.wide.0 + (s.wide.1 - s.wide.0) * eased;
        let colour = s.hot.mix(&s.cold, (t * 4.0).min(1.0));
        // old smoke comes apart
        let torn = 1.0 - 0.6 * t * (0.5 + 0.5 * (d * 8.0 + seed * 5.0).sin());
        let there = (1.0 - t) * torn;
        (at, wide, if s.light { (colour * there * (1.0 - t)).with_alpha(1.0) } else { colour.with_alpha(colour.alpha * there) })
    }
}

/// The flame behind a motor: it comes out of `tail` and points `back`, which has a length of 1.
pub fn jet(canvas: &mut Canvas, tail: Vec3, back: Vec3, long: f32, wide: f32, colours: (LinearRgba, LinearRgba), now: f32) {
    let long = long * (0.88 + 0.12 * (now * 67.0 + tail.x * 9.0).sin());
    // narrow at the nozzle, then it swells, and it ends in a point
    let mut tongue = |long: f32, wide: f32, colour: LinearRgba| {
        let at = |part: f32, k: f32, light: f32| (tail + back * long * part, wide * k, (colour * light).with_alpha(1.0));
        canvas.ribbon(true, &[at(0.0, 0.55, 1.0), at(0.14, 1.0, 1.0), at(0.38, 0.80, 0.75), at(0.70, 0.40, 0.4), at(1.0, 0.05, 0.0)]);
    };
    tongue(long, wide * 1.25, colours.0 * 2.2);
    tongue(long * 0.6, wide * 0.65, colours.1 * 3.4);
    canvas.spot(true, tail, wide * 0.9, colours.0 * 0.6);
}

/// Smoke that is blown away in one direction and stops soon.
pub fn blown(fx: &mut Effects, at: Vec3, way: Vec3, n: u32, size: f32, colour: LinearRgba) {
    for i in 0..n {
        let part = (i as f32 + 0.6) / n as f32;
        let speed = (way + fx.any() * way.length() * 0.22) * part * 3.6;
        let (turn, spin, life) = (fx.chance() * TAU, fx.between(-1.2, 1.2), fx.between(0.45, 0.8));
        let look = if i % 2 == 0 { Look::Smoke } else { Look::Smoke2 };
        fx.bit(Bit { at, speed, life, size: (size * 0.35, size), colour, light: false, look, turn, spin, drag: 3.6, ..default() });
    }
}

/// A ring of smoke from a round mouth: it flies on the way that points, gets wider and dissolves.
pub fn ring(fx: &mut Effects, at: Vec3, way: Vec3, from: f32, to: f32, thick: f32, colour: LinearRgba, life: f32) {
    let axis = way.normalize_or(Vec3::Y);
    let (side, seed) = (axis.any_orthonormal_vector(), fx.chance() * TAU);
    let up = axis.cross(side);
    fx.show(life, move |canvas, t| {
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        let (middle, wide) = (at + way * eased, from + (to - from) * eased);
        let there = (t * 10.0).min(1.0) * (1.0 - t);
        let point = |i: u32| {
            let a = i as f32 / 18.0 * TAU;
            // it isn't quite round, the less the older it is
            let wide = wide * (1.0 + 0.16 * t * (a * 3.0 + seed).sin());
            let thick = thick * (0.5 + 0.9 * eased) * (1.0 + 0.3 * (a * 2.0 + seed).sin());
            (middle + (side * a.cos() + up * a.sin()) * wide, thick, colour.with_alpha(colour.alpha * there))
        };
        canvas.ribbon(false, &(0..=18).map(point).collect::<Vec<_>>());
    });
}

/// A crown of earth, thrown up in `n` jets that fall back: so wide, and so high.
pub fn earth(fx: &mut Effects, at: Vec3, wide: f32, tall: f32, n: u32, colour: LinearRgba) {
    let turn = fx.chance() * TAU;
    let jets: Vec<(Vec3, f32, f32)> = (0..n)
        .map(|i| {
            let a = turn + (i as f32 + fx.between(-0.3, 0.3)) / n as f32 * TAU;
            let (far, high) = (wide * fx.between(0.6, 1.1), tall * fx.between(0.55, 1.1));
            (Vec3::new(a.cos() * far, high, a.sin() * far), fx.between(0.7, 1.25), fx.chance() * TAU)
        })
        .collect();
    let thick = 0.24 + 0.36 * wide.max(tall * 0.6);
    fx.show(0.42 + 0.22 * tall, move |canvas, t| {
        let up = |part: f32| 4.0 * part - 4.0 * t * t;
        for (way, k, turn) in &jets {
            // all of it left at once, the tip faster than the rest: so it is a line that leans outward
            let place = |s: f32| at + Vec3::new(way.x * (0.15 + s * t), (way.y * up(s * t)).max(0.0), way.z * (0.15 + s * t));
            let low = t.clamp(0.05, 1.0);
            let there = ((1.0 - t) * 3.0).min(1.0);
            // the fire below lights it at first
            let lit = FIRE * (1.6 * (1.0 - t * 2.2).max(0.0));
            let shade = |part: f32, near: f32| (colour + lit * near).with_alpha(colour.alpha * there * part);
            let (root, tip) = (place(low), place(1.0));
            // (the picture has an edge with nothing on it)
            let over = (tip - root) * 0.22;
            let look = if *turn > 3.0 { Look::Smoke } else { Look::Smoke2 };
            let wide = thick * k * (0.7 + 0.6 * t);
            canvas.plume(look, root - over * 0.6, tip + over, wide, shade(0.9, 1.0), shade(1.0, 0.15));
            // and a clod ahead of it
            let clod = place(1.15) + Vec3::Y * 0.02;
            canvas.stamp(false, Look::Shard, clod, 0.03 + thick * 0.10 * k, turn + t * 7.0, (colour * 0.45).with_alpha(there));
        }
    });
}

/// Dust that rolls outward along the ground.
pub fn dust(fx: &mut Effects, at: Vec3, radius: f32, n: u32, colour: LinearRgba) {
    let turn = fx.chance() * TAU;
    for i in 0..n {
        let a = turn + i as f32 / n as f32 * TAU;
        let way = Vec3::new(a.cos(), 0.10, a.sin());
        let (turn, life) = (fx.chance() * TAU, fx.between(0.45, 0.75));
        let look = if i % 2 == 0 { Look::Smoke } else { Look::Smoke2 };
        fx.bit(Bit {
            at: at + way * radius * 0.25 + Vec3::Y * 0.08,
            speed: way * radius * 3.4,
            life,
            size: (radius * 0.14, radius * 0.36),
            colour,
            light: false,
            look,
            turn,
            drag: 4.2,
            ..default()
        });
    }
}

/// Cracks in the ground that glow and cool down, running outward from the middle.
pub fn cracks(fx: &mut Effects, at: Vec3, radius: f32, n: u32, colour: LinearRgba, life: f32) {
    let at = at.with_y(at.y.max(OVER));
    let turn = fx.chance() * TAU;
    let ways: Vec<Vec<Vec3>> = (0..n)
        .map(|i| {
            let mut a = turn + i as f32 / n as f32 * TAU;
            let mut points = vec![at];
            let step = radius * fx.between(0.6, 1.05) / 7.0;
            for _ in 0..7 {
                a += fx.between(-0.8, 0.8);
                points.push(points[points.len() - 1] + Vec3::new(a.cos(), 0.0, a.sin()) * step * fx.between(0.6, 1.4));
                a = a.lerp(turn + i as f32 / n as f32 * TAU, 0.4);
            }
            points
        })
        .collect();
    fx.show(life, move |canvas, t| {
        let grown = (t * life / 0.10).min(1.0) * 7.0;
        let left = (1.0 - t) * (1.0 - t);
        for points in &ways {
            for (k, w) in points.windows(2).enumerate() {
                let part = (grown - k as f32).clamp(0.0, 1.0);
                // wide at the middle, and it goes dark from its end
                let thin = 1.0 - k as f32 / 7.5;
                let hot = colour * (left * thin);
                if part > 0.0 {
                    canvas.strip(true, w[0], w[0].lerp(w[1], part), 0.13 * thin, hot, hot * 0.85);
                }
            }
        }
    });
}

/// How much of its light a blast still gives when there are so many bits already: many at once, or at three times
/// the speed, would add up to white, and nobody could see whom they hit.
pub fn calm(bits: usize) -> f32 {
    (1.0 - (bits as f32 - 120.0) / 400.0).clamp(0.25, 1.0)
}

/// The heart of a blast: a star of light for an instant, and fire that rolls out of it.
pub fn blast(fx: &mut Effects, at: Vec3, radius: f32, fires: u32, ground: bool) {
    let turn = fx.chance() * TAU;
    let core = at + Vec3::Y * 0.1;
    let calm = calm(fx.bits());
    let fires = (fires as f32 * calm).ceil() as u32;
    fx.bit(Bit {
        at: core,
        life: 0.12,
        size: (radius * 1.15, radius * 0.6),
        colour: HOT * (2.4 * calm),
        look: Look::Star,
        turn,
        ..default()
    });
    fx.bit(Bit { at: core, life: 0.18, size: (radius * 1.1, radius * 0.5), colour: FIRE.mix(&HOT, 0.4) * (1.5 * calm), ..default() });
    // it is over before what is thrown up has come down again, and smaller, so that this is seen
    for _ in 0..fires {
        let (way, which) = (fx.any(), (fx.chance() * 8.0) as u32);
        let (turn, spin, life) = (fx.chance() * TAU, fx.between(-1.0, 1.0), fx.between(0.26, 0.46));
        fx.bit(Bit {
            at: at + way * radius * 0.16 + Vec3::Y * 0.05,
            speed: Vec3::new(way.x, way.y.abs() * 0.9 + 0.5, way.z) * radius * 1.3,
            life,
            size: (radius * 0.22, radius * 0.42),
            colour: rgb(1.9, 1.6, 1.4).with_alpha(0.85),
            look: Look::Blaze,
            turn,
            spin,
            drag: 3.0,
            which,
            ..default()
        });
    }
    if ground {
        fx.flash(at, 0.5 + radius * 1.2, FIRE * (0.6 * calm), 0.30);
        fx.mark(Look::Soot, at, radius * 0.95, LinearRgba::new(0.006, 0.005, 0.008, 0.8), 9.0);
    }
}

/// The air that a blast pushes out before it: a soft ring over the ground, that gets wider and thinner.
pub fn shock(fx: &mut Effects, at: Vec3, to: f32, colour: LinearRgba, life: f32) {
    let at = at.with_y(at.y.max(OVER));
    let colour = colour * calm(fx.bits());
    fx.show(life, move |canvas, t| {
        let eased = 1.0 - (1.0 - t).powi(3);
        let wide = 0.12 + (0.38 * to).min(0.5) * eased;
        canvas.ring(true, at, to * eased - wide * 0.4, wide, colour * ((1.0 - t) * (1.0 - t)));
    });
}

/// Drops of something molten, that are thrown and glow until they lie there.
pub fn drops(fx: &mut Effects, at: Vec3, n: u32, way: Vec3, wide: f32, size: f32, colour: LinearRgba) {
    for _ in 0..n {
        let off = fx.any() * wide;
        let speed = way * fx.between(0.6, 1.15) + off.with_y(off.y.abs() * 0.5);
        let (big, life) = (size * fx.between(0.6, 1.3), fx.between(0.5, 0.95));
        fx.bit(Bit {
            at,
            speed,
            fall: 8.0,
            life,
            size: (big * 1.6, big * 0.7),
            colour: (colour.mix(&HOT, 0.5) * 5.0).with_alpha(1.0),
            to: Some(colour * 3.5),
            streak: 0.045,
            drag: 0.5,
            ..default()
        });
    }
}
