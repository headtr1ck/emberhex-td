//! The flak battery: tracers of brass that climb a little apart, and what they are for: bursts in the air,
//! sharp first, then a dark puff from which glitter falls.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::way::*;
use super::{Fired, spot};
use crate::canvas::{Canvas, Look};

const BRASS: LinearRgba = LinearRgba::rgb(1.0, 0.62, 0.12);
const EMBER: LinearRgba = LinearRgba::rgb(1.0, 0.30, 0.05);
const HOT: LinearRgba = LinearRgba::rgb(1.0, 0.90, 0.60);
const SOOT: LinearRgba = LinearRgba::new(0.012, 0.010, 0.013, 0.95);
const GREY: LinearRgba = LinearRgba::new(0.36, 0.31, 0.28, 0.95);
const DUST: LinearRgba = LinearRgba::new(0.42, 0.31, 0.22, 0.8);

/// The shot and its burst are one: the rules know of no flight between them.
pub fn fires(s: &mut Fired) {
    let (to, t) = (spot(s.b, s.to), s.t);
    let way = Way { from: s.from, to, bend: Vec3::ZERO, time: 0.05 + 0.012 * s.from.distance(to), luck: s.fx.chance() };
    let radius = t.stats.radius;
    let (level, life) = (t.level, way.time + 1.0);
    match (t.level >= TOP).then_some(path(t.form)) {
        None => s.fx.show(life, move |c, part| battery(c, &way, part * life, radius, level)),
        Some(0) => s.fx.show(life, move |c, part| shrapnel(c, &way, part * life, radius)),
        Some(1) => s.fx.show(life, move |c, part| net(c, &way, part * life, radius)),
        Some(_) => s.fx.show(life, move |c, part| walks(c, &way, part * life, radius)),
    }
}

/// A tongue of fire, and one to each side from the brake.
fn mouth(c: &mut Canvas, w: &Way, t: f32, big: f32) {
    let there = fades(t, 0.08);
    if there > 0.0 {
        let ahead = w.ahead(0.0);
        let across = ahead.cross(Vec3::Y).normalize_or_zero();
        c.ray(w.from, w.from + ahead * 0.42 * big, 0.17 * big, lit(BRASS, 3.0 * there));
        c.ray(w.from, w.from + ahead * 0.22 * big, 0.08 * big, lit(HOT, 3.0 * there));
        for side in [across, -across] {
            c.ray(w.from, w.from + (side - ahead * 0.35) * 0.24 * big, 0.10 * big, lit(BRASS, 2.4 * there));
        }
    }
    puff(c, w.from + w.ahead(0.0) * (0.12 + 0.5 * t.clamp(0.0, 0.3)), 0.17 * big, w.odd(1), (t, 0.4), GREY);
}

/// A dash and a dot behind it.
fn tracer(c: &mut Canvas, w: &Way, part: f32, big: f32) {
    if (0.0..1.0).contains(&part) {
        let point = |back: f32| w.at((part - back * big / w.long()).max(0.0));
        c.line(true, point(0.26), point(0.0), 0.075 * big, lit(BRASS, 1.6), lit(HOT, 3.6));
        c.line(true, point(0.48), point(0.36), 0.055 * big, lit(BRASS, 1.0), lit(BRASS, 2.2));
        c.spot(true, point(0.0), 0.09 * big, lit(BRASS, 1.6));
    }
}

/// The flash of a burst: a star with uneven points.
fn crack(c: &mut Canvas, w: &Way, at: Vec3, t: f32, radius: f32, n: u32) {
    let there = fades(t, 0.13);
    if there > 0.0 {
        let turn = w.odd(n) * PI;
        c.stamp(true, Look::Star, at, radius * 0.95, turn, lit(BRASS, 2.8 * there));
        c.stamp(true, Look::Star, at, radius * 0.55, turn + 0.75, lit(HOT, 3.0 * there));
        for i in 0..6 {
            let (y, x) = (turn + (i as f32 + 0.35 * w.odd(n + i)) / 6.0 * TAU).sin_cos();
            let far = radius * (0.72 + 0.28 * w.odd(n + i + 9)) * bursts(t / 0.09);
            c.ray(at + c.facing(x, y) * far * 0.3, at + c.facing(x, y) * far, 0.06, lit(HOT, 2.8 * there));
        }
    }
}

/// Glitter that falls from a burst and twinkles.
fn glitter(c: &mut Canvas, w: &Way, at: Vec3, t: f32, radius: f32, (n, first): (u32, u32)) {
    if !(0.03..0.75).contains(&t) {
        return;
    }
    for i in first..first + n {
        let out = Vec3::new(w.odd(i), 0.25 + 0.4 * w.odd(i + 50), w.odd(i + 100)) * radius;
        let at = at + out * bursts(t / 0.3) - Vec3::Y * (1.5 * t * t);
        let on = (t * 34.0 + i as f32 * 2.1).sin().max(0.0);
        splinter(c, at, at + Vec3::Y * 0.17, 0.06, lit(HOT.mix(&BRASS, 0.5), 4.0 * on * (1.0 - t / 0.75)));
    }
}

/// Black smoke, lit from below on one side: two puffs, or it wouldn't be seen before dark ground.
fn cloud(c: &mut Canvas, w: &Way, at: Vec3, size: f32, t: f32, life: f32) {
    puff(c, at, size, w.odd(3), (t, life), GREY);
    puff(c, at + c.facing(-0.16, 0.18) * size, size * 0.68, w.odd(4), (t - 0.02, life * 0.85), SOOT);
}

/// How many shells a level fires, how long after each other, and how large each of them is.
fn volley(level: u8) -> (u32, f32, f32) {
    match level {
        1 => (1, 0.0, 2.2),
        2 => (2, 0.15, 1.8),
        _ => (5, 0.055, 1.4),
    }
}

/// Levels 1 to 3: one large shell, two by turns, or a quick volley whose bursts walk across whoever it is for.
fn battery(c: &mut Canvas, w: &Way, t: f32, radius: f32, level: u8) {
    let (many, apart, big) = volley(level);
    let across = w.ahead(1.0).cross(Vec3::Y).normalize_or_zero() * if w.luck < 0.5 { 1.0 } else { -1.0 };
    for i in 0..many {
        let t = t - apart * i as f32;
        mouth(c, w, t, 0.5 + 0.3 * big);
        let step = if many > 1 { i as f32 / (many - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        let off = across * step * radius * if level == 2 { 0.45 } else { 0.85 };
        let one = Way { to: w.to + off, bend: off * 0.3, luck: w.luck + i as f32 * 0.13, ..*w };
        tracer(c, &one, t / w.time, big);
        let burst = t - w.time;
        let radius = radius * [1.0, 0.75, 0.55][usize::from(level.clamp(1, 3) - 1)];
        cloud(c, &one, one.to, radius * 0.95, burst, 0.85);
        crack(c, &one, one.to, burst, radius, 20 * i);
        glitter(c, &one, one.to, burst, radius, (if many > 2 { 4 } else { 8 }, 10));
    }
}

/// Shrapnel: a heavy shell that bursts like a sea urchin. Its splinters fly as far as they harm, and the
/// smoke is a wreath with nothing in its middle.
fn shrapnel(c: &mut Canvas, w: &Way, t: f32, radius: f32) {
    mouth(c, w, t, 1.5);
    tracer(c, w, t / w.time, 1.8);
    let burst = t - w.time;
    if burst < 0.0 {
        return;
    }
    for i in 0..6 {
        let (sin, cos) = (w.luck * TAU + i as f32 / 6.0 * TAU).sin_cos();
        let out = Vec3::new(cos, 0.0, sin) * radius * (0.30 + 0.30 * bursts(burst / 0.4));
        cloud(c, &Way { luck: w.luck + i as f32 * 0.1, ..*w }, w.to + out, radius * 0.24, burst, 0.6 + 0.15 * w.odd(i + 7));
    }
    crack(c, w, w.to, burst, radius * 0.75, 0);
    let there = fades(burst, 0.34);
    if there > 0.0 {
        for i in 0..14 {
            let (sin, cos) = (w.luck * TAU + (i as f32 + 0.4 * w.odd(i + 30)) / 14.0 * TAU).sin_cos();
            let out = Vec3::new(cos, 0.22 * w.odd(i + 60), sin);
            let far = radius * (0.92 + 0.12 * w.odd(i + 90)) * bursts(burst / 0.22);
            let back = (far - 0.45 * radius * there).max(0.0);
            c.ray(w.to + out * far, w.to + out * back, 0.075, lit(HOT.mix(&BRASS, burst / 0.2), 3.0 * there));
        }
    }
    glitter(c, w, w.to, burst - 0.12, radius, (8, 10));
}

/// Wingbreaker: a net flies up rolled together, snaps open among them, and sinks with its weights.
fn net(c: &mut Canvas, w: &Way, t: f32, radius: f32) {
    mouth(c, w, t, 1.0);
    let part = t / w.time;
    if (0.0..1.0).contains(&part) {
        let at = w.at(part);
        for i in 0..3 {
            let (y, x) = (t * 45.0 + i as f32 / 3.0 * PI).sin_cos();
            let half = c.facing(x, y) * 0.13;
            c.line(true, at - half, at + half, 0.045, lit(HOT, 2.4), lit(HOT, 2.4));
        }
        c.ray(at, w.at((part - 0.4 / w.long()).max(0.0)), 0.07, lit(BRASS, 2.0));
    }
    let open = t - w.time;
    if open < 0.0 {
        return;
    }
    let snap = fades(open, 0.09);
    c.stamp(true, Look::Star, w.to, radius * 0.5, w.luck * TAU, lit(HOT, 2.4 * snap));
    // it goes a little too far, and swings back
    let wide = radius * bursts(open / 0.12) * (1.0 + 0.10 * (open * 26.0).sin() * fades(open, 0.4)) * (1.0 - 0.9 * open * open);
    let there = fades(open, 0.62);
    let knot = |ring: f32, i: u32| {
        let (sin, cos) = (w.luck * TAU + open * 0.9 + i as f32 / 6.0 * TAU).sin_cos();
        // its rim is heavy
        let down = 1.1 * open * open + ring * ring * 1.3 * open;
        w.to + Vec3::new(cos, 0.0, sin) * wide * ring - Vec3::Y * down
    };
    let thread = lit(HOT.mix(&BRASS, 0.45), 1.9 * there);
    for i in 0..6 {
        c.line(true, knot(0.0, i), knot(1.0, i), 0.026, thread, thread);
        c.line(true, knot(0.5, i), knot(0.5, i + 1), 0.026, thread, thread);
        c.line(true, knot(1.0, i), knot(1.0, i + 1), 0.036, thread, thread);
        c.spot(true, knot(1.0, i), 0.07, lit(HOT, 2.6 * there));
    }
}

/// Low Fuse: three heavy shells flat over the ground, each a step further on. They burst right above whoever it is
/// for, without a cloud, and throw all they have down: a bell of splinters, and the ground spits dust where they hit.
fn walks(c: &mut Canvas, w: &Way, t: f32, radius: f32) {
    let low = w.to.y < 0.5;
    for i in 0..3 {
        let t = t - 0.07 * i as f32;
        mouth(c, w, t, 0.9 + 0.2 * w.odd(i));
        // the last one goes off right there
        let short = (0.62 - 0.31 * i as f32) / w.long();
        let one = Way { to: w.at(1.0 - short) + Vec3::Y * 0.45, luck: w.luck + i as f32 * 0.17, ..*w };
        if (0.0..1.0).contains(&(t / w.time)) {
            // a glowing lump, no dash
            let (at, tail) = (one.at(t / w.time), one.at((t / w.time - 0.5 / one.long()).max(0.0)));
            c.taper(at, tail, (0.16, 0.02), lit(EMBER, 3.0), lit(EMBER, 0.6));
            c.spot(true, at, 0.15, lit(HOT, 2.2));
        }
        let burst = t - w.time;
        let wide = radius * 0.5;
        let there = fades(burst, 0.26);
        if there > 0.0 {
            c.stamp(true, Look::Star, one.to, radius * 0.5, one.odd(1) * PI, lit(HOT, 2.6 * fades(burst, 0.10)));
            for k in 0..11 {
                let (sin, cos) = ((k as f32 + 0.5 * one.odd(k + 20)) / 11.0 * TAU).sin_cos();
                let way = Vec3::new(cos, 0.0, sin) * wide * (0.8 + 0.3 * one.odd(k + 40)) - Vec3::Y * 0.50;
                let far = bursts(burst / 0.14);
                let tail = (far - 0.7 * there).max(0.0);
                c.ray(one.to + way * far, one.to + way * tail, 0.06, lit(EMBER.mix(&HOT, there), 3.0 * there));
            }
        }
        if low {
            let ground = one.to.with_y(w.to.y.min(0.10));
            c.ring(true, ground, wide * (0.5 + 0.7 * bursts((burst - 0.06) / 0.3)), 0.12, lit(BRASS, 1.1 * fades(burst - 0.06, 0.3)));
            for k in 0..3 {
                let (sin, cos) = ((k as f32 / 3.0 + one.luck) * TAU).sin_cos();
                puff(c, ground + Vec3::new(cos, 0.0, sin) * wide, radius * 0.20, one.odd(k + 5), (burst - 0.08, 0.6), DUST);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_level_fires_more_and_smaller_shells() {
        let all = [1, 2, 3].map(volley);
        assert!(all.windows(2).all(|w| w[0].0 < w[1].0 && w[0].2 > w[1].2));
        // the last one of them bursts long before all is over
        assert!(all.iter().all(|(n, apart, _)| (n - 1) as f32 * apart < 0.3));
    }
}
