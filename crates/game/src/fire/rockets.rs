//! The rocket battery: rockets that follow whoever they are for. Each is pushed out of its tube, and only
//! then its motor catches fire.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::smoke::{self, BLACK, EARTH, HOT, Strand, WHITE};
use super::way::{bursts as eases, fades};
use super::{Landed, Make, ground, luck};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

/// The red of the lance.
const RED: LinearRgba = LinearRgba::rgb(1.0, 0.09, 0.02);
/// So long after it left, in seconds, the motor starts.
pub const COASTS: f32 = 0.05;

/// The flame of its motor: how long, how wide, and its colours outside and inside.
struct Motor(f32, f32, LinearRgba, LinearRgba);

fn motor(make: &Make) -> Motor {
    let yellow = rgb(1.0, 0.92, 0.70);
    match (make.ending, make.path) {
        (Some(Ending::Hornets), _) => Motor(0.30, 0.15, rgb(1.0, 0.55, 0.08), yellow),
        (Some(Ending::Barrage), _) => Motor(0.75, 0.17, rgb(1.0, 0.45, 0.12), rgb(1.0, 0.95, 0.88)),
        (Some(Ending::Cataclysm), _) => Motor(1.15, 0.60, FIRE, HOT),
        (Some(Ending::Headhunter), _) => Motor(1.05, 0.18, RED, rgb(1.0, 0.62, 0.42)),
        (Some(Ending::Hellfire), _) => Motor(0.50, 0.26, rgb(1.0, 0.07, 0.01), rgb(1.0, 0.34, 0.08)),
        (_, Some(0)) => Motor(0.42, 0.17, rgb(1.0, 0.45, 0.08), yellow),
        (_, Some(1)) => Motor(0.80, 0.40, FIRE, HOT),
        (_, Some(_)) => Motor(0.58, 0.22, rgb(1.0, 0.42, 0.05), yellow),
        _ => Motor(0.38 + 0.06 * f32::from(make.level), 0.17 + 0.02 * f32::from(make.level), FIRE, HOT),
    }
}

/// How large a rocket is, beside the first ones.
fn big(make: &Make) -> f32 {
    match (make.ending, make.path) {
        (Some(Ending::Hornets), _) => 0.7,
        (Some(Ending::Cataclysm), _) => 2.6,
        (Some(Ending::Headhunter), _) => 1.2,
        (None, Some(1)) => 1.8,
        _ => 1.0,
    }
}

/// What it leaves behind it.
pub fn trail(make: &Make) -> Vec<Strand> {
    let lit = |c: LinearRgba, a: f32| c.with_alpha(a);
    let warm = rgb(0.9, 0.42, 0.16);
    match (make.ending, make.path) {
        // thin, and each winds like a corkscrew
        (Some(Ending::Hornets), _) => {
            vec![Strand { coil: 0.07, sway: 0.03, ..Strand::smoke(0.60, 0.06, 0.12, lit(rgb(1.0, 0.72, 0.30), 0.8), lit(WHITE, 0.60)) }]
        }
        // straight and hard, one behind the other
        (Some(Ending::Barrage), _) => vec![
            Strand { sway: 0.02, ..Strand::smoke(0.65, 0.08, 0.20, lit(warm, 0.8), lit(WHITE, 0.62)) },
            Strand::glow(0.18, 0.13, rgb(1.6, 0.8, 0.3), FIRE),
        ],
        // a column of smoke, lit from within
        (Some(Ending::Cataclysm), _) => vec![
            Strand { sway: 0.16, rise: 0.25, ..Strand::smoke(1.5, 0.30, 0.80, lit(warm, 0.8), lit(BLACK, 0.8)) },
            Strand { sway: 0.10, rise: 0.34, ..Strand::smoke(1.3, 0.22, 0.46, lit(HOT, 0.9), lit(WHITE, 0.7)) },
            Strand::glow(0.34, 0.34, rgb(1.8, 0.7, 0.2), FIRE),
        ],
        // hardly smoke: a line of heat that beads
        (Some(Ending::Headhunter), _) => vec![
            Strand { sway: 0.015, ..Strand::smoke(0.60, 0.05, 0.12, lit(RED, 0.8), lit(WHITE, 0.55)) },
            Strand::glow(0.45, 0.11, RED * 2.6, RED * 1.2),
        ],
        // black as pitch, and it glows red inside
        (Some(Ending::Hellfire), _) => vec![
            Strand { sway: 0.12, rise: 0.34, ..Strand::smoke(1.25, 0.18, 0.50, lit(rgb(0.45, 0.05, 0.01), 0.95), lit(BLACK, 0.92)) },
            Strand { rise: 0.14, sway: 0.05, ..Strand::glow(0.60, 0.12, rgb(1.8, 0.22, 0.03), rgb(0.9, 0.04, 0.0)) },
        ],
        (_, Some(0)) => vec![Strand { sway: 0.05, ..Strand::smoke(0.75, 0.07, 0.19, lit(warm, 0.8), lit(WHITE, 0.65)) }],
        (_, Some(1)) => vec![
            Strand { sway: 0.10, ..Strand::smoke(1.1, 0.20, 0.50, lit(warm, 0.8), lit(WHITE * 0.40, 0.65)) },
            Strand { sway: 0.08, rise: 0.18, ..Strand::smoke(0.9, 0.14, 0.28, lit(HOT, 0.9), lit(WHITE, 0.7)) },
        ],
        // hardly any smoke: a ribbon of gold, and what it spills whirls round that
        (_, Some(_)) => vec![
            Strand { sway: 0.05, ..Strand::smoke(0.50, 0.08, 0.18, lit(warm, 0.6), lit(WHITE, 0.35)) },
            Strand::glow(0.34, 0.17, rgb(2.0, 1.0, 0.28), rgb(1.0, 0.36, 0.03)),
            Strand { coil: 0.055, sway: 0.03, ..Strand::glow(0.60, 0.055, rgb(2.2, 0.95, 0.20), rgb(1.4, 0.35, 0.02)) },
        ],
        _ => {
            let k = 0.85 + 0.15 * f32::from(make.level);
            vec![Strand::smoke(0.7 + 0.08 * f32::from(make.level), 0.085 * k, 0.21 * k, lit(warm, 0.8), lit(WHITE, 0.7))]
        }
    }
}

/// A rocket is pushed out of its tube: its tail was there, and `out` is where it points.
pub fn leaves(fx: &mut Effects, make: &Make, tail: Vec3, out: Vec3, long: f32) {
    let k = big(make);
    // out of the rear comes what pushes it: light, and smoke
    let blow = 0.42 * k.sqrt();
    fx.show(0.14, move |canvas, part| {
        // (what stands behind it hides that)
        let there = fades(part, 1.0);
        canvas.lying(|c| c.tongue(tail, tail - out * blow * 1.3, 0.13 * k.sqrt(), HOT * (2.4 * there), FIRE * (1.6 * there)));
    });
    let smoke = if make.path == Some(2) { BLACK } else { WHITE };
    let tip = tail + out * long;
    // (those of a fan have the hub behind them: their smoke rises from the tail)
    let fan = make.path == Some(0) && make.ending.is_none();
    let (at, way) = if fan { (tail, Vec3::Y * 0.20) } else { (tail - out * 0.05, -out * blow) };
    smoke::blown(fx, at, way, if k > 1.5 { 4 } else { 2 }, 0.20 * k.sqrt(), smoke.with_alpha(0.42));
    match make.ending {
        // each of the row blows a ring as it comes out of the drum
        Some(Ending::Barrage) => smoke::ring(fx, tip, out * 0.30, 0.05, 0.17, 0.05, WHITE, 0.5),
        Some(Ending::Cataclysm) => {
            // the whole pit breathes out
            let ground = tail.with_y(0.06);
            smoke::dust(fx, ground, 0.95, 9, WHITE.with_alpha(0.45));
            fx.flash(ground, 1.7, FIRE * 1.3, 0.5);
        }
        // (those of a fan lie open: what stands at their tip would sit on the nose)
        _ if fan => {}
        _ => fx.bit(Bit { at: tip, life: 0.10, size: (0.20 * k, 0.05), colour: FIRE * 2.4, look: Look::Star, ..default() }),
    }
}

/// Its motor catches fire: a flash at its tail.
pub fn ignites(fx: &mut Effects, make: &Make, tail: Vec3, back: Vec3) {
    let (k, Motor(.., outer, inner)) = (big(make), motor(make));
    let turn = fx.chance() * TAU;
    fx.show(0.11, move |canvas, part| {
        let size = (0.30 - 0.20 * part) * k.sqrt();
        canvas.lying(|c| c.stamp(true, Look::Star, tail, size, turn, inner * (2.4 * fades(part, 1.0))));
    });
    fx.flash(tail.with_y(0.05), 0.75 * k.sqrt(), outer * 0.7, 0.22);
    if k > 1.5 || make.ending == Some(Ending::Headhunter) {
        smoke::ring(fx, tail, back * 0.35, 0.06 * k, 0.17 * k, 0.05 * k, WHITE, 0.5);
    }
}

/// How strong its motor burns so many seconds after it left: at first too much.
pub fn power(age: f32) -> f32 {
    let t = ((age - COASTS) / 0.07).max(0.0);
    t.min(1.0) + 0.45 * (1.0 - (t - 1.0).abs()).max(0.0)
}

/// Its flame, and what else is seen of it while it flies. `goal` is where it goes, and `left` how far it still has.
pub fn burns(canvas: &mut Canvas, make: &Make, (tail, back): (Vec3, Vec3), age: f32, (goal, left): (Vec3, f32), now: f32) {
    let Motor(long, wide, outer, inner) = motor(make);
    let k = power(age);
    if k > 0.0 {
        // (what it has just left hides it)
        canvas.lying(|canvas| smoke::jet(canvas, tail, back, long * k, wide * k.sqrt(), (outer, inner), now));
    }
    match make.ending {
        Some(Ending::Headhunter | Ending::Barrage) => {
            // knots of light in a flame that is faster than sound
            for n in 1..=3 {
                let at = tail + back * long * k * (0.18 * n as f32 + 0.04);
                canvas.spot(true, at, wide * (0.62 - 0.12 * n as f32), inner * 1.5 * k);
            }
        }
        Some(Ending::Cataclysm) => canvas.pool(true, tail.with_y(OVER), 1.1, outer * 0.30 * k),
        _ => {}
    }
    if make.ending == Some(Ending::Headhunter) {
        aims(canvas, goal, left, now);
    }
}

/// Whoever is hunted has four marks round it, which close in.
fn aims(canvas: &mut Canvas, goal: Vec3, left: f32, now: f32) {
    let far = 0.30 + 0.16 * left.min(3.0);
    let at = goal.with_y(goal.y.max(OVER));
    let light = RED * (2.6 / (1.0 + 0.5 * left));
    for n in 0..4 {
        let a = now * 1.6 + n as f32 * TAU / 4.0;
        let place = |a: f32, far: f32| at + Vec3::new(a.cos(), 0.0, a.sin()) * far;
        let tip = place(a, far - 0.10);
        canvas.strip(true, place(a - 0.34, far), tip, 0.05, light, light);
        canvas.strip(true, tip, place(a + 0.34, far), 0.05, light, light);
    }
}

/// It hits. All that is seen of it.
pub fn bursts(fx: &mut Effects, l: &Landed, at: Vec3, radius: f32) {
    let ground = !l.high;
    // where it was going goes on for a moment
    let on = l.way.with_y(0.0).normalize_or_zero();
    match (l.make.ending, l.make.path) {
        (Some(Ending::Hornets), _) => {
            // a sting: small and sharp
            let turn = fx.chance() * TAU;
            fx.bit(Bit { at, life: 0.13, size: (0.42, 0.12), colour: rgb(1.0, 0.70, 0.24) * 2.6, look: Look::Star, turn, ..default() });
            fx.flames(at, 1, radius * 0.6, FIRE);
            fx.sparks(at, 4, 2.4, rgb(1.0, 0.62, 0.16));
            smoke::shock(fx, at, radius * 0.75, FIRE * 1.0, 0.23);
        }
        (Some(Ending::Barrage), _) => {
            // it drives in, and a jet comes out on the other side
            smoke::blast(fx, at, radius * 0.8, 3, ground);
            fx.ray(at, at + on * 0.8 + Vec3::Y * 0.25, 0.20, HOT * 2.2, 0.16);
            smoke::drops(fx, at, 5, on * 3.4 + Vec3::Y * 1.5, 0.8, 0.06, FIRE);
        }
        (Some(Ending::Cataclysm), _) => cataclysm(fx, at, radius, ground),
        (Some(Ending::Headhunter), _) => {
            // the marks snap shut, and the lance goes right through
            fx.wave(at, radius * 1.3, 0.1, RED * 3.0, 0.16);
            fx.ray(at - l.way * 0.2, at + on * 1.5 + Vec3::Y * 0.1, 0.30, RED * 3.0, 0.30);
            fx.bit(Bit { at, life: 0.22, size: (radius * 1.9, 0.2), colour: rgb(1.0, 0.34, 0.16) * 2.6, look: Look::Star, ..default() });
            fx.flames(at, 2, radius * 0.5, FIRE);
            smoke::drops(fx, at, 9, on * 5.0 + Vec3::Y * 1.6, 1.3, 0.07, RED);
            fx.shards(at, 7, 3.2, 0.08, LinearRgba::new(0.30, 0.07, 0.04, 1.0));
            if ground {
                fx.flash(at, radius * 1.5, RED * 0.7, 0.3);
                fx.mark(Look::Soot, at, radius * 0.7, LinearRgba::new(0.02, 0.004, 0.004, 0.8), 7.0);
            }
        }
        (Some(Ending::Hellfire), _) => {
            // the ground opens: a pillar of fire stands there, and a wall of it runs outward
            smoke::blast(fx, at, radius * 0.35, 1, ground);
            pillar(fx, at, radius, ground);
            smoke::drops(fx, at, 3, on * 0.6 + Vec3::Y * 3.4, 0.7, 0.07, rgb(1.0, 0.10, 0.01));
            fx.smoke(at + Vec3::Y * 0.6, 2, radius * 0.65, BLACK);
        }
        (_, Some(1)) => {
            smoke::blast(fx, at, radius, 9, ground);
            smoke::shock(fx, at, radius * 1.5, HOT * 1.4, 0.36);
            fx.sparks(at, 8, 3.0, HOT);
            if ground {
                smoke::earth(fx, at, radius * 0.95, 1.0, 9, EARTH);
                smoke::dust(fx, at, radius, 8, WHITE.with_alpha(0.32));
            }
            // it stuns: a second ring, slower and pale
            fx.after(0.10, move |fx| smoke::shock(fx, at, radius * 1.15, rgb(1.0, 0.86, 0.62) * 0.9, 0.59));
        }
        (_, Some(2)) => {
            smoke::blast(fx, at, radius, 5, ground);
            smoke::drops(fx, at, 6, on * 1.8 + Vec3::Y * 2.2, 1.6, 0.08, rgb(1.0, 0.2, 0.02));
            if ground {
                tongues(fx, at.with_y(l.low + 0.03), radius * 0.75);
            }
        }
        (_, path) => {
            let n = if path.is_some() { 3 } else { u32::from(l.make.level) };
            smoke::blast(fx, at, radius * (0.82 + 0.06 * n as f32), 2 + n, ground);
            smoke::shock(fx, at, radius * 1.1, FIRE * 1.2, 0.29);
            fx.sparks(at, 2 + 2 * n, 2.4, HOT);
            if ground {
                smoke::earth(fx, at, radius * 0.7, 0.34 + 0.08 * n as f32, 4 + n, EARTH);
            } else {
                fx.smoke(at, 1, radius * 0.7, WHITE.with_alpha(0.35));
            }
        }
    }
}

/// Hellfire: fire goes straight up, one ball above the other, and on the ground it runs outward in a ring.
fn pillar(fx: &mut Effects, at: Vec3, radius: f32, ground: bool) {
    const LONG: f32 = 0.50;
    const N: u32 = 9;
    let (turn, which) = (fx.chance() * TAU, (fx.chance() * 8.0) as u32);
    fx.show(LONG, move |canvas, t| {
        let there = ((1.0 - t) * 2.5).min(1.0);
        for k in 0..2 {
            // (the upper ones come a little later, and are smaller)
            let own = t - 0.05 * k as f32;
            if own > 0.0 {
                let up = 0.12 + k as f32 * 0.34 * eases(own * 2.4) + 0.25 * own;
                let (at, size) = (at + Vec3::Y * up, radius * (0.27 - 0.04 * k as f32));
                // (one sees who stands in it)
                let red = rgb(1.9, 1.05, 0.75).with_alpha(0.65 * there * canvas.clear(at, size));
                canvas.blaze(at, size, turn, Vec3::Y * 0.16, own * 0.95, which + k, red);
            }
        }
        if ground {
            // (it stays on the way)
            let far = radius * (0.20 + 0.28 * eases(t * 1.4));
            let strong = there * (t * 12.0).min(1.0);
            for i in 0..N {
                let own = luck(which * 31 + i);
                let (z, x) = (turn + (i as f32 + 0.5 * own) / N as f32 * TAU).sin_cos();
                let out = Vec3::new(x, 0.0, z);
                // (high enough for raised ground, which would cut it off)
                let foot = (at + out * far).with_y(at.y.max(0.26));
                let strong = strong * canvas.clear(foot, 0.1);
                let tip = foot + (Vec3::Y - out * 0.35) * (0.42 + 0.22 * own) * (1.0 - 0.5 * t);
                canvas.tongue(foot, tip, 0.20, rgb(1.8, 0.22, 0.02) * strong, rgb(1.1, 0.05, 0.004) * strong);
                canvas.tongue(foot, foot.lerp(tip, 0.6), 0.10, rgb(1.9, 0.75, 0.15) * strong, rgb(1.4, 0.25, 0.02) * strong);
            }
        }
    });
}

/// Small flames that spring up round a place, from the middle outward, and burn down the same way.
fn tongues(fx: &mut Effects, at: Vec3, far: f32) {
    const N: u32 = 16;
    let seed = (fx.chance() * 1e4) as u32;
    let turn = fx.chance() * TAU;
    fx.show(1.0, move |canvas, t| {
        for i in 0..N {
            let part = ((i as f32 + 0.5) / N as f32).sqrt();
            let (z, x) = (turn + i as f32 * 2.4).sin_cos();
            let strong = ((t - 0.16 * part) * 9.0).clamp(0.0, 1.0) * ((1.25 - 0.35 * part - t) * 2.5).clamp(0.0, 1.0);
            ground::flame(canvas, at + Vec3::new(x, 0.0, z) * far * part, luck(seed + i), strong, t + turn);
        }
    });
}

/// The one that is never forgotten: a dome of light swells over the ground, stands there for a moment, and
/// goes dark and tears, while a wall of dust rolls away from it. Embers come down for a while after.
fn cataclysm(fx: &mut Effects, at: Vec3, radius: f32, ground: bool) {
    let turn = fx.chance() * TAU;
    let core = at + Vec3::Y * 0.2;
    fx.bit(Bit { at: core, life: 0.16, size: (radius, 0.4), colour: HOT * 2.4, look: Look::Star, turn, ..default() });
    fx.flash(at, 0.5 + radius * 1.1, FIRE * 0.8, 0.55);
    fx.shake = fx.shake.max(0.7);
    let seed = fx.chance() * TAU;
    fx.show(1.15, move |canvas, t| {
        // out at once, then hardly any more
        let far = radius * (0.62 * (1.0 - (1.0 - t).powi(9)) + 0.10 * t);
        let hot = (1.0 - t * 2.7).clamp(0.0, 1.0);
        let there = ((1.0 - t) * 1.5).min(1.0);
        for k in 0..6 {
            // rings one over the other, wide enough to be one skin
            let up = (k as f32 + 0.35) / 6.0 * PI / 2.0;
            let point = |i: u32| {
                let a = i as f32 / 20.0 * TAU;
                let torn = 1.0 + 0.22 * t * (a * 3.0 + seed + k as f32 * 1.9).sin() + 0.05 * (a * 5.0 - seed).sin();
                let at = at + Vec3::new(a.cos() * up.cos(), up.sin() * 0.85, a.sin() * up.cos()) * far * torn;
                // white where it is highest, red at its foot, and black when it is over
                let heat = hot * (0.45 + 0.55 * up.sin());
                let light = rgb(0.07 + 2.6 * heat, 0.06 + 1.5 * heat * heat, 0.065 + 0.8 * heat * heat * heat);
                let holes = 1.0 - (1.0 - hot) * (0.45 + 0.45 * (a * 4.0 + seed * 2.0 + k as f32 * 2.3).sin());
                (at, far * 0.46, light.with_alpha(0.80 * there * holes))
            };
            canvas.ribbon(false, &(0..=20).map(point).collect::<Vec<_>>());
        }
        canvas.spot(true, at + Vec3::Y * far * 0.4, far * 1.25, FIRE * (0.9 * hot));
    });
    if ground {
        fx.mark(Look::Soot, at, radius * 0.95, LinearRgba::new(0.006, 0.005, 0.008, 0.85), 14.0);
        smoke::earth(fx, at, radius * 0.85, 1.0, 13, EARTH);
        smoke::cracks(fx, at, radius * 1.05, 9, rgb(1.0, 0.24, 0.03) * 1.8, 1.6);
        smoke::dust(fx, at, radius * 0.9, 13, WHITE.with_alpha(0.30));
        fx.after(0.08, move |fx| smoke::shock(fx, at, radius * 1.35, HOT * 1.1, 0.55));
    }
    for _ in 0..16 {
        let off = fx.any() * Vec3::new(radius * 0.75, 0.3, radius * 0.75);
        let (life, up) = (fx.between(1.0, 2.2), fx.between(1.8, 3.2));
        let (at, speed) = (at + off * 0.6 + Vec3::Y * 0.5, off.with_y(0.0) + Vec3::Y * up);
        fx.bit(Bit { at, speed, fall: 1.6, life, size: (0.055, 0.02), colour: FIRE * 4.0, drag: 1.5, ..default() });
    }
}
