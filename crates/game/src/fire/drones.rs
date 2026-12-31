//! The drones of the drone pad: they shoot from where they hover.

use bevy::prelude::*;
use game3_sim::sim::Drone;

use crate::effects::*;

pub fn fires(fx: &mut Effects, _d: &Drone, from: Vec3, to: Vec3) {
    fx.beam(vec![from, to], 0.035, CYAN * 3.0, 0.07);
}
