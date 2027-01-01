//! The pulse gun: plasma that really flies, in short slugs from one barrel after the other. What it becomes in
//! its paths and endings differs in shape and rhythm, not only in colour.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::way::*;
use super::{Fired, Stage, round, spot};
use crate::board::world;
use crate::canvas::{Canvas, Look};
use crate::dress;
use crate::effects::*;

const TEAL: LinearRgba = LinearRgba::rgb(0.10, 0.92, 0.95);
const PALE: LinearRgba = LinearRgba::rgb(0.75, 1.0, 0.97);
/// The white of what is hottest in it: a little warm, or nobody would see it before the rest.
const WHITE: LinearRgba = LinearRgba::rgb(1.0, 0.96, 0.82);
const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
const BRASS: LinearRgba = LinearRgba::rgb(0.75, 0.48, 0.14);
const SMOKE: LinearRgba = LinearRgba::new(0.26, 0.22, 0.21, 0.8);

/// A disc is this long on its way to the first, and to each it jumps on to.
const DISC: f32 = 0.09;

pub fn fires(s: &mut Fired) {
    if let Some(at) = dress::plates_at(s.sim, s.to, 0.12) {
        s.fx.glance(at);
    }
    let (from, to, t) = (s.from, spot(s.b, s.to), s.t);
    let luck = s.fx.chance();
    let quick = 0.045 + 0.014 * from.distance(to);
    let mut way = Way { from, to, bend: Vec3::ZERO, time: quick, luck };
    // barrels at the sides of a fan shoot round the outside
    let foot = world(t.at, from.y);
    let across = (to - foot).with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y);
    let side = (from - foot).dot(across);
    let fx = &mut *s.fx;
    match (t.stats.ending, path(t.form)) {
        (Some(Ending::BulletStorm), _) => {
            let heat = t.heat;
            // like water from a hose that is swung, and out of both its bundles
            way.bend = across * (s.sim.ticks as f32 * 0.31).sin() * (0.05 + 0.07 * heat);
            let ways = [way, Way { from: from - across * 2.0 * side, ..way }];
            fx.show(way.time + 0.26, move |c, part| storm(c, &ways, part * (way.time + 0.26), heat));
            if luck < 0.5 {
                casing(fx, foot, from, across);
            }
        }
        (Some(Ending::Ricochet), _) => {
            way.time = DISC;
            fx.show(DISC + 0.17, move |c, part| disc(c, &way, part * (DISC + 0.17), true));
        }
        (Some(Ending::WhiteHeat), _) => {
            way.time = quick + 0.03;
            fx.show(way.time + 0.85, move |c, part| molten(c, &way, part * (way.time + 0.85)));
        }
        (Some(Ending::PowderKeg), _) => {
            let out = s.out;
            (way.time, way.bend) = (quick + 0.06, Vec3::Y * 0.30);
            fx.show(way.time + 0.6, move |c, part| keg(c, &way, out, part * (way.time + 0.6)));
            fx.after(way.time, move |fx| breaks_open(fx, way.hit()));
        }
        (Some(_), _) => {
            // each serpent leaves along its own snout, wherever that looks
            way = Way { time: quick + 0.05, ..way }.leaves(s.out);
            fx.show(way.time + BITES, move |c, part| serpent(c, &way, part * (way.time + BITES)));
        }
        _ if t.level < 2 => {
            fx.show(way.time + SPLASH, move |c, part| dart(c, &way, part * (way.time + SPLASH)));
        }
        _ if t.level < 3 => {
            way.time = quick + 0.02;
            let from = pair(from, &s.guns);
            fx.show(way.time + SPLASH, move |c, part| linked(c, &way, from, part * (way.time + SPLASH)));
        }
        _ if t.level < TOP => {
            // what ran along all its barrels comes together before them, and leaves from there
            let guns = if s.guns.is_empty() { vec![from] } else { std::mem::take(&mut s.guns) };
            let out = s.out;
            way = Way { from: gathers(&guns, out), time: quick + 0.02, ..way };
            fx.show(way.time + 0.34, move |c, part| comet(c, &way, (&guns, out), part * (way.time + 0.34)));
        }
        (_, 0) => {
            fx.show(way.time + 0.22, move |c, part| stream(c, &way, part * (way.time + 0.22)));
            casing(fx, foot, from, across);
        }
        (_, 1) => {
            (way.time, way.bend) = (quick + 0.02, Vec3::Y * 0.12);
            fx.show(way.time + 0.6, move |c, part| coal(c, &way, part * (way.time + 0.6)));
        }
        _ => {
            fx.show(way.time + 0.2, move |c, part| fork(c, &way, part * (way.time + 0.2)));
        }
    }
}

/// How long one sees where it hit.
const SPLASH: f32 = 0.24;

/// A head of light: round in front, and it runs out to its tail.
fn blade(c: &mut Canvas, tip: Vec3, tail: Vec3, width: f32, colour: LinearRgba) {
    const N: usize = 8;
    c.glow(N, |i| {
        let x = i as f32 / N as f32;
        (tip.lerp(tail, x), width * (PI * x.powf(0.72)).sin().max(0.0), colour)
    });
}

/// What it strikes sprays on the way the shot had: `n` tongues, `wide` apart in all, and a bow runs over the ground
/// before them.
fn sprays(c: &mut Canvas, w: &Way, age: f32, n: u32, wide: f32, far: f32, colour: LinearRgba) {
    let there = fades(age, SPLASH);
    if there <= 0.0 {
        return;
    }
    let (at, on) = (w.hit(), w.ahead(1.0).with_y(0.0).normalize_or(Vec3::X));
    let out = far * bursts(age / 0.14);
    for i in 0..n {
        let x = if n > 1 { i as f32 / (n - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        let way = Quat::from_rotation_y(x * wide / 2.0) * on + Vec3::Y * 0.35 * (1.0 - x.abs());
        let reach = out * (1.0 - 0.45 * x.abs()) * (0.9 + 0.2 * w.odd(i));
        splinter(c, at + way * reach, at + way * reach * 0.25, 0.10 * there.sqrt(), lit(colour.mix(&WHITE, there * 0.6), 3.0 * there));
    }
    let low = at.with_y(at.y.max(0.06));
    c.glow(20, |i| {
        let x = i as f32 / 10.0 - 1.0;
        let edge = Quat::from_rotation_y(x * wide * 0.6) * on * out * (1.15 - 0.2 * x * x);
        (low + edge, 0.075 * (1.0 - 0.9 * x * x) * there, lit(colour, 2.4 * there * (1.0 - x * x)))
    });
}

/// Fire that stands before a muzzle for a moment, with a tongue out of each side of its brake. The barrel hides what is
/// in it.
fn flares(c: &mut Canvas, w: &Way, t: f32, long: f32) {
    let there = fades(t, 0.055);
    if there > 0.0 {
        let ahead = w.ahead(0.0);
        let (side, _) = round(ahead);
        // (it burns from inside: the barrel jumps back meanwhile)
        let root = w.from - ahead * 0.08;
        c.lying(|c| {
            for (long, wide, colour) in [(long, 0.30 * long, TEAL.mix(&PALE, 0.2)), (long * 0.65, 0.17 * long, WHITE)] {
                c.tongue(root, w.from + ahead * long, wide, lit(colour, 3.4 * there), lit(colour, 1.6 * there));
            }
            for x in [-1.0, 1.0] {
                let out = w.from + (side * x - ahead * 0.25) * long * 0.60;
                c.tongue(w.from, out, long * 0.12, lit(TEAL.mix(&PALE, 0.5), 3.0 * there), lit(TEAL, 1.2 * there));
            }
        });
    }
}

/// Level 1: an arrowhead of plasma, open behind, that cuts a wake into the air as a boat does into water.
fn dart(c: &mut Canvas, w: &Way, t: f32) {
    flares(c, w, t, 0.30);
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let (at, ahead) = (w.at(part), w.ahead(part));
        let (side, _) = round(ahead);
        let gone = (w.long() * part).min(0.62);
        let tip = at + ahead * 0.10;
        blade(c, tip, at - ahead * gone.min(0.24), 0.10, lit(WHITE, 4.0));
        for x in [-1.0, 1.0] {
            // (as much of it as has left the barrel)
            let open = |back: f32| at - ahead * (back * gone - 0.10) + side * x * (0.30 * back * gone);
            c.taper(tip - ahead * 0.03, open(0.45), (0.055, 0.045), lit(PALE, 2.6), lit(TEAL, 2.2));
            c.taper(open(0.45), open(1.0), (0.045, 0.0), lit(TEAL, 2.2), lit(TEAL, 0.0));
        }
    }
    let hit = t - w.time;
    sprays(c, w, hit, 3, 1.5, 0.50, TEAL);
    c.stamp(true, Look::Star, w.hit(), 0.20, w.luck * PI, lit(WHITE, 2.4 * fades(hit, 0.07)));
}

/// The two barrels a shot of level 2 leaves: both of one pod, and of the other the next time. `from` is the one
/// whose turn it is.
fn pair(from: Vec3, guns: &[Vec3]) -> [Vec3; 2] {
    let turn = guns.iter().position(|g| *g == from).unwrap_or(0);
    // (the first two are on the left, the others on the right)
    match guns {
        [a, b, c, d] => [[*a, *b], [*c, *d], [*b, *a], [*d, *c]][turn],
        _ => [from; 2],
    }
}

/// Level 2: two bolts out of both barrels of a pod, tied to each other: they whirl round their string as they fly,
/// and it wraps itself round whoever they hit.
fn linked(c: &mut Canvas, w: &Way, from: [Vec3; 2], t: f32) {
    let part = t / w.time;
    let (side, up) = round(w.ahead(0.0));
    let place = |k: usize, part: f32| {
        let turn = part * 1.35 * TAU + k as f32 * PI + w.luck * TAU;
        let (sin, cos) = turn.sin_cos();
        from[k].lerp(w.to, part) + (side * cos + up * sin) * 0.15 * (part * PI).sin().max(0.0).sqrt()
    };
    for (k, from) in from.into_iter().enumerate() {
        flares(c, &Way { from, ..*w }, t - 0.012 * k as f32, 0.24);
        if (0.0..1.0).contains(&part) {
            let at = |back: f32| place(k, (part - back / w.long()).max(0.0));
            c.glow(5, |i| {
                let x = i as f32 / 5.0;
                (at(0.42 * x), 0.085 * (1.0 - x), lit(TEAL.mix(&rgb(0.05, 0.45, 0.75), x), 2.8 * (1.0 - x)))
            });
            blade(c, at(-0.08), at(0.17), 0.115, lit(WHITE, 3.6));
        }
    }
    if (0.0..1.0).contains(&part) {
        // the string is never still
        let (a, b, beat) = (place(0, part), place(1, part), (t * 70.0) as u32);
        c.glow(4, |i| {
            let off = Vec3::new(w.odd(beat + i as u32), w.odd(beat + i as u32 + 40), w.odd(beat + i as u32 + 80));
            let off = off * if i % 4 == 0 { 0.0 } else { 0.045 };
            (a.lerp(b, i as f32 / 4.0) + off, 0.045, lit(PALE, 3.0))
        });
    }
    let hit = t - w.time;
    // one to the left and one to the right of whoever stands in the way
    let on = w.ahead(1.0);
    for x in [-1.0, 1.0] {
        let turned = Way { to: w.to + side * x * 0.09, from: w.to - Quat::from_rotation_y(-0.55 * x) * on, bend: Vec3::ZERO, ..*w };
        sprays(c, &turned, hit, 2, 0.5, 0.58, TEAL);
    }
    let there = fades(hit, 0.12);
    if there > 0.0 {
        let far = 0.26 * (1.0 - 0.7 * bursts(hit / 0.10));
        c.glow(12, |i| {
            let (z, x) = (i as f32 / 12.0 * TAU * 1.5 + w.luck * TAU).sin_cos();
            let far = far * (1.0 - i as f32 / 16.0);
            (w.to + Vec3::new(x * far, 0.02 + 0.012 * i as f32, z * far), 0.05, lit(PALE, 3.0 * there))
        });
    }
}

/// So long before level 3 fires one sees what it will fire with.
const LOADS: f32 = 0.24;

/// Where what ran along all the barrels comes together: before the middle of them.
fn gathers(guns: &[Vec3], ahead: Vec3) -> Vec3 {
    guns.iter().sum::<Vec3>() / guns.len().max(1) as f32 + ahead * 0.32
}

/// Before level 3 fires, light runs along each of its barrels, over one coil after the other, and jumps from
/// their muzzles to one point between them.
pub fn charges(s: &mut Stage) {
    // (when it is full it stands there until the shot goes, which takes up to one step of the rules)
    let full = 1.0 - s.waits() / LOADS;
    if s.t.level != 3 || s.muzzles.is_empty() || full <= 0.0 || !s.b.sim.sees(s.t) {
        return;
    }
    let (ahead, now, middle) = (s.ahead, s.now, gathers(&s.muzzles, s.ahead));
    let c = &mut *s.canvas;
    c.lying(|c| {
        for (n, tip) in s.muzzles.iter().enumerate() {
            // (on the side of the barrel that is seen)
            let side = c.behind(*tip, -0.09);
            let on = |back: f32| side - ahead * back;
            let run = (full / 0.7).min(1.0);
            let (head, tail) = (on(0.36 * (1.0 - run)), on(0.36));
            let next = on(0.36 * (1.0 - run) - 0.06);
            c.line(true, tail, head, 0.05, lit(TEAL, 0.5), lit(TEAL.mix(&PALE, 0.6), 2.6));
            blade(c, next, on(0.36 * (1.0 - run) + 0.12), 0.07, lit(WHITE, 3.2));
            for coil in [0.17, 0.137, 0.104] {
                if 0.36 * (1.0 - run) < coil {
                    c.spot(true, on(coil), 0.055, lit(TEAL, 1.8));
                }
            }
            // over to the others
            let jump = ((full - 0.6) / 0.4).max(0.0);
            if jump > 0.0 {
                let beat = (now * 60.0) as i32 as f32 + n as f32 * 3.7;
                let off = Vec3::new(beat.sin(), (beat * 1.7).cos(), (beat * 2.3).sin()) * 0.03;
                let to = tip.lerp(middle, jump);
                c.taper(*tip, tip.midpoint(to) + off, (0.05, 0.035), lit(TEAL, 1.6), lit(PALE, 2.6));
                c.taper(tip.midpoint(to) + off, to, (0.035, 0.02), lit(PALE, 2.6), lit(WHITE, 3.0));
            }
        }
    });
    let grown = ((full - 0.6) / 0.4).max(0.0);
    c.stamp(true, Look::Star, middle, 0.17 * grown, now * 9.0, lit(PALE, 2.4 * grown));
}

/// Level 3: a heavy lance of light. What came from the barrels is wound round it, and comes undone behind it.
fn comet(c: &mut Canvas, w: &Way, (guns, out): (&[Vec3], Vec3), t: f32) {
    let flash = fades(t, 0.11);
    if flash > 0.0 {
        let ahead = w.ahead(0.0);
        // out of each mouth, which the kick has thrown back; what is still in the barrel is hidden
        let strand =
            |c: &mut Canvas, g: &Vec3| c.taper(*g - out * 0.14, w.from, (0.05, 0.06), lit(PALE, 2.4 * flash), lit(WHITE, 3.0 * flash));
        c.lying(|c| guns.iter().for_each(|g| strand(c, g)));
        c.lying(|c| c.tongue(w.from, w.from + ahead * 0.50, 0.17, lit(TEAL.mix(&WHITE, 0.4), 3.4 * flash), lit(TEAL, 1.6 * flash)));
    }
    let (part, hit) = (t / w.time, t - w.time);
    let (side, up) = round(w.ahead(0.0));
    let back = |far: f32| part - far / w.long();
    if (0.0..1.0).contains(&part) {
        let at = |far: f32| w.at(back(far).clamp(0.0, 1.0));
        c.glow(5, |i| {
            let x = i as f32 / 5.0;
            (at(0.75 * x - 0.05), 0.26 * (x * 6.0).min(1.0) * (1.0 - x), lit(TEAL, 1.5 * (1.0 - x)))
        });
        blade(c, w.at(part) + w.ahead(part) * 0.20, at(0.40), 0.17, lit(WHITE, 4.0));
    }
    // three threads; they stay in the air for a moment, wider and wider
    let left = fades(hit.max(0.0), 0.20);
    if left > 0.0 && part > 0.0 {
        for k in 0..3 {
            c.glow(20, |i| {
                let far = i as f32 / 20.0 * 1.15;
                let x = back(far).clamp(0.0, 1.0);
                let (sin, cos) = (x * w.long() * 7.0 + k as f32 * TAU / 3.0 + w.luck * TAU).sin_cos();
                let wide = (0.05 + 0.11 * far) * (x * 8.0).min(1.0);
                let light = (1.0 - far / 1.15) * left;
                (w.at(x) + (side * cos + up * sin) * wide, 0.05, lit(TEAL.mix(&PALE, light), 2.4 * light))
            });
        }
    }
    // it goes through, and tears the ground open behind whom it hit
    sprays(c, w, hit, 7, 1.7, 0.85, TEAL);
    sprays(c, w, hit - 0.07, 0, 2.0, 1.05, TEAL);
    let there = fades(hit, 0.32);
    if there > 0.0 {
        let on = w.ahead(1.0).with_y(0.0).normalize_or(Vec3::X);
        let low = w.to.with_y(w.to.y.max(OVER));
        c.strip(true, low, low + on * 0.8 * bursts(hit / 0.12), 0.16 * there, lit(PALE, 2.2 * there), lit(TEAL, 0.0));
        c.stamp(true, Look::Star, w.hit(), 0.34, w.luck * PI, lit(WHITE, 2.4 * fades(hit, 0.09)));
    }
}

/// The gatling: needles, thin and long, so many that they are a stream, and a tongue of flame that never rests.
fn stream(c: &mut Canvas, w: &Way, t: f32) {
    for i in 0..3 {
        let t = t - 0.055 * i as f32;
        tongue(c, w, t, i, 0.0);
        // (every third one is lit)
        needle(c, w, t, i, if i == 1 { GOLD } else { PALE.mix(&TEAL, 0.4) });
    }
}

fn tongue(c: &mut Canvas, w: &Way, t: f32, i: u32, heat: f32) {
    let there = fades(t, 0.05);
    if there > 0.0 {
        let long = 0.26 + 0.10 * w.odd(i) + 0.14 * heat;
        let colour = PALE.mix(&GOLD, 0.35 + 0.5 * heat);
        c.ray(w.from, w.from + w.ahead(0.0) * long, 0.15, lit(colour, 2.6 * there));
        fan(c, w.from, w.ahead(0.0), 2 + (heat * 2.0) as u32, 1.9, (0.0, long * 0.6), 0.09, lit(colour, 1.7 * there));
    }
}

/// Three dashes close behind each other, and the tick with which they arrive.
fn needle(c: &mut Canvas, w: &Way, t: f32, i: u32, colour: LinearRgba) {
    // (they don't all hit the same spot)
    let off = Vec3::new(w.odd(i + 10), 0.0, w.odd(i + 20)) * 0.09;
    let part = t / w.time;
    for k in 0..3 {
        let (tip, tail) = (part - 0.30 * k as f32 / w.long(), part - (0.30 * k as f32 + 0.22) / w.long());
        if tip > 0.0 && tail < 1.0 {
            // each from another barrel of the bundle
            let beside = Quat::from_axis_angle(w.ahead(0.0), (i + k) as f32 * 2.1 + w.luck * TAU) * Vec3::Y * 0.05;
            let point = |part: f32| {
                let part = part.clamp(0.0, 1.0);
                w.at(part) + off * part + beside
            };
            let glow = 1.0 - 0.25 * k as f32;
            c.line(true, point(tail), point(tip), 0.085, lit(colour, 1.2 * glow), lit(colour, 4.5 * glow));
        }
    }
    let there = fades(t - w.time, 0.10);
    if there > 0.0 {
        let turn = w.odd(i) * PI;
        c.stamp(true, Look::Star, w.hit() + off, 0.15, turn, lit(colour, 2.4 * there));
        fan(c, w.hit() + off, -w.ahead(1.0), 2, 1.0 + w.odd(i), (0.05, 0.28), 0.045, lit(colour, 2.4 * there));
    }
}

/// The shell of a round that was fired jumps out to the side.
fn casing(fx: &mut Effects, foot: Vec3, from: Vec3, across: Vec3) {
    let out = if fx.chance() < 0.5 { across } else { -across };
    let speed = out * fx.between(0.8, 1.4) + Vec3::Y * fx.between(1.4, 2.0);
    let (turn, spin) = (fx.chance() * TAU, fx.between(12.0, 26.0));
    let at = foot.lerp(from, 0.35) + out * 0.10;
    fx.bit(Bit {
        at,
        speed,
        fall: 8.0,
        life: 0.55,
        size: (0.055, 0.05),
        colour: BRASS,
        light: false,
        look: Look::Shard,
        turn,
        spin,
        ..default()
    });
}

/// Bullet Storm: the stream sways like a jet of water. The hotter it runs the denser and the more golden it is,
/// and the more petals the flame at its mouth has.
fn storm(c: &mut Canvas, ways: &[Way; 2], t: f32, heat: f32) {
    let colour = PALE.mix(&GOLD, heat);
    for i in 0..2 + (heat * 2.0).round() as u32 {
        let (w, t) = (&ways[i as usize % 2], t - 0.022 * i as f32);
        // (its flame stands along the barrels, however the stream sways)
        tongue(c, &Way { bend: Vec3::ZERO, ..*w }, t, i, 0.4 + heat);
        jet(c, w, t, i, colour, heat);
    }
    let w = &ways[0];
    // sparks off whoever stands in it
    let hit = t - w.time;
    let there = fades(hit, 0.24) * heat;
    if there > 0.0 {
        for i in 0..3 {
            let way = Vec3::new(w.odd(i + 30), 0.9 + 0.5 * w.odd(i + 40), w.odd(i + 50)) * 1.9;
            let at = |t: f32| w.hit() + way * t - Vec3::Y * 4.0 * t * t;
            c.line(true, at((hit - 0.05).max(0.0)), at(hit), 0.04, lit(GOLD, 0.2), lit(GOLD, 3.4 * there));
        }
    }
}

/// How a jet of it goes: straight out of the barrel, and it sways only further out.
fn sways(w: &Way, part: f32) -> Vec3 {
    w.from.lerp(w.to, part) + w.bend * (6.75 * part * part * (1.0 - part))
}

/// A piece of it, bent as its way is.
fn jet(c: &mut Canvas, w: &Way, t: f32, i: u32, colour: LinearRgba, heat: f32) {
    let part = t / w.time;
    let long = (0.42 + 0.14 * heat) / w.long();
    let point = |k: u32| sways(w, (part - long * k as f32 / 4.0).clamp(0.0, 1.0));
    for k in 0..4 {
        if part - long * k as f32 / 4.0 > 0.0 && part - long * (k + 1) as f32 / 4.0 < 1.0 {
            let glow = |k: u32| lit(colour, 3.4 * (1.0 - k as f32 / 4.0).powi(2) + 0.1);
            c.line(true, point(k + 1), point(k), 0.06 + 0.03 * heat, glow(k + 1), glow(k));
        }
    }
    if (0.0..1.0).contains(&part) {
        // drops of it, not a beam
        c.spot(true, point(0), 0.07 + 0.02 * heat, lit(colour, 1.4));
    }
    let there = fades(t - w.time, 0.09);
    if there > 0.0 {
        c.stamp(true, Look::Star, w.hit(), 0.15 + 0.08 * heat, w.odd(i) * PI, lit(colour, 2.4 * there));
    }
}

/// Ricochet: a saw blade of light that spins flat over the ground, and rings where it strikes.
fn disc(c: &mut Canvas, w: &Way, t: f32, fresh: bool) {
    let flash = fades(t, 0.06);
    if fresh && flash > 0.0 {
        c.stamp(true, Look::Star, w.from, 0.20, FRAC_PI_4, lit(PALE, 2.2 * flash));
    }
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let (at, turn, r) = (w.at(part), w.luck * TAU + t * 38.0, 0.11);
        let rim = |i: f32, r: f32| {
            let (z, x) = (turn + i / 5.0 * TAU).sin_cos();
            at + Vec3::new(x, 0.0, z) * r
        };
        c.spot(true, at, 0.13, lit(TEAL, 1.2));
        for i in 0..5 {
            let i = i as f32;
            c.line(true, rim(i, r), rim(i + 1.0, r), 0.05, lit(PALE, 2.4), lit(PALE, 2.4));
            // its teeth lie back from the way it turns
            c.ray(rim(i, r), rim(i - 0.75, r * 2.3), 0.10, lit(TEAL.mix(&PALE, 0.5), 2.8));
        }
        // both edges cut the air
        let across = w.ahead(part).cross(Vec3::Y).normalize_or_zero() * r * 1.4;
        let tail = w.at((part - 0.6 / w.long()).max(0.0));
        for side in [across, -across] {
            c.ray(at + side, tail + side, 0.05, lit(TEAL, 1.4));
        }
    }
    let hit = t - w.time;
    let there = fades(hit, 0.16);
    if there > 0.0 {
        let at = w.to + Vec3::Y * 0.08;
        // like a stone that was struck: a cut edge that jumps outwards, and a long glint
        let far = 0.12 + 0.16 * bursts(hit / 0.12);
        hoop(c, at, far, 4, FRAC_PI_2, 0.07 * there, lit(TEAL.mix(&PALE, there), 2.6 * there));
        for side in [1.0, -1.0] {
            c.ray(at, at + c.facing(side, 0.35 * side) * far * 1.9, 0.07, lit(PALE, 2.8 * there));
        }
        c.spot(true, at, 0.14, lit(PALE, 1.8 * there * there));
    }
}

/// A shot that jumps on from one to another: the same disc goes on from where it is. It is its `n`th jump.
pub fn bounces(fx: &mut Effects, from: Vec3, to: Vec3, n: u32) {
    let way = Way { from, to, bend: Vec3::Y * 0.30, time: DISC, luck: fx.chance() };
    fx.after(DISC * (n + 1) as f32, move |fx| {
        fx.show(DISC + 0.17, move |c, part| disc(c, &way, part * (DISC + 0.17), false));
    });
}

/// Ember Rounds: a lump of coal, black outside, that smokes and breaks into crumbs that go on glowing.
fn coal(c: &mut Canvas, w: &Way, t: f32) {
    let flash = fades(t, 0.09);
    if flash > 0.0 {
        c.spot(true, w.from, 0.20, lit(FIRE, 2.6 * flash));
        c.ray(w.from, w.from + w.ahead(0.0) * 0.32, 0.22, lit(FIRE, 2.4 * flash));
    }
    // smoke stands where it flew
    for i in 0..4 {
        let part = 0.08 + 0.25 * i as f32;
        let size = 0.25 - 0.02 * i as f32;
        puff(c, w.at(part), size, w.odd(i), (t - part * w.time, 0.45), SMOKE);
    }
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let (at, turn) = (w.at(part), w.luck * TAU + t * 30.0);
        c.spot(true, at, 0.27, lit(FIRE, 1.5));
        c.stamp(false, Look::Smoke, at, 0.17, turn, lit(rgb(1.0, 0.30, 0.03), 3.0));
        for k in 0..3 {
            // its crust
            let (y, x) = (turn + k as f32 * 2.1).sin_cos();
            c.stamp(false, Look::Shard, at + c.facing(x, y) * 0.06, 0.055, turn * 1.3 + k as f32, rgb(0.03, 0.012, 0.01).with_alpha(1.0));
        }
        c.ray(at, w.at((part - 0.3 / w.long()).max(0.0)), 0.14, lit(FIRE, 1.6));
    }
    let hit = t - w.time;
    if hit >= 0.0 {
        let there = fades(hit, 0.12);
        c.spot(true, w.hit(), 0.26, lit(FIRE, 2.2 * there));
        for i in 0..5 {
            let way = Vec3::new(w.odd(i + 30), 1.1 + 0.4 * w.odd(i + 40), w.odd(i + 50)) * 1.15;
            let at = lands(w.hit(), way, hit);
            let glow = 1.0 - hit / 0.6;
            c.spot(true, at, 0.065, lit(rgb(1.0, 0.40, 0.04), 3.2 * glow * glow));
            c.stamp(false, Look::Shard, at, 0.035, way.x * 9.0, rgb(0.03, 0.012, 0.01).with_alpha(glow));
        }
    }
}

/// Where something thrown that way is after so many seconds: it falls, and stays where it comes down.
fn lands(from: Vec3, way: Vec3, t: f32) -> Vec3 {
    let (fall, floor) = (7.0, from.y.min(0.04));
    // (when it is down)
    let down = (way.y + (way.y * way.y + 2.0 * fall * (from.y - floor)).sqrt()) / fall;
    let t = t.min(down);
    from + way * t - Vec3::Y * (fall * 0.5 * t * t)
}

/// White Heat: molten metal. A drop swells at the point, stretches as it flies with beads behind it, splashes,
/// and what runs down cools from white to red.
fn molten(c: &mut Canvas, w: &Way, t: f32) {
    let swell = fades(t, 0.10);
    if swell > 0.0 {
        c.spot(true, w.from, 0.16 + 0.8 * t, lit(cools(0.35), 1.8 * swell));
        c.spot(true, w.from, 0.09, lit(cools(0.0), 3.0 * swell));
    }
    // one behind the other on a string that sags and tears
    let mut last: Option<Vec3> = None;
    for i in 0..4 {
        let (part, big) = ((t - 0.017 * i as f32) / w.time, [1.0, 0.66, 0.5, 0.36][i]);
        if !(0.0..1.0).contains(&part) {
            continue;
        }
        let at = w.at(part) - Vec3::Y * 0.05 * i as f32;
        c.spot(true, at, 0.21 * big, lit(cools(0.42), 1.5));
        splinter(c, at + w.ahead(part) * 0.12 * big, at - w.ahead(part) * 0.34 * big, 0.21 * big, lit(cools(0.10), 3.4));
        if let Some(last) = last {
            c.line(true, at, last, 0.035, lit(cools(0.5), 1.6), lit(cools(0.3), 2.4));
        }
        last = Some(at);
    }
    let hit = t - w.time;
    if hit >= 0.0 {
        let part = hit / 0.85;
        let colour = cools(0.15 + part);
        let ground = w.to.with_y(w.to.y.min(0.05));
        c.decal(true, Look::Splash, ground, 0.24 + 0.12 * bursts(part * 3.0), w.luck * TAU, lit(colour, 2.0 * (1.0 - part).powi(2)));
        c.pool(true, ground, 0.34, lit(cools(0.5), 0.7 * (1.0 - part).powi(2)));
        let there = fades(hit, 0.14);
        c.spot(true, w.hit(), 0.24, lit(cools(0.3), 2.0 * there));
        for i in 0..5 {
            let way = Vec3::new(w.odd(i + 30), 1.0 + 0.4 * w.odd(i + 40), w.odd(i + 50)) * 1.1;
            let (at, last) = (lands(w.hit(), way, hit), lands(w.hit(), way, hit - 0.06));
            c.ray(at, last, 0.12, lit(colour, 3.2 * (1.0 - part)));
            c.spot(true, at, 0.06, lit(colour, 3.0 * (1.0 - part)));
        }
    }
}

/// The colour of iron that was white hot when `part` of its time has passed.
fn cools(part: f32) -> LinearRgba {
    let (white, orange, red) = (rgb(1.0, 0.92, 0.70), rgb(1.0, 0.42, 0.07), rgb(0.55, 0.05, 0.01));
    if part < 0.35 { white.mix(&orange, part.max(0.0) / 0.35) } else { orange.mix(&red, ((part - 0.35) / 0.65).min(1.0)) }
}

/// Powder Keg: a small keg with two hoops, lobbed and tumbling, whose fuse spits. It breaks open, and its powder
/// crackles for a while.
fn keg(c: &mut Canvas, w: &Way, out: Vec3, t: f32) {
    // the bell hides what burns in it: only what comes out of its mouth is seen
    let flash = fades(t, 0.13);
    if flash > 0.0 {
        mouthful(c, w.from, out, (0.225, 0.62), 8, w.luck, (lit(FIRE, 2.6 * flash), lit(GOLD, 3.0 * flash)));
    }
    c.lying(|c| {
        for i in 0..4 {
            let away = out * (0.16 + 0.9 * t.min(0.25) * (1.0 + 0.5 * w.odd(i)));
            let off = Vec3::new(w.odd(i + 5), 0.4 * w.odd(i + 15), w.odd(i + 25)) * (0.10 + 0.4 * t.min(0.3));
            puff(c, w.from + away + off, 0.24, w.odd(i + 9), (t, 0.45), SMOKE);
        }
    });
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let at = w.at(part);
        // it comes out with its end first, and then tumbles
        let (right, above) = (out.dot(c.facing(1.0, 0.0)), out.dot(c.facing(0.0, 1.0)));
        let (sin, cos) = (above.atan2(right) + PI + 26.0 * (t - 0.02).max(0.0)).sin_cos();
        let (long, half) = (c.facing(cos, sin) * 0.15, c.facing(-sin, cos));
        let wood = rgb(0.85, 0.13, 0.03);
        let free = w.from.distance(at) > 0.45;
        // (fatter in the middle)
        c.line(false, at - long, at + long, 0.21, wood, wood);
        c.line(false, at - long * 0.6, at + long * 0.6, 0.28, wood, wood);
        let glows = |c: &mut Canvas| {
            c.spot(true, at, 0.24, lit(FIRE, 0.5));
            for k in [-0.6, 0.6] {
                c.line(true, at + long * k - half * 0.12, at + long * k + half * 0.12, 0.045, lit(GOLD, 1.6), lit(GOLD, 1.6));
            }
            spits(c, w, at + long * 1.3, t);
        };
        // (nor is any of it seen through the bell)
        if free { glows(c) } else { c.lying(glows) }
    }
    for i in 1..5 {
        let part = i as f32 / 5.0;
        let there = fades(t - part * w.time, 0.20);
        c.stamp(true, Look::Star, w.at(part), 0.12 * there, w.odd(i) * PI, lit(GOLD, 2.6 * there));
    }
    let hit = t - w.time;
    if hit >= 0.0 {
        puff(c, w.hit() + Vec3::Y * 0.15, 0.36, w.odd(3), (hit - 0.05, 0.5), SMOKE);
        // the powder: a crackle here, a crackle there
        for i in 0..3 {
            let beat = (hit * 18.0) as u32 + 7 * i;
            let at = w.hit() + Vec3::new(w.odd(beat), 0.3, w.odd(beat + 60)) * (0.12 + 0.35 * bursts(hit / 0.4));
            c.stamp(true, Look::Star, at, 0.12, w.odd(beat) * PI, lit(GOLD, 3.2 * (1.0 - hit / 0.6) * (1.0 - (hit * 18.0).fract())));
        }
    }
}

/// A keg that hits somebody goes off, too: small, but with all that belongs to it.
fn breaks_open(fx: &mut Effects, at: Vec3) {
    let way = Way { from: at, to: at, bend: Vec3::ZERO, time: 0.0, luck: fx.chance() };
    fx.show(0.5, move |c, part| {
        staves(c, &way, part * 0.7, 0.38);
        let there = fades(part, 0.5);
        c.ring(true, at.with_y(at.y.max(OVER)), 0.12 + 0.32 * bursts(part * 2.0), 0.08, lit(FIRE, 2.0 * there));
    });
    fx.flames(at, 1, 0.30, FIRE);
    fx.sparks(at, 3, 2.0, GOLD);
}

/// The burning end of a fuse.
fn spits(c: &mut Canvas, w: &Way, at: Vec3, t: f32) {
    let beat = (t * 40.0) as u32;
    c.stamp(true, Look::Star, at, 0.17 + 0.05 * w.odd(beat), w.odd(beat + 7) * PI, lit(GOLD, 3.0));
    for i in 0..2 {
        let way = Vec3::new(w.odd(beat + i), 0.4, w.odd(beat + i + 60)).normalize_or_zero();
        c.ray(at, at + way * 0.24, 0.045, lit(GOLD, 2.6));
    }
}

/// Trident: a dart with three points from each of its arms, straight along that, and a shaft of light behind it.
fn fork(c: &mut Canvas, w: &Way, t: f32) {
    let flash = fades(t, 0.05);
    if flash > 0.0 {
        // (it is over when the dart is out)
        c.ray(w.from, w.from + w.ahead(0.0) * 0.30, 0.16, lit(TEAL, 2.4 * flash));
        c.spot(true, w.from, 0.11, lit(PALE, 1.8 * flash));
    }
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let (at, ahead) = (w.at(part), w.ahead(part));
        let across = ahead.cross(Vec3::Y).normalize_or_zero();
        // (it unfolds as it flies)
        let wide = 0.10 * (part * 4.0).min(1.0);
        for (side, tip) in [(-1.0, 0.10), (0.0, 0.20), (1.0, 0.10)] {
            let root = at + across * side * wide - ahead * 0.10;
            c.line(true, at - ahead * 0.16, root, 0.045, lit(TEAL, 2.2), lit(TEAL, 2.6));
            splinter(c, at + across * side * wide + ahead * tip, root, 0.085, lit(PALE.mix(&TEAL, 0.35), 3.0));
        }
        c.ray(at, w.at((part - 0.6 / w.long()).max(0.0)), 0.07, lit(TEAL, 2.4));
    }
    let hit = t - w.time;
    let there = fades(hit, 0.2);
    if there > 0.0 {
        // three pricks that go on through
        let far = 0.16 + 0.26 * bursts(hit / 0.2);
        fan(c, w.hit(), w.ahead(1.0), 3, 1.2, (far - 0.24, far), 0.09, lit(TEAL.mix(&PALE, there), 3.0 * there));
    }
}

/// So long one sees how a serpent of the hydra bites.
const BITES: f32 = 0.24;

/// Hydra: serpents that strike out of its snouts. Each hangs on its own until it has bitten; then it lets go.
fn serpent(c: &mut Canvas, w: &Way, t: f32) {
    let (part, hit) = ((t / w.time).min(1.0), t - w.time);
    let ahead = w.ahead(0.0);
    let flash = fades(t, 0.07);
    if flash > 0.0 {
        // its breath
        c.lying(|c| c.tongue(w.from, w.from + ahead * 0.30, 0.10, lit(TEAL.mix(&PALE, 0.5), 3.0 * flash), lit(TEAL, 1.4 * flash)));
    }
    let end = (hit / 0.11).max(0.0);
    if end < 1.0 {
        let tail = end * end;
        let point = |k: f32| {
            // from its head to its tail
            let x = part + (tail - part) * k;
            let across = w.ahead(x).cross(Vec3::Y).normalize_or_zero();
            let far = x * w.long();
            // (still at the snout and at its goal)
            let calm = (far * 3.0).min(1.0) * ((1.0 - x) * w.long() * 4.0 + 0.25 * (1.0 - part)).min(1.0);
            w.at(x) + across * (far * 6.5 - t * 40.0 + w.luck * TAU).sin() * 0.095 * calm
        };
        const N: usize = 22;
        let deep = rgb(0.02, 0.35, 0.55);
        c.glow(N, |i| {
            let k = i as f32 / N as f32;
            (point(k), 0.125 * (1.0 - 0.72 * k), lit(TEAL.mix(&deep, k), 2.6 * (1.0 - 0.6 * k)))
        });
        if tail <= 0.0 {
            // (it comes from inside, also when the snout has jumped back)
            c.lying(|c| c.line(true, w.from - ahead * 0.13, w.from, 0.045, lit(TEAL, 1.2), lit(TEAL, 1.2)));
        }
        // its back shines
        c.glow(N, |i| {
            let k = i as f32 / N as f32;
            (point(k), 0.045 * (1.0 - k), lit(PALE, 2.6 * (1.0 - k)))
        });
        if hit < 0.0 {
            blade(c, point(0.0) + w.ahead(part) * 0.17, point(0.0) - w.ahead(part) * 0.13, 0.125, lit(PALE, 2.8));
        }
    }
    let there = fades(hit, 0.15);
    if there > 0.0 {
        // two jaws snap shut
        let open = 0.22 * (1.0 - (hit / 0.05).min(1.0));
        let (at, aside, above) = (w.to + Vec3::Y * 0.08, c.facing(1.0, 0.0), c.facing(0.0, 1.0));
        for above in [above, -above] {
            let jaw = |x: f32| at + aside * (x * 0.17) + above * (open + 0.13 - 0.10 * x * x);
            for (a, b) in [(-1.0, -0.4), (-0.4, 0.4), (0.4, 1.0)] {
                c.line(true, jaw(a), jaw(b), 0.05, lit(TEAL, 2.4 * there), lit(TEAL, 2.4 * there));
            }
            for x in [-0.55, 0.0, 0.55] {
                c.ray(jaw(x), jaw(x) - above * 0.13, 0.075, lit(PALE, 3.0 * there));
            }
        }
    }
}

/// Who dies burning by it goes up like a keg of powder: staves and hoops fly, a double flash, black smoke.
pub fn blows_up(fx: &mut Effects, at: Vec3, radius: f32) {
    let way = Way { from: at, to: at, bend: Vec3::ZERO, time: 0.0, luck: fx.chance() };
    fx.show(0.7, move |c, part| staves(c, &way, part * 0.7, radius));
    fx.flames(at + Vec3::Y * 0.1, 4, radius * 0.58, FIRE);
    fx.sparks(at + Vec3::Y * 0.15, 8, 2.6, GOLD);
    if at.y < 0.5 {
        fx.flash(at, radius * 1.4, lit(FIRE, 0.7), 0.3);
        fx.mark(Look::Soot, at, radius * 0.7, LinearRgba::new(0.006, 0.005, 0.008, 0.75), 7.0);
    }
}

fn staves(c: &mut Canvas, w: &Way, t: f32, radius: f32) {
    // twice, quickly: first the powder, then all of it
    for (late, big) in [(0.0, 0.6), (0.07, 1.0)] {
        let there = fades(t - late, 0.11);
        c.stamp(true, Look::Star, w.from + Vec3::Y * 0.12, radius * big, w.luck * TAU + late * 9.0, lit(GOLD, 2.4 * there));
    }
    let fade = 1.0 - t / 0.7;
    for i in 0..8 {
        let a = (i as f32 + 0.4 * w.odd(i)) / 8.0 * TAU;
        let way = Vec3::new(a.cos(), 1.1 + 0.4 * w.odd(i + 20), a.sin()) * radius * 1.7;
        let at = lands(w.from + Vec3::Y * 0.1, way, t);
        let turn = w.odd(i + 40) * TAU + t * 14.0;
        let half = Vec3::new(turn.cos(), 0.35 * turn.sin(), turn.sin()) * 0.13;
        let wood = rgb(0.20, 0.07, 0.03).with_alpha((fade * 3.0).min(1.0));
        c.line(false, at - half, at + half, 0.075, wood, wood);
        c.spot(true, at + half, 0.06, lit(EMBER, 2.4 * fade));
    }
    // its two hoops, still glowing, roll away
    for i in 0..2 {
        let side = if i == 0 { 1.0 } else { -1.0 };
        let out = Vec3::new(side, 0.9, 0.5 * w.odd(i + 60)) * radius * 1.1;
        let at = lands(w.from + Vec3::Y * 0.12, out, t);
        hoop(c, at, 0.15, 8, 0.0, 0.045, lit(cools(0.2 + t), 2.4 * fade));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn molten_iron_gets_darker_and_redder() {
        let all: Vec<LinearRgba> = (0..=20).map(|i| cools(i as f32 / 20.0)).collect();
        assert!(all.windows(2).all(|c| c[0].luminance() > c[1].luminance() && c[0].blue / c[0].red >= c[1].blue / c[1].red - 1e-6));
        assert_eq!(cools(2.0), cools(1.0));
    }

    #[test]
    fn crumbs_fall_and_stay_on_the_ground() {
        let from = Vec3::new(0.0, 0.9, 0.0);
        let at = |t: f32| lands(from, Vec3::new(1.0, 1.5, 0.0), t);
        assert_eq!(at(0.0), from);
        assert!(at(0.1).y > from.y && at(0.5).y < from.y);
        assert!((at(5.0).y - 0.04).abs() < 1e-4 && at(5.0) == at(6.0));
    }

    #[test]
    fn both_pods_of_level_2_fire_by_turns_and_each_barrel_leads_once() {
        let guns = [-0.3, -0.2, 0.2, 0.3].map(|x| Vec3::X * x);
        let all = guns.map(|g| pair(g, &guns));
        assert!(all.windows(2).all(|p| p[0][0].x * p[1][0].x < 0.0), "left and right in turn");
        assert!(all.iter().all(|p| p[0] != p[1] && p[0].x * p[1].x > 0.0), "two barrels of the same pod");
        assert!(guns.iter().all(|g| all.iter().filter(|p| p[0] == *g).count() == 1));
        // (and before its model is there)
        assert_eq!(pair(Vec3::Y, &[]), [Vec3::Y; 2]);
    }

    #[test]
    fn what_level_3_fires_gathers_before_the_middle_of_its_barrels() {
        let guns = [Vec3::new(-0.2, 0.5, 0.0), Vec3::new(0.2, 0.5, 0.0), Vec3::new(0.0, 0.8, 0.0)];
        assert!(gathers(&guns, Vec3::NEG_Z).distance(Vec3::new(0.0, 0.6, -0.32)) < 1e-5);
    }

    #[test]
    fn a_serpent_leaves_along_its_neck_and_arrives() {
        let straight = Way { from: Vec3::Y, to: Vec3::new(2.0, 0.2, 0.0), bend: Vec3::ZERO, time: 0.1, luck: 0.3 };
        for turn in [0.0, 50.0_f32, -104.0] {
            let neck = Quat::from_rotation_y(turn.to_radians()) * Vec3::X;
            let w = straight.leaves(neck);
            assert!(w.ahead(0.0).angle_between(neck) < 0.01, "{turn}");
            assert!(w.at(0.0).distance(w.from) < 1e-5 && w.at(1.0).distance(w.to) < 1e-5);
        }
    }

    #[test]
    fn the_storm_leaves_along_its_barrels_and_arrives() {
        let w = Way { from: Vec3::Y, to: Vec3::new(2.0, 0.0, 0.0), bend: Vec3::Z * 0.12, time: 0.1, luck: 0.3 };
        assert!(sways(&w, 0.0).distance(w.from) < 1e-5 && sways(&w, 1.0).distance(w.to) < 1e-5);
        assert!((sways(&w, 0.05) - w.from).angle_between(w.to - w.from) < 0.03);
        assert!(sways(&w, 0.66).z > 0.11);
    }
}
