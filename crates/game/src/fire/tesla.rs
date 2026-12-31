//! The tesla coil: lightning that leaps on from one to the next.

use bevy::prelude::*;
use game3_sim::sim::Built;

use crate::effects::*;

/// `points` are those it hits, one after the other.
pub fn fires(fx: &mut Effects, _t: &Built, from: Vec3, points: &[Vec3]) {
    let mut last = from;
    for to in points {
        fx.bolt(last, *to, 0.06, VIOLET * 3.5, 0.16);
        fx.sparks(*to, 3, 1.2, VIOLET);
        last = *to;
    }
}
