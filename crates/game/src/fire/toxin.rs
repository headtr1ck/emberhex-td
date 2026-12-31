//! The toxin sprayer: globs of poison that burst into clouds.

use bevy::prelude::*;

use super::Fired;
use crate::canvas::Canvas;
use crate::effects::*;

pub fn fires(s: &mut Fired) {
    s.fx.sparks(s.from, 6, 0.9, POISON);
}

/// A glob in the air.
pub fn flies(canvas: &mut Canvas, at: Vec3) {
    canvas.spot(false, at, 0.15, LinearRgba::new(0.14, 0.5, 0.04, 1.0));
    canvas.spot(true, at, 0.26, POISON * 0.9);
}
