//! The rocket battery: rockets that follow whoever they are for.

use bevy::prelude::*;
use game3_sim::kinds::*;

use crate::effects::*;

/// A rocket leaves its tube, with its tip there.
pub fn leaves(fx: &mut Effects, tip: Vec3, big: f32) {
    fx.bit(Bit { at: tip, life: 0.15, size: (0.24 * big, 0.1), colour: FIRE * 2.5, ..default() });
}

/// Its tail was at `last` a frame ago.
pub fn trails(fx: &mut Effects, last: Vec3, tail: Vec3, big: f32) {
    let n = (last.distance(tail) / 0.1).ceil().clamp(1.0, 2.0);
    for k in 0..n as u32 {
        let at = tail.lerp(last, k as f32 / n) + fx.any() * 0.02;
        fx.bit(Bit { at, life: 0.22, size: (0.09 * big, 0.03), colour: FIRE * 2.2, ..default() });
    }
    if fx.chance() < 0.5 {
        let at = tail + fx.any() * 0.02;
        fx.bit(Bit {
            at,
            life: 0.6,
            size: (0.05 * big, 0.15 * big),
            colour: LinearRgba::new(0.35, 0.33, 0.38, 0.35),
            light: false,
            ..default()
        });
    }
}

/// What its endings add to the blast.
pub fn bursts(fx: &mut Effects, by: Ending, at: Vec3, radius: f32) {
    match by {
        Ending::Cataclysm => {
            // a pillar with a cap on it, and light over half the field
            fx.beam(vec![at, at + Vec3::Y * 2.8], 0.8, FIRE * 1.6, 0.7);
            fx.explosion(at + Vec3::Y * 2.2, radius * 0.6, EMBER);
            fx.flames(at, 14, radius * 0.9, FIRE);
            fx.wave(at, 0.3, radius * 2.2, VIOLET * 2.4, 0.8);
            fx.flash(at, radius * 4.0, FIRE * 0.9, 0.5);
            fx.shake = fx.shake.max(0.9);
        }
        Ending::Headhunter => {
            fx.wave(at, radius * 1.8, 0.1, ROSE * 2.6, 0.3);
        }
        _ => {}
    }
}
