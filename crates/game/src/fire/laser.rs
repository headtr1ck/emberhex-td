//! The laser: a beam that burns hotter the longer it holds.

use bevy::prelude::*;

use super::Stage;
use crate::board::world;
use crate::view::HIGH;

/// Its beams, as long as it has someone in them.
pub fn burns(s: &mut Stage) {
    let muzzle = s.muzzle();
    let Stage { b, t, muzzles, now, dt, going, canvas, fx, sounds, .. } = s;
    let (sim, now, dt, going) = (&b.sim, *now, *dt, *going);
    for (n, id) in t.on.iter().enumerate() {
        let Some(c) = sim.creatures.iter().find(|c| c.id == *id) else { continue };
        let to = world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.14 });
        // a prism has a face for each beam
        let muzzle = muzzles.get(n).copied().unwrap_or(muzzle);
        let hot = LinearRgba::rgb(1.0, 0.16, 0.5) * (0.8 + 0.4 * t.heat);
        let flicker = 0.9 + 0.1 * (now * 40.0).sin();
        canvas.line(true, muzzle, to, 0.05 + 0.11 * t.heat, hot * 1.4 * flicker, hot * 1.4 * flicker);
        canvas.line(true, muzzle, to, 0.025 + 0.02 * t.heat, LinearRgba::WHITE * 2.5, LinearRgba::WHITE * 2.5);
        canvas.spot(true, to, 0.12 + 0.18 * t.heat, hot * 2.0);
        canvas.spot(true, muzzle, 0.12, hot * 2.0);
        if going && fx.chance() < dt * 25.0 {
            fx.sparks(to, 1, 1.1, hot);
        }
    }
    if !t.on.is_empty() && going && b.demo.is_none() {
        sounds.play("beam");
    }
}
