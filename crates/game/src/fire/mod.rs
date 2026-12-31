//! How the towers fire: each has a file of its own for what is seen of it. `view.rs` finds out where its
//! muzzles are and calls these.

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::Map;
use game3_sim::sim::{Built, Event, Shot, ShotKind, Sim};

use crate::battle::Battle;
use crate::board::{height, on_map, world};
use crate::canvas::Canvas;
use crate::effects::*;
use crate::sound::Sounds;
use crate::view::HIGH;

pub mod cryo;
pub mod drones;
pub mod flak;
pub mod flamer;
pub mod laser;
pub mod minelayer;
pub mod mortar;
pub mod pulse;
pub mod railgun;
pub mod relay;
pub mod rockets;
pub mod tesla;
pub mod toxin;
pub mod way;

/// What goes on at a tower all the time is drawn anew in each frame, with these.
pub struct Stage<'a> {
    pub b: &'a Battle,
    pub t: &'a Built,
    /// Its foot.
    pub at: Vec3,
    /// Those it uses now, in their order.
    pub muzzles: Vec<Vec3>,
    pub now: f32,
    pub dt: f32,
    /// Whether time goes on.
    pub going: bool,
    pub canvas: &'a mut Canvas,
    pub fx: &'a mut Effects,
    pub sounds: &'a mut Sounds,
}

impl Stage<'_> {
    pub fn muzzle(&self) -> Vec3 {
        self.muzzles.first().copied().unwrap_or(self.at + Vec3::Y * 0.6)
    }
}

/// A single shot, at the moment it is fired.
pub struct Fired<'a> {
    pub b: &'a Battle,
    pub sim: &'a Sim,
    pub t: &'a Built,
    /// The muzzle it leaves.
    pub from: Vec3,
    /// Where it goes, on the map.
    pub to: Pos,
    pub fx: &'a mut Effects,
}

/// Where a hit lands: flyers are up there, also those that died of it.
pub fn aim(b: &Battle, at: Pos) -> Vec3 {
    let dead = |e: &Event| matches!(e, Event::Died { enemy, at: there, .. } if enemy.spec().flies && there.distance(at) < 0.12);
    let there = b.sim.creatures.iter().find(|c| c.at.distance(at) < 0.12);
    let up = there.map_or_else(|| b.events.iter().any(dead), |c| c.spec().flies);
    world(at, if up { HIGH } else { 0.12 })
}

/// The ground below or above that place, for what lies on it.
pub fn floor(map: &Map, at: Vec3) -> Vec3 {
    at.with_y(height(map.cell(Hex::at(on_map(at)))) + 0.03)
}

/// The same for the same number, and any other for another.
pub fn luck(n: u32) -> f32 {
    let n = (n ^ 0x9e37).wrapping_mul(0x9e37_79b1);
    ((n ^ (n >> 15)).wrapping_mul(0x85eb_ca77) >> 8) as f32 / (1u32 << 24) as f32
}

/// A tower fired, and this is heard of it. `hung` says that its shot is one that hung in it.
pub fn fired(shot: &mut Fired, hung: bool) -> Option<&'static str> {
    match shot.t.kind {
        Tower::Pulse => pulse::fires(shot),
        Tower::Flak => flak::fires(shot),
        Tower::Mortar => mortar::fires(shot, hung),
        Tower::Toxin => toxin::fires(shot),
        // (what is seen of these is where each rocket leaves its tube, and the mine on its way)
        Tower::Rockets => return Some("rocket"),
        Tower::Minelayer => return Some("lay"),
        _ => return None,
    }
    Some(match shot.t.kind {
        Tower::Pulse => "pulse",
        Tower::Flak => "flak",
        Tower::Mortar => "mortar",
        _ => "glob",
    })
}

/// Whether the burst which is the `n`th thing that happened has a look of its own, and needs none of the usual fire.
pub fn own_burst(b: &Battle, fx: &mut Effects, n: usize) -> bool {
    let Event::Burst { at, high, radius, harm: Harm::Blast, by: None } = b.events[n] else { return false };
    let is = |id: u32, what: &dyn Fn(&Built) -> bool| b.sim.tower(id).is_some_and(what);
    // the flak's shells are there at once: the rules tell of the shot right after, and that one is drawn with its burst
    if matches!(b.events.get(n + 1), Some(Event::Fired { tower, at: goal }) if *goal == at && is(*tower, &|t| t.kind == Tower::Flak)) {
        return true;
    }
    // and of who dies burning by a powder keg before it blows up
    let kegs = b.sim.towers.iter().any(|t| t.stats.ending == Some(Ending::PowderKeg));
    let keg = kegs && b.events[..n].iter().any(|e| matches!(e, Event::Died { at: dead, .. } if *dead == at));
    if keg {
        pulse::blows_up(fx, world(at, if high { HIGH } else { 0.05 }), radius);
    }
    keg
}

/// What an ending adds to the blast of its shots.
pub fn burst(fx: &mut Effects, by: Ending, at: Vec3, radius: f32) {
    match by {
        Ending::Earthshaker | Ending::BunkerBuster => mortar::bursts(fx, by, at, radius),
        Ending::Cataclysm | Ending::Headhunter => rockets::bursts(fx, by, at, radius),
        _ => {}
    }
}

/// A shot in the air that has no model, and how much of its way it has flown.
pub fn flies(canvas: &mut Canvas, fx: &mut Effects, s: &Shot, at: Vec3, flown: f32, dt: f32, going: bool) {
    match s.kind {
        ShotKind::Glob => toxin::flies(canvas, fx, s, flown, dt, going),
        _ => mortar::flies(canvas, fx, s, at, dt, going),
    }
}
