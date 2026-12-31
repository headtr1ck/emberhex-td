//! The mortar: a dull thump, a ring of smoke, and a bomb with a glowing tail that throws up the ground
//! where it lands.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::smoke::{self, BLACK, EARTH, HOT, Strand, WHITE};
use super::way::{fades, lit, mouthful, splinter};
use super::{Landed, Make};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const LAVA: LinearRgba = LinearRgba::rgb(1.0, 0.16, 0.01);
/// The brass of what breaks armour.
const BRASS: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
/// The lamps of the ones that sleep.
const SIGNAL: LinearRgba = LinearRgba::rgb(1.0, 0.07, 0.03);
/// The part of its way on which the ground under its goal begins to glow.
const NEAR: f32 = 0.55;

/// Whether it throws something molten and no bomb.
pub fn molten(make: &Make) -> bool {
    make.path == Some(2)
}

/// Whether it throws a plain round bomb with a fuse, as the first ones do.
fn round_one(make: &Make) -> bool {
    make.path.is_none() && make.level < 3
}

/// Whether what flies is drawn here, and is none of the bombs of the model.
pub fn drawn(make: &Make) -> bool {
    molten(make) || round_one(make)
}

/// How large a bomb is that comes out of a barrel in which none is seen, beside those that are.
pub fn size(make: &Make) -> f32 {
    match (make.ending, make.path) {
        (Some(Ending::Earthshaker), _) => 1.75,
        (_, Some(0)) => 1.5,
        _ => 0.75 + 0.12 * f32::from(make.level),
    }
}

/// How large what it does is, beside the first ones.
fn big(make: &Make) -> f32 {
    match (make.ending, make.path) {
        (Some(Ending::Earthshaker), _) => 1.8,
        (Some(Ending::BunkerBuster), _) => 1.3,
        (_, Some(0)) => 1.6,
        (_, Some(1)) => 0.65,
        (_, Some(_)) => 1.4,
        _ => 0.85 + 0.12 * f32::from(make.level),
    }
}

/// What a bomb leaves behind it: a tail that glows, and black smoke.
pub fn trail(make: &Make) -> Vec<Strand> {
    let k = big(make);
    let soot = |life: f32, from: f32, to: f32| Strand::smoke(life, from, to, rgb(0.55, 0.20, 0.07).with_alpha(0.7), BLACK);
    match (make.ending, make.path) {
        // it falls like a nail: a thin tail, and no smoke
        (Some(Ending::BunkerBuster), _) => vec![
            Strand { sway: 0.01, ..Strand::smoke(0.50, 0.04, 0.09, BRASS.with_alpha(0.6), WHITE.with_alpha(0.35)) },
            Strand::glow(0.34, 0.11, BRASS * 2.0, FIRE),
        ],
        (Some(Ending::Carpet), _) => vec![Strand { sway: 0.03, ..Strand::smoke(0.5, 0.03, 0.09, WHITE, WHITE.with_alpha(0.4)) }],
        // it glides down, and hardly leaves anything
        (Some(Ending::Sleepers), _) => {
            vec![Strand { sway: 0.02, ..Strand::smoke(0.45, 0.02, 0.05, SIGNAL.with_alpha(0.55), WHITE.with_alpha(0.25)) }]
        }
        // it drips and burns in a broad band that waves
        (Some(Ending::Eruption), _) => vec![
            Strand { rise: 0.30, sway: 0.14, ..soot(0.95, 0.14, 0.42) },
            Strand { sway: 0.12, ..Strand::glow(0.55, 0.32, rgb(2.2, 0.7, 0.10), LAVA) },
        ],
        // each whirls on its own: a bright squiggle
        (_, Some(1)) => vec![Strand { coil: 0.075, ..Strand::glow(0.30, 0.060, BRASS * 2.2, FIRE) }],
        // the heaviest pushes the air away in walls: no smoke, only hoops that stay behind; and the other drags a
        // column of soot after it, that burns inside
        (Some(Ending::Earthshaker), _) => vec![
            Strand { rings: 0.44, ..Strand::smoke(0.80, 0.18, 0.66, HOT.with_alpha(0.75), EARTH.with_alpha(0.70)) },
            Strand::glow(0.20, 0.26, rgb(1.9, 0.75, 0.18), LAVA),
        ],
        (_, Some(0)) => vec![
            Strand { rise: 0.22, sway: 0.12, ..soot(1.3, 0.20, 0.52) },
            Strand { sway: 0.05, ..Strand::glow(0.50, 0.24, rgb(2.0, 0.80, 0.20), LAVA) },
        ],
        (_, Some(2)) => vec![
            Strand { rise: 0.22, ..soot(0.75, 0.10, 0.26) },
            Strand { sway: 0.05, ..Strand::glow(0.38, 0.24, rgb(2.0, 0.7, 0.12), LAVA) },
        ],
        // the thin smoke of a fuse
        _ if round_one(make) => vec![
            Strand { coil: 0.02, rise: 0.10, ..Strand::smoke(0.60, 0.025, 0.10 * k, WHITE.with_alpha(0.6), WHITE.with_alpha(0.35)) },
            Strand::glow(0.12, 0.05, BRASS * 2.4, FIRE),
        ],
        // it spins as a shell does: two threads that wind round each other
        _ => vec![
            Strand { rise: 0.10, ..soot(0.55, 0.05, 0.15) },
            Strand { coil: 0.085, ..Strand::glow(0.42, 0.065, rgb(2.0, 0.85, 0.22), LAVA) },
            Strand { coil: -0.085, ..Strand::glow(0.42, 0.065, rgb(2.0, 0.85, 0.22), LAVA) },
        ],
    }
}

/// Thump: a bomb leaves its tube, whose mouth is there and points `out`.
pub fn leaves(fx: &mut Effects, make: &Make, mouth: Vec3, out: Vec3) {
    let k = big(make);
    let hot = if make.ending == Some(Ending::BunkerBuster) { BRASS } else { FIRE };
    // fire stands in the mouth for a moment
    let luck = fx.chance();
    // (that of the heavy one is wide and low)
    let shape = if make.ending == Some(Ending::Earthshaker) { (0.24, 0.42) } else { (0.115 * k, 0.46 * k) };
    fx.show(0.15, move |canvas, part| {
        let there = fades(part, 1.0);
        mouthful(canvas, mouth, out, shape, 6, luck, (lit(hot, 2.4 * there), lit(hot.mix(&HOT, 0.6), 2.8 * there)));
    });
    if molten(make) {
        smoke::drops(fx, mouth, 5, out * 2.2, 1.1, 0.055, LAVA);
    }
    // (many bombs at once share the smoke: only each of them blows a small ring)
    if make.path == Some(1) {
        smoke::ring(fx, mouth, out * 0.32, 0.045, 0.15, 0.045, WHITE.with_alpha(0.5), 0.55);
        return;
    }
    let grey = if molten(make) { BLACK } else { LinearRgba::new(0.40, 0.38, 0.42, 0.85) };
    smoke::ring(fx, mouth, out * 0.55 * k.sqrt(), 0.09 * k, 0.24 * k, 0.12 * k, grey, 0.95);
    if k > 1.5 {
        fx.after(0.07, move |fx| smoke::ring(fx, mouth, out * 0.30, 0.12 * k, 0.33 * k, 0.09 * k, grey, 0.9));
    }
    smoke::blown(fx, mouth, out * 0.22 * k, 2, 0.20 * k, grey.with_alpha(0.40));
    fx.flash(mouth.with_y(0.05), 0.8 * k, hot * 0.55, 0.22);
    if make.ending == Some(Ending::Earthshaker) {
        // already here the ground feels it
        smoke::dust(fx, mouth.with_y(0.06), 0.95, 9, EARTH.with_alpha(0.45));
        smoke::shock(fx, mouth.with_y(0.06), 1.0, EMBER * 0.8, 0.30);
    }
}

/// What glows on a bomb in the air, and on the ground just before it lands there. `flown` is the part of
/// its way that is behind it.
pub fn flies(canvas: &mut Canvas, make: &Make, (at, tail): (Vec3, Vec3), (goal, flown): (Vec3, f32), now: f32) {
    let flicker = 0.85 + 0.15 * (now * 41.0 + goal.x * 7.0).sin();
    if molten(make) {
        // a lump of the melt, that isn't round and wobbles
        let k = if make.ending.is_some() { 1.25 } else { 1.0 };
        let wobble = (now * 23.0).sin();
        canvas.spot(true, at, 0.34 * k, LAVA * 1.1 * flicker);
        canvas.stamp(false, Look::Soft, at, 0.19 * k * (1.0 + 0.12 * wobble), 0.0, LinearRgba::new(1.5, 0.28, 0.02, 1.0));
        canvas.stamp(false, Look::Shard, at, 0.13 * k, now * 6.0, LinearRgba::new(0.10, 0.02, 0.01, 0.9));
        canvas.spot(true, at + Vec3::Y * 0.03, 0.10 * k * (1.0 - 0.15 * wobble), HOT * 2.0);
    } else if round_one(make) {
        ball(canvas, at, 0.085 + 0.012 * f32::from(make.level), flown * 9.0);
        // the end of its fuse spits
        let spit = at + canvas.facing(0.05, 0.11);
        canvas.stamp(true, Look::Star, spit, 0.13 + 0.05 * (now * 57.0).sin(), now * 19.0, BRASS * 3.2);
        canvas.spot(true, spit, 0.10, FIRE * 1.1 * flicker);
    } else if make.ending == Some(Ending::Sleepers) {
        chute(canvas, at, ((flown - 0.30) / 0.15).clamp(0.0, 1.0), now + goal.x);
        let blink = if (now * 7.0 + goal.x * 3.0).fract() < 0.4 { 1.0 } else { 0.25 };
        canvas.spot(true, at, 0.10, SIGNAL * (2.6 * blink));
    } else {
        canvas.spot(true, tail, 0.13 * big(make).sqrt(), FIRE * 1.3 * flicker);
    }
    // it is seen coming: light on the ground, and a ring that closes on the middle
    let near = ((flown - NEAR) / (1.0 - NEAR)).clamp(0.0, 1.0);
    if near > 0.0 {
        let ground = goal.with_y(goal.y.max(OVER));
        let hot = match make.ending {
            Some(Ending::BunkerBuster) => BRASS,
            Some(Ending::Sleepers) => SIGNAL,
            _ => FIRE,
        };
        canvas.pool(true, ground, make.radius * (0.35 + 0.55 * near), hot * (0.42 * near * near * flicker));
        if make.path != Some(1) {
            canvas.ring(true, ground, make.radius * (1.0 - 0.75 * near), 0.05, hot * (0.8 * near * (1.0 - near * near)));
        }
    }
}

/// A round of six corners each side that faces the eye: bright where light falls on it, and dark at its edge.
fn round(canvas: &mut Canvas, at: Vec3, r: f32, light: Vec3, (inner, outer): (LinearRgba, LinearRgba)) {
    let rim = |i: usize| {
        let (sin, cos) = (i as f32 / 12.0 * TAU).sin_cos();
        at + canvas.facing(cos * r, sin * r)
    };
    let rim: [Vec3; 13] = std::array::from_fn(rim);
    for i in (0..12).step_by(2) {
        canvas.face(false, [at + light, rim[i], rim[i + 1], rim[i + 2]], [inner, outer, outer, outer]);
    }
}

/// An iron ball that rolls through the air: one sees that by the band round it.
fn ball(canvas: &mut Canvas, at: Vec3, r: f32, turn: f32) {
    let iron = (LinearRgba::new(0.42, 0.40, 0.46, 1.0), LinearRgba::new(0.015, 0.013, 0.020, 1.0));
    let light = canvas.facing(-0.3 * r, 0.4 * r);
    round(canvas, at, r, light, iron);
    let (sin, cos) = turn.sin_cos();
    if cos > 0.0 {
        // (it comes up on one side and goes down on the other)
        let (middle, half) = (at + canvas.facing(0.0, sin * r * 0.9), canvas.facing(r * cos * 0.95, 0.0));
        let brass = (BRASS * 0.9).with_alpha(1.0);
        canvas.line(false, middle - half, middle + half, r * 0.42 * cos, brass, brass);
    }
}

/// What a bomb hangs on that comes down softly, `open` so far.
fn chute(canvas: &mut Canvas, at: Vec3, open: f32, now: f32) {
    if open <= 0.0 {
        return;
    }
    let sways = canvas.facing(0.035 * (now * 5.0).sin(), 0.0);
    let (top, r) = (at + Vec3::Y * 0.22 + canvas.facing(0.0, 0.06) + sways, 0.17 * open);
    let string = LinearRgba::new(0.55, 0.55, 0.60, 0.8);
    for x in [-0.9, 0.0, 0.9] {
        canvas.line(false, at, top + canvas.facing(x * r, 0.0), 0.012, string, string);
    }
    // eight panels, every other one red
    let rim: [Vec3; 9] = std::array::from_fn(|i| {
        let (sin, cos) = (i as f32 / 8.0 * TAU + 0.4).sin_cos();
        top + canvas.facing(cos * r, sin * r * 0.86)
    });
    for i in 0..8 {
        let cloth = if i % 2 == 0 { rgb(0.42, 0.42, 0.48) } else { rgb(0.42, 0.045, 0.03) };
        let (a, b, middle) = (rim[i], rim[i + 1], top + canvas.facing(-0.02, 0.05));
        canvas.face(
            false,
            [middle, a, a.midpoint(b) - (a.midpoint(b) - top) * 0.10, b],
            [cloth, cloth * 0.45, cloth * 0.35, cloth * 0.45].map(|c| c.with_alpha(1.0)),
        );
    }
}

/// One that sleeps goes off, at once or when somebody steps on it: red, a cross low over the ground, and two rings.
pub fn wakes(fx: &mut Effects, at: Vec3, radius: f32) {
    cracks_open(fx, at, radius * 1.15, 4, SIGNAL.mix(&HOT, 0.25));
    fx.flames(at + Vec3::Y * 0.05, 1, radius * 0.45, FIRE);
    fx.mark(Look::Soot, at, radius * 0.6, LinearRgba::new(0.006, 0.005, 0.008, 0.8), 7.0);
    for when in [0.0, 0.10] {
        fx.after(when, move |fx| smoke::shock(fx, at, radius * (0.8 + 3.0 * when), SIGNAL * 1.5, 0.28));
    }
    fx.shards(at, 4, 2.4, 0.05, LinearRgba::new(0.35, 0.36, 0.42, 1.0));
}

/// A small bomb goes off like a cracker: petals of light, all at once, and hardly any fire.
fn cracks_open(fx: &mut Effects, at: Vec3, radius: f32, petals: u32, colour: LinearRgba) {
    let (turn, calm) = (fx.chance() * TAU, smoke::calm(fx.bits()));
    let at = at.with_y(at.y.max(OVER));
    fx.show(0.30, move |canvas, t| {
        let there = fades(t, 1.0) * calm;
        let far = radius * (0.25 + 0.75 * (1.0 - (1.0 - t).powi(3)));
        for i in 0..petals {
            let (z, x) = (turn + i as f32 / petals as f32 * TAU).sin_cos();
            let out = Vec3::new(x, 0.0, z);
            // (each other one is shorter)
            let far = far * if i % 2 == 0 { 1.0 } else { 0.7 };
            splinter(canvas, at + out * far * (0.15 + 0.6 * t), at + out * far, 0.15 * radius, lit(colour, 2.8 * there));
        }
        canvas.spot(true, at, radius * 0.45, lit(colour, 1.5 * there * there));
        canvas.pool(true, at, radius, lit(colour, 0.35 * there));
    });
}

/// It lands. All that is seen of it.
pub fn bursts(fx: &mut Effects, l: &Landed, at: Vec3, radius: f32) {
    match (l.make.ending, l.make.path) {
        (Some(Ending::Earthshaker), _) => {
            smoke::blast(fx, at, radius * 0.9, 4, true);
            smoke::cracks(fx, at, radius * 1.35, 8, EMBER * 2.6, 1.3);
            // the ground itself jumps, in rings, one further out than the other
            smoke::earth(fx, at, radius * 0.5, 1.5, 7, EARTH);
            for (n, when) in [(1.0, 0.09), (2.0, 0.19)] {
                fx.after(when, move |fx| heave(fx, at, radius * 0.48 * n, 7 + 4 * n as u32, 0.72 - 0.16 * n));
            }
            smoke::shock(fx, at, radius * 1.3, EMBER * 1.1, 0.65);
            smoke::dust(fx, at, radius * 1.1, 8, EARTH.with_alpha(0.40));
            fx.shake = fx.shake.max(0.45);
        }
        (Some(Ending::BunkerBuster), _) => {
            // in like a nail, and then it comes up again
            fx.ray(at, at + Vec3::Y * 2.2, 0.26, BRASS * 2.6, 0.20);
            fx.wave(at, radius * 0.7, 0.05, BRASS * 2.6, 0.10);
            fx.after(0.07, move |fx| {
                smoke::blast(fx, at, radius * 0.75, 5, true);
                smoke::earth(fx, at, radius * 0.30, 2.3, 7, EARTH);
                smoke::earth(fx, at, radius * 0.75, 0.6, 7, EARTH);
                smoke::drops(fx, at, 10, Vec3::Y * 5.4, 1.1, 0.07, BRASS);
                fx.shards(at, 8, 3.4, 0.10, LinearRgba::new(0.45, 0.34, 0.16, 1.0));
                smoke::cracks(fx, at, radius * 0.7, 5, BRASS * 2.0, 0.7);
            });
        }
        (Some(Ending::Carpet), _) => {
            // low and wide: the row of them is what one sees
            smoke::blast(fx, at, radius * 0.8, 4, true);
            smoke::earth(fx, at, radius * 0.85, 0.42, 6, EARTH);
            smoke::shock(fx, at, radius * 0.9, HOT * 0.5, 0.21);
        }
        (Some(Ending::Eruption), _) => {
            smoke::blast(fx, at, radius * 0.9, 4, true);
            smoke::cracks(fx, at, radius * 1.1, 7, LAVA * 3.0, 2.2);
            smoke::ring(fx, at + Vec3::Y * 0.3, Vec3::Y * 1.5, radius * 0.25, radius * 0.65, radius * 0.30, BLACK, 1.3);
            // it opens, and goes on for a while
            for n in 0..7 {
                let k = 1.0 - n as f32 * 0.10;
                fx.after(n as f32 * 0.10, move |fx| {
                    smoke::drops(fx, at + Vec3::Y * 0.1, 5, Vec3::Y * 5.6 * k, 2.0, 0.13, LAVA);
                    fx.ray(at, at + Vec3::Y * 1.3 * k, 0.42 * k, LAVA * 2.2, 0.16);
                });
            }
        }
        (Some(Ending::Sleepers), _) => wakes(fx, at, radius),
        (_, Some(0)) => {
            smoke::blast(fx, at, radius * 0.85, 5, true);
            smoke::earth(fx, at, radius * 0.95, 0.8, 11, EARTH);
            smoke::dust(fx, at, radius, 9, EARTH.with_alpha(0.42));
            smoke::shock(fx, at, radius * 1.2, FIRE * 1.0, 0.34);
            fx.sparks(at, 7, 3.4, HOT);
            mushroom(fx, at, radius);
        }
        (_, Some(1)) => {
            cracks_open(fx, at, radius * 0.85, 8, BRASS);
            smoke::earth(fx, at, radius * 0.45, 0.35, 4, EARTH);
            fx.mark(Look::Soot, at, radius * 0.5, LinearRgba::new(0.006, 0.005, 0.008, 0.7), 6.0);
            fx.sparks(at, 5, 2.6, BRASS);
        }
        (_, Some(_)) => {
            // it splashes, and what flies about glows
            smoke::blast(fx, at, radius * 0.8, 3, true);
            smoke::earth(fx, at, radius * 0.8, 0.7, 8, LinearRgba::new(1.3, 0.20, 0.012, 0.95));
            smoke::drops(fx, at, 11, Vec3::Y * 3.0, 2.3, 0.10, LAVA);
            smoke::cracks(fx, at, radius * 0.8, 5, LAVA * 2.4, 1.2);
            fx.smoke(at + Vec3::Y * 0.3, 1, radius * 0.7, BLACK);
        }
        _ if round_one(&l.make) => {
            // a pop, and a ring of smoke that rolls outward from it
            let n = u32::from(l.make.level);
            smoke::blast(fx, at, radius * 0.72, 1 + n, true);
            smoke::ring(
                fx,
                at + Vec3::Y * 0.10,
                Vec3::Y * 0.30,
                radius * 0.25,
                radius * 0.95,
                radius * 0.24,
                EARTH.mix(&WHITE, 0.4).with_alpha(0.75),
                0.85,
            );
            smoke::earth(fx, at, radius * 0.35, 0.40, 4 + n, EARTH);
            fx.sparks(at, 2 * n, 2.6, HOT);
        }
        _ => {
            // two blows: one on the ground, and what the first throws up goes off as well
            smoke::blast(fx, at, radius * 0.8, 3, true);
            smoke::earth(fx, at, radius * 0.30, 1.5, 5, EARTH);
            smoke::earth(fx, at, radius * 0.95, 0.45, 8, EARTH);
            fx.sparks(at, 5, 2.8, HOT);
            fx.after(0.13, move |fx| {
                let high = at + Vec3::Y * 0.55;
                fx.bit(Bit { at: high, life: 0.12, size: (radius * 0.75, 0.2), colour: HOT * 2.0, look: Look::Star, ..default() });
                fx.flames(high, 2, radius * 0.42, FIRE);
                smoke::drops(fx, high, 7, Vec3::Y * 1.2, 2.6, 0.06, FIRE);
                smoke::shock(fx, at, radius * 1.05, FIRE * 1.2, 0.30);
            });
        }
    }
}

/// The smoke of a heavy one goes up in a stem, and rolls out at its top.
fn mushroom(fx: &mut Effects, at: Vec3, radius: f32) {
    let seed = fx.chance() * TAU;
    let soot = LinearRgba::new(0.115, 0.095, 0.095, 0.80);
    smoke::ring(fx, at + Vec3::Y * 0.25, Vec3::Y * 0.95, radius * 0.16, radius * 0.40, radius * 0.42, soot, 1.5);
    fx.show(1.35, move |canvas, t| {
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        let there = (t * 8.0).min(1.0) * ((1.0 - t) * 1.6).min(1.0);
        // it glows from below as long as it is young
        let hot = FIRE * (1.5 * (1.0 - t * 2.4).max(0.0));
        let top = at + Vec3::Y * (0.30 + 1.05 * eased);
        let (low, high) = ((soot + hot).with_alpha(soot.alpha * there), (soot + hot * 0.4).with_alpha(soot.alpha * there));
        canvas.plume(Look::Smoke, at - Vec3::Y * 0.1, top + Vec3::Y * 0.15, radius * (0.62 - 0.12 * t), low, high);
        canvas.stamp(false, Look::Smoke2, top, radius * (0.28 + 0.20 * eased), seed + t * 0.8, high);
    });
}

/// The ground is lifted in a ring: `n` clods that jump up and fall back.
fn heave(fx: &mut Effects, at: Vec3, far: f32, n: u32, high: f32) {
    let turn = fx.chance() * TAU;
    let clods: Vec<(Vec3, f32, f32)> = (0..n)
        .map(|i| {
            let a = turn + i as f32 / n as f32 * TAU;
            (Vec3::new(a.cos(), 0.0, a.sin()) * far, fx.between(0.7, 1.2), fx.chance() * TAU)
        })
        .collect();
    fx.show(0.42, move |canvas, t| {
        let up = 4.0 * t * (1.0 - t) * high;
        let there = ((1.0 - t) * 4.0).min(1.0);
        for (off, k, turn) in &clods {
            let foot = at + *off * (1.0 + 0.12 * t);
            let top = foot + Vec3::Y * up * *k;
            canvas.plume(
                Look::Smoke,
                foot - Vec3::Y * 0.1,
                top + Vec3::Y * 0.12,
                0.42 * k,
                EARTH.with_alpha(0.7 * there),
                EARTH.with_alpha(there),
            );
            canvas.stamp(false, Look::Shard, top + Vec3::Y * 0.04, 0.13 * k, turn + t * 3.0, (EARTH * 0.5).with_alpha(there));
        }
    });
}
