//! The relay: it feeds the towers round it.

use std::f32::consts::PI;

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::Stage;
use crate::board::{height, world};
use crate::effects::*;

/// What runs from it to its neighbours.
pub fn feeds(s: &mut Stage) {
    let Stage { b, t, at, now, canvas, .. } = s;
    let (sim, at, now) = (&b.sim, *at, *now);
    let map = &sim.setup.map;
    // light that runs out along its arms
    for n in t.hex.neighbours() {
        let out = (world(n.centre(), 0.0) - world(t.hex.centre(), 0.0)).normalize_or_zero();
        let part = (now * 1.4).fract();
        let colour = rgb(1.3, 0.85, 0.2) * (part * PI).sin();
        canvas.pool(true, at + out * (0.12 + 0.34 * part) + Vec3::Y * 0.08, 0.10, colour);
    }
    for n in t.hex.neighbours() {
        if let Some(o) = sim.tower_at(n).filter(|o| o.kind != Tower::Relay) {
            let to = world(o.at, height(map.cell(o.hex)) + 0.03);
            let from = at + Vec3::Y * 0.03;
            let part = (now * 1.2 + t.id as f32 * 0.37).fract();
            canvas.strip(true, from, to, 0.05, rgb(0.5, 0.33, 0.05), rgb(0.5, 0.33, 0.05));
            canvas.pool(true, from.lerp(to, part), 0.12, rgb(1.6, 1.0, 0.2));
            // arrows that rise over whoever is made stronger
            for k in 0..2 {
                let part = (now * 0.7 + o.id as f32 * 0.37 + k as f32 * 0.5).fract();
                let tip = to + Vec3::new(0.0, 0.75 + 0.60 * part, -0.05);
                let gold = rgb(2.6, 1.6, 0.25) * (part * PI).sin();
                for x in [-0.17, 0.17] {
                    canvas.line(true, tip + Vec3::new(x, -0.24, 0.06), tip, 0.10, gold, gold);
                }
            }
        }
    }
}
