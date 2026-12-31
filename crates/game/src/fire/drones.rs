//! The drones of the drone pad: they shoot from where they hover, with small quick darts from both their guns.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::*;
use game3_sim::sim::{DT, Drone, Sim};

use super::{aim, luck, round};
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
        Style::Plain(level) => {
            // both guns, and once more right after
            let sizes = 0.26 + 0.02 * f32::from(level);
            darts(fx, [left, right], to, sizes, if level > 2 { 3 } else { 2 });
        }
        Style::Swarm => {
            // one gun after the other: a needle each
            let guns = if luck(sim.ticks + d.id) < 0.5 { [left, right] } else { [right, left] };
            needles(fx, guns, to);
        }
        Style::Hunters => harpoon(fx, left.lerp(right, 0.5), to),
        Style::Bombers => {
            // (it goes off by itself: this is the ring of it that is theirs)
            fx.wave(to.with_y(to.y.min(0.05)), 0.1, 0.85, MINT * 1.8, 0.35);
            for n in 0..5 {
                let a = (n as f32 + fx.chance()) / 5.0 * TAU;
                let speed = Vec3::new(a.cos(), 0.6, a.sin()) * fx.between(2.0, 3.2);
                fx.bit(Bit { at: to, speed, fall: 6.0, life: 0.4, size: (0.06, 0.02), colour: MINT * 3.4, streak: 0.06, ..default() });
            }
        }
    }
}

/// A dart: it swells towards its head and ends in a point.
fn dart(canvas: &mut Canvas, from: Vec3, to: Vec3, part: f32, long: f32, width: f32) {
    let whole = from.distance(to).max(0.01);
    let (tail, tip) = (from.lerp(to, (part - long / whole).max(0.0)), from.lerp(to, part));
    // (one that has not quite left the gun is as slim as it is short)
    let width = width * (tail.distance(tip) / long).min(1.0);
    const N: usize = 7;
    canvas.ribbon(N, |i| {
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
                    canvas.spot(true, gun, 0.08, MINT * (2.4 * blink));
                }
            }
        }
    });
    for v in 0..volleys {
        fx.after(time + NEXT * v as f32, move |fx| hit(fx, to + side * (v as f32 - 0.5) * 0.07, 1.0));
    }
}

fn needles(fx: &mut Effects, guns: [Vec3; 2], to: Vec3) {
    let off = fx.any() * 0.06;
    let time = guns[0].distance(to) / (FAST * 1.2);
    let life = time + 0.05;
    fx.show(life, move |canvas, part| {
        for (n, gun) in guns.into_iter().enumerate() {
            let since = part * life - 0.05 * n as f32;
            if (0.0..time).contains(&since) {
                dart(canvas, gun, to + off * (1.0 - 2.0 * n as f32), since / time, 0.34, 0.06);
            }
        }
    });
    fx.after(time, move |fx| hit(fx, to + off, 0.7));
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
        let tail = tip - way * 0.50;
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
        canvas.ribbon(steps, |i| (point(i), 0.032, light));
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
