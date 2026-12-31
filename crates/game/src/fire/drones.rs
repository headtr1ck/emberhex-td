//! The drones of the drone pad: they shoot from where they hover, with small quick darts from both their guns.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::*;
use game3_sim::sim::{DT, Drone, Sim};

use super::{aim, luck, round, way};
use crate::battle::Battle;
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const MINT: LinearRgba = LinearRgba::rgb(0.22, 1.0, 0.62);
const PALE: LinearRgba = LinearRgba::rgb(0.75, 1.0, 0.88);

/// How far beside its muzzle each of its guns ends, as its model has them.
const GUNS: [Vec3; 2] = [Vec3::new(-0.021, 0.0, 0.0), Vec3::new(0.021, 0.0, 0.0)];
/// How fast darts fly.
const FAST: f32 = 12.0;
/// So long a bomb falls, in seconds, and so close its victim must be, as in the rules.
const FALLS: f32 = 0.30;
const NEAR: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Plain(u8),
    Swarm,
    Hunters,
    Bombers,
}

fn style(sim: &Sim, d: &Drone) -> Style {
    match sim.tower(d.tower) {
        Some(t) if t.level < TOP => Style::Plain(t.level),
        Some(t) => [Style::Swarm, Style::Hunters, Style::Bombers][usize::from(path(t.form))],
        None => Style::Plain(1),
    }
}

/// How much of its way down a bomb has behind it, when it goes off in so many seconds.
fn fallen(waits: f32) -> f32 {
    let part = 1.0 - (waits / FALLS).clamp(0.0, 1.0);
    part * part
}

/// What is seen of a drone just before it fires.
pub fn readies(canvas: &mut Canvas, b: &Battle, d: &Drone, place: &Transform, gun: &Transform) {
    let Some(c) = d.target.and_then(|id| b.sim.creatures.iter().find(|c| c.id == id)) else { return };
    let waits = (d.waits() - b.part * DT).max(0.0);
    match style(&b.sim, d) {
        Style::Hunters => {
            // light gathers before its nose
            let full = 1.0 - (waits / 0.38).clamp(0.0, 1.0);
            let at = *gun * Vec3::new(0.0, 0.0, -0.03);
            canvas.spot(true, at, 0.03 + 0.07 * full, MINT * (2.0 * full));
            canvas.spot(true, at, 0.05 * full, PALE * (2.0 * full));
            for k in 0..4 {
                let a = k as f32 / 4.0 * TAU + full * 3.0;
                let off = gun.rotation * Vec3::new(a.cos(), a.sin(), -0.3) * 0.20 * (1.0 - full);
                canvas.taper(at + off * 1.5, at + off * 0.6, (0.0, 0.03), MINT * 0.2, PALE * (1.8 * full * (1.0 - full) * 4.0));
            }
        }
        Style::Bombers => {
            // the bomb hangs under it, and lets go in time to be down when it should
            let hung = *place * Vec3::new(0.0, -0.07, 0.0);
            let near = Pos::distance(c.at, d.at) < NEAR;
            let part = if near { fallen(waits) } else { 0.0 };
            // (there is a new one after a while)
            let grown = (1.0 - (waits - FALLS) * 3.0).clamp(0.0, 1.0);
            let to = aim(b, b.at(c.id, c.at));
            bomb(canvas, hung, to, part, grown);
        }
        _ => {}
    }
}

fn bomb(canvas: &mut Canvas, from: Vec3, to: Vec3, part: f32, big: f32) {
    let at = from.lerp(to, part);
    if part > 0.0 {
        // two lines of light from its fins
        let (side, _) = round((to - from).normalize_or(Vec3::NEG_Y));
        let tail = from.lerp(to, (part - 0.35).max(0.0));
        for x in [-0.05, 0.05] {
            canvas.taper(tail + side * x * 0.4, at + side * x, (0.0, 0.035), MINT * 0.1, MINT * 2.2);
        }
        canvas.pool(true, to.with_y(to.y.min(0.24)), 0.16 + 0.30 * (1.0 - part), MINT * (0.9 * part));
    }
    canvas.stamp(false, Look::Shard, at, 0.10 * big, 0.6, LinearRgba::new(0.02, 0.05, 0.04, 1.0));
    canvas.spot(true, at, 0.07 * big, MINT * 2.2);
    canvas.spot(true, at, 0.03 * big, PALE * 2.4);
}

/// `gun` is where the middle of its two guns ends, and points where they do.
pub fn fires(fx: &mut Effects, sim: &Sim, d: &Drone, gun: Transform, to: Vec3) {
    let [left, right] = GUNS.map(|g| gun * g);
    match style(sim, d) {
        // one gun, then the other; from the second level on both at once, twice
        Style::Plain(1) => needles(fx, [left, right], to, (0.30, 0.095, 0.085)),
        Style::Plain(2) => darts(fx, [left, right], to, 0.30, 2),
        Style::Plain(_) => braid(fx, [left, right], to),
        Style::Swarm => {
            // one gun after the other: a needle each
            let guns = if luck(sim.ticks + d.id) < 0.5 { [left, right] } else { [right, left] };
            needles(fx, guns, to, (0.34, 0.06, 0.05));
        }
        Style::Hunters => harpoon(fx, left.lerp(right, 0.5), to),
        // (its bomb goes off by itself: see `bombed`)
        Style::Bombers => {}
    }
}

/// Whether a drone has just let go of a bomb that goes off there.
pub fn dropped(sim: &Sim, at: Pos, radius: f32) -> bool {
    sim.drones.iter().any(|d| {
        let pad = sim.tower(d.tower).filter(|t| t.stats.radius == radius);
        pad.is_some_and(|t| style(sim, d) == Style::Bombers && d.waits() > 1.0 / t.stats.rate - 0.2 && d.at.distance(at) < NEAR + 0.2)
    })
}

/// A bomb of a drone goes off: a green ring that runs out as far as it does harm, and in it a small fire. The one it
/// hit is seen all the time.
pub fn bombed(fx: &mut Effects, at: Vec3, radius: f32) {
    let ground = at.y < 0.5;
    let low = at.with_y(if ground { at.y.max(OVER) } else { at.y });
    let turn = fx.chance() * TAU;
    fx.bit(Bit { at, life: 0.10, size: (radius * 0.55, 0.12), colour: PALE * 1.8, look: Look::Star, turn, ..default() });
    fx.flames(at, 1, radius * 0.42, FIRE);
    fx.show(0.36, move |canvas, t| {
        let far = radius * (0.2 + 0.8 * (1.0 - (1.0 - t).powi(3)));
        let there = (1.0 - t) * (1.0 - t);
        // it is cut in six, and turns as it goes
        for n in 0..6 {
            let a = turn + n as f32 / 6.0 * TAU + t * 0.8;
            let point = |i: usize| {
                let (z, x) = (a + i as f32 * 0.13).sin_cos();
                (low + Vec3::new(x, 0.0, z) * far, 0.075 * (0.3 + (i as f32 / 6.0 * PI).sin()), MINT * (2.4 * there))
            };
            canvas.glow(6, point);
        }
        canvas.pool(true, low, far, MINT * (0.30 * there));
    });
    for n in 0..5 {
        let a = turn + (n as f32 + fx.chance()) / 5.0 * TAU;
        let speed = Vec3::new(a.cos(), 0.7, a.sin()) * fx.between(1.6, 2.6);
        fx.bit(Bit { at, speed, fall: 6.0, life: 0.4, size: (0.06, 0.02), colour: MINT * 3.4, streak: 0.06, ..default() });
    }
    if ground {
        fx.smoke(at, 1, radius * 0.45, LinearRgba::new(0.05, 0.06, 0.06, 0.4));
        fx.mark(Look::Soot, at, radius * 0.5, LinearRgba::new(0.006, 0.008, 0.008, 0.6), 4.0);
    }
}

/// A dart: it swells towards its head and ends in a point.
fn dart(canvas: &mut Canvas, from: Vec3, to: Vec3, part: f32, long: f32, width: f32) {
    let whole = from.distance(to).max(0.01);
    let (tail, tip) = (from.lerp(to, (part - long / whole).max(0.0)), from.lerp(to, part));
    // (one that has not quite left the gun is as slim as it is short)
    let width = width * (tail.distance(tip) / long).min(1.0);
    const N: usize = 7;
    canvas.glow(N, |i| {
        let x = i as f32 / N as f32;
        (tail.lerp(tip, x), width * 2.1 * x * (1.0 - x * x * x), MINT.mix(&PALE, x * x) * (0.4 + 3.2 * x))
    });
}

fn hit(fx: &mut Effects, at: Vec3, big: f32) {
    let turn = fx.chance() * PI;
    fx.bit(Bit { at, life: 0.10, size: (0.20 * big, 0.05), colour: MINT.mix(&PALE, 0.5) * 2.8, look: Look::Star, turn, ..default() });
    fx.sparks(at, 1, 1.2, MINT);
}

fn darts(fx: &mut Effects, guns: [Vec3; 2], to: Vec3, long: f32, volleys: usize) {
    const NEXT: f32 = 0.075;
    let (side, _) = round((to - guns[0]).normalize_or(Vec3::NEG_Z));
    let time = guns[0].distance(to) / FAST;
    let life = time + NEXT * (volleys - 1) as f32;
    fx.show(life, move |canvas, part| {
        for v in 0..volleys {
            let since = part * life - NEXT * v as f32;
            for (x, gun) in [-0.05, 0.05].into_iter().zip(guns) {
                if (0.0..time).contains(&since) {
                    dart(canvas, gun, to + side * x, since / time, long, 0.085);
                }
                let blink = 1.0 - since / 0.045;
                if since >= 0.0 && blink > 0.0 {
                    canvas.spot(true, gun, 0.055, MINT * (2.2 * blink));
                }
            }
        }
    });
    for v in 0..volleys {
        fx.after(time + NEXT * v as f32, move |fx| hit(fx, to + side * (v as f32 - 0.5) * 0.07, 1.0));
    }
}

/// One dart after the other, so long and so wide, and so late.
fn needles(fx: &mut Effects, guns: [Vec3; 2], to: Vec3, (long, wide, next): (f32, f32, f32)) {
    let off = fx.any() * 0.06;
    let time = guns[0].distance(to) / (FAST * 1.2);
    let life = time + next;
    fx.show(life, move |canvas, part| {
        for (n, gun) in guns.into_iter().enumerate() {
            let since = part * life - next * n as f32;
            if (0.0..time).contains(&since) {
                dart(canvas, gun, to + off * (1.0 - 2.0 * n as f32), since / time, long, wide);
            }
        }
    });
    for n in 0..2 {
        fx.after(time + next * n as f32, move |fx| hit(fx, to + off * (1.0 - 2.0 * n as f32), 0.7));
    }
}

/// Level 3: two darts that wind round each other, and the threads they leave behind them make a braid.
fn braid(fx: &mut Effects, guns: [Vec3; 2], to: Vec3) {
    let from = guns[0].midpoint(guns[1]);
    let way = to - from;
    let (side, up) = round(way.normalize_or(Vec3::NEG_Z));
    let whole = way.length();
    let time = whole / FAST + 0.02;
    let life = time + 0.20;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let on = (age / time).min(1.0);
        for turn in [0.0, PI] {
            let at = |x: f32| {
                let (sin, cos) = (turn + x * whole * 1.5 * TAU).sin_cos();
                // (they leave their guns, and meet where they hit)
                from + way * x + (side * cos + up * sin) * (0.02 + 0.075 * (x * PI).sin())
            };
            let left = (1.0 - (age - time).max(0.0) / 0.20).powi(2);
            const N: usize = 14;
            canvas.glow(N, |i| {
                let x = i as f32 / N as f32 * on;
                let new = 1.0 - ((on - x) * whole / 1.4).min(1.0);
                (at(x), 0.045, MINT * (left * (0.25 + 1.5 * new * new)))
            });
            if on < 1.0 {
                let back = |far: f32| at((on - far / whole.max(0.3)).max(0.0));
                canvas.taper(back(0.26), back(0.07), (0.01, 0.085), MINT * 1.2, PALE * 3.2);
                canvas.taper(back(0.07), at(on), (0.085, 0.0), PALE * 3.2, PALE * 3.2);
            }
        }
        let hit = (age - time) / 0.20;
        if hit > 0.0 {
            // a knot that comes undone
            way::hoop(canvas, to, 0.07 + 0.20 * hit.sqrt(), 12, 0.0, 0.05, MINT * (2.6 * (1.0 - hit) * (1.0 - hit)));
        }
        let blink = 1.0 - age / 0.05;
        if blink > 0.0 {
            guns.iter().for_each(|g| canvas.spot(true, *g, 0.055, MINT * (2.2 * blink)));
        }
    });
    fx.after(time, move |fx| hit(fx, to, 1.4));
}

/// Hunters: one heavy dart with rings behind it, that goes in and stays there for a moment.
fn harpoon(fx: &mut Effects, from: Vec3, to: Vec3) {
    let way = (to - from).normalize_or(Vec3::NEG_Z);
    let (side, up) = round(way);
    let whole = from.distance(to);
    let fly = whole / 15.0;
    let life = 0.34;
    fx.bit(Bit { at: from, life: 0.10, size: (0.24, 0.06), colour: MINT * 2.8, look: Look::Star, ..default() });
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let on = (age / fly).min(1.0);
        let tip = from.lerp(to, on) + way * if on >= 1.0 { 0.08 } else { 0.0 };
        let left = (1.0 - (age - fly).max(0.0) / (life - fly)).powi(2);
        // the shaft, with barbs at its head
        // (as much of it as has left the gun)
        let tail = tip - way * (whole * on).min(0.50);
        canvas.taper(tail, tip, (0.04, 0.11), MINT * (1.2 * left), MINT * (3.0 * left));
        canvas.taper(tail, tip, (0.015, 0.05), PALE * (1.5 * left), PALE * (3.4 * left));
        for x in [-1.0, 1.0] {
            canvas.taper(tip, tip - way * 0.13 + side * 0.13 * x, (0.06, 0.0), PALE * (2.4 * left), MINT * left);
        }
        // its wake: a thread that unwinds
        let steps = (whole * 20.0) as usize + 4;
        let point = |i: usize| {
            let x = i as f32 / steps as f32 * on;
            let (sin, cos) = (x * whole * 2.2 * TAU).sin_cos();
            from.lerp(to, x) + (side * cos + up * sin) * (0.02 + 0.09 * part) * (x * 6.0).min(1.0)
        };
        let light = MINT * (1.3 * (1.0 - part).powi(2));
        canvas.glow(steps, |i| (point(i), 0.032, light));
    });
    fx.after(fly, move |fx| {
        hit(fx, to, 2.0);
        for _ in 0..4 {
            let speed = way * fx.between(1.5, 3.5) + fx.any() * 1.2;
            fx.bit(Bit { at: to, speed, fall: 5.0, life: 0.28, size: (0.06, 0.02), colour: MINT * 3.6, streak: 0.06, ..default() });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bomb_is_down_when_it_goes_off() {
        assert_eq!((fallen(1.0), fallen(FALLS), fallen(0.0)), (0.0, 0.0, 1.0));
        assert!(fallen(FALLS / 2.0) < 0.5, "it gets faster");
    }
}
