//! How the towers fire: each has a file of its own for what is seen of it. `view.rs` finds out where its
//! muzzles are and calls these.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::Map;
use game3_sim::sim::{Built, DT, Event, Shot, ShotKind, Sim};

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
pub mod ground;
pub mod laser;
pub mod minelayer;
pub mod mortar;
pub mod pulse;
pub mod railgun;
pub mod relay;
pub mod rockets;
pub mod smoke;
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
    /// Which way each of these points.
    pub ways: Vec<Vec3>,
    /// Of beams: the number of the muzzle that each of those is.
    pub arms: Vec<u8>,
    /// Where its barrels point, tilted as they are.
    pub ahead: Vec3,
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

    /// Seconds until it fires again, between two steps of the rules too.
    pub fn waits(&self) -> f32 {
        (self.t.waits() - self.b.part * DT).max(0.0)
    }
}

/// A single shot, at the moment it is fired.
pub struct Fired<'a> {
    pub b: &'a Battle,
    pub sim: &'a Sim,
    pub t: &'a Built,
    /// The muzzle it leaves, which way that points, and all those it has now.
    pub from: Vec3,
    pub out: Vec3,
    pub guns: Vec<Vec3>,
    /// Where it goes, on the map.
    pub to: Pos,
    pub fx: &'a mut Effects,
}

/// Whose shot it is. The shot keeps it: its tower may be another one, or gone, before it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Make {
    pub kind: Tower,
    pub level: u8,
    pub path: Option<u8>,
    pub ending: Option<Ending>,
    /// How wide it bursts.
    pub radius: f32,
}

impl Make {
    pub fn of(t: &Built) -> Self {
        let path = (t.level >= TOP).then_some(path(t.form));
        Self { kind: t.kind, level: t.level, path, ending: t.stats.ending, radius: t.stats.radius }
    }

    /// What such a bomb or rocket leaves behind it in the air.
    pub fn trail(&self) -> Vec<smoke::Strand> {
        if self.kind == Tower::Rockets { rockets::trail(self) } else { mortar::trail(self) }
    }
}

/// A bomb, a rocket or a mine that is gone since the last step.
#[derive(Clone, Copy, Debug)]
pub struct Landed {
    pub make: Make,
    pub at: Pos,
    pub high: bool,
    /// How high the ground is there.
    pub low: f32,
    /// Which way it flew.
    pub way: Vec3,
    pub mine: bool,
}

/// Where a hit lands: flyers are up there, also those that died of it.
pub fn aim(b: &Battle, at: Pos) -> Vec3 {
    let dead = |e: &Event| matches!(e, Event::Died { enemy, at: there, .. } if enemy.spec().flies && there.distance(at) < 0.12);
    let there = b.sim.creatures.iter().find(|c| c.at.distance(at) < 0.12);
    let up = there.map_or_else(|| b.events.iter().any(dead), |c| c.spec().flies);
    world(at, if up { HIGH } else { 0.12 })
}

/// Where on a body a single shot hits: another place each time, and the same for all that is told of that shot.
pub fn spot(b: &Battle, at: Pos) -> Vec3 {
    let near = |there: Pos| there.distance(at) < 0.12;
    let dead = |e: &Event| match e {
        Event::Died { enemy, at, way, .. } if near(*at) => Some((enemy.body(), *way)),
        _ => None,
    };
    let there = b.sim.creatures.iter().find(|c| near(c.at)).map(|c| (c.body(), c.way));
    let Some((body, way)) = there.or_else(|| b.events.iter().find_map(dead)) else { return aim(b, at) };
    on_body(aim(b, at), body, way, at.x.to_bits() ^ at.y.to_bits().rotate_left(13) ^ b.sim.ticks)
}

/// A place on a body whose middle is at `middle` and that looks along `way`, another for each number.
fn on_body(middle: Vec3, body: Body, way: Pos, n: u32) -> Vec3 {
    let odd = |k: u32| luck(n.wrapping_mul(3).wrapping_add(k)) * 2.0 - 1.0;
    let ahead = world(way, 0.0) - world(Pos::default(), 0.0);
    let ahead = ahead.with_y(0.0).normalize_or(Vec3::X);
    // (a little less than all of it, so that nothing hits beside it; what flies has its middle where it flies)
    let up = if middle.y > 0.5 { 0.16 * body.tall * odd(2) } else { (0.45 + 0.25 * odd(2)) * body.tall - middle.y };
    middle + ahead * (0.6 * body.head * odd(0)) + ahead.cross(Vec3::Y) * (0.8 * body.flank * odd(1)) + Vec3::Y * up
}

/// The directions to the side of a way and across that, for what winds round it.
pub fn round(way: Vec3) -> (Vec3, Vec3) {
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    (side, side.cross(way).normalize_or(Vec3::Y))
}

/// A ring across a way: `side` and `up` as `round` gives them.
pub fn hoop(canvas: &mut Canvas, at: Vec3, (side, up): (Vec3, Vec3), radius: f32, width: f32, colour: LinearRgba) {
    const N: usize = 18;
    canvas.glow(N, |i| {
        let (sin, cos) = (i as f32 / N as f32 * TAU).sin_cos();
        (at + (side * cos + up * sin) * radius, width, colour)
    });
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

/// A tower fired, and this is heard of it.
pub fn fired(shot: &mut Fired) -> Option<&'static str> {
    match shot.t.kind {
        Tower::Pulse => pulse::fires(shot),
        Tower::Flak => flak::fires(shot),
        Tower::Toxin => toxin::fires(shot),
        // (what is seen of these is where each bomb, rocket or mine leaves its tower)
        Tower::Mortar => return Some("mortar"),
        Tower::Rockets => return Some("rocket"),
        Tower::Minelayer => return Some("lay"),
        _ => return None,
    }
    Some(match shot.t.kind {
        Tower::Pulse => "pulse",
        Tower::Flak => "flak",
        _ => "glob",
    })
}

/// Whether the burst which is the `n`th thing that happened has a look of its own, and needs none of the usual fire.
pub fn own_burst(b: &Battle, fx: &mut Effects, n: usize) -> bool {
    let Event::Burst { at, high, radius, harm: Harm::Blast, by } = b.events[n] else { return false };
    if by == Some(Ending::PowderKeg) {
        pulse::blows_up(fx, world(at, if high { HIGH } else { 0.05 }), radius);
        return true;
    }
    if by.is_none() && drones::dropped(&b.sim, at, radius) {
        drones::bombed(fx, world(at, if high { HIGH } else { 0.05 }), radius);
        return true;
    }
    // the flak's shells are there at once: the rules tell of the shot right after, and that one is drawn with its burst
    let flak = |id: u32| b.sim.tower(id).is_some_and(|t| t.kind == Tower::Flak);
    by.is_none() && matches!(b.events.get(n + 1), Some(Event::Fired { tower, at: goal }) if *goal == at && flak(*tower))
}

/// What has landed bursts, each in its own way.
pub fn lands(fx: &mut Effects, l: &Landed, at: Vec3, radius: f32) {
    match l.make.kind {
        Tower::Rockets => rockets::bursts(fx, l, at, radius),
        _ if l.mine => minelayer::bursts(fx, l, at, radius),
        _ => mortar::bursts(fx, l, at, radius),
    }
}

/// A shot in the air that has no model, and how much of its way it has flown.
pub fn flies(canvas: &mut Canvas, fx: &mut Effects, s: &Shot, flown: f32, dt: f32, going: bool) {
    if s.kind == ShotKind::Glob {
        toxin::flies(canvas, fx, s, flown, dt, going);
    }
}
