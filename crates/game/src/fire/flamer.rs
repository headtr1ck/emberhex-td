//! The flamethrower: a cone, a ring or a wall of fire. A small flame waits at each of its mouths. When
//! someone comes the fire builds up from there, and when they are gone it dies back the same way.

use std::f32::consts::TAU;

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::Cell;
use game3_sim::sim::Sim;

use super::{Stage, floor, luck};
use crate::board::{height, world};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

/// Out of the mouth it is too hot to have a colour.
const HOT: LinearRgba = LinearRgba::rgb(2.6, 2.0, 1.1);
/// And if it is blue, even more so.
const PALE: LinearRgba = LinearRgba::rgb(1.0, 1.7, 3.2);
const VIOLET_FIRE: LinearRgba = LinearRgba::rgb(0.28, 0.16, 1.0);
/// The films of fire are orange: this is what they are tinted with.
const BURNS: LinearRgba = LinearRgba::rgb(2.4, 1.7, 1.4);
const BURNS_BLUE: LinearRgba = LinearRgba::rgb(0.18, 0.55, 4.6);

/// How far its fire has come after so many seconds more: from 0, when only the small flame burns, to 1.
pub fn builds(t: &Stats, power: f32, wanted: bool, dt: f32) -> f32 {
    let (up, down) = match (t.ending, t.count) {
        (Some(Ending::Dragon), _) => (0.55, 0.7),
        // (it has to get there first)
        (_, 2) => (0.9, 0.7),
        // (nobody wants to see it burn where there is nobody any more)
        _ => (0.3, 0.26),
    };
    (power + if wanted { dt / up } else { -dt / down }).clamp(0.0, 1.0)
}

/// Its fire, as long as it burns, and what it does while it doesn't.
pub fn burns(s: &mut Stage) {
    let t = s.t;
    let wanted = s.going && (t.wall.is_some() || !t.on.is_empty());
    let kept = s.fx.kept.entry(t.id).or_default();
    let was = kept[0];
    let power = builds(&t.stats, was, wanted, s.dt);
    kept[0] = power;
    if wanted && s.b.demo.is_none() {
        s.sounds.play("flame");
    }
    // where each of its mouths is, and which way it points
    let foot = s.at;
    let first = s.muzzle();
    let ahead = (first - foot).with_y(0.0).try_normalize().unwrap_or(Vec3::new(t.way.x, 0.0, t.way.y));
    let around = t.stats.count == 3;
    let mouths: Vec<(Vec3, Vec3)> = match s.muzzles.is_empty() {
        true => vec![(first, ahead)],
        false => s.muzzles.iter().map(|m| (*m, if around { (*m - foot).with_y(0.0).normalize_or(ahead) } else { ahead })).collect(),
    };
    // (two guns, or two flat nozzles, which share a muzzle between them)
    let apart = match (t.level, path(t.form)) {
        (3, _) => 0.105,
        (TOP, 1) => 0.21,
        // (its two torches point at each other)
        _ if t.stats.ending == Some(Ending::BlueFlame) => 0.11,
        _ => 0.0,
    };
    let mouths = if apart > 0.0 && mouths.len() == 1 {
        let side = ahead.cross(Vec3::Y) * apart;
        vec![(first - side, ahead), (first + side, ahead)]
    } else {
        mouths
    };
    let blue = t.stats.ending == Some(Ending::BlueFlame);
    let dragon = t.stats.ending == Some(Ending::Dragon);
    for (n, (mouth, out)) in mouths.iter().enumerate() {
        if was <= 0.0 && power > 0.0 {
            catches(
                s.fx,
                *mouth,
                *out,
                if dragon {
                    1.7
                } else if mouths.len() > 2 {
                    0.7
                } else {
                    1.0
                },
                blue,
            );
        }
        if was > 0.0 && power <= 0.0 {
            goes_out(s.fx, *mouth, *out);
        }
        waits(s.canvas, *mouth, *out, (1.0 - power * 4.0).max(0.0), s.now + n as f32 * 1.7 + t.id as f32, blue);
    }
    if power <= 0.0 {
        if dragon && s.going && s.fx.chance() < s.dt * 1.4 {
            // it breathes through its nose
            let side = ahead.cross(Vec3::Y) * if s.fx.chance() < 0.5 { 0.05 } else { -0.05 };
            soot(s.fx, first + side + Vec3::Y * 0.06, ahead * 0.35 + Vec3::Y * 0.35, 0.2);
        }
        return;
    }
    if t.stats.count == 2 {
        for (n, (wall, way)) in t.wall.into_iter().chain(t.second_wall).enumerate() {
            let from: Vec<Vec3> = if t.stats.ending == Some(Ending::TwinWalls) {
                // (the nearer burner feeds the nearer wall, and each is as wide as the tower)
                let mouth = mouths.get(1 - n).unwrap_or(&mouths[0]).0;
                let side = ahead.cross(Vec3::Y) * 0.26;
                vec![mouth - side, mouth + side]
            } else {
                mouths.iter().map(|m| m.0).collect()
            };
            keeps_wall(s, &from, wall, way, power, blue);
        }
        return;
    }
    // where it pointed a moment ago: the end of the flame is still there
    let kept = s.fx.kept.entry(t.id).or_default();
    let late = if was <= 0.0 { ahead } else { Vec3::new(kept[2], 0.0, kept[3]).lerp(ahead, 1.0 - (-LAGS * s.dt).exp()) };
    if !around {
        (kept[2], kept[3]) = (late.x, late.z);
    }
    match t.stats.ending {
        Some(Ending::Furnace) => rolls_out(s, &mouths, power),
        Some(Ending::Wildfire) => {
            for (mouth, out) in &mouths {
                // (three fat arms that wind round it)
                let way = (*out + out.cross(Vec3::Y) * 0.25) * (t.stats.range - 0.5) * power - Vec3::Y * 0.36;
                for _ in 0..many(s.fx, s.dt * 58.0 * power, 4) {
                    let (life, size) = (s.fx.between(0.46, 0.62), s.fx.between(0.32, 0.50));
                    let off = s.fx.any() * 0.12;
                    puff(s.fx, *mouth, way + off, life, size, BURNS.with_alpha(0.68));
                }
                jet(s.canvas, *mouth, way * 0.45, 0.15, flickers(s.now, t.id), blue);
            }
            jumps(s);
        }
        Some(Ending::Dragon) => breathes(s, first, ahead, power),
        _ if around => {
            for _ in 0..many(s.fx, s.dt * 150.0 * power, 8) {
                let (mouth, out) = mouths[(s.fx.chance() * mouths.len() as f32) as usize % mouths.len()];
                // (they go round, and what they blow out goes on that way)
                let way = (out + out.cross(Vec3::Y) * 0.35) * (t.stats.range - 0.4) * (0.35 + 0.65 * power);
                let (life, size) = (s.fx.between(0.42, 0.6), s.fx.between(0.20, 0.34));
                puff(s.fx, mouth, way - Vec3::Y * 0.22, life, size, BURNS.with_alpha(0.62));
            }
            for (n, (mouth, out)) in mouths.iter().enumerate() {
                jet(s.canvas, *mouth, *out * 0.42 * power, 0.11, flickers(s.now + n as f32, t.id), false);
            }
        }
        _ => {
            let far = (t.stats.range - 0.3) * (0.25 + 0.75 * power);
            let down = Vec3::Y * (first.y - foot.y - 0.12);
            let (way, late) = (ahead * far - down, late * far - down);
            let flicker = flickers(s.now, t.id);
            if t.level >= TOP {
                twists(s, first, way, late, power);
                jet(s.canvas, first, way * 0.36, 0.24, flicker, false);
            } else {
                let guns = mouths.len();
                for (n, (mouth, _)) in mouths.iter().enumerate() {
                    let side = (first - *mouth) * 0.6;
                    let tongue =
                        Tongue { mouth: *mouth, way: way + side, late: late + side, wide: 0.34, big: 0.30, own: t.id * 7 + n as u32 };
                    tongue.burns(s.canvas, s.now, power, (6 + 2 * u32::from(t.level)) / guns as u32);
                    // what tears itself off
                    let n = many(s.fx, s.dt * 14.0 * power / guns as f32, 2);
                    s.fx.breath(*mouth, way + side, t.stats.radius * 0.5, n);
                    jet(s.canvas, *mouth, way * 0.40, 0.10 + 0.02 * f32::from(t.level) / guns as f32, flicker, false);
                }
            }
        }
    }
    let glow = FIRE * 0.4 * power * flickers(s.now, t.id);
    if around {
        s.canvas.pool(true, foot + Vec3::Y * 0.03, t.stats.range * 1.2, glow);
    } else {
        s.canvas.pool(true, foot + ahead * t.stats.range * 0.65 * power + Vec3::Y * 0.02, t.stats.range * 0.75, glow);
    }
    // a little of it stays on the ground and burns on for a while (not so much that it seems to go on firing)
    if power > 0.8 && s.fx.chance() < s.dt * if dragon { 6.0 } else { 2.0 } {
        let side = if around { TAU * s.fx.chance() } else { (s.fx.chance() - 0.5) * t.stats.radius * 1.3 };
        let way = t.way.unit();
        let way = Pos::new(way.x * side.cos() - way.y * side.sin(), way.x * side.sin() + way.y * side.cos());
        let spot = t.at + way * t.stats.range * (0.45 + 0.5 * s.fx.chance());
        kindles(&s.b.sim, s.fx, spot);
    }
}

fn kindles(sim: &Sim, fx: &mut Effects, spot: Pos) {
    let (hex, map) = (Hex::at(spot), &sim.setup.map);
    if sim.tower_at(hex).is_none() && map.cell(hex).is_some_and(|c| c != Cell::Rock) {
        fx.kindle(world(spot, height(map.cell(hex)) + 0.02));
    }
}

/// So many this time, if it is so many on average.
fn many(fx: &mut Effects, mean: f32, most: u32) -> u32 {
    ((mean + fx.chance()) as u32).min(most)
}

fn flickers(now: f32, id: u32) -> f32 {
    0.78 + 0.22 * (now * 31.0 + id as f32 * 2.0).sin() * (now * 13.0).cos()
}

/// The small flame that always burns at a mouth.
fn waits(canvas: &mut Canvas, mouth: Vec3, out: Vec3, there: f32, now: f32, blue: bool) {
    if there <= 0.0 {
        return;
    }
    let long = 0.10 + 0.025 * (now * 9.0).sin() * (now * 5.3).cos();
    let tip = mouth + (out * 0.5 + Vec3::Y * 0.8) * long;
    let (body, root) = if blue { (VIOLET_FIRE * 2.0, PALE) } else { (rgb(1.7, 0.75, 0.16), rgb(0.12, 0.32, 1.2)) };
    canvas.ray(mouth, tip, 0.085, body * there);
    canvas.ray(mouth, mouth.lerp(tip, 0.45), 0.06, root * there);
    canvas.spot(true, mouth, 0.13, if blue { VIOLET_FIRE } else { FIRE } * 0.45 * there);
}

/// It catches fire: a ball of it at the mouth.
fn catches(fx: &mut Effects, mouth: Vec3, out: Vec3, large: f32, blue: bool) {
    let colour = if blue { BURNS_BLUE } else { BURNS };
    for which in 0..2 {
        let turn = fx.chance() * TAU;
        fx.bit(Bit {
            // (it swells before the mouth, not over the gun)
            at: mouth + out * 0.08,
            speed: out * (1.7 + 0.9 * which as f32) * large + Vec3::Y * 0.2,
            life: 0.28,
            size: (0.03, 0.20 * large),
            colour: colour.with_alpha(0.8),
            look: Look::Blaze,
            turn,
            which,
            ..default()
        });
    }
    fx.bit(Bit {
        at: mouth + out * 0.06,
        life: 0.12,
        size: (0.08, 0.18 * large),
        colour: if blue { PALE } else { rgb(2.2, 1.3, 0.5) },
        ..default()
    });
}

/// The last of it: a curl of smoke at the mouth.
fn goes_out(fx: &mut Effects, mouth: Vec3, out: Vec3) {
    fx.lick(mouth + out * 0.04, 0.12);
    soot(fx, mouth, out * 0.2 + Vec3::Y * 0.5, 0.24);
}

fn soot(fx: &mut Effects, at: Vec3, speed: Vec3, size: f32) {
    let (turn, spin) = (fx.chance() * TAU, fx.chance() - 0.5);
    let colour = LinearRgba::new(0.05, 0.045, 0.05, 0.5);
    fx.bit(Bit { at, speed, life: 0.9, size: (size * 0.3, size), colour, light: false, look: Look::Smoke, turn, spin, ..default() });
}

/// What shoots out of the mouth before it becomes a flame: blue at the root, then white, then yellow.
fn jet(canvas: &mut Canvas, mouth: Vec3, way: Vec3, wide: f32, flicker: f32, blue: bool) {
    let (hot, body) = if blue { (PALE, VIOLET_FIRE * 2.4) } else { (HOT, rgb(1.5, 0.62, 0.10)) };
    canvas.ray(mouth, mouth + way * (0.85 + 0.15 * flicker), wide, body * flicker);
    canvas.ray(mouth, mouth + way * (0.55 + 0.25 * flicker), wide * 0.55, hot * flicker);
    canvas.ray(mouth, mouth + way * 0.18, wide * 1.1, rgb(0.10, 0.30, 1.3));
    canvas.spot(true, mouth, wide * 1.2, if blue { VIOLET_FIRE } else { rgb(1.6, 1.0, 0.4) } * flicker);
}

/// A puff of burning gas that goes so far in its life.
fn puff(fx: &mut Effects, from: Vec3, way: Vec3, life: f32, size: f32, colour: LinearRgba) {
    let (turn, spin) = (fx.chance() * TAU, (fx.chance() - 0.5) * 3.0);
    let which = (fx.chance() * 2.0) as u32;
    fx.bit(Bit {
        at: from,
        speed: way / life * 1.55,
        fall: -1.1,
        life,
        size: (0.05, size),
        colour,
        look: Look::Blaze,
        turn,
        spin,
        streak: 0.075,
        drag: 2.6,
        which,
        ..default()
    });
}

/// The end of a flame gets so much of the way to where its mouth points now, in each second.
const LAGS: f32 = 11.0;

/// A flame that hangs on its mouth: it goes where that turns to, its end a little later, like water from a hose.
struct Tongue {
    mouth: Vec3,
    /// To its end, as the mouth points now.
    way: Vec3,
    /// And as it did a moment ago.
    late: Vec3,
    /// How far to the side it spreads at its end, and how large its flames are there.
    wide: f32,
    big: f32,
    /// Other flames flicker otherwise.
    own: u32,
}

impl Tongue {
    /// The middle of it, `part` of its way.
    fn at(&self, part: f32) -> Vec3 {
        // (as long as ever where it bends)
        let way = self.way.lerp(self.late, part);
        self.mouth + way.normalize_or_zero() * self.way.length() * part
    }

    /// Flame `k` of `n`: how far it has burnt down, how far it has come, and a number of its own.
    fn puff(&self, k: u32, n: u32, now: f32) -> (f32, f32, u32) {
        let on = now * 1.9 + (k as f32 + 0.4 * luck(self.own * 3 + k)) / n as f32;
        // fast out of the mouth, and then the air stops it
        (on.fract(), 1.0 - (1.0 - on.fract()).powf(1.7), self.own * 131 + k * 17 + on as u32 * 57)
    }

    fn burns(&self, canvas: &mut Canvas, now: f32, power: f32, n: u32) {
        let side = self.way.cross(Vec3::Y).normalize_or_zero();
        for k in 0..n {
            let (age, part, own) = self.puff(k, n, now);
            let off = (side * (luck(own) - 0.5) * 2.0 + Vec3::Y * 0.5 * luck(own + 1)) * self.wide * part;
            self.flame(canvas, self.at(part) + off, age, part, own, power);
        }
    }

    fn flame(&self, canvas: &mut Canvas, at: Vec3, age: f32, part: f32, own: u32, power: f32) {
        let size = (0.05 + self.big * part.powf(0.8) * (0.75 + 0.5 * luck(own + 2))) * (0.6 + 0.4 * power);
        // (a short one is small as well, or it would cover the gun while it goes out)
        let size = size * (self.way.length() / 0.45).min(1.0);
        let along = (self.at(part + 0.05) - self.at(part)).normalize_or_zero() * 0.26 * (1.0 - 0.7 * age);
        // (it is as long as that to both sides, and nothing of it lies behind the mouth)
        let along = along * (part * self.way.length() / 0.26).min(1.0);
        canvas.blaze(at, size, luck(own + 3) * TAU, along, age * 0.92, own, BURNS.with_alpha(0.75 * (power * 2.5).min(1.0)));
        canvas.spot(true, at, size * 1.5, FIRE * (0.26 * (1.0 - age * 1.2).max(0.0)));
    }
}

/// The inferno: its turbine twists the flame into a rope with two strands.
fn twists(s: &mut Stage, mouth: Vec3, way: Vec3, late: Vec3, power: f32) {
    let side = way.cross(Vec3::Y).normalize_or_zero();
    let up = side.cross(way).normalize_or_zero();
    let rope = Tongue { mouth, way, late, wide: 0.30 * way.length(), big: 0.34, own: s.t.id * 7 };
    let n = 20;
    for k in 0..n {
        let (age, part, own) = rope.puff(k, n, s.now);
        // (it turns on while the strands run out)
        let a = s.now * 9.0 - part * 7.5 + (k % 2) as f32 * TAU / 2.0;
        let off = (side * a.cos() + up * a.sin() * 0.7) * rope.wide * part.powf(0.7) * (1.0 - 0.35 * part);
        rope.flame(s.canvas, rope.at(part) + off, age, part, own, power);
    }
    for _ in 0..many(s.fx, s.dt * 18.0 * power, 2) {
        let (life, size) = (s.fx.between(0.46, 0.62), s.fx.between(0.24, 0.36));
        let off = s.fx.any() * 0.2;
        puff(s.fx, mouth, way + off, life, size, BURNS.with_alpha(0.6));
    }
    if s.fx.chance() < s.dt * 9.0 {
        soot(s.fx, mouth + way * 0.95, way.normalize_or_zero() * 0.5 + Vec3::Y * 0.9, 0.42);
    }
}

/// The dragon: a stream that lashes, with great balls of fire where it ends, and embers over it all.
fn breathes(s: &mut Stage, mouth: Vec3, ahead: Vec3, power: f32) {
    let (t, now) = (s.t, s.now);
    let far = (t.stats.range - 0.45) * power * (2.0 - power);
    let side = ahead.cross(Vec3::Y);
    let down = mouth.y - s.at.y - 0.12;
    // where the stream is at so much of its way, that long after it came out
    let at = |part: f32| {
        let lash = (now * 7.0 - part * 5.0).sin() * 0.17 * part;
        mouth + (ahead + side * lash) * far * part - Vec3::Y * down * part
    };
    // first it draws breath
    if power < 0.5 {
        for _ in 0..many(s.fx, s.dt * 70.0, 4) {
            let from = mouth + ahead * 0.35 + s.fx.any() * 0.32;
            let speed = (mouth - from) / 0.2;
            s.fx.bit(Bit { at: from, speed, drag: 0.0, life: 0.2, size: (0.04, 0.02), colour: EMBER * 4.0, streak: 0.05, ..default() });
        }
    }
    let flicker = flickers(now, t.id);
    for _ in 0..many(s.fx, s.dt * 150.0 * power, 8) {
        let off = s.fx.any() * s.fx.chance() * t.stats.radius * 0.42 * far * 0.75;
        // (it is as large as it has come far, or it would hide its head)
        let (life, size) = (s.fx.between(0.5, 0.75), s.fx.between(0.42, 0.78) * (0.35 + 0.65 * power));
        puff(s.fx, mouth + ahead * (0.05 + 0.2 * (1.0 - power)), at(1.0) - mouth + off, life, size, BURNS.with_alpha(0.56));
    }
    // white hot where it leaves the throat, and it is not a beam: what burns there flows with the rest
    for _ in 0..many(s.fx, s.dt * 46.0 * power, 4) {
        let (life, size) = (s.fx.between(0.26, 0.38), s.fx.between(0.16, 0.26));
        puff(s.fx, mouth, (at(0.5) - mouth) * 0.9, life, size, rgb(4.5, 4.2, 4.4).with_alpha(0.8));
    }
    jet(s.canvas, mouth, (at(0.1) - mouth).normalize() * 0.42, 0.26, flicker, false);
    let light = at(0.75).with_y(s.at.y + 0.04);
    s.canvas.pool(true, light, far * 0.55, FIRE * 0.5 * power * flicker);
    if power > 0.7 && s.fx.chance() < s.dt * 11.0 {
        // it rolls up at its end
        let from = at(s.fx.between(0.72, 1.0));
        let size = s.fx.between(0.55, 0.85);
        let up = Vec3::Y * 0.55 + ahead * 0.5 + s.fx.any() * 0.25;
        puff(s.fx, from, up, 0.75, size, BURNS.with_alpha(0.7));
    }
    if s.fx.chance() < s.dt * 34.0 * power {
        let from = at(s.fx.between(0.3, 1.0));
        let speed = ahead * 0.9 + Vec3::Y * s.fx.between(0.7, 1.7) + s.fx.any() * 0.7;
        let life = s.fx.between(0.6, 1.3);
        s.fx.bit(Bit {
            at: from,
            speed,
            fall: -0.4,
            life,
            size: (0.045, 0.015),
            colour: rgb(4.0, 1.7, 0.35),
            streak: 0.045,
            drag: 1.0,
            ..default()
        });
    }
    if s.fx.chance() < s.dt * 7.0 {
        soot(s.fx, at(1.0) + Vec3::Y * 0.2, ahead * 0.5 + Vec3::Y * 1.0, 0.55);
    }
}

/// The furnace: rings of fire roll out from it over the ground, and it burns out of its top. The more
/// are in it the whiter it gets, and the higher.
fn rolls_out(s: &mut Stage, mouths: &[(Vec3, Vec3)], power: f32) {
    let (t, now) = (s.t, s.now);
    let near = s.b.sim.creatures.iter().filter(|c| !c.spec().flies && c.at.distance(t.at) < t.stats.range).count();
    let heat = crowded(near);
    let hot = BURNS.mix(&rgb(3.4, 3.1, 3.2), heat);
    // a ring of flames at a time, which rolls outwards together
    let kept = s.fx.kept.entry(t.id).or_default();
    let before = kept[1];
    kept[1] = (before + s.dt * 1.45).fract();
    let part = kept[1];
    if part < before {
        let (n, turn) = (24, s.fx.chance() * TAU);
        for which in 0..n {
            let a = turn + (which as f32 + 0.5 * s.fx.chance()) / n as f32 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let at = floor(&s.b.sim.setup.map, s.at + out * 0.5) + Vec3::Y * 0.12;
            let (size, life) = (s.fx.between(0.38, 0.52) * (1.0 + 0.2 * heat), s.fx.between(0.68, 0.82));
            let (turn, spin) = (s.fx.chance() * TAU, (s.fx.chance() - 0.5) * 3.0);
            s.fx.bit(Bit {
                at,
                speed: out * (t.stats.range - 0.4) * power / life * 1.35 + Vec3::Y * 0.1,
                life,
                size: (0.16, size),
                colour: hot.with_alpha(0.7),
                look: Look::Blaze,
                turn,
                spin,
                streak: 0.03,
                drag: 0.9,
                which,
                ..default()
            });
        }
    }
    let far = 0.5 + (t.stats.range - 0.5) * power * part;
    s.canvas.ring(true, s.at + Vec3::Y * 0.05, far, 0.45, FIRE * 0.45 * power * (1.0 - part));
    for (n, (mouth, out)) in mouths.iter().enumerate() {
        jet(s.canvas, *mouth, *out * 0.26 * power, 0.16, flickers(now + n as f32, t.id), false);
    }
    // out of its top
    if s.fx.chance() < s.dt * 26.0 * power {
        let off = s.fx.any() * Vec3::new(0.09, 0.0, 0.09);
        s.fx.lick(s.at + Vec3::Y * 0.66 + off, 0.28 + 0.26 * heat);
    }
    if s.fx.chance() < s.dt * (4.0 + 12.0 * heat) {
        s.fx.sparks(s.at + Vec3::Y * 0.8, 1, 1.0, FIRE);
    }
    s.canvas.spot(true, s.at + Vec3::Y * 0.7, 0.4, FIRE.mix(&HOT, heat) * 0.6 * power);
}

/// How white the furnace is with so many in it. (The rules make it hotter up to sixteen of them.)
pub fn crowded(n: usize) -> f32 {
    (n.saturating_sub(1) as f32 / 9.0).min(1.0)
}

/// Wildfire: one sees it leap from one to the next.
fn jumps(s: &mut Stage) {
    let sim = &s.b.sim;
    // (all of them share the same fire: one is enough to show it)
    let mine = sim.towers.iter().find(|t| t.stats.ending == Some(Ending::Wildfire)).is_some_and(|t| t.id == s.t.id);
    let burning: Vec<_> = sim.creatures.iter().filter(|c| c.wild && c.burn_time > 0.0 && !c.under).collect();
    if !mine || burning.len() < 2 || s.fx.chance() > s.dt * 6.0 {
        return;
    }
    let from = burning[(s.fx.chance() * burning.len() as f32) as usize % burning.len()];
    let Some(to) = burning.iter().find(|c| c.id != from.id && (0.25..1.1).contains(&c.at.distance(from.at))) else { return };
    leaps(s.fx, world(from.at, 0.15), world(to.at, 0.1));
}

/// A tongue of fire that leaps from here to there.
fn leaps(fx: &mut Effects, from: Vec3, to: Vec3) {
    let at = move |part: f32| from.lerp(to, part) + Vec3::Y * (part * TAU / 2.0).sin() * 0.45;
    fx.show(0.24, move |canvas, part| {
        for n in 0..4 {
            let p = (part - n as f32 * 0.09).max(0.0);
            let size = 0.20 - 0.035 * n as f32;
            canvas.blaze(at(p), size, p * 4.0, Vec3::ZERO, 0.25 + 0.1 * n as f32, n, BURNS.with_alpha(0.8));
        }
        canvas.spot(true, at(part), 0.3, FIRE * 0.8);
    });
    fx.after(0.24, move |fx| {
        fx.lick(to, 0.34);
        fx.sparks(to, 4, 1.3, FIRE);
    });
}

/// So far to each side of its middle a wall goes.
const HALF: f32 = 0.56;

/// Each of the mouths feeds its own half of a wall that stands across their way: low and without a gap, so that
/// one sees who walks through. It opens from its middle.
fn keeps_wall(s: &mut Stage, mouths: &[Vec3], wall: Pos, way: Pos, power: f32, blue: bool) {
    let (t, now, dt) = (s.t, s.now, s.dt);
    let foot = world(wall, height(s.b.sim.setup.map.cell(Hex::at(wall))) + 0.03);
    let across = Vec3::new(way.across().x, 0.0, way.across().y);
    let along = Vec3::new(way.x, 0.0, way.y);
    let (there, open) = ((power * 2.5).min(1.0), ((power - 0.35) / 0.65).max(0.0));
    // whoever is in it feeds it
    let fed = if t.on.is_empty() { 1.0 } else { 1.2 };
    let flicker = flickers(now, t.id);
    let middle = mouths.iter().sum::<Vec3>() / mouths.len().max(1) as f32;
    let place = |x: f32| foot + across * HALF * x * open;
    // the end of it that is nearer to the tower
    let near = if (middle - foot).dot(across) < 0.0 { -1.0 } else { 1.0 };

    for (n, mouth) in mouths.iter().copied().enumerate() {
        // Which half is on its side. If the wall goes straight away from the tower, both feed it at its near end.
        let half = (mouth - middle).with_y(0.0).normalize_or_zero().dot(across);
        let end = near * 0.9 * (1.0 - half.abs());
        if blue {
            // these cross before the tower, and each goes on to the other end
            torch(s.canvas, mouth, (place(end - 0.92 * half) + Vec3::Y * 0.08 - mouth) * there, now, flicker);
            continue;
        }
        let feed = (place(end + 0.5 * half) + Vec3::Y * 0.06 - mouth) * there;
        let tongue = Tongue { mouth, way: feed, late: feed, wide: 0.10, big: 0.13, own: t.id * 7 + n as u32 + wall.x as u32 };
        tongue.burns(s.canvas, now, there, 6);
        jet(s.canvas, mouth, feed * 0.6, 0.10, flicker, false);
    }
    if blue {
        // where the two of them meet
        let knot = middle + (foot - middle).with_y(0.0).normalize_or_zero() * 0.05;
        s.canvas.spot(true, knot, 0.13 + 0.02 * flicker, PALE * (0.9 * there));
        s.canvas.stamp(true, Look::Star, knot, 0.24, now * 2.0, BLUE * (1.6 * there * flicker));
    }
    if open <= 0.0 {
        return;
    }
    if blue {
        hisses(s, place, (across, along), open, fed);
        return;
    }
    // the bed of it: a glowing seam, and flames all along it, those behind between those in front
    let seam = |wide: f32, colour: LinearRgba, canvas: &mut Canvas| canvas.strip(true, place(-1.0), place(1.0), wide, colour, colour);
    seam(0.42, FIRE * (0.9 * flicker), s.canvas);
    seam(0.10, rgb(1.5, 0.62, 0.10), s.canvas);
    const N: u32 = 11;
    for row in 0..2 {
        for k in 0..N - row {
            let own = k * 31 + row * 7 + t.id;
            let on = now * (1.5 + 0.5 * luck(own)) + luck(own + 1);
            let (part, own) = (on.fract(), own + on as u32 * 101);
            let x = (k as f32 + 0.5 + 0.5 * row as f32) / N as f32 * 2.0 - 1.0;
            // (a wave runs through it)
            let wave = 0.9 + 0.14 * (x * 5.0 - now * 6.0).sin();
            let size = (0.13 + 0.05 * luck(own)) * wave * fed * (0.6 + 0.4 * open);
            let at = place(x + 0.05 * (luck(own + 2) - 0.5)) + along * (0.05 - 0.10 * row as f32) + Vec3::Y * size * (0.7 + 0.5 * part);
            s.canvas.blaze(at, size, 0.0, Vec3::Y * size * 0.8, 0.08 + 0.84 * part, own, BURNS.with_alpha(0.85));
        }
    }
    for x in [-0.5, 0.5] {
        s.canvas.pool(true, place(x) + Vec3::Y * 0.02, 0.30 + 0.45 * open, FIRE * (0.4 * flicker));
    }
    if s.fx.chance() < dt * 6.0 * fed {
        let at = place(s.fx.between(-1.0, 1.0)) + Vec3::Y * 0.3;
        s.fx.sparks(at, 1, 0.8, FIRE);
    }
}

/// The blue wall: one hissing line, white where it leaves the ground, with sharp points all along it.
fn hisses(s: &mut Stage, place: impl Fn(f32) -> Vec3, (across, along): (Vec3, Vec3), open: f32, fed: f32) {
    let now = s.now;
    for (wide, colour) in [(0.42, BLUE * 0.7), (0.15, rgb(0.16, 0.45, 2.4)), (0.05, PALE * 1.4)] {
        s.canvas.strip(true, place(-1.0), place(1.0), wide, colour, colour);
    }
    const N: u32 = 13;
    for k in 0..N {
        let x = (k as f32 + 0.5) / N as f32 * 2.0 - 1.0;
        let beat = 0.86 + 0.14 * (now * 37.0 + k as f32 * 2.4).sin();
        // (long and short in turn, and a wave of light runs from the middle to both ends)
        let light = 0.7 + 0.6 * (0.5 + 0.5 * (x.abs() * 5.0 - now * 9.0).sin()).powi(3);
        let tall = if k % 2 == 0 { 0.46 } else { 0.32 } * beat * fed * open;
        needle(s.canvas, place(x) + along * if k % 2 == 0 { 0.02 } else { -0.03 }, tall, light);
    }
    s.canvas.pool(true, place(0.0) + Vec3::Y * 0.02, 0.4 + 0.6 * open, VIOLET_FIRE * 0.7);
    if s.fx.chance() < s.dt * 10.0 * open {
        let x = s.fx.between(-0.9, 0.9);
        blue_lick(s.fx, place(x), 0.24 * fed);
    }
    if s.fx.chance() < s.dt * 14.0 {
        // it cuts
        let x = s.fx.between(-0.9, 0.9);
        let speed = across * s.fx.between(-0.8, 0.8) + Vec3::Y * s.fx.between(1.2, 2.2);
        s.fx.bit(Bit { at: place(x), speed, fall: 6.0, life: 0.35, size: (0.045, 0.02), colour: PALE * 1.6, streak: 0.05, ..default() });
    }
}

/// A tongue of the blue flame, which stands still and has no soot in it.
fn blue_lick(fx: &mut Effects, at: Vec3, size: f32) {
    let (turn, life, which) = ((fx.chance() - 0.5) * 0.7, fx.between(0.35, 0.6), (fx.chance() * 2.0) as u32);
    fx.bit(Bit {
        at: at + Vec3::Y * size * 0.45,
        speed: Vec3::Y * 0.8,
        life,
        size: (size * 0.75, size * 0.45),
        colour: BURNS_BLUE.with_alpha(0.40),
        look: Look::Blaze,
        turn,
        streak: size * 0.55,
        drag: 0.6,
        which,
        ..default()
    });
    // light flows up in it, which covers what is dark in the film
    let (turn, spin) = (fx.chance() * TAU, (fx.chance() - 0.5) * 4.0);
    fx.bit(Bit {
        at: at + Vec3::Y * size * 0.3,
        speed: Vec3::Y * 1.2,
        life: life * 0.8,
        size: (size * 0.42, size * 0.25),
        colour: rgb(0.14, 0.42, 2.2),
        to: Some(VIOLET_FIRE * 1.5),
        look: Look::Fire,
        turn,
        spin,
        ..default()
    });
}

fn needle(canvas: &mut Canvas, at: Vec3, tall: f32, beat: f32) {
    canvas.ray(at, at + Vec3::Y * tall, 0.15, rgb(0.14, 0.26, 2.2) * beat);
    canvas.ray(at, at + Vec3::Y * tall * 0.5, 0.06, PALE * 0.9 * beat);
}

/// A cutting torch: a thin blue flame with bright knots in it, closer together the further they are.
fn torch(canvas: &mut Canvas, mouth: Vec3, way: Vec3, now: f32, flicker: f32) {
    // (it opens a little, and then it is as sharp as a knife)
    let open = mouth + way * 0.22;
    canvas.taper(mouth, open, (0.06, 0.17), VIOLET_FIRE * 2.0 * flicker, BLUE * 2.2 * flicker);
    canvas.taper(open, mouth + way, (0.17, 0.02), BLUE * 2.2 * flicker, VIOLET_FIRE * 1.6 * flicker);
    canvas.taper(mouth, mouth + way * 0.8, (0.05, 0.01), PALE * 1.3, PALE * 0.6);
    let mut part = 0.10;
    for k in 0..6 {
        let size = 0.085 - 0.009 * k as f32;
        canvas.spot(true, mouth + way * (part + 0.006 * (now * 40.0 + k as f32).sin()), size, PALE * (0.9 - 0.11 * k as f32));
        part += 0.17 - 0.014 * k as f32;
    }
    canvas.spot(true, mouth, 0.12, VIOLET_FIRE * 1.2 * flicker);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flame_hangs_on_its_mouth_and_its_end_comes_after_it() {
        let t = Tongue { mouth: Vec3::Y, way: Vec3::NEG_Z * 2.0, late: Vec3::X * 2.0, wide: 0.3, big: 0.3, own: 4 };
        assert_eq!(t.at(0.0), Vec3::Y);
        // near the mouth it goes where that points, and at its end where it did
        assert!((t.at(0.05) - t.at(0.0)).normalize().dot(Vec3::NEG_Z) > 0.99);
        assert!(t.at(1.0).distance(Vec3::Y + Vec3::X * 2.0) < 0.001);
        assert!((1..10).all(|i| (t.at(i as f32 / 10.0).distance(Vec3::Y) - i as f32 / 5.0).abs() < 0.001), "as long as ever");
        for k in 0..8 {
            let (age, part, _) = t.puff(k, 8, 3.21);
            assert!((0.0..1.0).contains(&age) && part >= age && part <= 1.0);
        }
    }
}
