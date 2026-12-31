//! Sparks, smoke, fire, splinters, beams and marks on the ground, all drawn on the canvas.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::canvas::{Canvas, Look};

/// What glows in the hollow ones.
pub const ROSE: LinearRgba = LinearRgba::rgb(1.0, 0.07, 0.30);

pub fn rgb(r: f32, g: f32, b: f32) -> LinearRgba {
    LinearRgba::rgb(r, g, b)
}

pub const CYAN: LinearRgba = LinearRgba::rgb(0.1, 0.75, 1.0);
pub const EMBER: LinearRgba = LinearRgba::rgb(1.0, 0.28, 0.04);
/// Fire so hot that it is blue.
pub const BLUE: LinearRgba = LinearRgba::rgb(0.10, 0.40, 1.0);
pub const FIRE: LinearRgba = LinearRgba::rgb(1.0, 0.30, 0.03);
/// The surge: the yellow of lightning, not the orange of theirs.
pub const SURGE: LinearRgba = LinearRgba::rgb(1.0, 0.78, 0.22);
pub const VIOLET: LinearRgba = LinearRgba::rgb(0.55, 0.4, 1.0);
pub const POISON: LinearRgba = LinearRgba::rgb(0.35, 1.0, 0.12);
pub const FROST: LinearRgba = LinearRgba::rgb(0.55, 0.88, 1.0);
pub const HEAL: LinearRgba = LinearRgba::rgb(0.3, 1.0, 0.55);

#[derive(Clone, Copy)]
pub struct Bit {
    pub at: Vec3,
    pub speed: Vec3,
    pub fall: f32,
    pub age: f32,
    pub life: f32,
    pub size: (f32, f32),
    pub colour: LinearRgba,
    /// What the colour turns into.
    pub to: Option<LinearRgba>,
    pub light: bool,
    pub look: Look,
    pub turn: f32,
    pub spin: f32,
    /// Drawn as a streak along its way this long, in seconds of travel.
    pub streak: f32,
    /// How much the air slows it.
    pub drag: f32,
    /// Which of the films of fire it is.
    pub which: u32,
}

impl Default for Bit {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            speed: Vec3::ZERO,
            fall: 0.0,
            age: 0.0,
            life: 0.5,
            size: (0.1, 0.0),
            colour: LinearRgba::WHITE,
            to: None,
            light: true,
            look: Look::Soft,
            turn: 0.0,
            spin: 0.0,
            streak: 0.0,
            drag: 1.8,
            which: 0,
        }
    }
}

struct Beam {
    points: Vec<Vec3>,
    /// It comes to a point.
    ray: bool,
    width: f32,
    colour: LinearRgba,
    age: f32,
    life: f32,
}

struct Wave {
    at: Vec3,
    from: f32,
    to: f32,
    width: f32,
    colour: LinearRgba,
    age: f32,
    life: f32,
}

/// Something left on the ground, or a light that falls on it.
struct Mark {
    at: Vec3,
    look: Look,
    size: f32,
    turn: f32,
    colour: LinearRgba,
    light: bool,
    age: f32,
    life: f32,
}

/// Ember on its way from a dead creature to the reactor.
struct Mote {
    at: Vec3,
    speed: Vec3,
    age: f32,
}

/// Light on the ground is drawn this high up: over the raised hexes, which would cut it off.
pub const OVER: f32 = 0.24;

/// When smoke comes out of a ball of fire, as a part of its time.
const SMOKES: f32 = 0.55;

/// More than this many at once and new ones are left out.
const MOST: usize = 1300;
const MOST_MARKS: usize = 70;
const MOST_MOTES: usize = 90;
const MOST_SHOWS: usize = 160;

#[derive(Resource)]
pub struct Effects {
    bits: Vec<Bit>,
    beams: Vec<Beam>,
    waves: Vec<Wave>,
    marks: Vec<Mark>,
    motes: Vec<Mote>,
    shows: Vec<Show>,
    /// Small fires on the ground: where, how long still, and how long in all.
    fires: Vec<(Vec3, f32, f32)>,
    /// Where ember goes.
    pub home: Vec3,
    /// Something will happen in so many seconds.
    later: Vec<(f32, Later)>,
    /// What a tower, a shot or a cloud has to remember from one picture to the next, by its id.
    /// Each has its own use for it. With a new mission it is all forgotten.
    pub kept: HashMap<u32, [f32; 6]>,
    luck: u32,
    pub shake: f32,
    /// How many of the dead fall just now: the more there are, the less is made of each.
    pub falling: usize,
    /// Which shape the last strike from the sky had.
    pub struck: usize,
}

type Later = Box<dyn FnOnce(&mut Effects) + Send + Sync>;

/// Something with a look of its own, which draws itself: with what part of its time has passed.
struct Show {
    draw: Box<dyn FnMut(&mut Canvas, f32) + Send + Sync>,
    age: f32,
    life: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            bits: vec![],
            beams: vec![],
            waves: vec![],
            marks: vec![],
            motes: vec![],
            shows: vec![],
            fires: vec![],
            home: Vec3::ZERO,
            later: vec![],
            kept: HashMap::new(),
            luck: 0x1234_5678,
            shake: 0.0,
            falling: 0,
            struck: 0,
        }
    }
}

impl Effects {
    pub fn clear(&mut self) {
        *self = Self { luck: self.luck, struck: self.struck, ..default() };
    }

    /// How many sparks, puffs and splinters there are now.
    pub fn bits(&self) -> usize {
        self.bits.len()
    }

    /// How many bits there are now, and how many that draw themselves.
    #[cfg(test)]
    pub fn load(&self) -> (usize, usize) {
        (self.bits.len(), self.shows.len())
    }

    /// How much of the picture all bits cover, in squares of a hex.
    #[cfg(test)]
    pub fn spread(&self) -> f32 {
        self.bits.iter().map(|b| b.size.0.max(b.size.1).powi(2)).sum()
    }

    pub fn chance(&mut self) -> f32 {
        self.luck ^= self.luck << 13;
        self.luck ^= self.luck >> 17;
        self.luck ^= self.luck << 5;
        (self.luck >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn any(&mut self) -> Vec3 {
        Vec3::new(self.chance() - 0.5, self.chance() - 0.5, self.chance() - 0.5) * 2.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.chance()
    }

    pub fn bit(&mut self, bit: Bit) {
        if self.bits.len() < MOST {
            self.bits.push(bit);
        }
    }

    /// Does something in so many seconds.
    pub fn after(&mut self, time: f32, what: impl FnOnce(&mut Self) + Send + Sync + 'static) {
        self.later.push((time, Box::new(what)));
    }

    /// Draws something for so many seconds, each frame anew. It is told what part of them has passed.
    pub fn show(&mut self, life: f32, draw: impl FnMut(&mut Canvas, f32) + Send + Sync + 'static) {
        if self.shows.len() < MOST_SHOWS {
            self.shows.push(Show { draw: Box::new(draw), age: 0.0, life });
        }
    }

    pub fn beam(&mut self, points: Vec<Vec3>, width: f32, colour: LinearRgba, life: f32) {
        self.beams.push(Beam { points, ray: false, width, colour, age: 0.0, life });
    }

    pub fn ray(&mut self, from: Vec3, to: Vec3, width: f32, colour: LinearRgba, life: f32) {
        self.beams.push(Beam { points: vec![from, to], ray: true, width, colour, age: 0.0, life });
    }

    /// Lightning from here to there.
    pub fn bolt(&mut self, from: Vec3, to: Vec3, width: f32, colour: LinearRgba, life: f32) {
        let n = ((to - from).length() * if (to - from).length() > 3.0 { 4.0 } else { 9.0 }) as u32 + 3;
        let wild = ((to - from).length() * 0.10 + 0.03).min(0.24);
        let mut points = vec![from];
        for i in 1..n {
            let off = self.any() * wild;
            points.push(from.lerp(to, i as f32 / n as f32) + off);
        }
        points.push(to);
        // and a twig
        let (i, way) = ((self.chance() * n as f32) as usize, self.any() * 0.25);
        let twig = vec![points[i], points[i] + way * 0.6 + self.any() * 0.05, points[i] + way * 1.3];
        self.beam(twig, width * 0.6, colour, life);
        self.beam(points, width, colour, life);
    }

    pub fn wave(&mut self, at: Vec3, from: f32, to: f32, colour: LinearRgba, life: f32) {
        self.waves.push(Wave { at, from, to, width: 0.16, colour, age: 0.0, life });
    }

    pub fn mark(&mut self, look: Look, at: Vec3, size: f32, colour: LinearRgba, life: f32) {
        if self.marks.len() >= MOST_MARKS {
            self.marks.remove(0);
        }
        let turn = self.chance() * TAU;
        // each a little higher than the last, or they flicker
        let at = at + Vec3::Y * (0.012 + 0.008 * self.chance());
        self.marks.push(Mark { at, look, size, turn, colour, light: false, age: 0.0, life });
    }

    /// Light that falls on the ground for a moment.
    pub fn flash(&mut self, at: Vec3, size: f32, colour: LinearRgba, life: f32) {
        self.marks.push(Mark { at: at.with_y(at.y.max(OVER)), look: Look::Soft, size, turn: 0.0, colour, light: true, age: 0.0, life });
    }

    pub fn ember(&mut self, at: Vec3, n: u32) {
        for _ in 0..n {
            if self.motes.len() < MOST_MOTES {
                let speed = self.any() * 1.3 + Vec3::Y * 2.2;
                let age = -0.25 * self.chance();
                self.motes.push(Mote { at, speed, age });
            }
        }
    }

    pub fn sparks(&mut self, at: Vec3, n: u32, speed: f32, colour: LinearRgba) {
        for _ in 0..n {
            let way = (self.any() + Vec3::Y * 0.6) * speed;
            let life = 0.2 + 0.3 * self.chance();
            self.bit(Bit { at, speed: way, fall: 5.0, life, size: (0.05, 0.02), colour: colour * 4.0, streak: 0.05, ..default() });
        }
    }

    /// A shot that glances off thick iron: a few white sparks, and one streak that flies on.
    pub fn glance(&mut self, at: Vec3) {
        let at = at + self.any() * Vec3::new(0.22, 0.08, 0.22);
        let hot = rgb(1.0, 0.86, 0.55);
        self.bit(Bit { at, life: 0.13, size: (0.36, 0.12), colour: hot * 2.6, look: Look::Star, ..default() });
        for n in 0..6 {
            let way = self.any();
            let speed = Vec3::new(way.x, 0.5 + 0.5 * way.y.abs(), way.z) * if n == 0 { 5.5 } else { 2.6 };
            let life = self.between(0.22, 0.45);
            self.bit(Bit { at, speed, fall: 6.0, life, size: (0.07, 0.025), colour: hot * 4.5, streak: 0.09, drag: 0.6, ..default() });
        }
    }

    /// Splinters that fly, tumble and come to rest.
    pub fn shards(&mut self, at: Vec3, n: u32, speed: f32, size: f32, colour: LinearRgba) {
        for _ in 0..n {
            let way = self.any();
            let (turn, spin) = (self.chance() * TAU, (self.chance() - 0.5) * 26.0);
            let (big, life) = (size * self.between(0.5, 1.3), self.between(0.7, 1.4));
            self.bit(Bit {
                at: at + way * size,
                speed: Vec3::new(way.x, way.y.abs() * 1.1 + 0.7, way.z) * speed,
                fall: 8.0,
                life,
                size: (big, big * 0.7),
                colour,
                light: false,
                look: Look::Shard,
                turn,
                spin,
                drag: 0.7,
                ..default()
            });
        }
    }

    pub fn smoke(&mut self, at: Vec3, n: u32, radius: f32, colour: LinearRgba) {
        for i in 0..n {
            let way = self.any();
            let (turn, spin) = (self.chance() * TAU, (self.chance() - 0.5) * 1.4);
            let (life, rise) = (self.between(0.8, 1.6), self.between(0.4, 0.9));
            self.bit(Bit {
                at: at + way * radius * 0.4 + Vec3::Y * 0.1,
                speed: way * radius * 0.6 + Vec3::Y * rise,
                life,
                size: (radius * 0.35, radius * 0.85),
                colour,
                light: false,
                look: if i % 2 == 0 { Look::Smoke } else { Look::Smoke2 },
                turn,
                spin,
                ..default()
            });
        }
    }

    /// Flames that roll outwards and cool: white, then `colour`, then a dark red of it.
    pub fn flames(&mut self, at: Vec3, n: u32, radius: f32, colour: LinearRgba) {
        let (before, part) = (self.bits.len(), self.room());
        self.roll(at, n, radius * part, colour);
        self.bits.iter_mut().skip(before).for_each(|b| b.life *= part);
    }

    /// Where many die fire is smaller and sooner over, or those that still walk there couldn't be seen.
    pub fn room(&self) -> f32 {
        (1.0 - 0.045 * self.falling.saturating_sub(4) as f32).max(0.5)
    }

    fn roll(&mut self, at: Vec3, n: u32, radius: f32, colour: LinearRgba) {
        // (poison and light burn in their own colours)
        if colour.red > colour.green && colour.green > colour.blue * 1.5 {
            for i in 0..n.div_ceil(2) + 1 {
                let way = self.any();
                let (turn, spin) = (self.chance() * TAU, (self.chance() - 0.5) * 1.6);
                let life = self.between(0.45, 0.85);
                // (the first stays round what burns, or with few of them the fire would be beside it)
                let off = if i == 0 { 0.15 } else { 1.0 };
                self.bit(Bit {
                    at: at + way * radius * 0.25 * off,
                    speed: Vec3::new(way.x * off, way.y.abs() * 0.8 * off + 0.45, way.z * off) * radius * 1.25,
                    life,
                    size: (radius * 0.34, radius * 0.78),
                    colour: rgb(1.9, 1.7, 1.6).with_alpha(0.85),
                    look: Look::Blaze,
                    turn,
                    spin,
                    drag: 3.0,
                    which: i + (turn * 9.0) as u32,
                    ..default()
                });
            }
            return;
        }
        for _ in 0..n {
            let way = self.any();
            let (turn, spin) = (self.chance() * TAU, (self.chance() - 0.5) * 5.0);
            let life = self.between(0.28, 0.62);
            self.bit(Bit {
                at: at + way * radius * 0.22,
                speed: Vec3::new(way.x, way.y.abs() * 0.9 + 0.35, way.z) * radius * 2.3,
                life,
                size: (radius * 0.30, radius * 0.72),
                colour: (colour + rgb(0.35, 0.22, 0.08)) * 2.6,
                to: Some(rgb(colour.red * 0.7, colour.green * 0.28, colour.blue * 0.4)),
                look: Look::Fire,
                turn,
                spin,
                drag: 3.4,
                ..default()
            });
        }
    }

    /// A small fire that stands on the ground and licks up.
    pub fn lick(&mut self, at: Vec3, size: f32) {
        let (turn, life) = ((self.chance() - 0.5) * 0.7, self.between(0.45, 0.8));
        let (up, which) = (self.between(0.35, 0.75), (self.chance() * 2.0) as u32);
        self.bit(Bit {
            at: at + Vec3::Y * size * 0.45,
            speed: Vec3::Y * up,
            life,
            size: (size * 0.75, size * 0.5),
            colour: rgb(1.9, 1.4, 1.2).with_alpha(0.8),
            look: Look::Blaze,
            turn,
            streak: size * 0.55,
            drag: 0.6,
            which,
            ..default()
        });
    }

    /// Sets a spot on the ground on fire, for a second or two.
    pub fn kindle(&mut self, at: Vec3) {
        if self.fires.len() < 40 && self.fires.iter().all(|f| f.0.distance(at) > 0.22) {
            let time = self.between(1.4, 2.8);
            self.fires.push((at, time, time));
        }
    }

    /// The breath of a flamethrower: `way` is as long as it reaches, `wide` how far it spreads there.
    pub fn breath(&mut self, from: Vec3, way: Vec3, wide: f32, n: u32) {
        let far = way.length();
        let ahead = way.normalize_or_zero();
        for _ in 0..n {
            let life = self.between(0.42, 0.62);
            // (more of it in the middle than at the sides)
            let off = self.any() * self.chance().max(self.chance()) * wide;
            // fast out of the mouth, then the air stops it and it rolls and rises
            let speed = (way + off * far * 0.8) / life * self.between(1.25, 1.75);
            let (turn, which) = (self.chance() * TAU, (self.chance() * 2.0) as u32);
            let (big, spin) = (self.between(0.24, 0.42) * (0.6 + wide), (self.chance() - 0.5) * 3.0);
            let at = from + ahead * self.between(0.0, 0.12);
            self.bit(Bit {
                at,
                speed,
                fall: -1.1,
                life,
                size: (0.05, big),
                colour: rgb(2.4, 1.7, 1.4).with_alpha(0.72),
                look: Look::Blaze,
                turn,
                spin,
                streak: 0.075,
                drag: 2.6,
                which,
                ..default()
            });
        }
        // what doesn't burn is soot
        if self.chance() < n as f32 * 0.10 {
            let at = from + way * self.between(0.75, 1.0) + self.any() * wide * 0.4;
            let (turn, spin) = (self.chance() * TAU, self.chance() - 0.5);
            self.bit(Bit {
                at,
                speed: ahead * 0.5 + Vec3::Y * 0.9,
                life: 1.1,
                size: (0.16, 0.42),
                colour: LinearRgba::new(0.018, 0.015, 0.018, 0.42),
                light: false,
                look: Look::Smoke,
                turn,
                spin,
                ..default()
            });
        }
    }

    /// `at` is where it goes off; the ground under it burns if it is near enough.
    pub fn explosion(&mut self, at: Vec3, radius: f32, colour: LinearRgba) {
        let turn = self.chance() * TAU;
        self.bit(Bit {
            at: at + Vec3::Y * 0.1,
            life: 0.13,
            size: (radius * 1.7, radius * 1.0),
            colour: (colour + rgb(0.5, 0.4, 0.3)) * 2.2,
            look: Look::Star,
            turn,
            ..default()
        });
        self.bit(Bit { at, life: 0.2, size: (radius * 1.3, radius * 0.6), colour: (colour + rgb(0.35, 0.22, 0.12)) * 1.3, ..default() });
        self.smoke(at, (2.0 + radius * 3.0) as u32, radius, LinearRgba::new(0.075, 0.065, 0.08, 0.7));
        self.flames(at, (5.0 + radius * 7.0) as u32, radius, colour);
        self.shards(at, (radius * 5.0) as u32, 1.4 + radius * 1.5, 0.05 + radius * 0.025, LinearRgba::new(0.05, 0.04, 0.055, 1.0));
        self.sparks(at, (radius * 9.0) as u32, 1.4 + radius * 1.7, colour);
        self.wave(at, radius * 0.2, radius * 1.15, colour * 2.0, 0.3);
        if at.y < 0.5 {
            let ground = at.with_y(at.y.min(0.05));
            self.flash(ground, radius * 2.4, colour * 1.1, 0.35);
            self.mark(Look::Soot, ground, radius * 0.95, LinearRgba::new(0.006, 0.005, 0.008, 0.8), 9.0);
        }
    }

    /// Less of all that has come since there were so many.
    pub fn calm(&mut self, since: usize, part: f32) {
        for b in self.bits.iter_mut().skip(since) {
            b.life *= part;
            b.size = (b.size.0 * part, b.size.1 * part);
        }
    }

    /// The heart of something very large bursts out of its back: all of it goes straight up, and rains down again.
    pub fn erupts(&mut self, at: Vec3, colour: LinearRgba) {
        let ground = at.with_y(0.02);
        self.flames(at, 5, 0.75, colour);
        self.flash(ground, 4.2, colour * 1.2, 0.8);
        self.mark(Look::Soot, ground, 1.5, LinearRgba::new(0.004, 0.003, 0.006, 0.6), 20.0);
        self.wave(ground, 0.4, 2.6, colour * 1.6, 0.5);
        self.shake = self.shake.max(1.1);
        // a pillar that shoots up and gets thinner
        self.show(1.0, move |canvas, t| {
            let up = 4.6 * (1.0 - (1.0 - t).powi(4));
            let out = (1.0 - t) * (1.0 - t * t);
            let wide = 0.62 * (1.0 - 0.75 * t) * (1.0 + 0.12 * (t * 70.0).sin());
            let (top, hot) = (at + Vec3::Y * up, rgb(1.0, 0.86, 0.60));
            canvas.taper(at, top, (wide * 1.6, wide * 0.5), colour * (2.0 * out), colour * (0.1 * out));
            canvas.taper(at, at.lerp(top, 0.8), (wide * 0.6, wide * 0.1), hot * (3.0 * out), hot * (0.2 * out));
            canvas.spot(true, at, 0.9 * (1.0 - 0.5 * t), colour * (1.6 * out));
        });
        // plates of its back are thrown up with it
        for _ in 0..12 {
            let way = self.any();
            let (big, turn, spin, up) = (self.between(0.12, 0.26), self.chance() * TAU, way.y * 9.0, self.between(5.0, 8.0));
            self.bit(Bit {
                at,
                speed: Vec3::new(way.x * 1.5, up, way.z * 1.5),
                fall: 9.0,
                life: 1.7,
                size: (big, big * 0.8),
                colour: LinearRgba::new(0.16, 0.14, 0.17, 1.0),
                light: false,
                look: Look::Shard,
                turn,
                spin,
                drag: 0.2,
                ..default()
            });
        }
        for n in 0..14 {
            self.after(n as f32 * 0.055, move |fx| {
                let strong = 1.0 - n as f32 / 20.0;
                for i in 0..5 {
                    let (way, up) = (fx.any(), fx.between(7.0, 10.0) * strong);
                    fx.bit(Bit {
                        at,
                        speed: Vec3::new(way.x * 0.55, up, way.z * 0.55),
                        fall: 9.0,
                        life: up / 9.0 * 2.0,
                        size: (0.12, 0.05),
                        colour: if i == 0 { rgb(1.0, 0.85, 0.5) * 3.4 } else { rgb(1.0, 0.40, 0.06) * 2.8 },
                        streak: 0.045,
                        drag: 0.1,
                        ..default()
                    });
                }
                if n % 3 == 0 {
                    fx.ember(at + Vec3::Y * 0.8, 7);
                    fx.smoke(at + Vec3::Y * 0.4, 1, 0.8, LinearRgba::new(0.10, 0.09, 0.10, 0.5));
                }
            });
        }
    }

    /// Something very large comes apart, and all the ember it had eaten springs out of it.
    pub fn end(&mut self, at: Vec3, colour: LinearRgba) {
        self.explosion(at, 1.35, colour);
        self.shards(at, 26, 4.2, 0.15, LinearRgba::new(0.16, 0.14, 0.17, 1.0));
        let ground = at.with_y(0.02);
        for (n, wide) in [(0.0, 2.6), (0.14, 4.4)] {
            self.waves.push(Wave { at: ground, from: 0.3, to: wide, width: 0.30, colour: colour * 2.4, age: -n, life: 0.8 });
        }
        for i in 0..9 {
            let a = i as f32 / 9.0 * TAU + self.chance() * 0.3;
            let far = self.between(1.6, 3.2);
            let to = at + Vec3::new(a.cos(), self.between(0.0, 0.5), a.sin()) * far;
            let width = self.between(0.08, 0.30);
            self.ray(at, to, width, colour * 1.6, 0.4);
        }
        self.flash(ground, 5.0, colour * 1.1, 0.6);
        self.mark(Look::Soot, ground, 1.9, LinearRgba::new(0.004, 0.003, 0.006, 0.6), 20.0);
        self.shake = self.shake.max(1.1);
        // the fountain: it rises, bends over and rains down all round
        for n in 0..16 {
            self.after(0.10 + n as f32 * 0.07, move |fx| {
                let strong = 1.0 - n as f32 / 22.0;
                for i in 0..5 {
                    let a = fx.chance() * TAU;
                    let out = fx.between(0.3, 1.25);
                    let up = fx.between(5.2, 7.6) * strong;
                    fx.bit(Bit {
                        at: ground + Vec3::Y * 0.25,
                        speed: Vec3::new(a.cos() * out, up, a.sin() * out),
                        fall: 7.5,
                        life: up / 7.5 * 2.0,
                        size: (0.10, 0.05),
                        colour: if i == 0 { rgb(1.0, 0.85, 0.5) * 3.4 } else { rgb(1.0, 0.52, 0.10) * 2.8 },
                        look: if i % 2 == 0 { Look::Shard } else { Look::Soft },
                        turn: a,
                        spin: 9.0,
                        drag: 0.15,
                        ..default()
                    });
                }
                if n % 3 == 0 {
                    fx.ember(ground + Vec3::Y * 0.8, 7);
                }
            });
        }
    }
}

fn run(mut fx: ResMut<Effects>, mut canvas: ResMut<Canvas>, time: Res<Time>) {
    let dt = time.delta_secs();
    let fx = &mut *fx;
    fx.shake = (fx.shake - dt * 2.4).max(0.0);

    fx.later.iter_mut().for_each(|l| l.0 -= dt);
    let (now, later): (Vec<_>, _) = std::mem::take(&mut fx.later).into_iter().partition(|l| l.0 <= 0.0);
    fx.later = later;
    now.into_iter().for_each(|(_, what)| what(fx));

    fx.shows.retain_mut(|s| {
        s.age += dt;
        let there = s.age < s.life;
        if there {
            (s.draw)(&mut canvas, s.age / s.life);
        }
        there
    });

    let mut fires = std::mem::take(&mut fx.fires);
    fires.retain_mut(|(at, left, whole)| {
        *left -= dt;
        let there = (*left / *whole * 2.0).clamp(0.0, 1.0);
        canvas.pool(true, at.with_y(at.y + 0.02), 0.42, FIRE * 0.30 * there);
        if fx.chance() < dt * 9.0 {
            let off = fx.any() * Vec3::new(0.09, 0.0, 0.09);
            fx.lick(*at + off, 0.13 + 0.13 * there);
        }
        if *left <= 0.0 {
            fx.mark(Look::Soot, *at, 0.24, LinearRgba::new(0.006, 0.005, 0.008, 0.55), 5.0);
        }
        *left > 0.0
    });
    fx.fires = fires;

    fx.marks.retain_mut(|m| {
        m.age += dt;
        let t = m.age / m.life;
        if t >= 1.0 {
            return false;
        }
        if m.light {
            canvas.decal(true, m.look, m.at, m.size, m.turn, (m.colour * ((1.0 - t) * (1.0 - t))).with_alpha(1.0));
        } else {
            let there = (m.age * 9.0).min(1.0) * ((1.0 - t) * 3.0).min(1.0);
            canvas.decal(false, m.look, m.at, m.size, m.turn, m.colour.with_alpha(m.colour.alpha * there));
        }
        true
    });
    let mut smokes = vec![];
    fx.bits.retain_mut(|b| {
        let before = b.age;
        b.age += dt;
        b.speed.y -= b.fall * dt;
        b.speed *= 1.0 - (b.drag * dt).min(0.5);
        b.at += b.speed * dt;
        if b.at.y < 0.02 && b.fall > 0.0 {
            b.at.y = 0.02;
            b.speed = Vec3::new(b.speed.x * 0.6, b.speed.y.abs() * 0.4, b.speed.z * 0.6);
            b.spin *= 0.5;
        }
        b.turn += b.spin * dt;
        let t = b.age / b.life;
        if t >= 1.0 {
            return false;
        }
        // things thrown out are fast at first: they also grow fast at first
        let size = b.size.0
            + (b.size.1 - b.size.0)
                * if matches!(b.look, Look::Soft | Look::Blaze) {
                    t.powf(if b.look == Look::Soft { 1.0 } else { 0.8 })
                } else {
                    1.0 - (1.0 - t) * (1.0 - t)
                };
        if b.look == Look::Blaze {
            // a ball of fire turns into smoke before it is gone
            if b.streak == 0.0 && b.life > 0.2 && b.size.1 > 0.12 && before < b.life * SMOKES && b.age >= b.life * SMOKES {
                smokes.push((b.at, b.speed, size, b.turn, b.which));
            }
            let along = b.speed * b.streak;
            canvas.blaze(b.at, size, b.turn, along, t, b.which, b.colour);
            // the air round it glows, as long as it is hot
            let hot = (1.0 - t * 1.35).max(0.0);
            let glow = if b.colour.blue > b.colour.red * 2.0 { BLUE } else { FIRE };
            canvas.spot(true, b.at, size * 1.5, glow * (0.34 * hot * b.colour.alpha));
            return true;
        }
        let colour = b.to.map_or(b.colour, |to| b.colour.mix(&to, (t * 1.5).min(1.0)));
        if b.light {
            let out = (1.0 - t) * (1.0 - t).sqrt();
            let colour = (colour * out).with_alpha(1.0);
            if b.streak > 0.0 {
                canvas.line(true, b.at - b.speed * b.streak, b.at, size, colour * 0.1, colour);
            } else {
                canvas.stamp(true, b.look, b.at, size, b.turn, colour);
            }
        } else {
            // splinters stay whole until the end, smoke thins all the time
            let there = if b.look == Look::Shard { ((1.0 - t) * 5.0).min(1.0) } else { (1.0 - t) * (t * 12.0).min(1.0) };
            canvas.stamp(false, b.look, b.at, size, b.turn, colour.with_alpha(colour.alpha * there));
        }
        true
    });
    for (at, speed, size, turn, which) in smokes {
        fx.bit(Bit {
            at,
            speed: speed * 0.5 + Vec3::Y * 0.45,
            life: 0.62,
            size: (size * 0.80, size * 1.20),
            colour: LinearRgba::new(0.42, 0.39, 0.42, 0.60),
            light: false,
            look: if which.is_multiple_of(2) { Look::Smoke } else { Look::Smoke2 },
            turn,
            spin: 0.5,
            drag: 1.5,
            ..default()
        });
    }
    let home = fx.home;
    let mut arrived = 0;
    fx.motes.retain_mut(|m| {
        m.age += dt;
        if m.age < 0.0 {
            return true;
        }
        let to = home + Vec3::Y * 0.4 - m.at;
        // first they float, then they are drawn in
        let pull = ((m.age - 0.35) * 2.2).clamp(0.0, 1.0);
        let want = to.normalize_or_zero() * (3.0 + 7.0 * pull);
        m.speed = m.speed.lerp(want, (pull * dt * 7.0).min(1.0)) * (1.0 - (1.0 - pull) * (2.4 * dt).min(0.5));
        m.at += m.speed * dt;
        if to.length() < 0.3 || m.age > 4.0 {
            arrived += 1;
            return false;
        }
        canvas.line(true, m.at - m.speed * 0.045, m.at, 0.05, EMBER * 0.1, rgb(1.0, 0.45, 0.08) * 1.8);
        canvas.spot(true, m.at, 0.13, EMBER * 0.45);
        // a dark edge, so that it is seen before fire too
        canvas.stamp(false, Look::Shard, m.at, 0.125, m.age * 5.0, rgb(0.03, 0.01, 0.0).with_alpha(1.0));
        canvas.stamp(false, Look::Shard, m.at, 0.092, m.age * 5.0, rgb(1.6, 0.85, 0.22).with_alpha(1.0));
        true
    });
    for _ in 0..arrived {
        let at = home + Vec3::Y * 0.4;
        fx.bit(Bit { at, life: 0.22, size: (0.32, 0.12), colour: rgb(1.0, 0.5, 0.12) * 0.7, look: Look::Star, ..default() });
    }
    fx.beams.retain_mut(|b| {
        b.age += dt;
        let t = b.age / b.life;
        if t >= 1.0 {
            return false;
        }
        let out = (1.0 - t) * (1.0 - t);
        if b.ray {
            canvas.ray(b.points[0], b.points[1], b.width * (1.0 + t), b.colour * out);
            canvas.ray(b.points[0], b.points[1], b.width * 0.4, LinearRgba::WHITE * out * 2.0);
            return true;
        }
        for w in b.points.windows(2) {
            canvas.line(true, w[0], w[1], b.width * (1.0 + t), b.colour * out, b.colour * out);
            canvas.line(true, w[0], w[1], b.width * 0.35, LinearRgba::WHITE * out * 3.0, LinearRgba::WHITE * out * 3.0);
        }
        true
    });
    fx.waves.retain_mut(|w| {
        w.age += dt;
        let t = w.age / w.life;
        if t >= 1.0 {
            return false;
        }
        if t > 0.0 {
            let eased = 1.0 - (1.0 - t) * (1.0 - t);
            canvas.ring(true, w.at.with_y(w.at.y.max(OVER)), w.from + (w.to - w.from) * eased, w.width, w.colour * (1.0 - t));
        }
        true
    });
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Effects>().add_systems(PostUpdate, run.before(crate::canvas::show));
}
