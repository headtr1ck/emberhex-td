//! The mortar: bombs that fly in an arc and burst.

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::{Shot, ShotKind};

use super::Fired;
use crate::canvas::Canvas;
use crate::effects::*;

/// `hung` says that the bomb is one that hung in it, for which `leaves` is called.
pub fn fires(s: &mut Fired, hung: bool) {
    if !hung {
        s.fx.bit(Bit { at: s.from, life: 0.12, size: (0.34, 0.1), colour: FIRE * 3.0, ..default() });
        puff(s.fx, s.from);
    }
}

/// A bomb of the model leaves its tube, with its tip there.
pub fn leaves(fx: &mut Effects, tip: Vec3, big: f32) {
    fx.bit(Bit { at: tip, life: 0.15, size: (0.24 * big, 0.1), colour: FIRE * 2.5, ..default() });
    puff(fx, tip);
}

/// The smoke at a mouth from which a bomb was thrown.
fn puff(fx: &mut Effects, at: Vec3) {
    for _ in 0..5 {
        let way = fx.any() * 0.4;
        fx.bit(Bit {
            at,
            speed: way + Vec3::Y * 1.2,
            life: 0.6,
            size: (0.08, 0.24),
            colour: LinearRgba::new(0.2, 0.19, 0.22, 0.45),
            light: false,
            ..default()
        });
    }
}

/// A bomb without a model in the air.
pub fn flies(canvas: &mut Canvas, fx: &mut Effects, s: &Shot, at: Vec3, dt: f32, going: bool) {
    let size = if s.kind == ShotKind::Shell { 0.13 } else { 0.08 };
    canvas.spot(true, at, size * 2.0, FIRE * 1.3);
    canvas.spot(false, at, size, LinearRgba::new(0.02, 0.02, 0.03, 1.0));
    if going && fx.chance() < dt * 40.0 {
        fx.bit(Bit { at, life: 0.35, size: (0.07, 0.02), colour: FIRE * 1.2, ..default() });
    }
}

/// What its endings add to the blast.
pub fn bursts(fx: &mut Effects, by: Ending, at: Vec3, radius: f32) {
    match by {
        Ending::Earthshaker => {
            // the ground itself jumps, in rings
            for (from, time) in [(0.2, 0.45), (0.6, 0.7), (1.0, 0.95)] {
                fx.wave(at, from, radius * 1.25, EMBER * 2.4, time);
            }
            fx.shards(at, 22, 2.8, 0.16, LinearRgba::new(0.30, 0.24, 0.22, 0.95));
            fx.shake = fx.shake.max(0.45);
        }
        Ending::BunkerBuster => {
            fx.beam(vec![at + Vec3::Y * 2.6, at], 0.22, rgb(1.0, 0.85, 0.5) * 2.4, 0.22);
            fx.shards(at, 14, 3.6, 0.12, LinearRgba::new(0.55, 0.45, 0.25, 0.95));
        }
        _ => {}
    }
}
