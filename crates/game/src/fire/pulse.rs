//! The pulse gun: small, quick shots, from two barrels in turn.

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::{Fired, aim};
use crate::dress;
use crate::effects::*;

pub fn fires(s: &mut Fired) {
    let Fired { sim, t, from, to, fx } = s;
    if let Some(at) = dress::plates_at(sim, *to, 0.12) {
        fx.glance(at);
    }
    let (colour, wide) = match t.stats.ending {
        // it glows the more the faster it fires
        Some(Ending::BulletStorm) => (CYAN.mix(&rgb(1.0, 0.75, 0.35), t.heat), 0.05 + 0.03 * t.heat),
        Some(Ending::Ricochet) => (rgb(0.45, 1.0, 0.95), 0.06),
        Some(Ending::WhiteHeat) => (rgb(1.0, 0.85, 0.60), 0.10),
        Some(Ending::PowderKeg) => (FIRE, 0.09),
        _ if t.level >= TOP && path(t.form) == 1 => (FIRE, 0.05),
        _ => (CYAN, 0.05),
    };
    let to = aim(sim, *to);
    let from = *from;
    fx.bit(Bit { at: from, life: 0.07, size: (0.16, 0.05), colour: colour * 3.0, ..default() });
    // it is a short streak that flies there, and not a line
    let time = from.distance(to) / 26.0;
    fx.show(time, move |canvas, part| {
        let (tail, tip) = (from.lerp(to, (part - 0.35).max(0.0)), from.lerp(to, part));
        canvas.line(true, tail, tip, wide * 1.4, colour * 0.2, colour * 3.0);
        canvas.line(true, tail.lerp(tip, 0.5), tip, wide * 0.5, colour, LinearRgba::WHITE * 3.0);
    });
    fx.after(time, move |fx| fx.sparks(to, 2, 1.0, colour));
}

/// A shot that jumps on from one to another.
pub fn bounces(fx: &mut Effects, from: Vec3, to: Vec3) {
    fx.beam(vec![from, to], 0.05, rgb(0.45, 1.0, 0.95) * 3.0, 0.14);
    fx.bit(Bit {
        at: from,
        life: 0.16,
        size: (0.30, 0.05),
        colour: rgb(0.6, 1.0, 0.95) * 2.6,
        look: crate::canvas::Look::Star,
        ..default()
    });
    fx.sparks(to, 2, 1.2, CYAN);
}
