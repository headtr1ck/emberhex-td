//! The flamethrower: a cone, a ring or a wall of fire. A small flame waits at each of its mouths. When
//! someone comes the fire builds up from there, and when they are gone it dies back the same way.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::*;
use game3_sim::map::Cell;
use game3_sim::sim::Sim;

use super::{Stage, floor, luck, round};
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
        false => {
            let way = |n: usize| s.ways.get(n).map_or(ahead, |w| w.with_y(0.0).normalize_or(ahead));
            s.muzzles.iter().enumerate().map(|(n, m)| (*m, if around { way(n) } else { ahead })).collect()
        }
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
        // it catches fire: that flares up at the mouth, and turns with it
        let flare = if wanted && power > 0.0 { (1.0 - power / 0.4).max(0.0) } else { 0.0 };
        if flare > 0.0 {
            let large = if dragon { 0.24 } else { 0.15 };
            s.canvas.spot(true, *mouth + *out * 0.07, large * (1.3 - 0.6 * flare), if blue { PALE } else { rgb(2.2, 1.3, 0.5) } * flare);
        }
        if was > 0.0 && power <= 0.0 {
            // the last of it is a curl of smoke
            soot(s.fx, *mouth, *out * 0.2 + Vec3::Y * 0.5, 0.24);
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
            let twin = t.stats.ending == Some(Ending::TwinWalls);
            let from: Vec<Vec3> = if twin {
                // (the burner in front feeds the wall it looks at, the one behind it the other, each as wide as the tower)
                let mouth = mouths.get(n).unwrap_or(&mouths[0]).0;
                let side = ahead.cross(Vec3::Y) * 0.26;
                vec![mouth - side, mouth + side]
            } else {
                mouths.iter().map(|m| m.0).collect()
            };
            // (they are open at the top, and the nozzles of the others in front)
            let ring = (twin && n == 1).then_some(foot);
            keeps_wall(s, &from, (if twin { Vec3::Y } else { ahead }, ahead), ring, (wall, way), power, blue);
        }
        return;
    }
    // where it pointed a moment ago: the end of the flame is still there
    let (going, dt) = (s.going, s.dt);
    let kept = s.fx.kept.entry(t.id).or_default();
    let late = if was <= 0.0 { ahead } else { Vec3::new(kept[2], 0.0, kept[3]).lerp(ahead, 1.0 - (-LAGS * dt).exp()) };
    if !around {
        (kept[2], kept[3]) = (late.x, late.z);
    } else if going && dt > 0.0 {
        // or how fast it turns, in radians a second
        let at = mouths[0].1.x.atan2(mouths[0].1.z);
        let fast = if was <= 0.0 { 0.0 } else { ((at - kept[2] + PI).rem_euclid(TAU) - PI) / dt };
        (kept[2], kept[3]) = (at, kept[3] + (fast - kept[3]) * 0.2);
    }
    let turns = kept[3];
    // who it is for, and how far it goes for them: when they are gone it dies back from there
    let most = t.stats.range - 0.3;
    let target = s.b.sim.creatures.iter().find(|c| t.on.first() == Some(&c.id)).map(|c| s.b.at(c.id, c.at));
    if let Some(at) = target {
        let goal = reaches(at.distance(t.at) - (first - foot).with_y(0.0).length(), most);
        let floor = foot.y - height(s.b.sim.setup.map.cell(Hex::at(at)));
        let fast = if was <= 0.0 { 1.0 } else { 1.0 - (-8.0 * dt).exp() };
        kept[5] += (goal - kept[5]) * fast;
        kept[4] += if around { 0.0 } else { (floor - kept[4]) * fast };
    }
    let (reach, drop) = (if kept[5] > 0.0 { kept[5] } else { most }, kept[4].max(0.0));
    let flicker = flickers(s.now, t.id);
    match t.stats.ending {
        Some(Ending::Furnace) => rolls_out(s, &mouths, power),
        Some(Ending::Dragon) => breathes(s, first, (ahead, late), (reach, drop), power),
        _ if around => {
            let wild = t.stats.ending == Some(Ending::Wildfire);
            // (three fat arms that wind round it, or eight slim ones)
            let (far, bends) = if wild { (t.stats.range - 0.25, 1.25) } else { (t.stats.range - 0.5, 0.65) };
            let bend = (-turns * 0.4).clamp(-bends, bends);
            for (n, (mouth, out)) in mouths.iter().enumerate() {
                let far = far * (0.2 + 0.8 * power);
                let low = Vec3::Y * (mouth.y - foot.y - 0.14);
                // it leaves the way the mouth points, and what came out earlier has stayed behind
                let at = |part: f32| foot + Quat::from_rotation_y(bend * part) * (*mouth - foot + *out * far * part) - low * part;
                let (many, wide, big) = if wild { (13, 0.22, 0.30) } else { (6, 0.13, 0.19) };
                let burning = Burning { n: many, wide, big, own: t.id * 7 + n as u32, tint: BURNS, power };
                burns_along(s.canvas, at, &burning, s.now);
                let (long, thick) = if wild { (0.42, 0.15) } else { (0.30, 0.09) };
                jet(
                    s.canvas,
                    *mouth,
                    (at(0.12) - *mouth).normalize_or(*out) * long * power,
                    thick,
                    flickers(s.now + n as f32, t.id),
                    false,
                );
            }
            if wild {
                jumps(s);
            }
        }
        _ => {
            let far = reach * (0.25 + 0.75 * power);
            let down = Vec3::Y * (first.y - foot.y - 0.12);
            let (way, late) = (ahead * far - down, late * far - down);
            if t.level >= TOP {
                twists(s, Tongue { mouth: first, way, late, drop }, power);
            } else {
                for (n, (mouth, _)) in mouths.iter().enumerate() {
                    // two guns throw two lances of fire beside each other, one a slim cone
                    let side = (*mouth - first) * 1.1;
                    let tongue = Tongue { mouth: *mouth, way: way + side, late: late + side, drop };
                    let (n, own) = (n as u32, t.id * 7 + n as u32);
                    let burning = match mouths.len() {
                        1 => Burning { n: 7 + 2 * u32::from(t.level), wide: 0.32, big: 0.27, own, tint: BURNS, power },
                        // (they breathe in turn)
                        _ => {
                            let beat = 0.88 + 0.12 * (s.now * 11.0 + n as f32 * PI).sin();
                            Burning { n: 10, wide: 0.08, big: 0.17 * beat, own, tint: BURNS, power }
                        }
                    };
                    burns_along(s.canvas, |part| tongue.at(part), &burning, s.now);
                    jet(s.canvas, *mouth, (way + side) * 0.40, 0.10 + 0.01 * f32::from(t.level), flicker, false);
                }
            }
        }
    }
    let glow = FIRE * 0.4 * power * flicker;
    if around {
        s.canvas.pool(true, foot + Vec3::Y * 0.03, t.stats.range * 1.2, glow);
    } else {
        s.canvas.pool(true, foot + ahead * (reach + 0.3) * 0.65 * power + Vec3::Y * 0.02, t.stats.range * 0.75, glow);
    }
    // a little of it stays on the ground and burns on for a while (not so much that it seems to go on firing)
    if power > 0.8 && s.fx.chance() < s.dt * if dragon { 6.0 } else { 2.0 } {
        let side = if around { TAU * s.fx.chance() } else { (s.fx.chance() - 0.5) * t.stats.radius * 1.3 };
        let way = t.way.unit();
        let way = Pos::new(way.x * side.cos() - way.y * side.sin(), way.x * side.sin() + way.y * side.cos());
        // (near whoever it burns, not far behind them)
        let far = if around { t.stats.range * 0.95 } else { reach + (first - foot).with_y(0.0).length() };
        let spot = t.at + way * far * (0.55 + 0.45 * s.fx.chance());
        kindles(&s.b.sim, s.fx, spot);
    }
}

/// Something on the way goes on burning there.
fn kindles(sim: &Sim, fx: &mut Effects, spot: Pos) {
    let (hex, map) = (Hex::at(spot), &sim.setup.map);
    if sim.tower_at(hex).is_none() && map.cell(hex).is_some_and(Cell::walkable) {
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

/// The end of a flame gets so much of the way to where its mouth points now, in each second.
const LAGS: f32 = 11.0;

/// How far from its mouth a flame goes for whoever is that far from it: a little behind them, and not further than `most`.
fn reaches(to: f32, most: f32) -> f32 {
    (to + 0.35).clamp(0.45_f32.min(most), most)
}

/// A flame that hangs on its mouth: it goes where that turns to, its end a little later, like water from a hose.
struct Tongue {
    mouth: Vec3,
    /// To its end, as the mouth points now.
    way: Vec3,
    /// And as it did a moment ago.
    late: Vec3,
    /// So much lower it is at its end than that: it bends down to whoever it is for.
    drop: f32,
}

impl Tongue {
    /// The middle of it, `part` of its way.
    fn at(&self, part: f32) -> Vec3 {
        // (as long as ever where it bends)
        let way = self.way.lerp(self.late, part);
        self.mouth + way.normalize_or_zero() * self.way.length() * part - Vec3::Y * self.drop * part * part
    }
}

/// What burns along a way: so many flames.
struct Burning {
    n: u32,
    /// How far to the side it spreads at its end, and how large its flames are there.
    wide: f32,
    big: f32,
    /// Other flames flicker otherwise.
    own: u32,
    tint: LinearRgba,
    power: f32,
}

impl Burning {
    /// Flame `k`: how far it has burnt down, how far it has come, and a number of its own.
    fn puff(&self, k: u32, now: f32) -> (f32, f32, u32) {
        let on = now * 1.9 + (k as f32 + 0.4 * luck(self.own * 3 + k)) / self.n as f32;
        // fast out of the mouth, and then the air stops it
        (on.fract(), 1.0 - (1.0 - on.fract()).powf(1.7), self.own * 131 + k * 17 + on as u32 * 57)
    }

    /// One of them, so far from the mouth and on its way there.
    fn flame(&self, canvas: &mut Canvas, at: Vec3, far: f32, way: Vec3, (age, part, own): (f32, f32, u32)) {
        // (nothing of it lies behind the mouth, and what is still near is small)
        let size = (0.05 + self.big * part.powf(0.8) * (0.75 + 0.5 * luck(own + 2))) * (0.6 + 0.4 * self.power);
        let size = size.min(0.02 + far * 0.55);
        let along = way * (0.26 * (1.0 - 0.7 * age)).min(far * 0.5);
        let there = canvas.clear(at, size) * (self.power * 2.5).min(1.0);
        canvas.blaze(at, size, luck(own + 3) * TAU, along, age * 0.92, own, self.tint.with_alpha(0.78 * there));
        canvas.spot(true, at, size * 1.5, FIRE * (0.26 * (1.0 - age * 1.2).max(0.0) * there));
    }
}

/// All flames of it, on the way that `at` tells. They hang on its beginning: where that goes they go too.
fn burns_along(canvas: &mut Canvas, at: impl Fn(f32) -> Vec3, b: &Burning, now: f32) {
    for k in 0..b.n {
        let (age, part, own) = b.puff(k, now);
        let here = at(part);
        let way = (at(part + 0.05) - here).normalize_or_zero();
        let side = way.cross(Vec3::Y).normalize_or_zero();
        let off = (side * (luck(own) - 0.5) * 2.0 + Vec3::Y * 0.5 * luck(own + 1)) * b.wide * part;
        b.flame(canvas, here + off, here.distance(at(0.0)), way, (age, part, own));
    }
}

/// The inferno: a jet engine. White hot knots stand in the middle of it, and its turbine twists the fire round that
/// into a rope with two strands, which open up at the end like a corkscrew.
fn twists(s: &mut Stage, rope: Tongue, power: f32) {
    let (way, now) = (rope.way, s.now);
    let (side, up) = round(way.normalize_or(Vec3::NEG_Z));
    let burning = Burning { n: 26, wide: 0.0, big: 0.17, own: s.t.id * 7, tint: BURNS.mix(&rgb(3.4, 3.0, 2.6), 0.35), power };
    // (it has less room to open when they are near)
    let open = |part: f32| 0.03 + 0.40 * (way.length() / 1.6).min(1.0) * part.powf(1.5);
    for k in 0..burning.n {
        let (age, part, own) = burning.puff(k, now);
        // (it turns on while the strands run out)
        let a = now * 10.0 - part * 9.5 + (k % 2) as f32 * PI;
        let off = (side * a.cos() + up * a.sin() * 0.6) * open(part);
        let here = rope.at(part);
        // (each lies along its strand)
        let along =
            (way.normalize_or_zero() + (up * a.cos() * 0.6 - side * a.sin()) * -9.5 * open(part) / way.length()).normalize_or_zero();
        burning.flame(s.canvas, here + off, here.distance(rope.mouth), along, (age, part, own));
    }
    let flicker = flickers(now, s.t.id);
    let (hot, sheath) = (HOT * (1.1 * flicker * power), rgb(1.6, 0.70, 0.14) * (flicker * power));
    s.canvas.taper(rope.mouth, rope.at(0.62), (0.25, 0.02), sheath, sheath * 0.4);
    s.canvas.taper(rope.mouth, rope.at(0.50), (0.12, 0.01), hot, hot * 0.5);
    for k in 0..5 {
        let part = 0.07 + 0.10 * k as f32 + 0.004 * (now * 40.0 + k as f32).sin();
        s.canvas.spot(true, rope.at(part), 0.12 - 0.015 * k as f32, HOT * ((1.0 - 0.16 * k as f32) * power));
    }
    if s.fx.chance() < s.dt * 9.0 {
        soot(s.fx, rope.at(0.98), way.normalize_or_zero() * 0.5 + Vec3::Y * 0.9, 0.42);
    }
}

/// The dragon: a stream that lashes, with great balls of fire where it ends, black smoke, and embers over it all.
fn breathes(s: &mut Stage, mouth: Vec3, (ahead, late): (Vec3, Vec3), (reach, drop): (f32, f32), power: f32) {
    let (t, now) = (s.t, s.now);
    let far = reach * power * (2.0 - power);
    let side = ahead.cross(Vec3::Y);
    let down = Vec3::Y * (mouth.y - s.at.y - 0.12);
    let tongue = Tongue { mouth, way: ahead * far - down, late: late * far - down, drop };
    // where the stream is at so much of its way, that long after it came out
    let at = |part: f32| tongue.at(part) + side * (now * 6.5 - part * 4.6).sin() * 0.30 * far * 0.5 * part * part;
    // first it draws breath
    if power < 0.5 {
        for _ in 0..many(s.fx, s.dt * 70.0, 4) {
            let from = mouth + ahead * 0.35 + s.fx.any() * 0.32;
            let speed = (mouth - from) / 0.2;
            s.fx.bit(Bit { at: from, speed, drag: 0.0, life: 0.2, size: (0.04, 0.02), colour: EMBER * 4.0, streak: 0.05, ..default() });
        }
    }
    let flicker = flickers(now, t.id);
    let stream = Burning { n: 18, wide: 0.20, big: 0.26, own: t.id * 7, tint: BURNS, power };
    burns_along(s.canvas, at, &stream, now);
    // where it ends it rolls up into balls, darker and redder
    let balls = Burning { n: 13, wide: 0.0, big: 0.46, own: t.id * 7 + 3, tint: rgb(1.7, 0.85, 0.60), power };
    for k in 0..balls.n {
        let (age, part, own) = balls.puff(k, now * 0.62);
        let spread = (side * (luck(own) - 0.5) * 1.7 + Vec3::Y * 0.4 * luck(own + 1)) * (0.25 + 0.5 * part) * far * 0.45;
        let here = at(0.62 + 0.36 * part) + spread + Vec3::Y * 0.25 * age;
        balls.flame(s.canvas, here, far * 0.7, Vec3::ZERO, (age, 0.45 + 0.55 * part, own));
    }
    // white hot where it leaves the throat
    let out = (at(0.1) - mouth).normalize_or(ahead);
    s.canvas.taper(mouth, at(0.34), (0.17, 0.03), HOT * (1.2 * power * flicker), HOT * (0.3 * power));
    jet(s.canvas, mouth, out * 0.42, 0.26, flicker, false);
    let light = at(0.75).with_y(s.at.y + 0.04);
    s.canvas.pool(true, light, far * 0.55, FIRE * 0.5 * power * flicker);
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
    // a ring of flames at a time, which rolls outwards together
    let kept = s.fx.kept.entry(t.id).or_default();
    let before = kept[1];
    kept[1] = (before + s.dt * 1.45).fract();
    if kept[1] < before {
        kept[4] = (kept[4] + 1.0) % 1000.0;
    }
    let (part, round) = (kept[1], kept[4] as u32);
    let far = 0.5 + (t.stats.range - 0.5) * power * (1.0 - (1.0 - part).powf(1.4));
    let ring =
        Burning { n: 24, wide: 0.0, big: 0.34 * (1.0 + 0.2 * heat), own: t.id * 7, tint: BURNS.mix(&rgb(3.4, 3.1, 3.2), heat), power };
    for k in 0..ring.n {
        let own = round * 101 + k * 17;
        let a = (k as f32 + 0.5 * luck(own + 5) + luck(round) * 3.0) / ring.n as f32 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let at = floor(&s.b.sim.setup.map, s.at + out * far) + Vec3::Y * (0.12 + 0.06 * part);
        ring.flame(s.canvas, at, far, out * 0.3, (part, 0.25 + 0.75 * part, own));
    }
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

/// How far from the middle of the Twin Walls the nozzles at its foot are.
const RING: f32 = 0.56;
/// So far to each side of its middle a wall goes: from one side of the way to the other.
const HALF: f32 = 0.56;
/// The rows of flames in it, as parts of how far it burns before and behind its middle: how far out each is, how many
/// flames are in it and how tall they are. It is highest in the middle, and outside one sees who walks in.
const ROWS: [(f32, u32, f32); 5] = [(-0.80, 8, 0.58), (-0.42, 9, 0.74), (0.42, 9, 0.74), (0.80, 8, 0.58), (0.0, 11, 1.0)];

/// Each of the mouths feeds its own half of a wall that stands across their way. It burns as far to each side as it
/// harms, but low. It opens from its middle. What feeds it leaves the mouths in the direction `out`; the tower looks to
/// the `front`.
fn keeps_wall(
    s: &mut Stage,
    mouths: &[Vec3],
    (out, front): (Vec3, Vec3),
    ring: Option<Vec3>,
    (wall, way): (Pos, Pos),
    power: f32,
    blue: bool,
) {
    let (t, now, dt) = (s.t, s.now, s.dt);
    let foot = world(wall, height(s.b.sim.setup.map.cell(Hex::at(wall))) + 0.03);
    let across = Vec3::new(way.across().x, 0.0, way.across().y);
    let along = Vec3::new(way.x, 0.0, way.y);
    let (there, open) = ((power * 2.5).min(1.0), ((power - 0.35) / 0.65).max(0.0));
    // whoever is in it feeds it
    let fed = if t.on.is_empty() { 1.0 } else { 1.15 };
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
        let goal = place(end + 0.5 * half) + Vec3::Y * 0.06;
        if let Some(tower) = ring {
            // not over the tower itself: the ring round its foot throws it from the side where the wall is
            if n == 0 {
                let goal = place(end * 0.5) + Vec3::Y * 0.06;
                let side = (goal - tower).with_y(0.0).normalize_or(front);
                let from = tower + side * RING + Vec3::Y * 0.17;
                let over = |part: f32| from.lerp(goal, part * there) + Vec3::Y * (part * there * PI).sin() * 0.55;
                let stream = Burning { n: 14, wide: 0.07, big: 0.15, own: t.id * 7, tint: BURNS, power };
                burns_along(s.canvas, over, &stream, now);
                jet(s.canvas, from, (over(0.2) - from).normalize_or(Vec3::Y) * 0.22 * there, 0.09, flicker, false);
            }
            continue;
        }
        // it goes where the mouth points, and bends down to its half of the wall
        let bend = mouth + out * mouth.distance(goal) * 0.45;
        let at = |part: f32| {
            let part = part * there;
            mouth.lerp(bend, part).lerp(bend.lerp(goal, part), part)
        };
        let burning = Burning { n: 8, wide: 0.10, big: 0.12, own: t.id * 7 + n as u32 + wall.x as u32, tint: BURNS, power };
        burns_along(s.canvas, at, &burning, now);
        jet(s.canvas, mouth, (at(0.2) - mouth).normalize_or(out) * 0.30 * there, 0.10, flicker, false);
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
    // the ground glows as far as it burns, and most in the middle
    let deep = t.stats.radius * open;
    let (glow, seam) = if blue { (rgb(0.16, 0.24, 1.9), rgb(0.45, 0.9, 2.6)) } else { (FIRE, rgb(1.5, 0.62, 0.10)) };
    s.canvas.strip(true, place(-1.0), place(1.0), 2.5 * deep, glow * (0.42 * flicker), glow * (0.42 * flicker));
    s.canvas.strip(true, place(-1.0), place(1.0), 0.9 * deep, glow * (0.7 * flicker), glow * (0.7 * flicker));
    s.canvas.strip(true, place(-1.0), place(1.0), 0.10, seam, seam);
    s.canvas.pool(true, place(0.0) + Vec3::Y * 0.02, 1.0 * open, glow * 0.35);
    for (row, (off, n, tall)) in ROWS.into_iter().enumerate() {
        for k in 0..n {
            let own = k * 31 + row as u32 * 77 + t.id;
            let on = now * (1.5 + 0.5 * luck(own)) + luck(own + 1);
            let (part, own) = (on.fract(), own + on as u32 * 101);
            let x = (k as f32 + 0.5 + 0.5 * (luck(own + 2) - 0.5)) / n as f32 * 2.0 - 1.0;
            // (no two of them stand in a line)
            let foot = place(x) + along * (off + (0.10 + 0.55 * off.abs()) * (luck(own + 4) - 0.5)) * deep;
            // (a wave runs through it)
            let tall = tall * (0.9 + 0.14 * (x * 5.0 - now * 6.0).sin()) * fed * (0.6 + 0.4 * open);
            if blue {
                sears(s.canvas, foot, tall * (0.75 + 0.5 * luck(own)), part, now + own as f32);
                continue;
            }
            let size = (0.125 + 0.05 * luck(own)) * tall;
            let at = foot + Vec3::Y * size * (0.7 + 0.5 * part);
            let thick = 0.85 * s.canvas.clear(at, size);
            s.canvas.blaze(at, size, 0.0, Vec3::Y * size * 0.8, 0.08 + 0.84 * part, own, BURNS.with_alpha(thick));
        }
    }
    if s.fx.chance() < dt * 7.0 * fed {
        let at = place(s.fx.between(-1.0, 1.0)) + along * s.fx.between(-0.6, 0.6) * deep + Vec3::Y * 0.2;
        s.fx.sparks(at, 1, 0.9, if blue { BLUE * 2.0 } else { FIRE });
    }
}

/// A flame of the blue wall, `part` of its short time after it leapt up: white hot at its foot, blue above that, and
/// violet where it ends.
fn sears(canvas: &mut Canvas, foot: Vec3, tall: f32, part: f32, own: f32) {
    // up at once, and then it is torn off
    let up = (part * 5.0).min(1.0) * (1.0 - part * part * 0.6);
    let bright = (part * 8.0).min(1.0) * (1.0 - part).sqrt() * 1.5 * canvas.clear(foot, 0.1).max(0.7);
    // (it stands up in the picture, or it would be a dot for who looks down on it)
    let tip = foot + (canvas.facing(0.16 * (own * 7.0).sin(), 0.50) + Vec3::Y * 0.10) * tall * (0.45 + 0.55 * up);
    canvas.tongue(foot, tip, 0.13 * (0.6 + 0.4 * tall), rgb(0.12, 0.42, 2.6) * bright, rgb(0.42, 0.14, 1.7) * bright);
    canvas.tongue(foot, foot.lerp(tip, 0.6), 0.065, rgb(0.75, 1.3, 2.4) * bright, rgb(0.08, 0.40, 2.2) * bright);
    canvas.spot(true, foot, 0.045 + 0.03 * tall, PALE * (0.35 * bright));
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
        let t = Tongue { mouth: Vec3::Y, way: Vec3::NEG_Z * 2.0, late: Vec3::X * 2.0, drop: 0.0 };
        assert_eq!(t.at(0.0), Vec3::Y);
        // near the mouth it goes where that points, and at its end where it did
        assert!((t.at(0.05) - t.at(0.0)).normalize().dot(Vec3::NEG_Z) > 0.99);
        assert!(t.at(1.0).distance(Vec3::Y + Vec3::X * 2.0) < 0.001);
        assert_eq!(Tongue { drop: 0.3, ..t }.at(1.0).y, t.at(1.0).y - 0.3);
        assert!((1..10).all(|i| (t.at(i as f32 / 10.0).distance(Vec3::Y) - i as f32 / 5.0).abs() < 0.001), "as long as ever");
        let b = Burning { n: 8, wide: 0.3, big: 0.3, own: 4, tint: BURNS, power: 1.0 };
        for k in 0..8 {
            let (age, part, _) = b.puff(k, 3.21);
            assert!((0.0..1.0).contains(&age) && part >= age && part <= 1.0);
        }
    }

    #[test]
    fn a_flame_ends_a_little_behind_whoever_it_is_for() {
        assert!(reaches(0.8, 1.6) > 0.8 && reaches(0.8, 1.6) < 1.3);
        assert_eq!((reaches(5.0, 1.6), reaches(0.0, 1.6)), (1.6, 0.45));
    }

    #[test]
    fn a_wall_burns_nearly_as_far_as_it_harms() {
        let out: Vec<f32> = ROWS.iter().map(|r| r.0.abs()).collect();
        assert!(out.iter().any(|o| *o >= 0.8) && out.iter().all(|o| *o < 1.0));
        // and the further out the lower
        assert!(ROWS.iter().all(|a| ROWS.iter().all(|b| a.0.abs() <= b.0.abs() || a.2 <= b.2)));
    }
}
