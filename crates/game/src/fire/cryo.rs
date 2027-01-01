//! The cryo emitter: it breathes slowly. With each breath a front of frost creeps out over the ground,
//! crystals grow where it has been, stand for a while and shatter.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::{Cell, Map, hex_of};

use super::{Stage, floor, luck};
use crate::battle::Battle;
use crate::board::{on_map, world};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

/// Ice that is thick, and its side in the shade.
const DEEP: LinearRgba = LinearRgba::rgb(0.10, 0.42, 1.0);
const SHADE: LinearRgba = LinearRgba::rgb(0.10, 0.26, 0.48);
const WHITE: LinearRgba = LinearRgba::rgb(0.80, 0.95, 1.05);

/// How long a breath takes, and how much of that the front is on its way.
const BREATH: f32 = 3.0;
const CREEPS: f32 = 0.66;
/// How long a deep freeze holds them.
const HOLDS: f32 = 1.2;
/// After so many seconds it comes again, if there is anybody.
const AGAIN: f32 = 4.5;

/// What the tower remembers: how far its breath is, how awake it is, and how long ago it froze everything.
const AT: usize = 0;
const AWAKE: usize = 1;
const SINCE: usize = 2;

/// Its cold, all the time.
pub fn breathes(s: &mut Stage) {
    let t = s.t;
    let kept = s.fx.kept.entry(t.id).or_insert([0.96, 0.0, 9.0, 0.0, 0.0, 0.0]);
    let run = if s.going { s.dt } else { 0.0 };
    let goal = if s.going && !t.on.is_empty() { 1.0 } else { 0.0 };
    kept[AWAKE] += (goal - kept[AWAKE]) * (1.0 - (-3.0 * s.dt).exp());
    kept[SINCE] += run;
    let before = kept[AT];
    kept[AT] = (before + run / BREATH).fract();
    let (part, awake, since) = (kept[AT], kept[AWAKE], kept[SINCE]);
    let begins = part < before;
    match (t.level >= TOP).then_some(path(t.form)) {
        Some(1) => winters(s, part, begins),
        Some(2) => whirls(s, awake),
        top => {
            let deep = top == Some(0);
            creeps(s, part, awake, deep);
            if begins {
                exhales(s, awake, deep);
            }
            if deep && awake > 0.3 {
                gathers(s, ((since - AGAIN + 1.3) / 1.3).clamp(0.0, 1.0));
            }
        }
    }
}

/// How far the front has come, as a part of its way, and how bright it still is.
pub fn front(part: f32) -> (f32, f32) {
    let on = (part / CREEPS).min(1.0);
    (1.0 - (1.0 - on).powf(1.7), (on * 8.0).min(1.0) * (1.0 - (part - CREEPS).max(0.0) / (1.0 - CREEPS)).powi(2))
}

/// The points of a front that far out: it doesn't come equally far everywhere, and it lies on the ground.
fn edge(map: &Map, at: Vec3, radius: f32, seed: f32, rough: f32) -> Vec<Vec3> {
    let n = (16.0 + radius * 11.0) as usize;
    let point = |i: usize| {
        let a = (i % n) as f32 / n as f32 * TAU;
        let uneven = (a * 3.0 + seed).sin() * 0.45 + (a * 7.0 - seed * 1.7).sin() * 0.35 + (a * 13.0 + seed * 2.3).sin() * 0.3;
        floor(map, at + Vec3::new(a.cos(), 0.0, a.sin()) * radius * (1.0 + rough * uneven))
    };
    (0..=n).map(point).collect()
}

/// Where cold air has just got to: a soft glow without an edge.
fn haze(canvas: &mut Canvas, points: &[Vec3], wide: f32, colour: LinearRgba) {
    for w in points.windows(2) {
        canvas.strip(true, w[0], w[1], wide, colour, colour);
    }
}

/// Frost as it grows on a window: stems that wander outwards, with twigs. It lies on the ground, and each piece
/// says how far out it begins.
struct Rime {
    twigs: Vec<(f32, Vec3, Vec3, f32)>,
    /// And white patches between them: how far out, where, how large and how turned.
    patches: Vec<(f32, Vec3, f32, f32)>,
}

fn rime(fx: &mut Effects, map: &Map, at: Vec3, range: f32, stems: u32) -> Rime {
    let mut all = Rime { twigs: vec![], patches: vec![] };
    let out = |a: f32| Vec3::new(a.cos(), 0.0, a.sin());
    // (it doesn't hang over the edge of a canyon, and what is too short there isn't worth it)
    let level = |p: Vec3, q: Vec3| (floor(map, p).y - floor(map, q).y).abs() < 0.01;
    let mut stem: Vec<(f32, Vec3, Vec3, f32)> = vec![];
    for k in 0..stems {
        let mut way = (k as f32 + fx.between(0.0, 0.9)) / stems as f32 * TAU;
        // (every other one begins further out, where there is more room)
        let begin = if k % 2 == 0 { fx.between(0.36, 0.5) } else { range * fx.between(0.4, 0.6) };
        let mut p = at + out(way) * begin;
        let end = range * fx.between(0.82, 1.0);
        let mut steps = 0;
        loop {
            let r = (p - at).with_y(0.0).length();
            let q = p + out(way) * 0.15;
            if r > end || !level(p, q) {
                if steps >= 3 {
                    all.twigs.append(&mut stem);
                }
                stem.clear();
                steps = 0;
            }
            if r > end {
                break;
            }
            way += fx.between(-0.2, 0.2);
            if level(p, q) {
                // long twigs near its foot, and none at its tip
                let thin = ((end - r) / (end - begin)).clamp(0.12, 1.0);
                stem.push((r, floor(map, p), floor(map, q), 0.045 + 0.045 * thin));
                for side in [-1.0, 1.0] {
                    let long = fx.between(0.14, 0.34) * thin * (steps as f32 / 2.0).min(1.0);
                    let tip = q + out(way + side * fx.between(0.85, 1.15)) * long;
                    if long > 0.04 && level(q, tip) {
                        stem.push((r + 0.1, floor(map, q), floor(map, tip), 0.055));
                    }
                }
                steps += 1;
            }
            p = q;
        }
    }
    for k in 0..stems {
        let r = fx.between(0.35, 0.9) * range;
        let p = at + out((k as f32 + fx.chance()) / stems as f32 * TAU) * r;
        all.patches.push((r, floor(map, p), fx.between(0.35, 0.6), fx.chance() * TAU));
    }
    all
}

impl Rime {
    /// As much of it as there is when the cold has got that far.
    fn draw(&self, canvas: &mut Canvas, far: f32, colour: LinearRgba) {
        for (r, at, size, turn) in &self.patches {
            let there = ((far - r + 0.2) * 2.5).clamp(0.0, 1.0);
            if there > 0.0 {
                canvas.decal(true, Look::Fire, *at, *size * (0.6 + 0.4 * there), *turn, colour * 0.60 * there);
            }
        }
        for (r, a, b, wide) in &self.twigs {
            let grown = ((far - r) * 7.0).clamp(0.0, 1.0);
            if grown > 0.0 {
                // (it is brightest where it grows)
                let fresh = 1.0 + 1.2 * (1.0 - (far - r) * 2.5).max(0.0);
                canvas.strip(true, *a, a.lerp(*b, grown), *wide, colour * fresh, colour * fresh * 0.75);
            }
        }
    }
}

/// The front of a breath on its way over the ground.
fn creeps(s: &mut Stage, part: f32, awake: f32, deep: bool) {
    let (far, light) = front(part);
    let radius = 0.42 + (s.t.stats.range - 0.42) * far;
    let points = edge(&s.b.sim.setup.map, s.at, radius, s.t.id as f32 * 1.3, 0.055);
    let cold = if deep { FROST.mix(&DEEP, 0.55) } else { FROST };
    // (the ground under it stays cold)
    s.canvas.pool(true, s.at + Vec3::Y * 0.02, s.t.stats.range * 1.25, cold * (0.05 + 0.09 * awake));
    haze(s.canvas, &points, 0.42, cold * (0.14 + 0.30 * awake) * light * (1.0 - 0.6 * far));
    s.canvas.spot(true, s.muzzle(), 0.22, FROST * (0.25 + 0.6 * (1.0 - part * 3.0).max(0.0)) * (0.4 + 0.6 * awake));
}

/// A breath begins: cold air pours down over it, and seeds of ice fly with the front.
fn exhales(s: &mut Stage, awake: f32, deep: bool) {
    let (t, from) = (s.t, s.muzzle());
    let level = u32::from(t.level.min(TOP));
    for n in 0..5 + 2 * level {
        let a = (n as f32 + s.fx.chance()) / (5 + 2 * level) as f32 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        mist(s.fx, from + out * 0.12 - Vec3::Y * 0.1, out * t.stats.range * 0.75 - Vec3::Y * 0.35, 1.5, 0.34, 0.16 + 0.12 * awake);
    }
    let range = t.stats.range;
    let grows = rime(s.fx, &s.b.sim.setup.map, s.at, range, if deep { 18 } else { 11 + 2 * level });
    let colour = if deep { FROST.mix(&DEEP, 0.5) } else { FROST } * (0.30 + 0.42 * awake);
    // (the last of it melts long after the next breath has come)
    const MELTS: f32 = 1.75;
    s.fx.show(BREATH * MELTS, move |canvas, part| {
        let (far, _) = front((part * MELTS).min(1.0));
        grows.draw(canvas, 0.42 + (range - 0.42) * far, colour * ((1.0 - part) * 1.9).min(1.0));
    });
    if awake < 0.3 {
        return;
    }
    let n = if deep { 9 } else { 2 + 2 * level };
    let grown = plant(s.fx, s.b, s.at, t.stats.range * 0.95, n, if deep { 1.9 } else { 1.0 + 0.2 * level as f32 });
    // (each when the front has reached it)
    let when = |c: &Crystal| (1.0 - (1.0 - c.far).max(0.0).powf(1.0 / 1.7)) * CREEPS * BREATH;
    let grown = grown.into_iter().map(|c| (when(&c), c)).collect();
    grow(s.fx, grown, 1.5, deep);
}

/// A rag of cold mist.
fn mist(fx: &mut Effects, at: Vec3, speed: Vec3, life: f32, size: f32, thick: f32) {
    let (turn, spin) = (fx.chance() * TAU, (fx.chance() - 0.5) * 1.2);
    let look = if fx.chance() < 0.5 { Look::Smoke } else { Look::Smoke2 };
    let colour = LinearRgba::new(0.50, 0.68, 0.82, thick);
    fx.bit(Bit { at, speed, life, size: (size * 0.35, size), colour, light: false, look, turn, spin, drag: 1.1, ..default() });
}

/// Some needles of ice that stand together.
#[derive(Clone)]
struct Crystal {
    at: Vec3,
    /// How far out, as a part of the range.
    far: f32,
    /// Where each leans to, how tall and how wide it is.
    needles: Vec<(Vec3, f32, f32)>,
}

/// Places for so many of them round a tower, where nothing stands.
fn plant(fx: &mut Effects, b: &Battle, at: Vec3, range: f32, n: u32, large: f32) -> Vec<Crystal> {
    let mut all = vec![];
    for k in 0..n {
        let a = (k as f32 + fx.chance() * 0.8) / n as f32 * TAU;
        let far = fx.between(0.45, 1.0);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let spot = at + out * range * far;
        let hex = Hex::at(on_map(spot));
        let free = b.sim.setup.map.cell(hex).is_some_and(|c| !matches!(c, Cell::Rock | Cell::Crystal | Cell::Reactor));
        if !free || b.sim.tower_at(hex).is_some() {
            continue;
        }
        let needles = (0..3)
            .map(|i| {
                let lean = out * 0.25 + fx.any().with_y(0.0) * if i == 0 { 0.15 } else { 0.55 };
                let tall = large * fx.between(0.16, 0.26) * if i == 0 { 1.0 } else { 0.6 };
                (lean, tall, tall * 0.30)
            })
            .collect();
        all.push(Crystal { at: floor(&b.sim.setup.map, spot) - Vec3::Y * 0.02, far, needles });
    }
    all
}

/// They grow, each at its own time, stand for so long, and shatter.
fn grow(fx: &mut Effects, all: Vec<(f32, Crystal)>, stands: f32, deep: bool) {
    let life = all.iter().map(|c| c.0).fold(0.0, f32::max) + stands;
    for (when, c) in &all {
        let (at, tall) = (c.at, c.needles[0].1);
        fx.after(when + stands, move |fx| shatters(fx, at + Vec3::Y * tall * 0.5, tall));
    }
    fx.show(life, move |canvas, part| {
        for (when, c) in &all {
            let age = part * life - when;
            if age <= 0.0 || age >= stands {
                continue;
            }
            // it shoots up, a little too far, and stands
            let up = (age / 0.22).min(1.0);
            let up = 1.0 + 2.0 * (up - 1.0).powi(3) + (up - 1.0).powi(2);
            for (lean, tall, wide) in &c.needles {
                needle(canvas, c.at, *lean, tall * up, *wide, deep);
            }
            canvas.pool(true, c.at + Vec3::Y * 0.02, c.needles[0].1 * 1.3, FROST * 0.25 * up);
        }
    });
}

/// One needle: a lit face, a dark one, and a tip.
fn needle(canvas: &mut Canvas, at: Vec3, lean: Vec3, tall: f32, wide: f32, deep: bool) {
    let (lit, dark) = if deep { (WHITE.mix(&DEEP, 0.42), SHADE.mix(&DEEP, 0.25)) } else { (WHITE, SHADE.mix(&WHITE, 0.25)) };
    let (lit, dark) = (lit.with_alpha(0.95), dark.with_alpha(0.95));
    let up = Vec3::Y + lean;
    let (left, right, front) = (Vec3::NEG_X * wide * 0.5, Vec3::X * wide * 0.5, Vec3::Z * wide * 0.4);
    let (high, tip) = (at + up * tall * 0.62, at + up * tall);
    canvas.face(false, [at + left, at + front, high + front, high + left], [dark, lit, lit, lit]);
    canvas.face(false, [at + front, at + right, high + right, high + front], [dark, dark, dark, dark]);
    canvas.face(false, [high + left, high + front, tip, tip], [WHITE; 4]);
    canvas.face(false, [high + front, high + right, tip, tip], [dark, dark, lit, lit]);
}

fn shatters(fx: &mut Effects, at: Vec3, tall: f32) {
    fx.shards(at, 3, 1.1, tall * 0.32, rgb(0.62, 0.85, 1.0));
    for _ in 0..3 {
        let speed = fx.any() * 0.8 + Vec3::Y * 0.6;
        let life = fx.between(0.25, 0.5);
        fx.bit(Bit { at, speed, fall: 2.5, life, size: (0.06, 0.0), colour: WHITE * 2.4, look: Look::Star, ..default() });
    }
}

/// Before everything freezes, the cold is drawn back into its crystal.
fn gathers(s: &mut Stage, part: f32) {
    if part <= 0.0 {
        return;
    }
    let (from, range) = (s.muzzle(), s.t.stats.range);
    let left = 1.0 - part;
    let points = edge(&s.b.sim.setup.map, s.at, 0.4 + (range - 0.4) * left * left, s.now * 0.4, 0.05);
    haze(s.canvas, &points, 0.30, DEEP * 0.7 * part);
    s.canvas.spot(true, from, 0.25 + 0.30 * part, FROST.mix(&DEEP, 0.4) * (0.9 * part));
    if s.going && s.fx.chance() < s.dt * 34.0 * part {
        let a = s.fx.chance() * TAU;
        let at = from + Vec3::new(a.cos(), s.fx.between(-0.5, 0.3), a.sin()) * range * 0.45;
        let speed = (from - at) / 0.35;
        s.fx.bit(Bit { at, speed, drag: 0.0, life: 0.35, size: (0.05, 0.02), colour: FROST * 2.6, streak: 0.07, ..default() });
    }
}

/// Deep freeze: a front races out, a flower of ice covers the ground, spikes break out of it, and when
/// it lets them go it all shatters at once.
pub fn freezes(fx: &mut Effects, b: &Battle, tower: Pos, radius: f32) {
    let map = &b.sim.setup.map;
    let at = floor(map, world(tower, 0.0));
    if let Some(t) = b.sim.towers.iter().find(|t| t.at == tower) {
        fx.kept.entry(t.id).or_default()[SINCE] = 0.0;
    }
    const RACES: f32 = 0.20;
    let steps: Vec<_> = (0..9).map(|n| edge(map, at, 0.35 + (radius - 0.35) * n as f32 / 8.0, radius, 0.07)).collect();
    fx.show(RACES * 1.8, move |canvas, part| {
        let on = part * 1.8;
        let n = ((on * 9.0) as usize).min(8);
        let light = (1.8 - on).min(1.0);
        haze(canvas, &steps[n], 0.62, FROST * 0.4 * light);
        haze(canvas, &steps[n], 0.2, WHITE * 0.45 * light);
    });
    let grows = rime(fx, map, at, radius, 22);
    fx.show(HOLDS + 0.5, move |canvas, part| {
        let age = part * (HOLDS + 0.5);
        let there = ((HOLDS + 0.5 - age) / 0.5).min(1.0);
        grows.draw(canvas, radius * (age / RACES).min(1.0) + age * 0.3, FROST.mix(&DEEP, 0.45) * 0.45 * there);
    });
    // six arms with twigs, each piece with how far out it begins
    let mut arms: Vec<(f32, Vec3, Vec3, f32)> = vec![];
    let turn = fx.chance();
    for k in 0..6 {
        let a = (k as f32 + turn) * TAU / 6.0;
        let (out, side) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
        for n in 0..5 {
            let (from, to) = (0.40 + 0.12 * n as f32, 0.40 + 0.12 * (n + 1) as f32);
            let (p, q) = (floor(map, at + out * from * radius), floor(map, at + out * to * radius));
            arms.push((from, p, q, 0.10 - 0.013 * n as f32));
            for way in [-1.0, 1.0] {
                let twig = floor(map, q + (out * 0.8 + side * way) * radius * (0.17 - 0.022 * n as f32));
                arms.push((to, q, twig, 0.06));
            }
        }
    }
    let life = HOLDS + 0.35;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let there = ((life - age) / 0.35).min(1.0);
        for (from, a, b, wide) in &arms {
            let grown = ((age / RACES - from) * 5.0).clamp(0.0, 1.0);
            if grown > 0.0 {
                let colour = FROST.mix(&WHITE, 0.2) * 0.55 * there;
                canvas.strip(true, *a, a.lerp(*b, grown), *wide, colour, colour * 0.6);
            }
        }
        canvas.pool(true, at + Vec3::Y * 0.03, radius * 1.25, FROST.mix(&DEEP, 0.7) * 0.28 * there);
    });
    let spikes = plant(fx, b, at, radius * 0.97, 16, 2.6);
    let spikes: Vec<_> = spikes.into_iter().map(|c| (c.far * RACES, c)).collect();
    grow(fx, spikes, HOLDS - RACES * 0.5, true);
    for _ in 0..16 {
        let way = fx.any().with_y(0.0) * radius * 0.7;
        let life = fx.between(0.7, 1.2);
        fx.bit(Bit {
            at: at + way + Vec3::Y * 0.2,
            speed: Vec3::Y * 0.4,
            life,
            size: (0.09, 0.0),
            colour: WHITE * 1.8,
            look: Look::Star,
            ..default()
        });
    }
}

/// A long winter is everywhere: it snows on all of the map, and flowers of frost open all over the ground.
fn winters(s: &mut Stage, part: f32, begins: bool) {
    let sim = &s.b.sim;
    let map = &sim.setup.map;
    let light = (1.0 - part).min(part * 6.0).min(1.0);
    s.canvas.pool(true, s.at + Vec3::Y * 0.02, 1.3, FROST * 0.18);
    s.canvas.spot(true, s.muzzle(), 0.30, FROST * (0.35 + 0.35 * light));
    // (two of them don't make two winters)
    let first = sim.towers.iter().find(|t| t.stats.range >= EVERYWHERE && t.kind == Tower::Cryo).is_some_and(|t| t.id == s.t.id);
    if !first || !s.going {
        return;
    }
    let anywhere = |fx: &mut Effects| {
        let hex = hex_of((fx.chance() * map.cells.len() as f32) as usize);
        let off = fx.any() * 0.5;
        (hex, world(hex.centre(), 0.0) + off.with_y(0.0))
    };
    for _ in 0..((s.dt * 58.0 + s.fx.chance()) as u32).min(4) {
        let (_, at) = anywhere(s.fx);
        let (near, sway) = (s.fx.chance(), s.fx.any());
        let speed = Vec3::new(0.55 + sway.x * 0.2, -0.62 - 0.2 * near, 0.16 + sway.z * 0.1);
        let size = 0.032 + 0.036 * near * near;
        s.fx.bit(Bit { at: at.with_y(1.5), speed, drag: 0.0, life: 2.0, size: (size, size), colour: WHITE * 1.1, ..default() });
    }
    if s.fx.chance() < s.dt * 6.5 {
        let (hex, at) = anywhere(s.fx);
        if map.cell(hex).is_some_and(|c| c.walkable() || c.buildable()) && sim.tower_at(hex).is_none() {
            let (size, turn) = (s.fx.between(0.18, 0.40), s.fx.chance());
            flower(s.fx, floor(map, at), size, turn);
        }
    }
    if s.fx.chance() < s.dt * 1.5 {
        let (_, at) = anywhere(s.fx);
        gust(s.fx, at.with_y(0.35));
    }
    if begins {
        let grows = rime(s.fx, map, s.at, 1.25, 12);
        s.fx.show(BREATH, move |canvas, part| {
            grows.draw(canvas, 0.4 + 2.5 * part, FROST * 0.55 * ((1.0 - part) * 2.0).min(1.0));
        });
        // one long breath goes over all of the land
        let (at, id) = (s.at, s.t.id as f32);
        let steps: Vec<_> = (0..22).map(|n| edge(map, at, 0.5 + 0.5 * n as f32, id, 0.03)).collect();
        s.fx.show(BREATH * 0.95, move |canvas, part| {
            let on = part * 21.0;
            let (n, between) = (on as usize, on.fract());
            // (two of them are drawn, one coming and one going, so that it glides)
            for (n, light) in [(n, 1.0 - between), (n + 1, between)] {
                if let Some(points) = steps.get(n) {
                    let colour = FROST * 0.24 * light * (1.0 - part * 0.6);
                    points.windows(2).for_each(|w| canvas.strip(true, w[0], w[1], 0.45, colour, colour));
                }
            }
        });
    }
}

/// A flower of frost: it opens on the ground and melts.
fn flower(fx: &mut Effects, at: Vec3, size: f32, turn: f32) {
    fx.show(2.8, move |canvas, part| {
        let (open, light) = ((part * 4.0).min(1.0), 0.75 * ((1.0 - part) * 2.0).min(1.0));
        for k in 0..6 {
            let a = (k as f32 + turn) * TAU / 6.0;
            let (out, side) = (Vec3::new(a.cos(), 0.0, a.sin()) * size, Vec3::new(-a.sin(), 0.0, a.cos()) * size);
            canvas.strip(true, at, at + out * open, 0.032, FROST * light, FROST * light);
            for way in [-0.32, 0.32] {
                let from = at + out * 0.55 * open;
                canvas.strip(true, from, from + (out * 0.3 + side * way) * open, 0.026, FROST * light, FROST * light * 0.5);
            }
        }
    });
}

/// A gust that carries snow with it, seen as a thin curl.
fn gust(fx: &mut Effects, at: Vec3) {
    let (bend, phase) = (fx.between(0.12, 0.3), fx.chance() * TAU);
    fx.show(1.5, move |canvas, part| {
        let light = (part * TAU / 2.0).sin() * 0.30;
        let point = |n: usize| {
            let far = part * 2.6 + n as f32 * 0.17;
            at + Vec3::new(far, 0.05 * (far * 3.0).sin(), 0.25 * far + bend * (far * 2.4 + phase).sin())
        };
        for n in 0..8 {
            let (a, b) = (n as f32 / 8.0, (n + 1) as f32 / 8.0);
            canvas.line(true, point(n), point(n + 1), 0.045, FROST * light * a, FROST * light * b);
        }
    });
}

/// A blizzard: snow and splinters of ice race round it.
fn whirls(s: &mut Stage, awake: f32) {
    let (t, range, map) = (s.t, s.t.stats.range, &s.b.sim.setup.map);
    let strong = 0.30 + 0.70 * awake;
    // (kept as an angle, or it would jump when it gets faster)
    let kept = s.fx.kept.entry(t.id).or_default();
    kept[3] = (kept[3] + if s.going { s.dt * (0.8 + 2.4 * awake) } else { 0.0 }) % (TAU * 100.0);
    let turn = kept[3];
    // arms of driven snow that wind outwards over the ground
    for arm in 0..3 {
        let from = turn * 0.8 + arm as f32 * TAU / 3.0;
        let steps = 14;
        let point = |n: usize, wide: f32| {
            let part = n as f32 / steps as f32;
            let a = from - part * 2.9;
            floor(map, s.at + Vec3::new(a.cos(), 0.0, a.sin()) * (0.36 + (range - 0.36) * part + wide)) + Vec3::Y * 0.05
        };
        for n in 0..steps {
            let light = |n: usize| (n as f32 / steps as f32 * TAU / 2.0).sin() * strong;
            let (a, b) = (FROST * light(n), FROST * light(n + 1));
            for (off, wide, much) in [(-0.14, 0.75, 0.30), (0.0, 0.30, 0.42)] {
                s.canvas.strip(true, point(n, off), point(n + 1, off), wide, a * much, b * much);
            }
        }
    }
    // what flies with the wind: the nearer to the middle the faster
    let n = (14.0 + 48.0 * awake) as u32;
    for k in 0..n {
        let (far, high, phase) = (luck(k * 3), luck(k * 3 + 1), luck(k * 3 + 2));
        let radius = 0.42 + (range - 0.45) * far.sqrt();
        let a = phase * TAU + turn * (2.3 - 1.1 * far);
        let high = 0.12 + 0.75 * high * (1.0 - 0.5 * far) + 0.05 * (turn * 2.0 + phase * TAU).sin();
        let point = |a: f32| s.at + Vec3::new(a.cos() * radius, high, a.sin() * radius);
        let long = (0.06 + 0.26 * awake) / radius.max(0.6);
        let light = WHITE * (0.5 + 0.9 * phase) * strong;
        s.canvas.line(true, point(a - long), point(a), 0.026 + 0.022 * phase, light * 0.05, light * 1.5);
    }
    s.canvas.pool(true, s.at + Vec3::Y * 0.03, range * 1.15, FROST * 0.13 * strong);
    if !s.going || awake < 0.3 {
        return;
    }
    if s.fx.chance() < s.dt * 14.0 {
        let a = s.fx.chance() * TAU;
        let (out, side) = (Vec3::new(a.cos(), 0.0, a.sin()), Vec3::new(-a.sin(), 0.0, a.cos()));
        let far = s.fx.between(0.5, 0.9);
        mist(s.fx, s.at + out * range * far + Vec3::Y * 0.15, side * 1.9, 0.8, 0.5, 0.26);
    }
    // and it cuts whoever is in it
    if s.fx.chance() < s.dt * 16.0 {
        let near: Vec<_> = s.b.sim.creatures.iter().filter(|c| !c.under && c.at.distance(t.at) < range).collect();
        if let Some(c) = near.get((s.fx.chance() * near.len() as f32) as usize) {
            let at = world(c.at, if c.spec().flies { crate::view::HIGH } else { 0.2 }) + s.fx.any() * c.size() * 0.4;
            let turn = s.fx.chance() * TAU;
            s.fx.bit(Bit { at, life: 0.16, size: (0.17, 0.04), colour: WHITE * 2.2, look: Look::Star, turn, ..default() });
        }
    }
}
