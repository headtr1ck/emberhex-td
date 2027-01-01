//! What each weapon makes of those it kills: the last beat of its shot, in its colours and its shapes.
//! How they fall after that, and what is left of them, is in `corpses.rs`.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::{Ending, Enemy, Harm, Tower};
use game3_sim::sim::Weapon;

use crate::board::Land;
use crate::canvas::{Canvas, Look};
use crate::corpses::{Bones, Corpse, ichor};
use crate::effects::*;
use crate::ragdoll::{Pillar, Solid};
use crate::shells::{Moulds, Part};
use crate::view::HIGH;

/// So long it stands there as ice before it breaks or falls.
pub const FROZEN: f32 = 0.28;
/// So many of those that something hard hits in the cold break.
pub const BREAKS: f32 = 0.6;
/// So long a boss takes to die.
pub const BOSS_DIES: f32 = 2.9;
/// When its limbs come off, one after the other and ever faster, and when all is still before the end.
pub const LOSES: [f32; 6] = [0.30, 0.74, 0.98, 1.18, 1.36, 1.74];
/// When the Titan goes down on its knees, and how long it takes to.
const KNEELS: (f32, f32) = (1.50, 0.20);
/// When the shots of the drones take something off.
pub const STINGS: [f32; 3] = [0.10, 0.19, 0.28];
/// And when the last volley comes, from all sides at once.
const VOLLEY: f32 = 0.42;
pub const SILENT: f32 = 2.25;
/// If so many are falling already, the next ones die in a simpler way.
pub const MANY: usize = if cfg!(target_os = "android") { 10 } else { 18 };
/// So many halves fly about at most.
pub const HALVES: usize = if cfg!(target_os = "android") { 6 } else { 12 };
/// Smaller ones than this aren't torn in two: nobody would see it.
pub const SMALL: f32 = 0.14;

/// How a creature ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    // ── what each harm does, if nothing better is known or too many die at once ──
    /// Shot: it is knocked over and lies there.
    Falls,
    /// Blown up, and thrown away from where that was.
    Thrown,
    /// Shot through with current. Small ones go up in light, of the others something black falls down.
    Shocked,
    /// Black, and ash when the next wave comes.
    Burnt,
    /// Runs into a puddle.
    Melts,
    /// Frozen through. It breaks to pieces.
    Shatters,
    /// The same, but it was hit by something hard: it breaks there, and large pieces fly on.
    Cracks,
    /// A boss.
    Huge,

    // ── and each weapon ──
    /// Pulse gun: a last burst shakes it and knocks it off its feet, and the holes glow.
    Punched,
    /// Ricochet: light goes in and comes out behind it, and for a blink it hangs there. Then it spins away.
    Spun,
    /// Railgun: run through it hangs there for a blink, then it is torn along the line of the shot.
    Pierced,
    /// Laser: cut through, and the halves slip apart. Nothing throws them.
    Cut,
    /// Mortar: thrown high, with dirt.
    Tossed,
    /// Earthshaker: the ground throws it up, and it comes down flat.
    Quaked,
    /// Bunker buster: driven into the ground head first, and there it sticks.
    Crushed,
    /// Rockets: blown apart, and the parts trail smoke.
    Blown,
    /// Headhunter: the rocket takes it along, and goes off then.
    Carried,
    /// Cataclysm: nothing is left but its shadow, burnt into the ground.
    Shadow,
    /// Mines: flipped onto its back.
    Flipped,
    /// Flak: with a torn wing it spirals down, away from the gun, and its wreck lies there and smokes.
    Downed,
    /// Drones: each shot takes a leg or a plate, and the last volley throws it onto its back.
    Stung,
    /// Fire: a few hasty steps, and a puff.
    Runs,
    /// Fire so hot that they run like metal.
    Slumps,
    /// The blue flame: it flakes away into embers, from the side where the nozzle is.
    Peels,
    /// Poison: it swells and bursts.
    Swells,
    /// The lance from the sky: it is lifted in the light, and little comes down again.
    Lifted,
}

impl End {
    /// `luck` is from 0 to 1. `lance` says that it was hit from the sky.
    pub fn of(enemy: Enemy, by: Option<Weapon>, harm: Harm, cold: bool, lance: bool, luck: f32) -> Self {
        if enemy.spec().boss {
            return End::Huge;
        }
        let Some(by) = by else {
            return match harm {
                Harm::Blast if lance => End::Lifted,
                Harm::Fire => End::Burnt,
                _ if cold && luck < 0.5 => End::Cracks,
                _ if cold => End::Shatters,
                Harm::Shot => End::Falls,
                Harm::Blast => End::Thrown,
                Harm::Energy => End::Shocked,
                Harm::Toxin => End::Melts,
            };
        };
        let (path, ending) = (by.path(), by.ending());
        match (ending, harm) {
            (Some(Ending::Cataclysm), Harm::Blast) => return End::Shadow,
            (Some(Ending::Headhunter), Harm::Blast) => return End::Carried,
            (Some(Ending::WhiteHeat), _) => return End::Slumps,
            (Some(Ending::BlueFlame), _) => return End::Peels,
            // (whoever dies of this one is the keg, or stood beside it)
            (Some(Ending::PowderKeg), Harm::Shot | Harm::Fire) => return End::Blown,
            (_, Harm::Fire) if enemy.spec().flies => return End::Burnt,
            (_, Harm::Fire) => return End::Runs,
            (_, Harm::Toxin) => return End::Swells,
            _ => {}
        }
        // what is frozen breaks when something hard hits it, but not always: or one would never see what it was
        if cold && !matches!(by.kind, Tower::Railgun | Tower::Laser | Tower::Tesla | Tower::Cryo) && luck < BREAKS {
            return if luck < 0.35 { End::Cracks } else { End::Shatters };
        }
        match by.kind {
            Tower::Pulse if harm == Harm::Blast => End::Thrown,
            Tower::Pulse if ending == Some(Ending::Ricochet) => End::Spun,
            Tower::Pulse => End::Punched,
            Tower::Railgun => End::Pierced,
            Tower::Laser => End::Cut,
            Tower::Tesla => End::Shocked,
            Tower::Mortar if ending == Some(Ending::Earthshaker) => End::Quaked,
            Tower::Mortar if ending == Some(Ending::BunkerBuster) => End::Crushed,
            Tower::Mortar => End::Tossed,
            Tower::Rockets => End::Blown,
            Tower::Minelayer if path == Some(2) => End::Shatters,
            Tower::Minelayer => End::Flipped,
            Tower::Flak if enemy.spec().flies => End::Downed,
            Tower::Flak => End::Punched,
            Tower::Dronepad if path == Some(2) => End::Tossed,
            Tower::Dronepad if path == Some(1) => End::Punched,
            Tower::Dronepad => End::Stung,
            Tower::Cryo => End::Shatters,
            Tower::Flamer => End::Runs,
            Tower::Toxin => End::Swells,
            Tower::Relay => End::Falls,
        }
    }

    /// The same, for when many die at once: over sooner, and with less to draw.
    pub fn plain(self) -> Self {
        match self {
            End::Punched | End::Stung | End::Spun | End::Downed => End::Falls,
            End::Tossed | End::Carried => End::Thrown,
            End::Runs => End::Burnt,
            End::Swells => End::Melts,
            other => other,
        }
    }

    /// How long something still holds it before it falls, in seconds.
    pub fn held(self) -> f32 {
        match self {
            End::Shocked => 0.5,
            End::Shatters => FROZEN,
            End::Cracks => 0.12,
            End::Huge => BOSS_DIES,
            End::Punched => 0.12,
            End::Pierced => 0.17,
            End::Cut => 0.20,
            End::Stung => VOLLEY + 0.06,
            End::Spun => 0.62,
            End::Quaked => 1.02,
            End::Crushed => 0.24,
            End::Peels => 0.20,
            End::Carried => 0.30,
            End::Shadow => 0.20,
            End::Downed => 1.15,
            End::Runs => 0.36,
            End::Slumps => 0.18,
            End::Swells => 0.50,
            End::Lifted => 0.50,
            End::Falls | End::Thrown | End::Burnt | End::Melts => 0.0,
            End::Tossed | End::Blown | End::Flipped => 0.0,
        }
    }

    /// How long those take to run flat that don't fall, and how high they are then.
    pub fn flat(self) -> Option<(f32, f32)> {
        match self {
            End::Melts => Some((0.9, 0.10)),
            End::Slumps => Some((1.3, 0.13)),
            End::Swells => Some((0.45, 0.10)),
            End::Shadow => Some((0.02, 0.015)),
            _ => None,
        }
    }

    /// It doesn't fall at all: it stays as it is when nothing holds it any more.
    pub fn stands(self) -> bool {
        matches!(self, End::Crushed | End::Peels)
    }

    /// Its limbs jerk while it is held.
    pub fn twitches(self) -> bool {
        matches!(self, End::Shocked | End::Stung | End::Quaked | End::Spun)
    }

    /// It goes on walking, or beating its wings, for as long as it is held: so much faster.
    pub fn walks(self) -> Option<f32> {
        match self {
            End::Runs => Some(4.2),
            End::Downed => Some(2.8),
            _ => None,
        }
    }

    /// It comes apart when it is let go.
    pub fn splits(self) -> bool {
        matches!(self, End::Pierced | End::Cut | End::Blown | End::Carried | End::Cracks | End::Huge)
    }

    /// All of it has one colour: it needs none of its own.
    pub fn bare(self) -> bool {
        matches!(
            self,
            End::Burnt | End::Shocked | End::Cracks | End::Shatters | End::Runs | End::Slumps | End::Peels | End::Shadow | End::Lifted
        )
    }
}

const MAGENTA: LinearRgba = LinearRgba::rgb(1.0, 0.22, 0.85);
const RUBY: LinearRgba = LinearRgba::rgb(1.0, 0.10, 0.05);
const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.74, 0.34);
const BRASS: LinearRgba = LinearRgba::rgb(1.0, 0.68, 0.20);
const MINT: LinearRgba = LinearRgba::rgb(0.30, 1.0, 0.66);
const AMBER: LinearRgba = LinearRgba::rgb(1.0, 0.50, 0.06);
const ACID: LinearRgba = LinearRgba::rgb(0.62, 1.0, 0.08);
const DIRT: LinearRgba = LinearRgba::new(0.085, 0.060, 0.042, 1.0);
const PUFF: LinearRgba = LinearRgba::new(0.30, 0.29, 0.32, 0.55);

/// The colour of a weapon, as it is in its shots.
pub fn tone(by: Option<Weapon>, id: u32) -> LinearRgba {
    let Some(by) = by else { return EMBER };
    match (by.kind, by.path(), by.ending()) {
        (Tower::Pulse, _, Some(Ending::WhiteHeat)) => rgb(1.0, 0.80, 0.50),
        (Tower::Pulse, Some(1), _) => FIRE,
        (Tower::Pulse, ..) => rgb(0.30, 0.95, 1.0),
        (Tower::Railgun, ..) => GOLD,
        // each beam of a prism has another colour
        (Tower::Laser, Some(0), _) => [RUBY, rgb(1.0, 0.75, 0.05), rgb(0.25, 1.0, 0.30), rgb(0.35, 0.30, 1.0)][id as usize % 4],
        (Tower::Laser, Some(1), _) => rgb(1.0, 0.62, 0.22),
        (Tower::Laser, ..) => RUBY,
        (Tower::Tesla, ..) => VIOLET,
        (Tower::Dronepad, ..) => MINT,
        (Tower::Flak, ..) => BRASS,
        (Tower::Minelayer, Some(2), _) | (Tower::Cryo, ..) => FROST,
        (Tower::Minelayer, ..) => AMBER,
        (Tower::Flamer, _, Some(Ending::BlueFlame)) => rgb(0.30, 0.32, 1.0),
        (Tower::Toxin, ..) => ACID,
        (Tower::Mortar | Tower::Rockets | Tower::Flamer | Tower::Relay, ..) => FIRE,
    }
}

/// A spot on a body that glows and goes out.
pub struct Hole {
    /// Seen from its model.
    pub at: Vec3,
    pub size: f32,
    pub colour: LinearRgba,
    pub age: f32,
    pub life: f32,
}

/// A star with four arms, as the pulse gun has at its muzzle.
fn cross(fx: &mut Effects, at: Vec3, size: f32, colour: LinearRgba, life: f32) {
    let turn = fx.chance() * PI;
    fx.bit(Bit { at, life, size: (size, size * 0.4), colour, look: Look::Star, turn, ..default() });
}

/// Clods that are thrown up, and rain down again.
fn dirt(fx: &mut Effects, ground: Vec3, n: u32, speed: f32, size: f32) {
    for i in 0..n {
        let way = fx.any();
        let (turn, spin, big) = (fx.chance() * TAU, fx.any().x * 14.0, size * fx.between(0.5, 1.2));
        let (up, life) = (speed * fx.between(0.55, 1.1), fx.between(0.8, 1.3));
        fx.bit(Bit {
            at: ground + way.with_y(0.0) * size * 1.4 + Vec3::Y * 0.05,
            speed: Vec3::new(way.x * 0.35 * speed, up, way.z * 0.35 * speed),
            fall: 9.0,
            life,
            size: (big, big * 0.8),
            colour: DIRT * if i % 3 == 0 { 0.5 } else { 1.0 },
            light: false,
            look: Look::Shard,
            turn,
            spin,
            drag: 0.3,
            ..default()
        });
    }
}

/// A ring of dust that rolls out over the ground.
fn dust(fx: &mut Effects, ground: Vec3, radius: f32, n: u32) {
    let first = fx.chance() * TAU;
    for i in 0..n {
        let a = first + i as f32 / n as f32 * TAU;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        fx.bit(Bit {
            at: ground + way * radius * 0.3 + Vec3::Y * 0.06,
            speed: way * radius * 2.6 + Vec3::Y * 0.2,
            life: 0.7,
            size: (radius * 0.18, radius * 0.42),
            colour: LinearRgba::new(0.15, 0.125, 0.11, 0.42),
            light: false,
            look: if i % 2 == 0 { Look::Smoke } else { Look::Smoke2 },
            turn: a,
            drag: 4.0,
            ..default()
        });
    }
}

/// Wet drops that fly, fall and stay.
fn drops(fx: &mut Effects, at: Vec3, n: u32, speed: f32, size: f32, colour: LinearRgba) {
    for _ in 0..n {
        let way = fx.any();
        let (life, big) = (fx.between(0.35, 0.6), size * fx.between(0.6, 1.2));
        fx.bit(Bit {
            at,
            speed: Vec3::new(way.x, 0.55 + 0.5 * way.y.abs(), way.z) * speed,
            fall: 9.0,
            life,
            size: (big, big * 0.5),
            colour,
            streak: 0.05,
            drag: 0.6,
            ..default()
        });
    }
}

/// A line on the ground that glows and cools down from white over its own colour.
fn scratch(fx: &mut Effects, a: Vec3, b: Vec3, wide: f32, colour: LinearRgba, life: f32) {
    let up = Vec3::Y * 0.03;
    fx.show(life, move |canvas, t| {
        let glow = heat(colour, t);
        canvas.strip(true, a.lerp(b, 0.5) + up, a + up, wide, glow, glow * 0.1);
        canvas.strip(true, a.lerp(b, 0.5) + up, b + up, wide, glow, glow * 0.1);
    });
}

/// What was white-hot cools: over its own colour to a dark amber, and then it is out.
fn heat(colour: LinearRgba, t: f32) -> LinearRgba {
    let hot = LinearRgba::rgb(1.0, 0.92, 0.78) * 3.4;
    let own = colour * 2.4;
    let dull = LinearRgba::rgb(0.55, 0.17, 0.03);
    let now = if t < 0.22 { hot.mix(&own, t / 0.22) } else { own.mix(&dull, ((t - 0.22) / 0.5).min(1.0)) };
    (now * ((1.0 - t) * 2.2).clamp(0.0, 1.0)).with_alpha(1.0)
}

/// What is seen at the moment of death, of those that die as only one weapon kills. `way` is where the blow
/// came from and how hard it was, `size` how large the creature is.
pub fn starts(fx: &mut Effects, end: End, by: Option<Weapon>, colour: LinearRgba, at: Vec3, way: Vec3, size: f32) {
    let ground = at.with_y(at.y.min(0.15) - 0.13);
    let ahead = way.normalize_or_zero();
    let ending = by.and_then(|b| b.ending());
    if matches!(end, End::Tossed | End::Quaked | End::Blown | End::Thrown | End::Crushed) {
        // what burns there burns round it, wherever the shot came down
        fx.flames(at, 1, 0.12 + size * 0.75, FIRE);
    }
    match end {
        End::Spun => {
            // a spike of light right through it: short where it goes in, long where it comes out
            let (far, wide) = (0.35 + size * 1.5, 0.07 + size * 0.16);
            fx.show(0.24, move |canvas, t| {
                let light = colour * (3.4 * (1.0 - t * t));
                canvas.ray(at, at + ahead * far * (0.4 + 0.6 * (t * 4.0).min(1.0)), wide * (1.0 - 0.6 * t), light);
                canvas.ray(at, at - ahead * far * 0.35, wide * 0.7 * (1.0 - t), light);
            });
            for _ in 0..6 {
                let speed = ahead * fx.between(2.5, 6.0) + fx.any() * 0.7 + Vec3::Y * 0.5;
                fx.bit(Bit {
                    at: at + ahead * size * 0.4,
                    speed,
                    fall: 4.0,
                    life: 0.32,
                    size: (0.06, 0.02),
                    colour: colour * 3.2,
                    streak: 0.05,
                    ..default()
                });
            }
        }
        End::Pierced => {
            // the lance is still in it
            let (far, wide) = (0.7 + size * 1.6, 0.05 + size * 0.10);
            fx.show(0.20, move |canvas, t| {
                let light = colour * (3.6 * (1.0 - t));
                canvas.ray(at, at + ahead * far, wide, light);
                canvas.ray(at, at - ahead * far * 0.7, wide * 0.8, light);
            });
            cross(fx, at, size * 1.5, colour * 2.2, 0.17);
        }
        End::Tossed => {
            let strong = if ending == Some(Ending::Carpet) || by.is_some_and(|b| b.path() == Some(1)) { 0.7 } else { 1.0 };
            dirt(fx, ground, 9 + (size * 10.0) as u32, 5.2 * strong, 0.07 + size * 0.10);
            fx.mark(Look::Soot, ground, size * 1.2, LinearRgba::new(0.012, 0.009, 0.008, 0.8), 6.0);
        }
        End::Crushed => {
            dirt(fx, ground, 10, 4.4, 0.09 + size * 0.06);
            dust(fx, ground, size * 1.5, 7);
            // the ground cracks
            let first = fx.chance() * TAU;
            for i in 0..6 {
                let a = first + (i as f32 + 0.6 * fx.chance()) * TAU / 6.0;
                let to = ground + Vec3::new(a.cos(), 0.0, a.sin()) * size * fx.between(1.2, 2.1);
                scratch(fx, ground, ground.lerp(to, 2.0), 0.05, GOLD, 0.8);
            }
        }
        End::Blown => {
            let turn = fx.chance() * TAU;
            let (big, hot) = (size * 1.9, rgb(1.0, 0.45, 0.14));
            fx.bit(Bit { at, life: 0.13, size: (big, big * 0.5), colour: hot * 2.6, look: Look::Star, turn, ..default() });
            fx.wave(ground, 0.1, size * 2.6, FIRE * 1.8, 0.22);
            fx.shards(at, 4 + (size * 10.0) as u32, 3.0, 0.07 + size * 0.10, LinearRgba::new(0.17, 0.15, 0.18, 1.0));
            // pieces that draw white smoke after them
            for i in 0..3 + (size * 5.0) as u32 {
                let a = i as f32 * 2.4 + turn;
                let to = Vec3::new(a.cos(), fx.between(0.9, 1.7), a.sin()) * fx.between(1.3, 2.3);
                trail(fx, at, to + way * 0.3, 0.05 + size * 0.05);
            }
            fx.mark(Look::Soot, ground, size * 1.3, LinearRgba::new(0.006, 0.005, 0.007, 0.85), 7.0);
        }
        End::Carried => {
            cross(fx, at, size * 1.6, rgb(1.0, 0.22, 0.10) * 2.6, 0.12);
        }
        End::Shadow => {
            // pale ash round where it stood, over the soot of the blast, which comes first
            fx.after(0.05, move |fx| {
                fx.mark(Look::Splash, ground, size * 2.6, LinearRgba::new(0.23, 0.18, 0.15, 0.85), 10.0);
                fx.mark(Look::Soft, ground, size * 2.2, LinearRgba::new(0.26, 0.20, 0.17, 0.9), 10.0);
            });
            fx.flash(ground, size * 3.0, rgb(1.0, 0.80, 0.55) * 1.4, 0.4);
        }
        End::Flipped => {
            // it comes from below: a ring, and a spike of light under it
            fx.wave(ground, size * 0.4, size * 2.2, AMBER * 2.6, 0.28);
            fx.show(0.20, move |canvas, t| {
                canvas.ray(ground, ground + Vec3::Y * (0.5 + size) * 1.5, size * 1.5 * (1.0 - t), colour * (2.6 * (1.0 - t)))
            });
            dirt(fx, ground, 6 + (size * 7.0) as u32, 3.6, 0.05 + size * 0.09);
            fx.mark(Look::Soot, ground, size * 1.1, LinearRgba::new(0.008, 0.007, 0.007, 0.8), 6.0);
        }
        End::Downed => {
            cross(fx, at, size * 1.7, BRASS * 2.4, 0.13);
            // shreds of its wing, and glitter
            fx.shards(at, 5 + (size * 8.0) as u32, 2.6, 0.09 + size * 0.10, LinearRgba::new(0.30, 0.24, 0.28, 1.0));
            fx.flames(at, 1, size * 0.7, FIRE);
            glitter(fx, at, 5, size);
        }
        End::Runs => {
            fx.flames(at, 1 + (size * 3.0) as u32, size * 0.6, FIRE);
        }
        End::Peels => {
            fx.flash(ground, size * 2.2, colour * 0.9, 0.9);
        }
        End::Slumps => {
            fx.flash(ground, size * 2.4, colour * 1.2, 1.2);
            fx.bit(Bit { at, life: 0.22, size: (size * 1.5, size * 0.6), colour: rgb(1.0, 0.86, 0.6) * 1.8, ..default() });
        }
        End::Swells => {
            fx.flash(ground, size * 1.9, ACID * 0.4, 0.6);
        }
        End::Lifted => {
            fx.show(0.62, move |canvas, t| {
                let light = CYAN * (2.2 * (1.0 - t));
                canvas.line(true, ground, ground + Vec3::Y * 2.4, size * (1.5 - t), light, light * 0.05);
            });
        }
        // (the others begin when they are hit for the first time)
        _ => {}
    }
}

/// A piece too small to have a model flies there, with fire at its head and white smoke behind it.
fn trail(fx: &mut Effects, from: Vec3, speed: Vec3, size: f32) {
    let where_ = move |t: f32| (from + speed * t - Vec3::Y * 4.0 * t * t).max(Vec3::new(f32::MIN, 0.03, f32::MIN));
    const LIFE: f32 = 0.75;
    fx.show(LIFE, move |canvas, part| {
        const N: usize = 6;
        let (now, tail) = (part * LIFE, 0.34);
        let out = ((1.0 - part) * 2.0).min(1.0);
        for i in 0..N {
            let t = |i: usize| (now - tail * i as f32 / N as f32).max(0.0);
            let old = i as f32 / N as f32;
            let grey = |old: f32| LinearRgba::new(0.42, 0.40, 0.42, 0.5 * (1.0 - old) * out);
            canvas.line(false, where_(t(i)), where_(t(i + 1)), size * (1.0 + 2.2 * old), grey(old), grey(old + 1.0 / N as f32));
        }
        canvas.spot(true, where_(now), size * 1.6, FIRE * (1.8 * (1.0 - part)));
        canvas.spot(false, where_(now), size * 0.7, LinearRgba::new(0.05, 0.03, 0.03, out));
    });
}

/// Brass that falls and blinks.
fn glitter(fx: &mut Effects, at: Vec3, n: u32, size: f32) {
    for _ in 0..n {
        let way = fx.any();
        let (life, turn) = (fx.between(0.5, 0.9), fx.chance() * PI);
        fx.bit(Bit {
            at: at + way * size * 0.5,
            speed: way * 1.6 + Vec3::Y * 0.5,
            fall: 2.6,
            life,
            size: (0.055, 0.02),
            colour: BRASS * 3.0,
            look: Look::Star,
            turn,
            spin: 9.0,
            drag: 2.0,
            ..default()
        });
    }
}

/// What a corpse goes through while something still holds it.
pub fn held(fx: &mut Effects, c: &mut Corpse, place: &mut Transform, land: &Land, step: f32, now: f32) {
    let whole = c.end.held();
    let t = c.age / whole;
    // whether this moment is in this step
    let (was, is) = (c.age - step, c.age);
    let at = |time: f32| was <= time && time < is;
    let middle = c.middle(place);
    let ahead = c.blow.normalize_or_zero();
    match c.end {
        End::Shocked => {
            // it jerks, bent like a bow, and hangs a little above the ground
            let beat = (now * 23.0).floor();
            let any = |n: f32| ((beat * 12.9898 + n * 78.233).sin() * 43758.547).fract();
            let lean = Vec3::new(any(1.0), any(2.0), any(3.0)) * 0.30;
            let up = 0.20 * (t * 3.0).min(1.0);
            place.translation = c.from.translation + Vec3::new(any(4.0), 0.0, any(5.0)) * 0.05 + Vec3::Y * up;
            place.rotation = Quat::from_scaled_axis(lean) * c.from.rotation;
            if let Some(body) = &mut c.body {
                body.put(place.translation, place.rotation);
                body.jerk(|| fx.any() * 90.0 * step);
            }
            if fx.chance() < 22.0 * step {
                // sparks jump off it, onto the ground round it
                let a = fx.chance() * TAU;
                let far = c.size * fx.between(0.8, 1.7);
                let to = (middle + Vec3::new(a.cos(), 0.0, a.sin()) * far).with_y(land.height(middle.xz()) + 0.04);
                let colour = if fx.chance() < 0.4 { MAGENTA } else { VIOLET };
                let from = middle + fx.any() * c.size * 0.4;
                fx.bolt(from, to, 0.035, colour * 3.2, 0.10);
                fx.bit(Bit { at: to, life: 0.12, size: (0.10, 0.03), colour: colour * 2.6, look: Look::Star, ..default() });
            }
        }
        End::Huge => {
            // it shakes and leans to where it has lost something, and then all is still for a moment
            let calm = ((SILENT - c.age) * 5.0).clamp(0.0, 1.0);
            let shake = (now * 60.0).sin() * 0.022 * (1.0 + t) * calm;
            c.lean *= 1.0 - (1.6 * step).min(1.0);
            place.translation = c.from.translation + Vec3::new(shake, 0.0, -shake) + c.lean.with_y(0.0) * 0.26;
            place.translation.y -= 0.10 * c.lean.length().min(1.0);
            place.rotation = Quat::from_scaled_axis(Vec3::Y.cross(c.lean) * 0.40) * c.from.rotation;
            if c.kind == Enemy::Titan {
                kneels(fx, c, place, middle, was, step);
            }
            place.scale = c.from.scale * (1.0 - 0.05 * (1.0 - calm));
            if calm > 0.0 && fx.chance() < (5.0 + 16.0 * t) * step {
                // light breaks out of it, the last of it in the colour of what killed it
                let to = fx.any() * Vec3::new(1.3, 0.8, 1.3) + Vec3::Y * 0.5;
                let colour = if fx.chance() < t { c.tone } else { ichor(c.kind) };
                fx.ray(middle, middle + to, 0.10 + 0.14 * t, colour * 1.4, 0.2);
            }
            if at(SILENT) && c.kind != Enemy::Titan {
                // it draws in all light
                let (foot, colour, time) = (middle.with_y(0.06), ichor(c.kind), BOSS_DIES - SILENT);
                fx.show(time, move |canvas, t| {
                    canvas.ring(true, foot, 1.7 * (1.0 - t * t) + 0.1, 0.05 + 0.10 * t, colour * (1.5 * t));
                    canvas.spot(true, middle, 0.25 + 0.35 * t * t, colour * (1.6 * t * t));
                });
            }
        }
        End::Punched => {
            // two, three hits one after the other, each of which pushes it back a little
            let heavy = c.heavy();
            let hits: &[f32] = if heavy { &[0.0] } else { &[0.0, 0.045, 0.09] };
            for (n, when) in hits.iter().enumerate() {
                if at(*when) {
                    let hole = c.hole(fx, if heavy { 0.16 } else { 0.10 }, 0.75);
                    let spot = place.transform_point(hole);
                    cross(fx, spot, 0.10 + c.size * if heavy { 0.9 } else { 0.55 }, c.tone * 2.6, 0.09);
                    // what goes through comes out behind it
                    for _ in 0..2 {
                        let speed = ahead * fx.between(2.5, 4.5) + fx.any() * 0.9 + Vec3::Y * 0.6;
                        fx.bit(Bit {
                            at: spot,
                            speed,
                            fall: 5.0,
                            life: 0.26,
                            size: (0.05, 0.02),
                            colour: c.tone * 3.4,
                            streak: 0.05,
                            ..default()
                        });
                    }
                    place.translation += (ahead * 0.045 + fx.any() * 0.012).with_y(0.012);
                    let side = if n % 2 == 0 { 0.13 } else { -0.13 };
                    place.rotation = Quat::from_rotation_y(side) * Quat::from_scaled_axis(Vec3::Y.cross(ahead) * 0.10) * place.rotation;
                }
            }
        }
        End::Stung => {
            // small darts in pairs, each time from another side, and each time it jumps
            for (n, when) in std::iter::once(0.0).chain(STINGS).enumerate() {
                if at(when) {
                    let side = dart(fx, c, place, middle, c.luck * TAU + n as f32 * 2.5);
                    c.lean = -side;
                    if let Some(body) = &mut c.body {
                        body.jerk(|| Vec3::Y * 2.5 + fx.any() * 3.0);
                    }
                }
            }
            if at(VOLLEY) {
                // and then all at once
                for n in 0..3 {
                    dart(fx, c, place, middle, c.luck * TAU + 1.2 + n as f32 * TAU / 3.0);
                }
                fx.bit(Bit { at: middle, life: 0.16, size: (0.3 + c.size * 1.3, 0.1), colour: MINT * 2.2, look: Look::Star, ..default() });
                fx.flash(middle.with_y(0.05), 0.6 + c.size * 2.0, MINT * 1.2, 0.25);
                fx.sparks(middle, 9, 3.0, MINT);
                fx.shards(middle, 4 + (c.size * 8.0) as u32, 2.4, 0.07 + c.size * 0.12, LinearRgba::new(0.22, 0.20, 0.24, 1.0));
            }
            // it is thrown to the other side and comes back, ever less on its feet
            c.lean *= 1.0 - (9.0 * step).min(1.0);
            place.translation = c.from.translation + c.lean * 0.10 + Vec3::Y * 0.14 * c.lean.length();
            place.rotation = Quat::from_scaled_axis(Vec3::Y.cross(c.lean) * 0.62) * c.from.rotation;
            if let Some(body) = &mut c.body {
                body.put(place.translation, place.rotation);
            }
        }
        End::Spun => {
            // it hangs there for a blink, and then it goes along the line of the shot, as flat as the disc
            let go = ((c.age - 0.14) / (whole - 0.14)).clamp(0.0, 1.0);
            let on = 1.0 - (1.0 - go) * (1.0 - go);
            let to = c.from.translation + ahead * 0.40 * on;
            if free(land, place.translation, to) {
                (place.translation.x, place.translation.z) = (to.x, to.z);
            }
            place.translation.y = c.from.translation.y + 0.05 * (c.age * 20.0).min(1.0) + 0.26 * (go * PI).sin();
            let round = Quat::from_rotation_y(on * 2.5 * TAU * if c.luck < 0.5 { 1.0 } else { -1.0 });
            turn_about(place, c.heart, round * c.from.rotation);
            if let Some(body) = &mut c.body {
                body.put(place.translation, place.rotation);
                // its legs fly outwards
                let (at, out) = (body.at, 30.0 * step * (1.0 - go));
                body.limbs.iter_mut().for_each(|l| l.pull((l.ends().1 - at).with_y(0.03).normalize_or_zero() * out));
            }
            // the hole is seen, and what runs out of it is flung off all round
            if at(0.0) {
                let out = Vec3::new(0.0, c.reach.y * 0.5, c.reach.z * 0.45);
                c.holes.push(Hole { at: c.heart + out, size: 0.10 + c.size * 0.22, colour: c.tone, age: 0.0, life: 1.2 });
            }
            if go > 0.0 && go < 0.85 && fx.chance() < 45.0 * step {
                let Some(from) = c.holes.first().map(|h| place.transform_point(h.at)) else { return };
                let out = (from - c.middle(place)).with_y(0.0).normalize_or(ahead);
                let round = Vec3::Y.cross(out) * if c.luck < 0.5 { 1.0 } else { -1.0 };
                fx.bit(Bit {
                    at: from,
                    speed: (round * 1.8 + out * 0.8) * (1.2 - go) + Vec3::Y * 0.6,
                    fall: 5.0,
                    life: 0.30,
                    size: (0.055, 0.02),
                    colour: c.tone * 2.8,
                    streak: 0.05,
                    ..default()
                });
            }
        }
        End::Quaked => {
            // high up at first, with all its legs in the air, and then once more as on a drum
            let hops = [(0.0, 0.76, 1.30), (0.76, 0.26, 0.16)];
            for (from, long, high) in hops {
                let k = (c.age - from) / long;
                if (0.0..1.0).contains(&k) {
                    place.translation = c.from.translation + Vec3::Y * high * 4.0 * k * (1.0 - k);
                    let rock = if c.luck < 0.5 { -1.0 } else { 1.0 } * high.min(0.8) * (k * PI).sin();
                    place.rotation = Quat::from_rotation_y(rock * 0.8) * c.from.rotation * Quat::from_rotation_z(rock);
                }
                if at(from + long) {
                    let foot = middle.with_y(land.height(middle.xz()));
                    dust(fx, foot, c.size * (1.0 + high), if high > 0.5 { 6 } else { 3 });
                }
            }
            if let Some(body) = &mut c.body {
                body.put(place.translation, place.rotation);
                body.jerk(|| Vec3::Y * 9.0 * step);
            }
        }
        End::Crushed => {
            // head down it goes into the ground like a nail, up to its middle
            let go = (t * 1.4).min(1.0).powi(2);
            let ground = land.height(c.from.translation.xz());
            let down = Quat::from_rotation_x(-1.25 * go) * Quat::from_rotation_z((c.luck - 0.5) * 0.7 * go);
            let long = c.reach.z * c.from.scale.x;
            let from = c.from.translation + c.from.rotation * (c.heart * c.from.scale);
            let mid = from.with_y(from.y.lerp(ground + long * 0.28, go) + 0.25 * (t * PI).sin());
            place.rotation = c.from.rotation * down;
            place.translation = mid - place.rotation * (c.heart * place.scale);
            if at(whole * 0.72) {
                dirt(fx, mid.with_y(ground), 8, 3.0, 0.06 + c.size * 0.06);
                dust(fx, mid.with_y(ground), c.size * 1.3, 6);
            }
        }
        End::Peels => {
            place.translation = c.from.translation + fx.any().with_y(0.0) * 0.010 + ahead * 0.03 * t;
        }
        End::Cracks => {
            // the crack runs through it from where it was hit
            if at(0.0) {
                c.holes.push(Hole { at: c.heart, size: 0.10 + c.size * 0.2, colour: FROST, age: 0.0, life: 0.2 });
                cross(fx, middle, c.size * 1.2, FROST * 2.0, 0.12);
            }
            place.translation = c.from.translation + (ahead * 0.04 + fx.any() * 0.012).with_y(0.0) * t;
        }
        End::Pierced => {
            // time stands still: it is lifted onto its toes, stretched along the line
            place.translation = c.from.translation + (ahead * 0.10 + Vec3::Y * 0.07) * (t * 2.5).min(1.0);
            if at(0.0) {
                c.holes.push(Hole { at: c.heart, size: 0.05 + c.size * 0.12, colour: c.tone, age: 0.0, life: 0.9 });
                for n in [0.0, 0.5] {
                    let way = ahead * (0.25 + 0.5 * n) * (0.6 + c.size);
                    ring(fx, middle, way, ahead, c.size * (0.55 - 0.2 * n), c.tone, 0.28);
                }
            }
        }
        End::Cut => {
            // it doesn't move at all: the line burns through it (`shine` draws that)
            if at(0.0) {
                let (side, w) = (c.beam(), c.reach.x * place.scale.x * 1.6 + 0.12);
                let foot = middle.with_y(land.height(middle.xz()));
                scratch(fx, foot - side * w, foot + side * w, 0.055, c.tone, 1.7);
            }
            if fx.chance() < 60.0 * step {
                let along = c.beam() * (t * 2.0 - 1.0) * c.reach.x * place.scale.x;
                drops(fx, middle + along + Vec3::Y * c.reach.y * 0.5, 1, 1.3, 0.05, rgb(1.0, 0.62, 0.30) * 3.0);
            }
        }
        End::Carried => {
            // on the tip of the rocket it goes up and away
            let go = t * t * (1.6 - 0.6 * t);
            let to = ahead * 0.55 + Vec3::Y * 0.80;
            place.translation = c.from.translation + to * go;
            let over = Quat::from_scaled_axis(Vec3::Y.cross(ahead) * 0.9 * go);
            turn_about(place, c.heart, over * c.from.rotation);
            let tail = c.middle(place) - (ahead + Vec3::Y * 0.4).normalize() * c.size * 0.6;
            let red = rgb(1.0, 0.14, 0.05);
            for n in 0..2 {
                let at = tail - to * step / whole * (n as f32 * 0.5);
                fx.bit(Bit {
                    at,
                    speed: -to * 0.8,
                    life: 0.20,
                    size: (0.13 + c.size * 0.18, 0.04),
                    colour: red * 2.6,
                    look: Look::Fire,
                    ..default()
                });
            }
            if fx.chance() < 45.0 * step {
                fx.smoke(tail, 1, 0.22 + c.size * 0.3, LinearRgba::new(0.40, 0.36, 0.37, 0.4));
            }
        }
        End::Downed => {
            // round and round, faster and lower, on the side where the wing is gone
            if at(0.0) {
                c.tears = true;
            }
            // (away from the gun, which it would else fall behind)
            let from = c.from.translation + c.from.rotation * (c.heart * c.from.scale);
            let wide = 0.36 * (t * 3.0).min(1.0) * (1.0 - 0.3 * t);
            let turned = TAU * (0.8 * t + 1.5 * t * t);
            let a = c.luck * TAU + turned;
            let on = from + (ahead * 0.62 + c.own * 0.2) * t + Vec3::new(a.cos(), 0.0, a.sin()) * wide;
            let ground = land.height(on.xz()) + 0.10;
            let mid = on.with_y(from.y + (ground - from.y) * t.powf(1.6));
            let bank = Quat::from_rotation_z(0.75 * (t * 3.0).min(1.0));
            place.rotation = Quat::from_rotation_y(-turned) * c.from.rotation * bank;
            place.translation = mid - place.rotation * (c.heart * place.scale);
            // what it draws after it stays in the air for as long as a turn takes: that is how the spiral is seen
            for _ in 0..(fx.chance() + 60.0 * step) as u32 {
                let (turn, big) = (fx.chance() * TAU, 0.10 + c.size * 0.22);
                let puff = LinearRgba::new(0.34, 0.32, 0.36, 0.55);
                fx.bit(Bit {
                    at: mid,
                    life: 0.60,
                    size: (big, big * 1.7),
                    colour: puff,
                    light: false,
                    look: Look::Smoke,
                    turn,
                    ..default()
                });
                fx.bit(Bit {
                    at: mid,
                    life: 0.34,
                    size: (0.08 + c.size * 0.24, 0.03),
                    colour: BRASS * 1.7,
                    to: Some(FIRE * 0.7),
                    look: Look::Fire,
                    turn,
                    ..default()
                });
            }
            if fx.chance() < 10.0 * step {
                glitter(fx, mid, 1, c.size * 0.5);
            }
        }
        End::Runs => {
            // a few hasty steps, as if the ground were hot, and a small puff at each
            let speed = c.own.length().clamp(0.35, 0.8) * 1.6;
            let turn = (c.age * 17.0 + c.luck * TAU).sin() * 0.65;
            let way = Quat::from_rotation_y(turn) * (c.from.rotation * Vec3::NEG_Z);
            let to = place.translation + way * speed * step;
            if free(land, place.translation, to) {
                (place.translation.x, place.translation.z) = (to.x, to.z);
            }
            let hop = (c.age / 0.12).fract();
            place.translation.y = c.from.translation.y + 0.36 * hop * (1.0 - hop);
            let rock = Quat::from_rotation_z((c.age / 0.12 * PI).sin() * 0.28);
            place.rotation = place.rotation.slerp(Quat::from_rotation_y(turn) * c.from.rotation * rock, (step * 20.0).min(1.0));
            for when in [0.12, 0.24] {
                if at(when) {
                    fx.smoke(middle.with_y(0.03), 1, 0.12 + c.size * 0.35, PUFF);
                }
            }
        }
        End::Slumps => {
            place.translation = c.from.translation + fx.any().with_y(0.0) * 0.012;
        }
        End::Swells => {
            // tighter and tighter, and it wobbles
            let grown = t * t * (3.0 - 2.0 * t);
            let wave = (c.age * 34.0).sin() * 0.07 * t;
            place.scale = c.from.scale * (1.0 + 0.55 * grown) * Vec3::new(1.0 + wave, 1.15 - wave, 1.0 + wave);
            // (it swells round its middle, not from its feet)
            let up = if c.kind.spec().flies { HIGH * (1.0 - place.scale.y / c.from.scale.y) } else { 0.0 };
            place.translation = c.from.translation + Vec3::Y * up * c.from.scale.y;
            if fx.chance() < 26.0 * step {
                // bubbles on its skin
                let off = fx.any() * c.reach * place.scale * 0.6;
                let (at, big) = (middle + off.with_y(off.y.abs()), fx.between(0.05, 0.10));
                fx.bit(Bit { at, speed: Vec3::Y * 0.35, life: 0.24, size: (0.02, big), colour: ACID * 0.9, ..default() });
            }
        }
        End::Lifted => {
            place.translation = c.from.translation + Vec3::Y * 0.75 * t * t;
            place.rotation = Quat::from_rotation_y(t * t * 2.2) * c.from.rotation;
            if fx.chance() < 60.0 * step {
                let off = fx.any() * c.reach * place.scale;
                fx.bit(Bit {
                    at: middle + off,
                    speed: Vec3::Y * 2.6,
                    life: 0.4,
                    size: (0.06, 0.0),
                    colour: CYAN * 2.4,
                    streak: 0.06,
                    drag: 0.2,
                    ..default()
                });
            }
        }
        _ => {}
    }
}

/// Whether nothing is in the way of who goes from here to there: no step in the ground and no tower.
fn free(land: &Land, from: Vec3, to: Vec3) -> bool {
    let blocked = |p: &Pillar| p.at.distance(to.xz()) < p.radius + 0.10 && to.y < p.top;
    (land.height(to.xz()) - land.height(from.xz())).abs() < 0.05 && !land.pillars().iter().any(blocked)
}

/// A drone hits it from this side: two darts, and a spark where they go in. Says which way that side is.
fn dart(fx: &mut Effects, c: &mut Corpse, place: &Transform, middle: Vec3, a: f32) -> Vec3 {
    let side = Vec3::new(a.cos(), 0.0, a.sin());
    let spot = middle + (place.rotation * ((place.rotation.inverse() * side) * c.reach * 0.7)) * c.from.scale.x;
    let hole = place.rotation.inverse() * (spot + Vec3::Y * c.reach.y * 0.4 - place.translation) / place.scale;
    c.holes.push(Hole { at: hole, size: 0.10 * (0.6 + c.size), colour: MINT, age: 0.0, life: 1.0 });
    let from = spot + side * 0.55 + Vec3::Y * 0.4;
    let off = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.05;
    for off in [off, -off] {
        fx.show(0.12, move |canvas, t| {
            let tip = (from + off).lerp(spot + off * 0.4, (t * 1.6).min(1.0));
            let light = MINT * (3.6 * (1.0 - t * t));
            canvas.line(true, tip + (from - spot) * 0.45 * (1.0 - t), tip, 0.055, light * 0.1, light);
        });
    }
    cross(fx, spot, 0.22 + c.size * 0.3, MINT * 2.4, 0.10);
    fx.sparks(spot, 2, 1.1, MINT);
    side
}

/// The Titan goes down on its knees with a thud, and then its back begins to glow.
fn kneels(fx: &mut Effects, c: &Corpse, place: &mut Transform, middle: Vec3, was: f32, step: f32) {
    let down = ((c.age - KNEELS.0) / KNEELS.1).clamp(0.0, 1.0);
    place.translation.y -= 0.36 * c.from.scale.y * down * down;
    place.rotation *= Quat::from_rotation_x(-0.20 * down * down);
    let lands = KNEELS.0 + KNEELS.1;
    let ground = middle.with_y(0.02);
    if was < lands && c.age >= lands {
        dust(fx, ground, 1.5, 12);
        dirt(fx, ground, 10, 3.0, 0.14);
        fx.shake = fx.shake.max(0.7);
    }
    if c.age > lands {
        // brighter and brighter, and sparks rise from it
        let t = (c.age - lands) / (BOSS_DIES - lands);
        let (back, colour) = (middle + Vec3::Y * 0.25, ichor(c.kind));
        fx.bit(Bit { at: back, life: 0.09, size: (0.25 + 0.75 * t * t, 0.2), colour: colour * (0.35 + 0.9 * t * t), ..default() });
        if fx.chance() < (10.0 + 50.0 * t) * step {
            let (off, up) = (fx.any() * Vec3::new(0.35, 0.0, 0.35), fx.between(1.0, 3.5) * (0.5 + t));
            fx.bit(Bit {
                at: back + off,
                speed: Vec3::Y * up,
                life: 0.5,
                size: (0.07, 0.0),
                colour: EMBER * 3.0,
                streak: 0.05,
                ..default()
            });
        }
    }
}

/// A limb comes off at `at`: a crack, light out of the joint, and plates that spring off with it.
pub fn comes_off(fx: &mut Effects, c: &mut Corpse, at: Vec3, middle: Vec3) {
    let out = (at - middle).with_y(0.0).normalize_or(Vec3::X);
    if c.end != End::Huge {
        fx.shards(at, 2, 1.8, 0.05 + c.size * 0.10, LinearRgba::new(0.22, 0.20, 0.24, 1.0));
        fx.smoke(at, 1, 0.08 + c.size * 0.25, PUFF);
        return;
    }
    let colour = ichor(c.kind);
    cross(fx, at, 0.75, colour * 2.6, 0.15);
    fx.sparks(at, 9, 2.6, colour);
    fx.shards(at, 6, 2.6, 0.16, LinearRgba::new(0.20, 0.18, 0.22, 1.0));
    // a puff that is pushed out with it, and one that stays
    for n in 0..5 {
        let (turn, way) = (fx.chance() * TAU, out * (0.5 + 0.5 * n as f32) + fx.any() * 0.5 + Vec3::Y * 0.4);
        let colour = LinearRgba::new(0.42, 0.39, 0.44, 0.70);
        let look = if n % 2 == 0 { Look::Smoke } else { Look::Smoke2 };
        fx.bit(Bit { at, speed: way, life: 0.65, size: (0.16, 0.52), colour, light: false, look, turn, drag: 2.0, ..default() });
    }
    fx.shake = fx.shake.max(0.42);
    for _ in 0..4 {
        let speed = out * fx.between(1.0, 2.6) + Vec3::Y * fx.between(1.0, 2.4) + fx.any() * 0.5;
        fx.bit(Bit { at, speed, fall: 7.0, life: 0.55, size: (0.09, 0.03), colour: EMBER * 2.6, streak: 0.05, ..default() });
    }
    c.lean = (c.lean + out * 1.2).clamp_length_max(1.5);
}

/// A ring round the line of a shot, at `off` from its middle, that widens.
fn ring(fx: &mut Effects, middle: Vec3, off: Vec3, ahead: Vec3, size: f32, colour: LinearRgba, life: f32) {
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = side.cross(ahead).normalize_or(Vec3::Y);
    fx.show(life, move |canvas, t| {
        let r = size * (0.45 + 0.75 * t);
        let light = colour * (2.0 * (1.0 - t) * (1.0 - t));
        let p = |i: u32| {
            let a = i as f32 / 12.0 * TAU;
            middle + off * (1.0 + t) + (side * a.cos() + up * a.sin()) * r
        };
        (0..12).for_each(|i| canvas.line(true, p(i), p(i + 1), 0.045, light, light));
    });
}

/// Turns something round its middle instead of where it stands.
fn turn_about(place: &mut Transform, heart: Vec3, to: Quat) {
    let middle = place.translation + place.rotation * (heart * place.scale);
    place.rotation = to;
    place.translation = middle - to * (heart * place.scale);
}

/// The moment it falls. Says whether there is anything left to fall.
pub fn let_go(fx: &mut Effects, c: &mut Corpse, place: &mut Transform) -> bool {
    let middle = c.middle(place);
    let ground = middle.with_y(0.02);
    match c.end {
        End::Shocked => {
            fx.bit(Bit { at: middle, life: 0.16, size: (c.size * 1.6, 0.1), colour: VIOLET * 2.6, look: Look::Star, ..default() });
            fx.sparks(middle, 9, 2.0, VIOLET);
            fx.smoke(middle, 2, c.size * 0.8, LinearRgba::new(0.03, 0.027, 0.035, 0.6));
            // of the smallest nothing is left
            c.size > SMALL
        }
        End::Shatters => {
            shatter(fx, c.size, middle, c.blow);
            false
        }
        End::Cracks if c.whole => {
            shatter(fx, c.size, middle, c.blow);
            false
        }
        End::Cracks => {
            // splinters out of the crack, most of them the way the shot goes
            let (ahead, ice) = (c.blow.normalize_or(Vec3::X), LinearRgba::new(0.42, 0.75, 0.95, 0.95));
            fx.shards(middle, 3 + (c.size * 7.0) as u32, 1.4, 0.05 + c.size * 0.10, ice);
            fx.shards(middle + ahead * 0.2, 3 + (c.size * 6.0) as u32, 1.8, 0.07 + c.size * 0.14, ice);
            fx.bit(Bit { at: middle, life: 0.16, size: (c.size * 1.6, c.size * 0.6), colour: FROST * 1.8, look: Look::Star, ..default() });
            fx.smoke(middle, 1, c.size * 0.8, LinearRgba::new(0.55, 0.75, 0.9, 0.3));
            true
        }
        End::Runs => {
            // puff
            fx.smoke(middle, 3, 0.16 + c.size * 0.55, PUFF);
            dust(fx, ground, c.size * 1.1, 5);
            true
        }
        End::Huge => {
            place.scale = c.from.scale;
            true
        }
        End::Pierced => {
            let ahead = c.blow.normalize_or_zero();
            // all that comes out of it flies along the line
            for _ in 0..7 + (c.size * 10.0) as u32 {
                let speed = ahead * fx.between(3.0, 8.0) + fx.any() * 0.8 + Vec3::Y * 0.5;
                fx.bit(Bit {
                    at: middle,
                    speed,
                    fall: 3.5,
                    life: 0.35,
                    size: (0.06, 0.02),
                    colour: c.tone * 3.2,
                    streak: 0.06,
                    drag: 1.0,
                    ..default()
                });
            }
            fx.shards(middle + ahead * 0.15, 3 + (c.size * 9.0) as u32, 2.2, 0.07 + c.size * 0.12, LinearRgba::new(0.13, 0.075, 0.09, 1.0));
            true
        }
        End::Cut => {
            drops(fx, middle, 4, 1.4, 0.05, rgb(1.0, 0.5, 0.2) * 2.6);
            fx.smoke(middle, 1, c.size * 0.5, LinearRgba::new(0.10, 0.09, 0.10, 0.35));
            true
        }
        End::Carried => {
            // and there it goes off
            starts(fx, End::Blown, c.by, c.tone, middle, c.blow, c.size * 1.15);
            fx.wave(ground, 0.2, c.size * 3.2, rgb(1.0, 0.16, 0.06) * 2.0, 0.3);
            true
        }
        End::Shadow => {
            // it is gone, and light still streams away from where it stood
            let away = c.blow.normalize_or(Vec3::X);
            for _ in 0..9 {
                let at = middle + fx.any() * c.reach * place.scale;
                let speed = away * fx.between(1.5, 4.0) + Vec3::Y * fx.between(0.2, 1.6);
                let to = Some(rgb(0.10, 0.02, 0.01));
                fx.bit(Bit {
                    at,
                    speed,
                    life: 0.5,
                    size: (0.08, 0.02),
                    colour: rgb(1.0, 0.7, 0.4) * 2.2,
                    to,
                    drag: 1.0,
                    look: Look::Shard,
                    spin: 8.0,
                    ..default()
                });
            }
            true
        }
        End::Downed => {
            // it strikes
            let foot = middle.with_y(ground.y.max(middle.y - 0.08));
            cross(fx, foot, 0.35 + c.size * 1.5, BRASS * 2.4, 0.15);
            fx.flames(foot, 2, 0.12 + c.size * 0.8, FIRE);
            dirt(fx, foot, 7 + (c.size * 7.0) as u32, 3.8, 0.06 + c.size * 0.10);
            dust(fx, foot, 0.2 + c.size * 1.5, 7);
            fx.mark(Look::Soot, foot, 0.1 + c.size * 1.4, LinearRgba::new(0.008, 0.007, 0.007, 0.8), 9.0);
            fx.shake = fx.shake.max(0.18);
            true
        }
        End::Swells => {
            let at = middle;
            fx.bit(Bit { at, life: 0.14, size: (c.size * 1.7, c.size * 2.3), colour: ACID * 0.9, ..default() });
            fx.wave(ground, 0.1, c.size * 2.3, ACID * 1.5, 0.3);
            let turn = fx.chance() * TAU;
            fx.bit(Bit { at, life: 0.22, size: (c.size * 1.2, c.size * 3.6), colour: ACID * 0.8, look: Look::Splash, turn, ..default() });
            drops(fx, at, 12 + (c.size * 10.0) as u32, 3.4, 0.10 + c.size * 0.10, ACID * 1.3);
            // what runs out of it shines for a while
            let (size, turn) = (c.size, fx.chance() * TAU);
            fx.show(1.6, move |canvas, t| {
                let wide = size * (1.0 + 1.5 * (1.0 - (1.0 - t).powi(3)));
                canvas.decal(true, Look::Splash, ground + Vec3::Y * 0.03, wide, turn, ACID * (0.55 * (1.0 - t)));
            });
            // and it lies all round
            for _ in 0..3 + (c.size * 5.0) as u32 {
                let (off, big) = (fx.any().with_y(0.0) * c.size * 1.9, c.size * fx.between(0.18, 0.42));
                fx.mark(Look::Splash, ground + off, big, LinearRgba::new(0.09, 0.30, 0.01, 0.85), 5.0);
            }
            place.scale = c.from.scale;
            place.translation = c.from.translation;
            true
        }
        End::Lifted => {
            fx.bit(Bit { at: middle, life: 0.18, size: (c.size * 1.9, 0.1), colour: CYAN * 2.6, look: Look::Star, ..default() });
            for _ in 0..8 + (c.size * 12.0) as u32 {
                let (off, up) = (fx.any() * c.reach * place.scale, fx.between(0.8, 2.6));
                fx.bit(Bit {
                    at: middle + off,
                    speed: Vec3::Y * up + off * 1.5,
                    life: 0.8,
                    size: (0.07, 0.0),
                    colour: rgb(0.6, 0.95, 1.0) * 2.0,
                    drag: 1.0,
                    ..default()
                });
            }
            c.size > 0.42
        }
        _ => true,
    }
}

/// Ice that breaks. What hit it takes the pieces along.
fn shatter(fx: &mut Effects, size: f32, at: Vec3, way: Vec3) {
    let ground = at.with_y(0.0);
    let (shell, ice) = (LinearRgba::new(0.13, 0.075, 0.09, 1.0), LinearRgba::new(0.42, 0.75, 0.95, 0.95));
    fx.shards(at, 6 + (size * 17.0) as u32, 2.2, 0.09 + size * 0.17, ice);
    fx.shards(at + way * 0.05, 3 + (size * 8.0) as u32, 1.8 + way.length() * 0.4, 0.09 + size * 0.15, ice);
    fx.shards(at, 3 + (size * 6.0) as u32, 1.6, 0.08 + size * 0.15, shell);
    fx.bit(Bit { at, life: 0.2, size: (size * 1.5, size * 0.8), colour: FROST * 1.8, look: Look::Star, ..default() });
    fx.smoke(at, 2, size * 0.9, LinearRgba::new(0.55, 0.75, 0.9, 0.3));
    fx.mark(Look::Splash, ground, size, LinearRgba::new(0.30, 0.55, 0.70, 0.45), 3.0);
}

/// What still comes off a body when nothing holds it any more. `middle` is where it is.
pub fn goes_on(fx: &mut Effects, c: &Corpse, middle: Vec3, step: f32) {
    let after = c.age - c.end.held();
    let often = |fx: &mut Effects, n: f32| fx.chance() < n * step;
    match c.end {
        End::Tossed if after < 0.8 && often(fx, 26.0) => {
            // earth runs off it
            let (at, turn) = (middle + fx.any() * c.size * 0.3, fx.chance() * TAU);
            fx.bit(Bit {
                at,
                fall: 8.0,
                life: 0.6,
                size: (0.07, 0.05),
                colour: DIRT,
                light: false,
                look: Look::Shard,
                turn,
                spin: 8.0,
                ..default()
            });
        }
        End::Pierced if after < 0.30 && often(fx, 60.0) => {
            fx.bit(Bit { at: middle, life: 0.24, size: (0.05 + c.size * 0.16, 0.02), colour: c.tone * 1.2, ..default() });
        }
        End::Blown | End::Carried if after < 1.0 => {
            if often(fx, 30.0 * (1.0 - after)) {
                fx.smoke(middle, 1, 0.12 + c.size * 0.40, LinearRgba::new(0.38, 0.36, 0.38, 0.42));
            }
            if after < 0.5 && often(fx, 34.0) {
                fx.bit(Bit {
                    at: middle,
                    life: 0.30,
                    size: (0.08 + c.size * 0.22, 0.03),
                    colour: FIRE * 1.9,
                    look: Look::Fire,
                    ..default()
                });
            }
        }
        End::Downed if after > 0.0 && often(fx, 7.0) => {
            // the wreck smokes
            fx.smoke(middle, 1, 0.12 + c.size * 0.45, LinearRgba::new(0.20, 0.19, 0.21, 0.45));
        }
        End::Cut if often(fx, 5.0 * (1.0 - after / 1.4)) => {
            fx.smoke(middle, 1, c.size * 0.35, LinearRgba::new(0.09, 0.08, 0.09, 0.30));
        }
        End::Shocked if after < 0.9 && often(fx, 5.0) => {
            // the last of it crackles over the body
            let (a, b) = (fx.any() * c.size * 0.45, fx.any() * c.size * 0.55);
            fx.bolt(middle + a, middle + b, 0.025, VIOLET * 2.6, 0.09);
        }
        End::Slumps => {
            if after < 1.0 && often(fx, 16.0) {
                let off = fx.any().with_y(0.0) * c.size * 0.6;
                fx.bit(Bit {
                    at: middle.with_y(0.10) + off,
                    speed: Vec3::Y * 0.5,
                    life: 0.5,
                    size: (0.05, 0.0),
                    colour: rgb(1.0, 0.45, 0.10) * 2.2,
                    ..default()
                });
            }
            if often(fx, 3.0) {
                fx.smoke(middle.with_y(0.15), 1, c.size * 0.5, LinearRgba::new(0.13, 0.12, 0.13, 0.30));
            }
        }
        _ => {}
    }
}

/// What glows on them: holes, the edges of a cut, and lightning in their bones.
pub fn shine(
    corpses: Query<(Entity, &Corpse, &Transform)>,
    bones: Bones,
    moulds: Res<Moulds>,
    mut canvas: ResMut<Canvas>,
    time: Res<Time>,
) {
    let beat = (time.elapsed_secs() * 34.0) as u32;
    for (e, c, place) in &corpses {
        // the outline of a cut, where it is now
        let edge = |part: Part| {
            let (Some(mould), Some(pose), Some(was)) = (moulds.get(c.kind), bones.pose(e), bones.place(e)) else { return vec![] };
            let on = place.compute_affine() * was.inverse();
            mould.edge(part, &pose.iter().map(|b| on * *b).collect::<Vec<_>>())
        };
        for h in c.holes.iter().filter(|h| h.age < h.life) {
            let t = h.age / h.life;
            let at = place.transform_point(h.at);
            canvas.spot(true, at, h.size * (1.5 - 0.6 * t), h.colour * (1.1 * (1.0 - t) * (1.0 - t)));
            canvas.spot(true, at, h.size * 0.55, heat(h.colour, t) * 0.8);
        }
        let after = c.age - c.end.held();
        match c.end {
            End::Cut if after < 0.0 => {
                // the line eats its way through, along the beam
                let (part, beam) = (c.age / c.end.held(), c.beam());
                let lines = edge(Part::Side(c.way, false));
                let far = |p: &Vec3| p.dot(beam);
                let (low, high) = lines.iter().flatten().map(far).fold((f32::MAX, f32::MIN), |b, f| (b.0.min(f), b.1.max(f)));
                let now = low + (high - low) * part;
                let mut tip = c.middle(place);
                for [a, b] in lines.iter().filter(|l| far(&l[0]).min(far(&l[1])) < now) {
                    let light = heat(c.tone, (now - far(a)).max(0.0) / (high - low).max(0.01) * 0.3);
                    canvas.line(true, *a, *b, 0.035, light, light);
                    for p in [a, b] {
                        if far(p) <= now + 0.03 && (far(p) > far(&tip) + 0.02 || (far(p) > far(&tip) - 0.02 && p.y > tip.y)) {
                            tip = *p;
                        }
                    }
                }
                canvas.spot(true, tip, 0.18, c.tone * 1.5);
                canvas.spot(true, tip, 0.06, LinearRgba::rgb(1.0, 0.95, 0.85) * 3.0);
            }
            End::Cut | End::Pierced | End::Blown | End::Carried if c.part.is_some() => {
                let life = match c.end {
                    End::Cut => 1.7,
                    End::Pierced => 0.8,
                    _ => 0.6,
                };
                if after < life
                    && let Some(part) = c.part
                {
                    // where it was cut its outline glows, and a little of what is inside
                    let light = heat(c.tone, after / life);
                    let lines = edge(part);
                    let n = (lines.len() * 2).max(1) as f32;
                    canvas.spot(true, lines.iter().flatten().sum::<Vec3>() / n, 0.05 + c.size * 0.30, light * 0.22);
                    lines.iter().for_each(|[a, b]| canvas.line(true, *a, *b, 0.020 + 0.018 * c.size, light, light));
                }
            }
            End::Shocked if after < 0.0 && !beat.wrapping_mul(7).wrapping_add(c.id).is_multiple_of(3) => {
                // its bones shine through
                let light = if beat.is_multiple_of(5) { MAGENTA } else { VIOLET } * 2.6;
                let Some(body) = &c.body else { continue };
                for limb in &body.limbs {
                    let (a, b) = limb.ends();
                    canvas.line(true, a, b, 0.024, LinearRgba::rgb(0.9, 0.8, 1.0) * 2.4, light);
                    if limb.on.is_none() {
                        canvas.line(true, body.at, a, 0.018, light, light);
                    }
                }
                canvas.spot(true, body.at, c.size * 0.4, light * 0.4);
            }
            _ => {}
        }
    }
}
