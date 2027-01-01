//! The relay: it feeds the towers round it. Now and then a calm pulse runs out to them over the ground
//! and lights up their feet, and who fires glows a little more. All of it is faint: it stands among those who fight.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::{Built, Event};

use super::Stage;
use crate::board::{height, world};
use crate::canvas::Canvas;
use crate::effects::*;

const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.62, 0.14);

/// How long it is from one pulse to the next, how much of that it walks, and how strong it is.
/// The higher the level the stronger.
fn pace(level: u8, form: u8) -> (f32, f32, f32) {
    match (level >= TOP).then_some(path(form)) {
        Some(0) => (1.9, 0.50, 1.35),
        Some(1) => (3.2, 0.36, 1.2),
        Some(_) => (2.8, 0.42, 1.2),
        None => (3.0, 0.42, 0.80 + 0.15 * f32::from(level)),
    }
}

/// How much its rim answers to what a tower does now.
pub fn answers(o: &Built, events: &[Event]) -> f32 {
    let fired = events.iter().filter(|e| match e {
        Event::Fired { tower, .. } | Event::Ray { tower, .. } | Event::Arc { tower, .. } => *tower == o.id,
        _ => false,
    });
    // (what fires fast lets it glow, what fires rarely makes it flash)
    let each = (0.9 / o.stats.rate.max(0.5)).clamp(0.12, 1.0);
    fired.count() as f32 * each
}

/// What runs from it to its neighbours.
pub fn feeds(s: &mut Stage) {
    let t = s.t;
    let (sim, now) = (&s.b.sim, s.now);
    let map = &sim.setup.map;
    let (every, walks, strong) = pace(t.level, t.form);
    let part = (now / every + t.id as f32 * 0.37).fract();
    let form = (t.level >= TOP).then_some(path(t.form));
    let mut kept = s.fx.kept.get(&t.id).copied().unwrap_or_default();
    let (from, top) = (s.at + Vec3::Y * 0.03, s.muzzle());
    for (n, hex) in t.hex.neighbours().into_iter().enumerate() {
        kept[n] *= (-3.2 * s.dt).exp();
        let Some(o) = sim.tower_at(hex).filter(|o| o.kind != Tower::Relay) else { continue };
        let was = kept[n];
        let steady = matches!(o.kind, Tower::Laser | Tower::Flamer) && !o.on.is_empty();
        kept[n] = (was + if s.going { answers(o, &s.b.events) } else { 0.0 }).min(1.0).max(if steady && s.going { 0.6 } else { 0.0 });
        let to = world(o.at, height(map.cell(o.hex)) + 0.03);
        // whoever it helps has a rim of light round its foot, brighter while it fires
        let since = (part - walks) / (1.0 - walks);
        let there = if since > 0.0 { (since * 9.0).min(1.0) * (1.0 - since).powi(2) } else { 0.0 };
        s.canvas.hex(true, to + Vec3::Y * 0.05, 0.535, 0.06, GOLD * (0.10 + 0.9 * strong * there + 0.35 * kept[n]));
        // (and the ground lights up under it for a moment)
        s.canvas.hex(true, to + Vec3::Y * 0.04, 0.50, 0.30, GOLD * (0.55 * strong * there));
        s.canvas.pool(true, to + Vec3::Y * 0.03, 1.0, GOLD * (0.40 * strong * there));
        if form == Some(1) && since > 0.0 {
            // it sees further
            s.canvas.ring(true, to + Vec3::Y * 0.22, 0.5 + 1.1 * since, 0.09, GOLD * 0.40 * (1.0 - since));
        }
        // the pulse runs over to it
        if part < walks {
            runs(s.canvas, from + Vec3::Y * 0.02, to + Vec3::Y * 0.02, part / walks, GOLD * 1.1 * strong);
        }
    }
    s.fx.kept.insert(t.id, kept);
    let answer = kept.iter().fold(0.0f32, |a, b| a.max(*b));
    let begins = (1.0 - part * 5.0).max(0.0);
    s.canvas.spot(true, top, 0.22, GOLD * (0.22 + 0.30 * begins + 0.30 * answer));
    match form {
        Some(1) => {
            // its eye goes round
            let a = -now * 0.9;
            for k in 0..5 {
                let (a, light) = (a + k as f32 * 0.09, 0.16 * (1.0 - k as f32 / 5.0));
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                s.canvas.line(true, top, from + out * 1.35, 0.16, GOLD * light, LinearRgba::BLACK);
            }
        }
        Some(2) if s.going && s.fx.chance() < s.dt * 3.5 => {
            // it gathers what lies about
            let a = s.fx.chance() * TAU;
            let at = s.at + Vec3::new(a.cos(), 0.05, a.sin()) * 0.85;
            let to = top + Vec3::Y * 0.02;
            let turn = s.fx.between(-0.3, 0.3);
            s.fx.show(1.3, move |canvas, part| {
                let on = part * part;
                let side = (to - at).cross(Vec3::Y) * turn * (part * PI).sin();
                canvas.spot(true, at.lerp(to, on) + side, 0.055, EMBER.mix(&GOLD, 0.5) * 1.5 * (part * PI).sin());
            });
        }
        _ => {}
    }
}

/// A pulse of light that runs over the ground from here to there: a broad soft band, brightest at its head.
fn runs(canvas: &mut Canvas, from: Vec3, to: Vec3, part: f32, colour: LinearRgba) {
    let at = |part: f32| from.lerp(to, part.clamp(0.0, 1.0));
    let light = (part * PI).sin().max(0.0).sqrt();
    let (head, tail) = (at(part * 1.15), at(part * 1.15 - 0.55));
    for (wide, much) in [(0.90, 0.45), (0.30, 0.9)] {
        canvas.strip(true, tail, head, wide, LinearRgba::BLACK, colour * much * light);
    }
    canvas.pool(true, head, 0.55, colour * 0.8 * light);
}
