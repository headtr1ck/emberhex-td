//! The toxin sprayer: wet globs that wobble and drip, and burst into a puddle that boils. Each of its
//! brews looks different: acid that fizzes, spores of a plague, and a fog that creeps round.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::*;
use game3_sim::map::Map;
use game3_sim::sim::{DT, Event, Shot, ShotKind, Zone};

use super::{Fired, Stage, luck, round};
use crate::board::{height, world};
use crate::canvas::{Canvas, Look};
use crate::effects::*;
use crate::view::glob_flown;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Brew {
    Plain,
    Acid,
    Plague,
    Nerve,
}

impl Brew {
    fn of(level: u8, form: u8) -> Self {
        match (level >= TOP).then_some(path(form)) {
            None => Self::Plain,
            Some(0) => Self::Acid,
            Some(1) => Self::Plague,
            Some(_) => Self::Nerve,
        }
    }

    fn lies_there(z: &Zone) -> Self {
        match z {
            z if z.corrode => Self::Acid,
            z if z.plague => Self::Plague,
            z if z.slow > 0.0 => Self::Nerve,
            _ => Self::Plain,
        }
    }

    /// Where light falls on it, what it is, and its edge.
    fn tones(self) -> [LinearRgba; 3] {
        match self {
            Self::Plain => [rgb(0.75, 1.5, 0.22), rgb(0.20, 0.62, 0.05), rgb(0.03, 0.16, 0.02)],
            Self::Acid => [rgb(1.8, 1.7, 0.25), rgb(0.66, 0.72, 0.03), rgb(0.16, 0.17, 0.01)],
            Self::Plague => [rgb(0.42, 0.75, 0.12), rgb(0.12, 0.32, 0.05), rgb(0.02, 0.09, 0.02)],
            Self::Nerve => [rgb(0.85, 1.0, 0.62), rgb(0.45, 0.62, 0.30), rgb(0.16, 0.26, 0.10)],
        }
    }
}

/// What a glob remembers: where it left the nozzle, what is in it, and how many small ones whirl round it.
fn note(from: Vec3, brew: Brew, level: u8) -> [f32; 6] {
    [from.x, from.y, from.z, f32::from(brew as u8), f32::from(level.clamp(1, 3) - 1), 0.0]
}

fn noted(kept: &[f32; 6]) -> (Vec3, Brew) {
    let brew = [Brew::Plain, Brew::Acid, Brew::Plague, Brew::Nerve][kept[3] as usize % 4];
    (Vec3::new(kept[0], kept[1], kept[2]), brew)
}

/// What a tower remembers: seconds since its last shot, and how many it has fired.
const SINCE: usize = 0;
const SHOTS: usize = 1;

pub fn fires(s: &mut Fired) {
    let brew = Brew::of(s.t.level, s.t.form);
    if let Some(shot) = s.sim.shots.iter().rev().find(|g| g.tower == s.t.id && g.kind == ShotKind::Glob) {
        s.fx.kept.insert(shot.id, note(s.from, brew, s.t.level));
    }
    let kept = s.fx.kept.entry(s.t.id).or_default();
    kept[SINCE] = 0.0;
    kept[SHOTS] += 1.0;
    let out = (arc(s.from, world(s.to, 0.0), 0.05) - s.from).normalize_or_zero();
    if brew == Brew::Nerve {
        for _ in 0..4 {
            let speed = out * s.fx.between(0.6, 1.6) + s.fx.any() * 0.3;
            fog(s.fx, s.from, speed, 0.7, 0.26, 0.4);
        }
        return;
    }
    // it squirts
    for n in 0..7 + 2 * s.t.level.min(3) {
        let speed = out * s.fx.between(0.8, 3.2) + s.fx.any() * 0.55 + Vec3::Y * 0.7;
        drop_of(s.fx, s.from, speed, 0.035 + 0.02 * f32::from(n % 3), brew);
    }
}

/// The thread behind a glob tears when it has flown so much of its way.
const THREAD: f32 = 0.34;

/// A drop that falls.
fn drop_of(fx: &mut Effects, at: Vec3, speed: Vec3, size: f32, brew: Brew) {
    let [lit, body, _] = brew.tones();
    let life = fx.between(0.35, 0.6);
    let colour = body.mix(&lit, 0.45).with_alpha(1.0);
    fx.bit(Bit { at, speed, fall: 6.0, life, size: (size * 1.6, size), colour, light: false, drag: 0.5, ..default() });
    fx.bit(Bit { at, speed, fall: 6.0, life, size: (size * 0.5, size * 0.2), colour: lit * 1.6, drag: 0.5, ..default() });
}

fn fog(fx: &mut Effects, at: Vec3, speed: Vec3, life: f32, size: f32, thick: f32) {
    let (turn, spin) = (fx.chance() * TAU, (fx.chance() - 0.5) * 2.0);
    let look = if fx.chance() < 0.5 { Look::Smoke } else { Look::Smoke2 };
    let colour = LinearRgba::new(0.42, 0.58, 0.28, thick);
    fx.bit(Bit { at, speed, life, size: (size * 0.4, size), colour, light: false, look, turn, spin, ..default() });
}

/// Something wet and round that faces the eye, drawn out along `along` and thin at its tail.
fn blob(canvas: &mut Canvas, at: Vec3, size: f32, along: Vec3, phase: f32, tones: [LinearRgba; 3], thick: f32) {
    let (right, up) = canvas.sides();
    let way = Vec2::new(along.dot(right), along.dot(up));
    let long = 1.0 + way.length().min(1.5) * 0.38;
    let (ahead, side) = match way.try_normalize() {
        Some(w) => (right * w.x + up * w.y, up * w.x - right * w.y),
        None => (right, up),
    };
    const N: usize = 12;
    let points = |size: f32| -> [Vec3; N] {
        std::array::from_fn(|i| {
            let a = i as f32 / N as f32 * TAU;
            let r = size * (1.0 + 0.11 * (a * 2.0 + phase).sin() + 0.08 * (a * 3.0 - phase * 1.7).sin());
            let (sin, cos) = a.sin_cos();
            // a drop: thinner behind
            let slim = if cos < 0.0 { 1.0 + cos * 0.45 * (long - 1.0).min(1.0) } else { 1.0 };
            at + ahead * cos * r * if cos < 0.0 { long * 1.2 * long.min(1.25) } else { long } + side * sin * r * slim / long.sqrt()
        })
    };
    let [lit, body, rim] = tones;
    let mut fan = |points: [Vec3; N], middle: Vec3, inner: LinearRgba, outer: LinearRgba| {
        for i in (0..N).step_by(2) {
            let corners = [middle, points[i], points[i + 1], points[(i + 2) % N]];
            canvas.face(false, corners, [inner, outer, outer, outer]);
        }
    };
    fan(points(size * 1.16), at, rim.with_alpha(thick), rim.with_alpha(thick));
    // (the light comes from above on the left)
    fan(points(size), at + (up * 0.35 - right * 0.3) * size, lit.with_alpha(thick), body.with_alpha(thick));
    canvas.spot(true, at + (up * 0.42 - right * 0.36) * size, size * 0.42, rgb(1.1, 1.3, 0.8));
}

/// A string of it from its head to where it is thin and ends: `at` tells where it is at each part of that.
fn stream(canvas: &mut Canvas, at: impl Fn(f32) -> Vec3, wide: f32, [lit, body, rim]: [LinearRgba; 3]) {
    const N: usize = 8;
    let (right, up) = canvas.sides();
    // (light falls on it from above on the left)
    for (size, off, colour) in [(1.25, 0.0, rim), (1.0, 0.0, body), (0.34, 0.16, lit * 1.4)] {
        let points: [(Vec3, f32, LinearRgba); N + 1] = std::array::from_fn(|i| {
            let x = i as f32 / N as f32;
            (at(x) + (up - right) * off * wide * (1.0 - x), wide * size * (1.0 - 0.85 * x), colour.with_alpha(1.0))
        });
        canvas.ribbon(false, &points);
    }
}

/// A spore of the plague: a ball full of knobs.
fn spore(canvas: &mut Canvas, at: Vec3, size: f32, turn: f32, thick: f32) {
    let (right, up) = canvas.sides();
    let knob = rgb(1.0, 0.85, 0.10);
    for k in 0..7 {
        let a = turn + k as f32 / 7.0 * TAU;
        let out = right * a.cos() + up * a.sin();
        let tip = at + out * size * (1.55 + 0.12 * (turn * 3.0 + k as f32 * 2.0).sin());
        let side = (up * a.cos() - right * a.sin()) * size * 0.12;
        let stem = rgb(0.20, 0.42, 0.06).with_alpha(thick);
        canvas.face(false, [at - side, at + side, tip + side, tip - side], [stem; 4]);
        let (r, u) = (right * size * 0.24, up * size * 0.24);
        canvas.face(false, [tip - r, tip - u, tip + r, tip + u], [knob.with_alpha(thick); 4]);
    }
    blob(canvas, at, size, Vec3::ZERO, turn * 2.0, Brew::Plague.tones(), thick);
}

/// Where a glob left its nozzle.
pub fn left(kept: &[f32; 6]) -> Vec3 {
    noted(kept).0
}

/// How high a glob goes above the straight line, over so many hexes. (The nozzle points up just as far.)
pub fn loft(far: f32) -> f32 {
    0.20 + 0.13 * far
}

/// The way of a glob from the nozzle to where it lands.
pub fn arc(from: Vec3, to: Vec3, part: f32) -> Vec3 {
    from.lerp(to, part) + Vec3::Y * (part * PI).sin() * loft(from.distance(to))
}

/// A glob in the air, and how much of its way it has flown.
pub fn flies(canvas: &mut Canvas, fx: &mut Effects, s: &Shot, part: f32, dt: f32, going: bool) {
    let Some((from, brew)) = fx.kept.get(&s.id).map(noted) else { return };
    let goal = world(s.goal, 0.0);
    let place = |part: f32| arc(from, goal, part.max(0.0));
    let here = place(part);
    let speed = (place(part + 0.03) - place(part - 0.03)) / 0.06;
    let (tones, age) = (brew.tones(), part * 14.0 + s.id as f32);
    // (it is stretched as it is thrown, and swings to and fro between long and round)
    let along = speed.normalize_or_zero() * (0.15 + 1.1 * (part * PI).cos().abs() + 0.45 * (part * 22.0).sin()).max(0.0);
    let small = fx.kept.get(&s.id).map_or(0, |k| k[4] as u32);
    // it swells out of the nozzle
    let size = (part * 9.0 + 0.35).min(1.0);
    match brew {
        Brew::Plain => {
            // a drop comes loose from its tail
            stream(canvas, |x| place(part - 0.19 * x), 0.17 * size, tones);
            blob(canvas, place(part - 0.27), 0.045 * size, along, age * 1.3, tones, 1.0);
            // from the second level on small ones whirl round it, each on a string of slime
            let (side, up) = round(speed.normalize_or_zero());
            let way = |k: u32, part: f32| {
                let (sin, cos) = (part * 15.0 + k as f32 / small as f32 * TAU).sin_cos();
                place(part) + (side * cos + up * sin) * 0.33 * (part * 6.0).min(1.0)
            };
            for k in 0..small {
                let (at, shade) = (way(k, part), [tones[0] * 0.8, tones[1], tones[2]]);
                stream(canvas, |x| at.lerp(here, x), 0.05 * size, shade);
                stream(canvas, |x| way(k, part - 0.13 * x), 0.10 * size, shade);
                blob(canvas, at, 0.09 * size, along, age * 1.2 + k as f32, tones, 1.0);
            }
            blob(canvas, here, 0.13 * size, along, age, tones, 1.0);
        }
        Brew::Acid => {
            // a jet out of a needle that falls apart into beads
            stream(canvas, |x| place(part - 0.30 * x), 0.13 * size, tones);
            for (behind, bead) in [(0.42, 0.030), (0.36, 0.040)] {
                if part > behind {
                    blob(canvas, place(part - behind), bead, along * 0.5, age + behind * 9.0, tones, 1.0);
                }
            }
            blob(canvas, here, 0.090 * size, along * 1.3, age, tones, 1.0);
        }
        Brew::Plague => spore(canvas, here, 0.145 * size, age * 0.5, 1.0),
        Brew::Nerve => {
            for n in 0..4u8 {
                let a = age * 0.6 + f32::from(n) * TAU / 4.0;
                let off = Vec3::new(a.cos(), a.sin(), 0.0) * 0.08;
                let look = if n % 2 == 0 { Look::Smoke } else { Look::Smoke2 };
                canvas.stamp(false, look, here + off, (0.17 + 0.12 * part) * size, a, tones[usize::from(n % 2)].with_alpha(0.75));
            }
        }
    }
    canvas.spot(true, here, 0.24, tones[1] * 0.5);
    if !going || fx.chance() > dt * 24.0 {
        return;
    }
    if brew == Brew::Nerve {
        fog(fx, here, speed * 0.1, 0.7, 0.24, 0.35);
    } else {
        let wild = fx.any() * 0.25;
        drop_of(fx, here, speed * 0.35 + wild, 0.035, brew);
    }
}

/// What it does between its shots: a drop swells at the nozzle, and falls. Before a shot it swells more.
pub fn drips(s: &mut Stage) {
    let t = s.t;
    let brew = Brew::of(t.level, t.form);
    let kept = s.fx.kept.entry(t.id).or_insert([99.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    kept[SINCE] += if s.going { s.b.passes(s.dt) } else { 0.0 };
    let (since, shots) = (kept[SINCE], kept[SHOTS] as usize);
    let n = s.muzzles.len().max(1);
    let pause = 1.0 / t.stats.rate.max(0.1);
    // (if there is still somebody)
    let near = s.b.sim.creatures.iter().any(|c| !c.spec().flies && !c.under && c.at.distance(t.at) < t.stats.range);
    let ready = if near { ((since - pause + 0.7) / 0.7).clamp(0.0, 1.0) } else { 0.0 };
    for (k, mouth) in s.muzzles.iter().copied().enumerate() {
        let next = (shots + 1) % n == k;
        let swells = if next { ready } else { 0.0 };
        let every = 3.4 + 0.7 * k as f32;
        let part = ((s.now + t.id as f32 * 0.77) / every + k as f32 * 0.37).fract();
        match brew {
            Brew::Plain | Brew::Acid => {
                let grown = (part / 0.8).min(1.0);
                let size = 0.022 + 0.028 * grown + if brew == Brew::Acid { 0.02 } else { 0.055 } * swells;
                let hangs = Vec3::NEG_Y * (0.3 + 0.9 * grown * grown);
                if part < 0.8 || swells > 0.0 {
                    blob(s.canvas, mouth - Vec3::Y * size * 0.6, size, hangs, s.now * 3.0 + k as f32, brew.tones(), 1.0);
                } else {
                    let fell = (part - 0.8) * every;
                    let at = mouth - Vec3::Y * (0.05 + 3.0 * fell * fell);
                    if at.y > s.at.y {
                        blob(s.canvas, at, 0.042, Vec3::NEG_Y, 0.0, brew.tones(), 1.0);
                    }
                }
            }
            Brew::Plague => {
                let beat = 1.0 + 0.10 * (s.now * 3.0).sin();
                spore(s.canvas, mouth, (0.045 + 0.06 * swells) * beat, s.now * 0.5, 1.0);
            }
            Brew::Nerve => {
                if s.going && s.fx.chance() < s.dt * (1.6 + 16.0 * swells) {
                    let out = (mouth - s.at).with_y(0.0).normalize_or_zero();
                    fog(s.fx, mouth, out * 0.35 - Vec3::Y * 0.12, 1.1, 0.20 + 0.1 * swells, 0.35);
                }
            }
        }
    }
    if brew != Brew::Nerve {
        // a thread still hangs between the nozzle and what has just left it, thinner and thinner, and tears
        for shot in s.b.sim.shots.iter().filter(|g| g.tower == t.id && g.kind == ShotKind::Glob) {
            let Some(from) = s.fx.kept.get(&shot.id).map(left) else { continue };
            let near = |a: &Vec3, b: &Vec3| a.distance(from).total_cmp(&b.distance(from));
            let (Some(mouth), goal) = (s.muzzles.iter().copied().min_by(near), world(shot.goal, 0.0)) else { continue };
            let flown = glob_flown(shot, s.b.part * DT);
            let thick = 1.0 - flown / THREAD;
            if thick > 0.0 {
                // (the nozzle has jumped back meanwhile)
                let way = |x: f32| arc(from, goal, flown * x) + (mouth - from) * (1.0 - x);
                let waist = |x: f32| 0.02 + 0.07 * thick * (2.0 * x - 1.0).powi(2);
                let points: [(Vec3, f32, LinearRgba); 7] = std::array::from_fn(|i| {
                    let x = i as f32 / 6.0;
                    (way(x), waist(x), brew.tones()[1].mix(&brew.tones()[0], 0.35).with_alpha(1.0))
                });
                s.canvas.ribbon(false, &points);
            }
        }
    }
    if brew != Brew::Plague {
        return;
    }
    // whoever dies of the plague gives it on
    let first = s.b.sim.towers.iter().find(|o| o.kind == Tower::Toxin && Brew::of(o.level, o.form) == brew).is_some_and(|o| o.id == t.id);
    for event in s.b.events.iter().filter(|_| first) {
        if let Event::Died { harm: Harm::Toxin, at, .. } = event {
            spreads(s.fx, world(*at, 0.15));
        }
    }
}

/// Spores fly from a victim to all sides.
fn spreads(fx: &mut Effects, at: Vec3) {
    let ways: Vec<Vec3> = (0..6)
        .map(|k| {
            let a = (k as f32 + fx.chance() * 0.7) * TAU / 6.0;
            Vec3::new(a.cos(), 0.0, a.sin()) * fx.between(0.7, 1.15)
        })
        .collect();
    fx.show(0.75, move |canvas, part| {
        let out = 1.0 - (1.0 - part) * (1.0 - part);
        for (k, way) in ways.iter().enumerate() {
            let at = at + *way * out + Vec3::Y * (part * PI).sin() * 0.45;
            spore(canvas, at, 0.075 * (1.0 - part * 0.5), part * 6.0 + k as f32, ((1.0 - part) * 3.0).min(1.0));
        }
    });
    fx.wave(at, 0.1, 1.2, rgb(0.35, 0.45, 0.04), 0.5);
}

/// It bursts: a crown of poison stands up for a moment, and drops fly.
fn splats(fx: &mut Effects, at: Vec3, radius: f32, brew: Brew) {
    if brew == Brew::Nerve {
        for n in 0..12 {
            let a = (n as f32 + fx.chance()) / 12.0 * TAU;
            fog(fx, at + Vec3::Y * 0.12, Vec3::new(a.cos(), 0.12, a.sin()) * radius * 1.7, 0.9, 0.5, 0.42);
        }
        return;
    }
    let [lit, body, rim] = brew.tones();
    fx.mark(Look::Splash, at, radius * 0.95, rim.mix(&body, 0.5).with_alpha(0.85), 5.0);
    for _ in 0..16 {
        let way = fx.any();
        let speed = Vec3::new(way.x, 0.0, way.z).normalize_or_zero() * fx.between(0.7, 2.4) * radius + Vec3::Y * fx.between(1.4, 3.4);
        let size = fx.between(0.03, 0.07);
        drop_of(fx, at + Vec3::Y * 0.05, speed, size, brew);
    }
    let turn = fx.chance() * TAU;
    fx.show(0.40, move |canvas, part| {
        // (it leaps out, and hangs there before it falls)
        let part = part.powf(0.75);
        let wide = radius * (0.16 + 0.56 * part);
        let tall = 0.58 * (part * PI).sin();
        // eleven soft points stand round it, each with a drop at its tip, and it gets clear as it falls
        const POINTS: usize = 11;
        const FINE: usize = 5;
        let left = 1.0 - part * part;
        let edge = |i: usize| {
            let (a, on) = (turn + i as f32 / (POINTS * FINE) as f32 * TAU, (i % FINE) as f32 / FINE as f32);
            let finger = i / FINE % POINTS;
            let own = 0.65 + 0.35 * ((finger * 5 % POINTS) as f32 / POINTS as f32);
            let up = 0.22 + 0.78 * own * (on * PI).sin().powi(3);
            let way = Vec3::new(a.cos(), 0.0, a.sin()) * wide;
            (at + way, at + way * (1.06 + 0.26 * up) + Vec3::Y * tall * up)
        };
        let (low, top) = (body.with_alpha(0.55 * left), lit.with_alpha(0.75 * left));
        for i in 0..POINTS * FINE {
            let ((a, d), (b, c)) = (edge(i), edge(i + 1));
            canvas.face(false, [a, b, c, d], [low, low, top, top]);
            if i % FINE == FINE / 2 {
                canvas.spot(false, d.lerp(c, 0.5), 0.05, lit.with_alpha(left));
            }
        }
    });
}

/// How far a cloud has opened, and how much of it is still there, with so much of its time left.
fn there(z: &Zone) -> (f32, f32) {
    let age = z.whole - z.left;
    let open = 1.0 - (1.0 - (age / 0.35).clamp(0.0, 1.0)).powi(3);
    (open, (z.left / 0.8).clamp(0.0, 1.0))
}

/// What lies where it burst, as long as it harms.
pub fn lies(canvas: &mut Canvas, fx: &mut Effects, map: &Map, z: &Zone, now: f32, dt: f32, going: bool) {
    let at = world(z.at, height(map.cell(Hex::at(z.at))) + 0.03);
    let brew = Brew::lies_there(z);
    let age = z.whole - z.left;
    if age < 0.4 && !fx.kept.contains_key(&z.id) {
        fx.kept.insert(z.id, [0.0; 6]);
        splats(fx, at, z.radius, brew);
    } else if age > 0.6 {
        fx.kept.remove(&z.id);
    }
    let (open, left) = there(z);
    let tones = brew.tones();
    let radius = z.radius * open;
    // it shines when it bursts, and then lies there quietly
    let fresh = (-age * 2.2).exp();
    canvas.pool(true, at, radius * 1.25, tones[1] * (0.16 + 0.34 * fresh) * left);
    if brew == Brew::Nerve {
        creeps(canvas, at, radius, now, left);
        return;
    }
    let any = |n: u32| luck(z.id.wrapping_mul(977).wrapping_add(n));
    // it is never quite the same all over
    for k in 0..4 {
        let a = any(k + 60) * TAU + now * 0.12 * if k % 2 == 0 { 1.0 } else { -1.0 };
        let spot = at + Vec3::new(a.cos(), 0.0, a.sin()) * radius * 0.34 + Vec3::Y * 0.012;
        canvas.decal(true, Look::Fire, spot, radius * 0.5, a * 1.7, tones[0] * (0.10 + 0.22 * fresh) * left);
    }
    let quiet = 0.55 + 0.45 * fresh;
    let shades = [tones[0] * quiet, tones[1] * quiet, tones[2]];
    puddle(canvas, at, radius * if brew == Brew::Plague { 0.62 } else { 0.86 }, now + z.id as f32, shades, left);
    let bubbles = match brew {
        Brew::Plain => 6,
        Brew::Acid => 9,
        _ => 0,
    };
    for k in 0..bubbles {
        // each comes up somewhere, swells, and bursts
        let every = if brew == Brew::Acid { 0.55 } else { 1.05 } * (1.0 + 0.6 * any(k * 5));
        let turn = age / every + any(k * 5 + 1);
        let (round, part) = (turn as u32, turn.fract());
        let (a, far) = (any(k * 97 + round * 13) * TAU, any(k * 89 + round * 17).sqrt() * 0.68);
        let spot = at + Vec3::new(a.cos(), 0.0, a.sin()) * radius * far;
        let most = if brew == Brew::Acid { 0.055 } else { 0.10 } * (0.6 + 0.6 * any(k * 5 + 2));
        if part < 0.8 {
            let size = most * (part / 0.8).sqrt();
            blob(canvas, spot + Vec3::Y * size * 0.5, size, Vec3::ZERO, now * 5.0 + k as f32, tones, 0.85 * left);
        } else {
            let gone = (part - 0.8) * 5.0;
            canvas.ring(true, spot + Vec3::Y * 0.02, most * (1.0 + gone), 0.03, tones[0] * 0.5 * (1.0 - gone) * left);
        }
    }
    if brew == Brew::Plague {
        for k in 0..7 {
            // they hang over it and look for somebody
            let a = any(k) * TAU + now * (0.35 + 0.3 * any(k + 9)) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let far = radius * (0.30 + 0.62 * any(k + 20));
            let high = 0.16 + 0.22 * any(k + 30) + 0.05 * (now * 2.0 + k as f32 * 1.9).sin();
            let size = 0.050 + 0.035 * any(k + 40);
            let beat = 1.0 + 0.12 * (now * 4.0 + k as f32).sin();
            spore(canvas, at + Vec3::new(a.cos() * far, high * open, a.sin() * far), size * beat, now * 0.7 + k as f32, left);
        }
    }
    if !going {
        return;
    }
    if brew == Brew::Acid {
        // it eats into the ground, and that fizzes and steams
        for _ in 0..((dt * 26.0 + fx.chance()) as u32).min(3) {
            let way = fx.any().with_y(0.0) * radius * 0.6;
            let speed = Vec3::Y * fx.between(0.7, 1.5) + fx.any() * 0.2;
            fx.bit(Bit { at: at + way, speed, fall: 5.0, life: 0.36, size: (0.035, 0.01), colour: tones[0] * 1.8, ..default() });
        }
    }
    if brew == Brew::Plain && fx.chance() < dt * 3.0 * left {
        // now and then a bubble spits
        let spot = at + fx.any().with_y(0.0) * radius * 0.6;
        for _ in 0..3 {
            let speed = fx.any() * 0.7 + Vec3::Y * fx.between(1.6, 2.8);
            drop_of(fx, spot + Vec3::Y * 0.05, speed, 0.045, brew);
        }
    }
    if fx.chance() < dt * 9.0 * z.radius * left {
        let way = fx.any().with_y(0.0) * radius * 0.65;
        let colour = match brew {
            Brew::Acid => LinearRgba::new(0.55, 0.58, 0.40, 0.26),
            _ => LinearRgba::new(tones[1].red * 0.7, tones[1].green * 0.7, tones[1].blue, 0.30),
        };
        let (turn, spin, look) = (fx.chance() * TAU, fx.chance() - 0.5, if fx.chance() < 0.5 { Look::Smoke } else { Look::Smoke2 });
        let speed = Vec3::Y * if brew == Brew::Acid { 0.75 } else { 0.30 } + way * 0.15;
        fx.bit(Bit {
            at: at + way + Vec3::Y * 0.1,
            speed,
            life: 1.1,
            size: (0.12, 0.40),
            colour,
            light: false,
            look,
            turn,
            spin,
            ..default()
        });
    }
}

/// A puddle with a thick, shining edge that is never quite still.
fn puddle(canvas: &mut Canvas, at: Vec3, radius: f32, now: f32, [lit, body, rim]: [LinearRgba; 3], left: f32) {
    // (so many that one doesn't see where they meet)
    const N: usize = 48;
    let edge: [Vec3; N + 1] = std::array::from_fn(|i| {
        let a = (i % N) as f32 / N as f32 * TAU;
        let uneven = 0.11 * (a * 3.0 + now * 0.7).sin() + 0.08 * (a * 5.0 - now * 0.9).sin() + 0.03 * (a * 8.0 + now * 2.1).sin();
        Vec3::new(a.cos(), 0.0, a.sin()) * radius * (1.0 + uneven) * (0.6 + 0.4 * left)
    });
    let (inner, outer, none) = (body.with_alpha(0.42 * left), rim.with_alpha(0.66 * left), rim.with_alpha(0.0));
    let on = |i: usize, size: f32, up: f32| at + edge[i] * size + Vec3::Y * up;
    for i in 0..N {
        canvas.face(false, [at, on(i, 0.88, 0.0), on(i + 1, 0.88, 0.0), at], [inner, outer, outer, inner]);
        // it gets thin at its edge
        canvas.face(false, [on(i, 0.88, 0.0), on(i, 1.06, 0.0), on(i + 1, 1.06, 0.0), on(i + 1, 0.88, 0.0)], [outer, none, none, outer]);
        // light runs along it
        let shine = |i: usize| lit * ((0.10 + 0.50 * ((i % N) as f32 / N as f32 * TAU * 3.0 + now * 1.6).sin().max(0.0)) * left);
        canvas.strip(true, on(i, 0.94, 0.01), on(i + 1, 0.94, 0.01), 0.05, shine(i), shine(i + 1));
    }
}

/// A fog that turns slowly round its middle, and lies low.
fn creeps(canvas: &mut Canvas, at: Vec3, radius: f32, now: f32, left: f32) {
    for k in 0..9u8 {
        let n = f32::from(k);
        let outer = k % 3 != 0;
        let a = n * TAU / 9.0 + now * if outer { 0.55 } else { 0.95 };
        let far = radius * if outer { 0.66 } else { 0.24 };
        let spot = at + Vec3::new(a.cos() * far, 0.10 + 0.03 * (now * 1.3 + n).sin(), a.sin() * far);
        let shade = 0.75 + 0.25 * (n * 2.4).sin();
        let colour = LinearRgba::new(0.42 * shade, 0.58 * shade, 0.26 * shade, 0.34 * left);
        canvas.stamp(false, if k % 2 == 0 { Look::Smoke } else { Look::Smoke2 }, spot, radius * 0.52, -a * 1.2, colour);
    }
    // two arms in which one sees it turn
    for arm in 0..2 {
        let point = |n: usize| {
            let part = n as f32 / 10.0;
            let a = arm as f32 * PI + now * 0.9 - part * 3.4;
            at + Vec3::new(a.cos(), 0.0, a.sin()) * radius * (0.15 + 0.8 * part) + Vec3::Y * 0.09
        };
        for n in 0..10 {
            let light = |n: usize| rgb(0.42, 0.60, 0.22) * ((n as f32 / 10.0 * PI).sin() * 0.55 * left);
            canvas.strip(true, point(n), point(n + 1), 0.13, light(n), light(n + 1));
        }
    }
}
