//! The flamethrower: a cone, a ring or a wall of fire.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::Cell;

use super::Stage;
use crate::board::{height, world};
use crate::effects::*;

/// Its fire, as long as it burns.
pub fn burns(s: &mut Stage) {
    let muzzle = s.muzzle();
    let Stage { b, t, at, muzzles, now, dt, going, canvas, fx, sounds } = s;
    let (sim, at, now, dt, going) = (&b.sim, *at, *now, *dt, *going);
    let map = &sim.setup.map;
    if !going {
        return;
    }
    if b.demo.is_none() {
        sounds.play("flame");
    }
    let blue = t.stats.ending == Some(Ending::BlueFlame);
    let flame = if blue { BLUE } else { FIRE };
    let own = |n: usize| muzzles.get(n).copied();
    for (n, (wall, way)) in t.wall.into_iter().chain(t.second_wall).enumerate() {
        // (the nearer burner feeds the nearer wall)
        let muzzle = if t.second_wall.is_some() { own(1 - n).unwrap_or(muzzle) } else { muzzle };
        // a low stream that feeds it, and the wall from one side of the way to the other
        let foot = world(wall, height(map.cell(Hex::at(wall))) + 0.03);
        let across = Vec3::new(way.across().x, 0.0, way.across().y);
        canvas.line(
            true,
            muzzle,
            foot.with_y(foot.y + 0.1),
            0.05,
            if blue { rgb(0.7, 1.2, 2.2) } else { rgb(1.6, 1.0, 0.45) },
            flame * 0.8,
        );
        if fx.chance() < dt * 22.0 {
            fx.breath(muzzle, foot + Vec3::Y * 0.1 - muzzle, 0.12, 1, blue);
        }
        for _ in 0..((dt * 42.0 + fx.chance()) as u32).min(6) {
            let (side, deep) = (fx.chance() - 0.5, (fx.chance() - 0.5) * 0.22);
            let size = 0.36 + 0.2 * fx.chance() - side.abs() * 0.22;
            let at = foot + across * side * 1.05 + Vec3::new(way.x, 0.0, way.y) * deep;
            if blue { fx.blue_lick(at, size * 1.25) } else { fx.lick(at, size) }
        }
        let flicker = 0.8 + 0.2 * (now * 17.0 + t.id as f32).sin() * (now * 7.3).cos();
        canvas.pool(true, foot + Vec3::Y * 0.02, 1.1, flame * 0.55 * flicker);
        if fx.chance() < dt * 5.0 {
            let at = foot + across * (fx.chance() - 0.5) + Vec3::Y * 0.3;
            fx.sparks(at, 1, 0.8, flame);
        }
    }
    if t.wall.is_some() {
        return;
    }
    let n = ((dt * 110.0 + fx.chance()) as u32).min(6);
    let flicker = 0.75 + 0.25 * (now * 31.0 + t.id as f32 * 2.0).sin();
    if t.stats.count == 3 {
        for _ in 0..n * 2 {
            let a = fx.chance() * TAU;
            let way = Vec3::new(a.cos(), -0.12, a.sin());
            fx.breath(at + Vec3::Y * 0.4 + way * 0.25, way * (t.stats.range - 0.2), 0.10, 1, false);
        }
        canvas.pool(true, at + Vec3::Y * 0.03, t.stats.range * 1.2, FIRE * 0.35 * flicker);
    } else {
        let ahead = Vec3::new(t.way.x, 0.0, t.way.y);
        let way = ahead * (t.stats.range - 0.3) - Vec3::Y * (muzzle.y - at.y - 0.12);
        fx.breath(muzzle, way, t.stats.radius * 0.42, n, false);
        // out of the mouth it is a jet, too hot to have a colour
        let hot = rgb(2.6, 2.0, 1.1) * flicker;
        canvas.line(true, muzzle, muzzle + way * 0.30, 0.075, hot, FIRE * 0.5);
        canvas.spot(true, muzzle, 0.13, rgb(1.6, 1.1, 0.5) * flicker);
        canvas.pool(true, at + ahead * t.stats.range * 0.65 + Vec3::Y * 0.02, t.stats.range * 0.75, FIRE * 0.4 * flicker);
    }
    // some of it stays on the ground and burns on for a while
    if fx.chance() < dt * 7.0 {
        let side = if t.stats.count == 3 { TAU * fx.chance() } else { (fx.chance() - 0.5) * t.stats.radius * 1.3 };
        let way = t.way.unit();
        let way = Pos::new(way.x * side.cos() - way.y * side.sin(), way.x * side.sin() + way.y * side.cos());
        let spot = t.at + way * t.stats.range * (0.45 + 0.5 * fx.chance());
        let hex = Hex::at(spot);
        if sim.tower_at(hex).is_none() && map.cell(hex).is_some_and(|c| c != Cell::Rock) {
            fx.kindle(world(spot, height(map.cell(hex)) + 0.02));
        }
    }
}
