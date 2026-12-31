//! The mortar: a dull thump, a ring of smoke, and a bomb with a glowing tail that throws up the ground
//! where it lands.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::smoke::{self, BLACK, EARTH, HOT, Strand, WHITE};
use super::{Landed, Make};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const LAVA: LinearRgba = LinearRgba::rgb(1.0, 0.16, 0.01);
/// The brass of what breaks armour.
const BRASS: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
/// The part of its way on which the ground under its goal begins to glow.
const NEAR: f32 = 0.55;

/// Whether it throws something molten and no bomb.
pub fn molten(make: &Make) -> bool {
    make.path == Some(2)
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
        (Some(Ending::Sleepers), _) => vec![Strand::glow(0.24, 0.07, rgb(1.6, 0.35, 0.05), rgb(0.8, 0.06, 0.02))],
        // it drips and burns in a broad band that waves
        (Some(Ending::Eruption), _) => vec![
            Strand { rise: 0.30, sway: 0.14, ..soot(0.95, 0.14, 0.42) },
            Strand { sway: 0.12, ..Strand::glow(0.55, 0.32, rgb(2.2, 0.7, 0.10), LAVA) },
        ],
        (_, Some(1)) => vec![
            Strand { coil: 0.03, ..Strand::glow(0.22, 0.09, rgb(1.8, 0.7, 0.15), FIRE) },
            Strand { coil: 0.03, ..soot(0.40, 0.03, 0.09) },
        ],
        (_, Some(2)) => vec![
            Strand { rise: 0.22, ..soot(0.75, 0.10, 0.26) },
            Strand { sway: 0.05, ..Strand::glow(0.38, 0.24, rgb(2.0, 0.7, 0.12), LAVA) },
        ],
        _ => vec![
            Strand { coil: 0.045, rise: 0.12, ..soot(0.62, 0.05 * k, 0.17 * k) },
            Strand { coil: 0.045, ..Strand::glow(0.30, 0.12 * k, rgb(1.9, 0.75, 0.18), LAVA) },
        ],
    }
}

/// Thump: a bomb leaves its tube, whose mouth is there and points `out`.
pub fn leaves(fx: &mut Effects, make: &Make, mouth: Vec3, out: Vec3) {
    let k = big(make);
    let hot = if make.ending == Some(Ending::BunkerBuster) { BRASS } else { FIRE };
    // fire stands in the mouth for a moment
    fx.ray(mouth - out * 0.04, mouth + out * 0.42 * k, 0.30 * k, hot * 2.4, 0.13);
    fx.bit(Bit { at: mouth, life: 0.14, size: (0.24 * k, 0.09), colour: hot.mix(&HOT, 0.5) * 2.4, ..default() });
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
    } else {
        canvas.spot(true, tail, 0.13 * big(make).sqrt(), FIRE * 1.3 * flicker);
    }
    // it is seen coming: light on the ground, and a ring that closes on the middle
    let near = ((flown - NEAR) / (1.0 - NEAR)).clamp(0.0, 1.0);
    if near > 0.0 {
        let ground = goal.with_y(goal.y.max(OVER));
        let hot = if make.ending == Some(Ending::BunkerBuster) { BRASS } else { FIRE };
        canvas.pool(true, ground, make.radius * (0.35 + 0.55 * near), hot * (0.42 * near * near * flicker));
        if make.path != Some(1) {
            canvas.ring(true, ground, make.radius * (1.0 - 0.75 * near), 0.05, hot * (0.8 * near * (1.0 - near * near)));
        }
    }
}

/// It lands. All that is seen of it.
pub fn bursts(fx: &mut Effects, l: &Landed, at: Vec3, radius: f32) {
    let smoke = LinearRgba::new(0.09, 0.075, 0.075, 0.55);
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
        (_, Some(0)) => {
            smoke::blast(fx, at, radius, 5, true);
            smoke::earth(fx, at, radius * 0.45, 1.6, 7, EARTH);
            smoke::earth(fx, at, radius * 0.95, 0.8, 11, EARTH);
            smoke::dust(fx, at, radius, 9, EARTH.with_alpha(0.42));
            smoke::shock(fx, at, radius * 1.2, FIRE * 1.0, 0.34);
            fx.sparks(at, 7, 3.4, HOT);
            fx.smoke(at + Vec3::Y * 0.4, 2, radius * 0.6, smoke);
        }
        (_, Some(1)) => {
            smoke::blast(fx, at, radius * 0.75, 3, true);
            smoke::earth(fx, at, radius * 0.55, 0.5, 5, EARTH);
            fx.sparks(at, 3, 2.2, HOT);
        }
        (_, Some(_)) => {
            // it splashes, and what flies about glows
            smoke::blast(fx, at, radius * 0.8, 3, true);
            smoke::earth(fx, at, radius * 0.8, 0.7, 8, LinearRgba::new(1.3, 0.20, 0.012, 0.95));
            smoke::drops(fx, at, 11, Vec3::Y * 3.0, 2.3, 0.10, LAVA);
            smoke::cracks(fx, at, radius * 0.8, 5, LAVA * 2.4, 1.2);
            fx.smoke(at + Vec3::Y * 0.3, 1, radius * 0.7, BLACK);
        }
        _ => {
            let n = u32::from(l.make.level);
            smoke::blast(fx, at, radius * 0.9, 1 + n, true);
            smoke::earth(fx, at, radius * 0.75, 0.55 + 0.18 * n as f32, 6 + n, EARTH);
            smoke::dust(fx, at, radius * 0.9, 4 + n, EARTH.with_alpha(0.34));
            fx.sparks(at, 2 * n, 2.6, HOT);
            fx.smoke(at + Vec3::Y * 0.2, 1 + n / 3, radius * 0.55, smoke);
        }
    }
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
