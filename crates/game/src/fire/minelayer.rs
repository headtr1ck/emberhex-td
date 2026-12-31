//! The minelayer: it throws mines on their way, and they lie there and blink.

use bevy::prelude::*;
use game3_sim::sim::Mine;

use crate::board::world;
use crate::canvas::Canvas;

/// One that lies there.
pub fn waits(canvas: &mut Canvas, m: &Mine, now: f32) {
    let blink = ((now * 1.4 + m.id as f32 * 0.3).fract() < 0.25) as u8 as f32;
    canvas.spot(true, world(m.at, 0.06), 0.1, LinearRgba::rgb(1.0, 0.1, 0.05) * (0.3 + 1.4 * blink));
}
