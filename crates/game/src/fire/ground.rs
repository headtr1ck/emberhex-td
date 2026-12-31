//! Ground that burns: a pool of lava where something molten fell, and a low carpet of flames where a rocket
//! spilled its fire. Those that touch are one, however many there are, and each place is drawn only once.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::Harm;
use game3_sim::map::Map;
use game3_sim::sim::Zone;

use super::{luck, smoke};
use crate::board::{height, on_map, world};
use crate::canvas::Canvas;
use crate::effects::*;

const LAVA: LinearRgba = LinearRgba::rgb(1.0, 0.16, 0.01);
/// So far apart are the plates of the crust, and the flames of a carpet.
const PLATES: f32 = 0.24;
const FLAMES: f32 = 0.19;
/// Rows of either are this much closer to each other than what is in them.
const ROWS: f32 = 0.866_025_4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Floor {
    /// What a rocket spills burns down quickly.
    Carpet,
    Lava,
    /// Of a volcano: hotter, and it boils.
    Boiling,
}

impl Floor {
    pub fn of(z: &Zone) -> Self {
        match z.whole {
            ..3.0 => Self::Carpet,
            ..5.0 => Self::Lava,
            _ => Self::Boiling,
        }
    }
}

/// One of them, as it is now.
#[derive(Clone, Copy)]
pub struct Spot {
    pub at: Vec3,
    pub radius: f32,
    /// From 1, when it is new, to 0.
    pub heat: f32,
}

impl Spot {
    fn of(map: &Map, z: &Zone) -> Self {
        let (age, left) = (z.whole - z.left, (z.left / z.whole).clamp(0.0, 1.0));
        // it runs out from the middle, and in the end it doesn't shrink but goes dark
        let open = 1.0 - (1.0 - (age / 0.45).clamp(0.0, 1.0)).powi(3);
        let low = height(map.cell(Hex::at(z.at)));
        Self { at: world(z.at, low + 0.03), radius: z.radius * (0.35 + 0.65 * open), heat: left.powf(1.5) }
    }
}

/// How deep in one of them, or in several at once, a place is (above 0), and how hot it is there.
pub fn depth(spots: &[Spot], p: Vec3) -> (f32, f32) {
    let wave = 0.10 * ((p.x * 5.3 + p.z * 2.1).sin() + (p.z * 6.1 - p.x * 3.7).sin());
    let (mut sum, mut heat) = (0.0, 0.0f32);
    for s in spots {
        let part = 1.0 - s.at.xz().distance(p.xz()) / s.radius + wave;
        // (two that nearly touch run together)
        let near = (part + 0.25).max(0.0);
        sum += near * near;
        heat = heat.max(s.heat * (part * 3.0 + 0.45).clamp(0.0, 1.0));
    }
    (sum.sqrt() - 0.25, heat)
}

/// Calls for each place of a grid that lies in one of them, on the way.
fn each(map: &Map, spots: &[Spot], apart: f32, mut what: impl FnMut(Vec3, u32)) {
    for (n, s) in spots.iter().enumerate() {
        let (high, wide) = (apart * ROWS, s.radius * 1.3 + apart);
        let (top, down) = (((s.at.z - wide) / high).floor() as i32, ((s.at.z + wide) / high).ceil() as i32);
        for row in top..=down {
            let shift = 0.5 * (row & 1) as f32;
            let (from, to) = ((s.at.x - wide) / apart - shift, (s.at.x + wide) / apart - shift);
            for col in from.floor() as i32..=to.ceil() as i32 {
                let p = Vec3::new((col as f32 + shift) * apart, s.at.y, row as f32 * high);
                // another one had it already
                let has = |o: &Spot| o.at.y == s.at.y && o.at.xz().distance(p.xz()) < o.radius * 1.3 + apart;
                if !has(s) || spots[..n].iter().any(has) {
                    continue;
                }
                // (where the ground is higher it would be below that; at the edge some of it is seen)
                let low = |p: Vec3| height(map.cell(Hex::at(on_map(p)))) <= p.y;
                let off = apart * 0.6;
                if low(p) || [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().any(|o| low(p + *o * off)) {
                    what(p, (row as u32).wrapping_mul(7919).wrapping_add(col as u32));
                }
            }
        }
    }
}

/// The colour of lava, from black to yellow.
fn glows(heat: f32) -> LinearRgba {
    let steps = [rgb(0.05, 0.012, 0.01), rgb(0.62, 0.05, 0.006), rgb(1.5, 0.27, 0.015), rgb(2.1, 0.85, 0.11)];
    let at = heat.clamp(0.0, 0.999) * 3.0;
    steps[at as usize].mix(&steps[at as usize + 1], at.fract())
}

/// All ground that burns now.
pub fn burns(canvas: &mut Canvas, fx: &mut Effects, map: &Map, zones: &[Zone], now: f32, dt: f32, going: bool) {
    let of = |carpet: bool| -> Vec<Spot> {
        let those = zones.iter().filter(|z| z.harm == Harm::Fire && (Floor::of(z) == Floor::Carpet) == carpet);
        those.map(|z| Spot::of(map, z)).collect()
    };
    let (pools, carpets) = (of(false), of(true));
    for s in pools.iter().chain(&carpets) {
        canvas.pool(true, s.at, s.radius * 1.35, FIRE * (0.30 * (s.heat * 4.0).min(1.0)));
    }
    each(map, &pools, PLATES, |p, n| plate(canvas, &pools, p, n, now));
    each(map, &carpets, FLAMES, |p, n| grows(canvas, &carpets, p, n, now));
    for z in zones.iter().filter(|z| going && z.harm == Harm::Fire) {
        let boils = Floor::of(z) == Floor::Boiling;
        let (s, off) = (Spot::of(map, z), fx.any());
        let at = s.at + off.with_y(0.0) * s.radius * 0.6;
        if height(map.cell(Hex::at(on_map(at)))) > at.y {
            continue;
        }
        let often = match Floor::of(z) {
            Floor::Carpet => 7.0,
            Floor::Lava => 2.6,
            Floor::Boiling => 4.0,
        };
        if fx.chance() < dt * often * s.heat {
            // a spark goes up
            let speed = Vec3::new(off.y * 0.3, fx.between(0.5, 1.0), 0.0);
            fx.bit(Bit { at, speed, life: 0.9, size: (0.045, 0.015), colour: LAVA * 5.0, drag: 0.4, ..default() });
        }
        if boils && fx.chance() < dt * 1.5 * s.heat {
            // a bubble bursts
            fx.wave(at, 0.03, 0.20, LAVA * 2.4, 0.30);
            smoke::drops(fx, at + Vec3::Y * 0.04, 3, Vec3::Y * 2.4, 0.7, 0.06, LAVA);
        }
    }
}

/// A piece of the pool: what glows, and a plate of crust that swims on it and grows until none of it is seen.
fn plate(canvas: &mut Canvas, spots: &[Spot], p: Vec3, n: u32, now: f32) {
    // neighbours share their corners: where one is depends on nothing but where it would be
    let shakes = |p: Vec3| {
        let (a, b) = (p.x * 17.3 + p.z * 9.1 + now * 0.45, p.z * 15.7 - p.x * 11.9 + now * 0.38);
        p + Vec3::new(a.sin(), 0.0, b.sin()) * PLATES * 0.31
    };
    let corner = |k: usize| {
        let (z, x) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos();
        shakes(p + Vec3::new(x, 0.0, z) * PLATES / 3.0f32.sqrt())
    };
    let corners: [Vec3; 6] = std::array::from_fn(corner);
    let there = corners.map(|c| depth(spots, c));
    if there.iter().all(|t| t.0 <= 0.0) {
        return;
    }
    let shine = |k: usize| {
        let (deep, heat) = there[k];
        // brighter places wander through it
        let (x, z) = (corners[k].x, corners[k].z);
        let runs = 0.11 * ((x * 4.0 + z * 3.0 - now * 1.7).sin() + (x * 9.0 - z * 13.0 + now * 0.9).sin());
        let edge = (deep * 5.0).clamp(0.0, 1.0);
        glows((heat * 0.80 + runs * heat.sqrt()) * (0.45 + 0.55 * edge)).with_alpha((deep * 9.0).clamp(0.0, 1.0) * (heat * 7.0).min(1.0))
    };
    let light: [LinearRgba; 6] = std::array::from_fn(shine);
    for [a, b, c, d] in [[0, 1, 2, 3], [3, 4, 5, 0]] {
        canvas.face(false, [corners[a], corners[b], corners[c], corners[d]], [light[a], light[b], light[c], light[d]]);
    }
    let (deep, heat) = depth(spots, p);
    let own = luck(n);
    // new it is all melt, then the skin closes, sooner here and later there
    let size = ((1.0 - heat) * 7.0 - own * 1.3).clamp(0.0, 1.0)
        * (0.94 - 0.62 * heat * (0.25 + 1.2 * own * own))
        * (0.35 + deep * 4.0).clamp(0.0, 1.0);
    if size < 0.12 {
        return;
    }
    let middle = corners.iter().sum::<Vec3>() / 6.0 + Vec3::Y * 0.012;
    let rim = corners.map(|c| middle + (c - middle).with_y(0.0) * size);
    let left = (heat * 7.0).min(1.0) * (deep * 9.0 + 0.3).clamp(0.0, 1.0);
    let dark = LinearRgba::new(0.030 + 0.02 * own, 0.020 + 0.012 * own, 0.024 + 0.012 * own, 0.96 * left);
    let warm = LinearRgba::new(0.045 + 0.17 * heat * heat, 0.022 + 0.02 * heat, 0.02, 0.96 * left);
    for [a, b, c] in [[0, 1, 2], [2, 3, 4], [4, 5, 0]] {
        canvas.face(false, [middle, rim[a], rim[b], rim[c]], [dark, warm, warm, warm]);
    }
}

/// A flame of a carpet, as strong as that is there.
fn grows(canvas: &mut Canvas, spots: &[Spot], p: Vec3, n: u32, now: f32) {
    let own = luck(n);
    let p = p + Vec3::new(own - 0.5, 0.0, luck(n ^ 0x5a5a) - 0.5) * FLAMES * 0.7;
    let (deep, heat) = depth(spots, p);
    flame(canvas, p, own, (deep * 4.0).clamp(0.0, 1.0) * (heat * 2.8).min(1.0), now);
}

/// A small, low flame. It stays where it is and leans with the wind that goes over all of them; `own` is what is
/// different about it, from 0 to 1.
pub fn flame(canvas: &mut Canvas, p: Vec3, own: f32, strong: f32, now: f32) {
    if strong <= 0.02 {
        return;
    }
    let gust = (p.x * 2.6 + p.z * 1.8 - now * 5.0).sin();
    let beat = 0.72 + 0.28 * (now * (9.0 + 5.0 * own) + own * TAU).sin();
    let tall = (0.13 + 0.15 * own) * (0.8 + 0.3 * gust) * beat * (0.4 + 0.6 * strong);
    let (right, up) = canvas.sides();
    let tip = p + (Vec3::Y * 0.6 + up).normalize_or(Vec3::Y) * tall * 1.7 + right * (0.035 * gust + 0.02 * (now * 7.0 + own * 40.0).sin());
    let wide = 0.13 + 0.04 * own;
    canvas.tongue(p, tip, wide, rgb(1.5, 0.27, 0.02) * strong, rgb(1.0, 0.08, 0.004) * strong);
    canvas.tongue(p, p.lerp(tip, 0.6), wide * 0.5, rgb(1.9, 0.95, 0.18) * strong, rgb(1.4, 0.40, 0.03) * strong);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: f32, heat: f32) -> Spot {
        Spot { at: Vec3::X * x, radius: 1.0, heat }
    }

    #[test]
    fn two_pools_that_nearly_touch_run_together() {
        let (one, two) = (spot(0.0, 1.0), spot(2.1, 0.5));
        let between = |all: &[Spot]| (0..20).map(|n| depth(all, Vec3::new(1.05, 0.0, n as f32 * 0.31 - 3.0)).0).fold(-1.0, f32::max);
        assert!(between(&[one, two]) > between(&[one]) && between(&[one, two]) > 0.0);
        assert!(depth(&[one, two], Vec3::ZERO).1 > depth(&[one, two], Vec3::X * 2.1).1, "the older one is cooler");
        assert!(depth(&[one, two], Vec3::X * 9.0).0 < 0.0 && depth(&[], Vec3::ZERO).0 < 0.0);
    }

    #[test]
    fn lava_gets_darker_as_it_cools() {
        let all: Vec<f32> = (0..=20).map(|n| glows(n as f32 / 20.0).luminance()).collect();
        assert!(all.windows(2).all(|c| c[1] >= c[0]) && all[20] > 10.0 * all[0]);
        assert_eq!((glows(-1.0), glows(7.0)), (glows(0.0), glows(0.999)));
    }
}
