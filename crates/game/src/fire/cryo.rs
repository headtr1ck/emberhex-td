//! The cryo emitter: cold that spreads round it.

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::Stage;
use crate::board::world;
use crate::effects::*;

/// Its cold, all the time.
pub fn breathes(s: &mut Stage) {
    let Stage { b, t, at, now, dt, going, canvas, fx, .. } = s;
    let (sim, at, now, dt, going) = (&b.sim, *at, *now, *dt, *going);
    let map = &sim.setup.map;
    // a long winter is everywhere: it snows on all of the map
    let winter = t.stats.range >= EVERYWHERE;
    if winter && going {
        for _ in 0..((dt * 46.0 + fx.chance()) as u32).min(4) {
            let hex = game3_sim::map::hex_of((fx.chance() * map.cells.len() as f32) as usize);
            let off = fx.any();
            let at = world(hex.centre(), 1.5 + off.y * 0.4) + Vec3::new(off.x, 0.0, off.z) * 0.5;
            let speed = Vec3::new(0.35 + off.z * 0.2, -0.75, 0.12);
            fx.bit(Bit { at, speed, drag: 0.0, life: 1.9, size: (0.035, 0.03), colour: FROST * 1.2, ..default() });
        }
    }
    let range = if winter { 2.2 } else { t.stats.range };
    let cold = if t.on.is_empty() { 0.10 } else { 0.24 };
    let t1 = (now * 0.6 + t.id as f32 * 0.3).fract();
    canvas.ring(true, at + Vec3::Y * 0.02, range * t1, 0.12, FROST * cold * 2.5 * (1.0 - t1));
    canvas.pool(true, at + Vec3::Y * 0.02, range * 1.15, FROST * cold * 0.5);
    if !t.on.is_empty() && going && fx.chance() < dt * 14.0 {
        let way = fx.any();
        let at = at + Vec3::new(way.x, 0.1, way.z) * range * 0.7;
        fx.bit(Bit { at, speed: Vec3::Y * 0.3, life: 0.9, size: (0.06, 0.0), colour: FROST * 1.4, ..default() });
    }
}
