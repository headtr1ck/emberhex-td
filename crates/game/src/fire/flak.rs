//! The flak battery: four quick barrels, and bursts among those that fly.

use bevy::prelude::*;

use super::Fired;
use crate::board::world;
use crate::effects::*;
use crate::view::HIGH;

pub fn fires(s: &mut Fired) {
    let to = world(s.to, HIGH);
    s.fx.beam(vec![s.from, to], 0.04, FIRE * 2.0, 0.07);
    s.fx.bit(Bit { at: s.from, life: 0.07, size: (0.15, 0.05), colour: FIRE * 3.0, ..default() });
}
