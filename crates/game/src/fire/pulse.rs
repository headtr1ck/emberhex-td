//! The pulse gun: plasma that really flies, in short slugs from one barrel after the other. What it becomes in
//! its paths and endings differs in shape and rhythm, not only in colour.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::way::*;
use super::{Fired, aim};
use crate::board::world;
use crate::canvas::{Canvas, Look};
use crate::dress;
use crate::effects::*;

const TEAL: LinearRgba = LinearRgba::rgb(0.10, 0.92, 0.95);
const PALE: LinearRgba = LinearRgba::rgb(0.75, 1.0, 0.97);
const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
const BRASS: LinearRgba = LinearRgba::rgb(0.75, 0.48, 0.14);
const SMOKE: LinearRgba = LinearRgba::new(0.26, 0.22, 0.21, 0.8);

/// A disc is this long on its way to the first, and to each it jumps on to.
const DISC: f32 = 0.09;

pub fn fires(s: &mut Fired) {
    if let Some(at) = dress::plates_at(s.sim, s.to, 0.12) {
        s.fx.glance(at);
    }
    let (from, to, t) = (s.from, aim(s.b, s.to), s.t);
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
            (way.time, way.bend) = (quick + 0.06, Vec3::Y * 0.45);
            fx.show(way.time + 0.6, move |c, part| keg(c, &way, part * (way.time + 0.6)));
            fx.after(way.time, move |fx| breaks_open(fx, way.hit()));
        }
        (Some(_), _) => {
            // its necks stand out like the points of a star: each serpent leaves along its own and winds round
            way = Way { time: quick + 0.05, ..way }.leaves((from - foot).with_y(0.0).normalize_or(Vec3::X));
            fx.show(way.time + 0.24, move |c, part| serpent(c, &way, part * (way.time + 0.24)));
        }
        _ if t.level < TOP => {
            let level = t.level;
            way.time = quick + 0.015;
            let life = way.time + GAP * f32::from(level) + SPLASH;
            fx.show(life, move |c, part| slugs(c, &way, part * life, level));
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

/// So long after one bolt comes the next of the same shot.
const GAP: f32 = 0.050;
/// How long one sees where it hit.
const SPLASH: f32 = 0.26;

/// How large the bolts of one shot are at this level: from the third on a heavy one comes last.
fn sizes(level: u8) -> &'static [f32] {
    match level {
        1 => &[1.0],
        2 => &[1.0, 1.0],
        _ => &[0.85, 0.85, 1.7],
    }
}

/// It beats twice, as a heart does: the second time weaker.
fn beats(t: f32, life: f32) -> f32 {
    fades(t, life) + 0.55 * fades(t - life * 0.9, life)
}

/// Levels 1 to 3: a bead of plasma that pushes waves before it, and rings where it strikes. One, two, or two and
/// a heavy one.
fn slugs(c: &mut Canvas, w: &Way, t: f32, level: u8) {
    for (i, big) in sizes(level).iter().enumerate() {
        let t = t - GAP * i as f32;
        let heavy = *big > 1.2;
        let flash = beats(t, 0.045);
        if flash > 0.0 {
            // (it sits in the mouth, also while the barrel jumps back)
            let ahead = w.ahead(0.0);
            let root = w.from - ahead * 0.08;
            splinter(c, root, w.from + ahead * 0.24 * big, 0.17 * big.sqrt(), lit(TEAL, 2.2 * flash));
            splinter(c, root, w.from + ahead * 0.14 * big, 0.08 * big.sqrt(), lit(PALE, 2.6 * flash));
        }
        let part = t / w.time;
        if (0.0..1.0).contains(&part) {
            bolt(c, w, part, *big);
        }
        // two rings go out from there, one after the other
        let hit = t - w.time;
        for (late, far) in [(0.0, 0.24), (0.07, 0.17)] {
            let there = fades(hit - late, SPLASH - 0.07);
            if there > 0.0 {
                let wide = far * big.sqrt() * (0.25 + 0.75 * bursts((hit - late) / 0.15));
                let corners = if heavy { 14 } else { 10 };
                hoop(
                    c,
                    w.hit(),
                    wide,
                    corners,
                    0.0,
                    0.075 * big.sqrt() * (0.3 + 0.7 * there),
                    lit(TEAL.mix(&PALE, 0.5 * there), 2.4 * there),
                );
            }
        }
        let there = fades(hit, 0.12);
        if there > 0.0 {
            c.spot(true, w.hit(), 0.17 * big.sqrt(), lit(PALE, 1.8 * there));
            let out = bursts(hit / 0.12) * 0.24 * big.sqrt();
            fan(
                c,
                w.hit(),
                -w.ahead(1.0),
                if heavy { 5 } else { 3 },
                2.4,
                (out * 0.5, out + 0.09),
                0.065 * big.sqrt(),
                lit(TEAL, 3.0 * there),
            );
        }
    }
}

/// A round bead, white inside, that pushes a bow of light before it, and echoes behind it that get smaller: one beat
/// and its rest. The heavy one is a ring that turns round its bead, with two bows.
fn bolt(c: &mut Canvas, w: &Way, part: f32, big: f32) {
    let (at, ahead) = (w.at(part), w.ahead(part));
    let across = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let gone = w.long() * part;
    let heavy = big > 1.2;
    let throb = 1.0 + 0.18 * (part * 3.0 * TAU).sin();
    c.spot(true, at, 0.14 * big * throb, lit(TEAL, 1.5));
    c.spot(true, at, 0.065 * big * throb, lit(PALE, 3.4));
    for k in 1..if heavy { 5 } else { 4 } {
        let back = 0.115 * big.sqrt() * k as f32;
        if back < gone {
            let left = 1.0 - k as f32 / 5.0;
            c.spot(true, at - ahead * back, 0.075 * big.sqrt() * left, lit(TEAL.mix(&PALE, 0.4 * left), 3.0 * left));
        }
    }
    for k in 0..if heavy { 2 } else { 1 } {
        let (front, half) = ((0.10 + 0.08 * k as f32) * big.sqrt(), (0.135 + 0.05 * k as f32) * big.sqrt() * throb);
        let point = |i: usize| {
            let x = i as f32 / 3.0 - 1.0;
            let light = lit(TEAL.mix(&PALE, 0.5), 2.4 * (1.0 - 0.75 * x * x) / (1.0 + k as f32));
            (at + ahead * (front - half * 1.15 * x * x) + across * (half * x), 0.045 * (1.0 - 0.7 * x * x), light)
        };
        c.glow(6, point);
    }
    if heavy {
        hoop(c, at, 0.13 * throb, 8, part * 5.0, 0.05, lit(PALE, 2.2));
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
fn keg(c: &mut Canvas, w: &Way, t: f32) {
    let flash = fades(t, 0.10);
    if flash > 0.0 {
        fan(c, w.from, w.ahead(0.0), 5, 1.5, (0.02, 0.36), 0.14, lit(FIRE, 2.4 * flash));
    }
    for i in 0..3 {
        let out = w.from + w.ahead(0.0) * (0.10 + 0.5 * t.min(0.2)) + Vec3::new(w.odd(i), 0.0, w.odd(i + 5)) * (0.10 + 0.4 * t.min(0.3));
        puff(c, out, 0.22, w.odd(i + 9), (t, 0.45), SMOKE);
    }
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let at = w.at(part);
        let (sin, cos) = (w.luck * TAU + t * 20.0).sin_cos();
        let (long, half) = (c.facing(cos, sin) * 0.15, c.facing(-sin, cos));
        let wood = rgb(0.85, 0.13, 0.03);
        // (fatter in the middle)
        c.spot(true, at, 0.24, lit(FIRE, 0.5));
        c.line(false, at - long, at + long, 0.21, wood, wood);
        c.line(false, at - long * 0.6, at + long * 0.6, 0.28, wood, wood);
        for k in [-0.6, 0.6] {
            c.line(true, at + long * k - half * 0.12, at + long * k + half * 0.12, 0.045, lit(GOLD, 1.6), lit(GOLD, 1.6));
        }
        spits(c, w, at + long * 1.3, t);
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

/// Hydra: serpents that wind through the air, and bite.
fn serpent(c: &mut Canvas, w: &Way, t: f32) {
    let flash = fades(t, 0.07);
    c.spot(true, w.from, 0.15, lit(TEAL, 2.0 * flash));
    let part = t / w.time;
    let hit = t - w.time;
    // its tail follows it in
    if part < 1.5 {
        let long = 0.95 / w.long();
        let point = |k: f32| {
            let part = part - long * k;
            let across = w.ahead(part.clamp(0.0, 1.0)).cross(Vec3::Y).normalize_or_zero();
            let wave = (k * 8.5 - t * 40.0 + w.luck * TAU).sin() * 0.085 * (k * 5.0).min(1.0);
            w.at(part.clamp(0.0, 1.0)) + across * wave
        };
        for i in 0..7 {
            let (a, b) = (i as f32 / 7.0, (i + 1) as f32 / 7.0);
            if part - long * a > 0.0 && part - long * b < 1.0 {
                let glow = |k: f32| lit(TEAL.mix(&rgb(0.02, 0.35, 0.55), k), 2.8 * (1.0 - 0.8 * k));
                c.line(true, point(b), point(a), 0.11 * (1.0 - 0.6 * a), glow(b), glow(a));
            }
        }
        if (0.0..1.0).contains(&part) {
            c.spot(true, point(0.0), 0.11, lit(PALE, 2.4));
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
    fn a_higher_level_sends_more() {
        let much = |level| sizes(level).iter().sum::<f32>();
        assert!(much(1) < much(2) && much(2) < much(3));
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
