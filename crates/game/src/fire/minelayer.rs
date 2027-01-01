//! The minelayer: it flicks mines on their way. They tumble there, dig themselves in, and once they are
//! armed they lie there and blink.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::Mine;

use super::smoke::{self, EARTH, HOT};
use super::way::fades;
use super::{Landed, Make, mortar};
use crate::aim;
use crate::board::world;
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const AMBER: LinearRgba = LinearRgba::rgb(1.0, 0.45, 0.04);
const RED: LinearRgba = LinearRgba::rgb(1.0, 0.08, 0.03);
/// The spark of the ones that stun. (What tells it from the coil's is that it runs over the ground, in a ring.)
const SPARK: LinearRgba = LinearRgba::rgb(0.62, 0.30, 1.0);
const ICE: LinearRgba = LinearRgba::rgb(0.74, 0.92, 1.0);
const RIME: LinearRgba = LinearRgba::new(0.50, 0.78, 0.95, 0.26);

/// Seconds from where it is first seen until it is armed: thrown, or a bomb that stays where it fell. And the
/// part of the first that it flies.
const WHOLE: (f32, f32) = (aim::FLIES, 0.3);
const FLIES: f32 = 0.76;

/// What is known of a mine since it was first seen.
pub struct Laid {
    pub make: Make,
    pub at: Vec3,
    /// The mouth it came out of; one that was a bomb has none.
    from: Option<Vec3>,
    /// What it has done already: flown, dug itself in, been armed.
    stage: u8,
}

/// The colour of its lamp.
fn lamp(make: &Make) -> LinearRgba {
    match (make.kind, make.path) {
        (Tower::Minelayer, Some(0)) => RED,
        (Tower::Minelayer, Some(1)) => SPARK,
        (Tower::Minelayer, Some(_)) => ICE,
        (Tower::Minelayer, None) => AMBER,
        _ => RED,
    }
}

/// How large it is, and how often it turns over on its way.
fn body(make: &Make) -> (f32, f32) {
    match (make.kind, make.path) {
        (Tower::Minelayer, Some(0)) => (1.6, 1.0),
        (Tower::Minelayer, Some(1)) => (1.0, 3.0),
        (Tower::Minelayer, Some(2)) => (1.2, 2.0),
        (Tower::Minelayer, None) => (0.90 + 0.07 * f32::from(make.level), 2.0),
        _ => (1.1, 2.0),
    }
}

fn heavy(make: &Make) -> bool {
    (make.kind, make.path) == (Tower::Minelayer, Some(0))
}

impl Laid {
    pub fn new(make: Make, from: Option<Vec3>, at: Vec3) -> Self {
        Self { make, at, from, stage: 0 }
    }

    /// It looks as it did on its slip.
    pub fn model(&self) -> &'static str {
        match (self.make.kind, self.make.path) {
            (Tower::Minelayer, Some(1)) => "mine_shock",
            (Tower::Minelayer, Some(2)) => "mine_cryo",
            _ => "mine",
        }
    }

    /// Which part of the time until it is armed has passed.
    fn part(&self, arming: f32) -> f32 {
        1.0 - (arming / if self.from.is_some() { WHOLE.0 } else { WHOLE.1 }).clamp(0.0, 1.0)
    }

    /// Where it is on its arc.
    fn arc(&self, from: Vec3, part: f32) -> Vec3 {
        // (a throw, not a drop: the heavy ones go up highest, or they would seem to weigh nothing)
        let (least, more) = if heavy(&self.make) { (0.95, 0.20) } else { (0.62, 0.16) };
        from.lerp(self.at, part) + Vec3::Y * (4.0 * part * (1.0 - part) * (least + more * from.distance(self.at)))
    }

    /// How it is seen so many seconds before it is armed.
    pub fn place(&self, arming: f32) -> Transform {
        let (size, turns) = body(&self.make);
        let part = self.part(arming);
        let heading = Quat::from_rotation_y((self.at.x * 7.0 + self.at.z * 3.0) % TAU);
        // on the ground it screws itself in, a little deeper than it will lie
        let dug = self.from.map_or(part, |_| ((part - FLIES) / (1.0 - FLIES)).clamp(0.0, 1.0));
        // (a heavy one comes down hard: it hops once, rocks, and lies there)
        let (hop, rocks, spins) = if heavy(&self.make) { (0.10, 0.30, 0.6) } else { (-0.02, 0.0, 4.0) };
        let rock = Quat::from_rotation_x(rocks * (1.0 - dug) * (dug * 9.0).sin());
        let still = Transform::from_translation(self.at + Vec3::Y * (0.05 * (1.0 - dug) + hop * (dug * PI).sin()))
            .with_rotation(heading * Quat::from_rotation_y((1.0 - dug) * (1.0 - dug) * spins) * rock)
            .with_scale(Vec3::splat(size));
        let Some(from) = self.from.filter(|_| part < FLIES) else { return still };
        let flown = part / FLIES;
        let over = (self.at - from).with_y(0.0).cross(Vec3::Y).normalize_or(Vec3::X);
        let tumble = Quat::from_axis_angle(over, -(1.0 - flown) * turns * TAU);
        // (it is nearer up there, and should be seen)
        let scale = still.scale * (1.0 + 0.45 * (flown * PI).sin());
        Transform { translation: self.arc(from, flown), rotation: tumble * still.rotation, scale }
    }

    /// What is seen round it until it is armed: the dots of its arc, and the ring that closes on it.
    pub fn draw(&self, canvas: &mut Canvas, arming: f32) {
        let (part, light) = (self.part(arming), lamp(&self.make));
        let size = body(&self.make).0;
        if let Some(from) = self.from {
            let flown = part / FLIES;
            if flown < 1.0 {
                // its shadow waits where it will come down, and gets larger and darker
                let dark = LinearRgba::new(0.0, 0.0, 0.0, 0.20 + 0.50 * flown);
                canvas.pool(false, self.at + Vec3::Y * 0.02, size * (0.14 + 0.20 * flown), dark);
            }
            // what it leaves in the air lies behind it, and so does its glow
            canvas.lying(|canvas| {
                // (all of it farther away than the mine, or it would cut through that)
                let tail = |i: usize| self.arc(from, (flown - 0.05 - 0.34 * i as f32 / 8.0).clamp(0.0, 1.0));
                let tail: Vec<Vec3> = (0..=8).map(|i| canvas.behind(tail(i), 0.22 * size)).collect();
                // (all of that is gone when it is armed)
                let ends = (1.0 / FLIES - flown).clamp(0.0, 0.25) * 4.0;
                if ends > 0.0 {
                    canvas.glow(8, |i| {
                        let k = i as f32 / 8.0;
                        (tail[i], 0.15 * size * (1.0 - k) * (8.0 * k).min(1.0), light * (1.5 * (1.0 - k) * ends))
                    });
                }
                for n in 1..=9 {
                    let dot = n as f32 / 10.0;
                    let ago = flown - dot;
                    if ago > 0.12 && ago < 0.62 {
                        let left = 1.0 - ago / 0.62;
                        // (dashes, pointed at both ends)
                        let (back, front) = (self.arc(from, dot - 0.03), self.arc(from, dot + 0.02));
                        let (middle, wide) = (back.lerp(front, 0.6), 0.09 * size.sqrt() * (0.4 + 0.6 * left));
                        let light = light * (2.6 * left * ends);
                        canvas.taper(back, middle, (0.0, wide), light * 0.4, light);
                        canvas.taper(middle, front, (wide, 0.0), light, light);
                    }
                }
                if flown < 1.0 {
                    let behind = canvas.behind(self.arc(from, flown), 0.22 * size);
                    canvas.spot(true, behind, 0.24 * size, light * (0.8 * ((1.0 - flown) * 4.0).min(1.0)));
                }
            });
        }
        let close = ((part - FLIES) / (1.0 - FLIES)).clamp(0.0, 1.0);
        if close > 0.0 && close < 1.0 {
            // with a click at each third of its turn
            let steps = (close * 3.0).ceil() / 3.0;
            let ground = self.at.with_y(self.at.y.max(OVER));
            let far = 0.12 * size + 0.30 * (1.0 - steps);
            for n in 0..3 {
                let a = (n as f32 + steps * 0.5) * TAU / 3.0;
                let arc = |k: f32| ground + Vec3::new((a + k).cos(), 0.0, (a + k).sin()) * far;
                for k in [-0.7, -0.25, 0.2] {
                    canvas.strip(true, arc(k), arc(k + 0.45), 0.045, light * 2.0, light * 2.0);
                }
            }
        }
    }

    /// What it does once, as soon as it is time for it.
    pub fn moves(&mut self, fx: &mut Effects, arming: f32) {
        let (part, light) = (self.part(arming), lamp(&self.make));
        let size = body(&self.make).0;
        if self.stage == 0 && (part >= FLIES || self.from.is_none()) {
            self.stage = 1;
            if (self.make.kind, self.make.path) == (Tower::Minelayer, Some(2)) {
                // the ground freezes round it
                crystals(fx, self.at, 0.26, 7);
                fx.mark(Look::Soot, self.at, 0.36, RIME, 1.6);
                smoke::blown(fx, self.at + Vec3::Y * 0.05, Vec3::Y * 0.12, 2, 0.20, LinearRgba::new(0.62, 0.76, 0.86, 0.35));
                fx.shards(self.at, 3, 1.4, 0.035, LinearRgba::new(0.62, 0.80, 0.90, 0.9));
            } else if heavy(&self.make) {
                // one hears it: the ground gives way, and dust rolls off to all sides
                smoke::earth(fx, self.at, 0.55, 0.50, 9, EARTH);
                smoke::dust(fx, self.at, 0.70, 9, EARTH.with_alpha(0.55));
                smoke::shock(fx, self.at, 0.75, HOT * 0.7, 0.24);
                fx.mark(Look::Soot, self.at, 0.42, LinearRgba::new(0.02, 0.014, 0.014, 0.7), 3.0);
            } else {
                smoke::earth(fx, self.at, 0.28 * size, 0.30 * size, 6, EARTH);
                smoke::dust(fx, self.at, 0.34 * size, 4, EARTH.with_alpha(0.40));
                smoke::blown(fx, self.at + Vec3::Y * 0.05, Vec3::Y * 0.10, 2, 0.17 * size, EARTH.with_alpha(0.45));
            }
        }
        if self.stage == 1 && arming <= 0.0 {
            self.stage = 2;
            let at = self.at + Vec3::Y * 0.09 * size;
            fx.wave(self.at, 0.10 * size, 0.34 * size, light * 2.2, 0.22);
            fx.bit(Bit { at, life: 0.18, size: (0.26 * size, 0.05), colour: light * 3.0, look: Look::Star, ..default() });
        }
    }
}

/// A mine is flung off its slip: a spring lets go, dust jumps off the rails, and sparks where it left them.
pub fn fires(fx: &mut Effects, from: Vec3, to: Vec3, t: &Make) {
    let (size, light) = (body(t).0, lamp(t));
    let way = (to - from).with_y(0.0).normalize_or_zero() + Vec3::Y * 0.9;
    let (side, _) = super::round(way);
    fx.show(0.15, move |canvas, part| {
        let there = fades(part, 1.0);
        canvas.lying(|canvas| {
            for x in [-1.0, 1.0] {
                let rail = from + side * x * 0.13 * size - way * 0.10;
                canvas.tongue(rail, rail + way * 0.34 * size, 0.045 * size, light.mix(&HOT, 0.6) * (3.0 * there), light * (1.4 * there));
            }
        });
    });
    for x in [-1.0, 1.0] {
        smoke::blown(
            fx,
            from - Vec3::Y * 0.08,
            side * x * 0.16 * size,
            if heavy(t) { 2 } else { 1 },
            0.17 * size,
            smoke::WHITE.with_alpha(0.42),
        );
    }
    fx.sparks(from, if heavy(t) { 6 } else { 3 }, 1.8, light.mix(&HOT, 0.5));
}

/// How bright its lamp is now: each kind has its own beat.
fn blinks(make: &Make, now: f32) -> f32 {
    let on = |from: f32, to: f32, beat: f32| f32::from(u8::from((from..to).contains(&beat)));
    match (make.kind, make.path) {
        // slow and heavy
        (Tower::Minelayer, Some(0)) => ((now * 0.8).fract() * PI).sin().powi(6),
        // it can hardly wait
        (Tower::Minelayer, Some(1)) => on(0.0, 0.35, (now * 3.2).fract()),
        (Tower::Minelayer, Some(_)) => 0.5 + 0.5 * (now * 2.2).sin(),
        // twice, and a rest
        _ => on(0.0, 0.10, (now * 0.9).fract()) + on(0.18, 0.28, (now * 0.9).fract()),
    }
}

/// One that lies there, armed.
pub fn waits(canvas: &mut Canvas, m: &Mine, make: &Make, now: f32) {
    let (size, light) = (body(make).0, lamp(make));
    let blink = blinks(make, now + m.id as f32 * 0.37);
    canvas.spot(true, world(m.at, 0.07 * size), 0.10 * size, light * (0.3 + 1.7 * blink));
    canvas.pool(true, world(m.at, OVER), 0.26 * size, light * (0.05 + 0.20 * blink));
}

/// Somebody stepped on it.
pub fn bursts(fx: &mut Effects, l: &Landed, at: Vec3, radius: f32) {
    match (l.make.kind, l.make.path) {
        (Tower::Minelayer, Some(0)) => {
            // from below: a column, and then the ground falls back
            smoke::blast(fx, at, radius, 9, true);
            smoke::earth(fx, at, radius * 0.35, 1.9, 8, EARTH);
            smoke::earth(fx, at, radius * 0.9, 0.7, 10, EARTH);
            smoke::dust(fx, at, radius, 8, EARTH.with_alpha(0.42));
            smoke::cracks(fx, at, radius * 0.9, 6, RED * 2.6, 0.9);
            smoke::shock(fx, at, radius * 1.15, FIRE * 1.3, 0.39);
        }
        (Tower::Minelayer, Some(1)) => {
            // no fire: what it holds jumps out over the ground, twice, and runs round it
            let turn = fx.chance() * TAU;
            let calm = smoke::calm(fx.bits());
            let heart = at + Vec3::Y * 0.1;
            fx.bit(Bit {
                at: heart,
                life: 0.15,
                size: (radius * 0.75, 0.15),
                colour: SPARK * (2.6 * calm),
                look: Look::Star,
                turn,
                ..default()
            });
            fx.flash(at, radius, SPARK * (0.45 * calm), 0.35);
            for when in [0.0, 0.10] {
                fx.after(when, move |fx| crackles(fx, at, radius, 6));
            }
            for (when, part) in [(0.04, 0.6), (0.13, 0.95), (0.21, 1.0)] {
                fx.after(when, move |fx| fence(fx, at, radius * part));
            }
            fx.sparks(at, 7, 3.0, SPARK);
            smoke::dust(fx, at, radius * 0.7, 5, LinearRgba::new(0.30, 0.24, 0.40, 0.30));
            fx.mark(Look::Soot, at, radius * 0.6, LinearRgba::new(0.008, 0.005, 0.014, 0.8), 6.0);
        }
        (Tower::Minelayer, Some(_)) => {
            let turn = fx.chance() * TAU;
            fx.bit(Bit { at: at + Vec3::Y * 0.1, life: 0.14, size: (radius, 0.3), colour: ICE * 2.4, look: Look::Star, turn, ..default() });
            crystals(fx, at, radius, 11);
            smoke::shock(fx, at, radius * 1.1, ICE * 1.0, 0.45);
            fx.flash(at, radius * 1.2, ICE * 0.4, 0.4);
            fx.mark(Look::Soot, at, radius * 0.95, RIME, 2.2);
            smoke::dust(fx, at, radius * 0.9, 7, LinearRgba::new(0.62, 0.72, 0.80, 0.22));
            fx.shards(at, 9, 2.8, 0.07, LinearRgba::new(0.62, 0.80, 0.90, 0.9));
        }
        (Tower::Mortar, _) => mortar::wakes(fx, at, radius),
        _ => {
            let n = u32::from(l.make.level.min(3));
            smoke::blast(fx, at, radius * 0.85, 3 + n, true);
            smoke::earth(fx, at, radius * 0.38, 0.75 + 0.15 * n as f32, 5 + n, EARTH);
            smoke::shock(fx, at, radius * 1.05, HOT * 1.1, 0.29);
            fx.sparks(at, 3 + n, 3.2, AMBER);
        }
    }
}

/// Short arcs over the ground, away from a place.
fn crackles(fx: &mut Effects, at: Vec3, radius: f32, n: u32) {
    let turn = fx.chance() * TAU;
    for i in 0..n {
        let a = turn + (i as f32 + fx.between(-0.3, 0.3)) / n as f32 * TAU;
        let far = radius * fx.between(0.6, 1.05);
        let to = at + Vec3::new(a.cos() * far, 0.08, a.sin() * far);
        let mut points = vec![at + Vec3::Y * 0.12];
        for k in 1..5 {
            let part = k as f32 / 5.0;
            let hop = Vec3::Y * 0.30 * (part * PI).sin();
            let off = fx.any() * 0.10;
            points.push(at.lerp(to, part) + hop + off);
        }
        points.push(to);
        fx.beam(points, 0.060, SPARK * 2.2, 0.14);
    }
}

/// Lightning that runs round a place, once.
fn fence(fx: &mut Effects, at: Vec3, radius: f32) {
    let turn = fx.chance() * TAU;
    let at = at.with_y(at.y.max(OVER));
    let mut points: Vec<Vec3> = (0..16)
        .map(|i| {
            let (z, x) = (turn + i as f32 / 16.0 * TAU).sin_cos();
            at + Vec3::new(x, 0.0, z) * radius * fx.between(0.86, 1.12)
        })
        .collect();
    points.push(points[0]);
    fx.beam(points, 0.050, SPARK * 1.8, 0.11);
}

/// Needles of ice that shoot out of the ground, stand there, and break off.
fn crystals(fx: &mut Effects, at: Vec3, radius: f32, n: u32) {
    let turn = fx.chance() * TAU;
    let needles: Vec<(Vec3, Vec3, f32)> = (0..n)
        .map(|i| {
            let a = turn + i as f32 * 2.4;
            let far = radius * 0.78 * ((i as f32 + 0.6) / n as f32).sqrt();
            let way = Vec3::new(a.cos(), 0.0, a.sin());
            let tall = fx.between(0.35, 0.62) * (radius * 1.6).min(1.0) * (1.15 - 0.5 * far / radius);
            (at + way * far, (way * 0.55 + Vec3::Y) * tall, far / radius)
        })
        .collect();
    fx.show(0.95, move |canvas, t| {
        for (foot, way, far) in &needles {
            // from the middle outward, and gone the same way
            let grown = ((t - 0.10 * far) / 0.09).clamp(0.0, 1.0);
            let left = ((0.80 + 0.2 * far - t) / 0.22).clamp(0.0, 1.0);
            let tip = *foot + *way * grown;
            let ice = |k: f32, a: f32| LinearRgba::new(0.62 * k, 0.92 * k, 1.10 * k, a * left);
            canvas
                .ribbon(false, &[(*foot, 0.13, ice(0.35, 0.85)), (foot.lerp(tip, 0.6), 0.09, ice(0.8, 0.9)), (tip, 0.012, ice(1.3, 0.95))]);
        }
    });
}
