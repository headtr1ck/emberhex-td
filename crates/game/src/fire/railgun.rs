//! The railgun: one shot through everything in a line.

use bevy::prelude::*;
use game3_sim::sim::Built;

use crate::effects::*;

pub fn fires(fx: &mut Effects, _t: &Built, from: Vec3, to: Vec3) {
    fx.beam(vec![from, to], 0.12, CYAN * 3.5, 0.32);
    fx.bit(Bit { at: from, life: 0.15, size: (0.45, 0.1), colour: CYAN * 3.0, ..default() });
    let length = from.distance(to);
    for n in 0..(length * 3.0) as u32 {
        let at = from.lerp(to, n as f32 / (length * 3.0));
        let speed = fx.any() * 0.3;
        let life = 0.3 + 0.3 * fx.chance();
        fx.bit(Bit { at, speed, life, size: (0.05, 0.0), colour: CYAN * 2.0, ..default() });
    }
    fx.shake = fx.shake.max(0.12);
}
