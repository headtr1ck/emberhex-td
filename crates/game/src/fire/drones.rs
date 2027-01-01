//! The drones of the drone pad: they shoot from where they hover, with small quick darts from both their guns.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::*;
use game3_sim::sim::{DT, Drone, Sim};

use super::{aim, luck, round, way};
use crate::battle::Battle;
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const MINT: LinearRgba = LinearRgba::rgb(0.22, 1.0, 0.62);
const PALE: LinearRgba = LinearRgba::rgb(0.45, 1.0, 0.72);

/// How far beside its muzzle each of its guns ends, as its model has them.
const GUNS: [Vec3; 2] = [Vec3::new(-0.021, 0.0, 0.0), Vec3::new(0.021, 0.0, 0.0)];
/// How fast darts fly.
const FAST: f32 = 12.0;
/// So long a bomb falls, in seconds, and so close its victim must be, as in the rules.
const FALLS: f32 = 0.30;
const NEAR: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Plain(u8),
    Swarm,
    Hunters,
    Bombers,
}

fn style(sim: &Sim, d: &Drone) -> Style {
    match sim.tower(d.tower) {
        Some(t) if t.level < TOP => Style::Plain(t.level),
        Some(t) => [Style::Swarm, Style::Hunters, Style::Bombers][usize::from(path(t.form))],
        None => Style::Plain(1),
    }
}

/// How far from whoever it shoots at a drone is seen at least. (The rules have it closer, where health bars and
/// creatures would hide it and all it does.) Those that drop bombs hover right above.
pub fn keeps(sim: &Sim, d: &Drone) -> f32 {
    if style(sim, d) == Style::Bombers { 0.0 } else { 1.0 }
}

/// How much of its way down a bomb has behind it, when it goes off in so many seconds.
fn fallen(waits: f32) -> f32 {
    let part = 1.0 - (waits / FALLS).clamp(0.0, 1.0);
    part * part
}

/// What is seen of a drone just before it fires.
pub fn readies(canvas: &mut Canvas, b: &Battle, d: &Drone, place: &Transform, gun: &Transform) {
    let Some(c) = d.target.and_then(|id| b.sim.creatures.iter().find(|c| c.id == id)) else { return };
    let waits = (d.waits() - b.part * DT).max(0.0);
    match style(&b.sim, d) {
        Style::Hunters => {
            // light gathers before its nose
            let full = 1.0 - (waits / 0.38).clamp(0.0, 1.0);
            let at = *gun * Vec3::new(0.0, 0.0, -0.03);
            canvas.spot(true, at, 0.03 + 0.07 * full, MINT * (2.0 * full));
            canvas.spot(true, at, 0.05 * full, PALE * (2.0 * full));
            for k in 0..4 {
                let a = k as f32 / 4.0 * TAU + full * 3.0;
                let off = gun.rotation * Vec3::new(a.cos(), a.sin(), -0.3) * 0.20 * (1.0 - full);
                canvas.taper(at + off * 1.5, at + off * 0.6, (0.0, 0.03), MINT * 0.2, PALE * (1.8 * full * (1.0 - full) * 4.0));
            }
        }
        Style::Bombers => {
            // the bomb hangs under it, and lets go in time to be down when it should
            let hung = *place * Vec3::new(0.0, -0.07, 0.0);
            let near = Pos::distance(c.at, d.at) < NEAR;
            let part = if near { fallen(waits) } else { 0.0 };
            // (there is a new one after a while)
            let grown = (1.0 - (waits - FALLS) * 3.0).clamp(0.0, 1.0);
            let to = aim(b, b.at(c.id, c.at));
            bomb(canvas, hung, to, part, grown);
        }
        _ => {}
    }
}

fn bomb(canvas: &mut Canvas, from: Vec3, to: Vec3, part: f32, big: f32) {
    let at = from.lerp(to, part);
    if part > 0.0 {
        // two lines of light from its fins
        let (side, _) = round((to - from).normalize_or(Vec3::NEG_Y));
        let tail = from.lerp(to, (part - 0.35).max(0.0));
        for x in [-0.05, 0.05] {
            canvas.taper(tail + side * x * 0.4, at + side * x, (0.0, 0.035), MINT * 0.1, MINT * 2.2);
        }
        canvas.pool(true, to.with_y(to.y.min(0.24)), 0.16 + 0.30 * (1.0 - part), MINT * (0.9 * part));
    }
    canvas.stamp(false, Look::Shard, at, 0.10 * big, 0.6, LinearRgba::new(0.02, 0.05, 0.04, 1.0));
    canvas.spot(true, at, 0.07 * big, MINT * 2.2);
    canvas.spot(true, at, 0.03 * big, PALE * 2.4);
}

/// `gun` is where the middle of its two guns ends, and points where they do.
pub fn fires(fx: &mut Effects, sim: &Sim, d: &Drone, gun: Transform, to: Vec3) {
    let moves = Moves { id: d.id, first: gun.translation };
    let [left, right] = GUNS.map(|g| gun * g);
    match style(sim, d) {
        // one gun, and the other the next time; from the second level on both at once, twice
        Style::Plain(1) => tracers(fx, &[if luck(sim.ticks + d.id) < 0.5 { left } else { right }], moves, to, 1),
        Style::Plain(2) => tracers(fx, &[left, right], moves, to, 2),
        Style::Plain(_) => braid(fx, [left, right], moves, to),
        Style::Swarm => {
            // one gun after the other, again and again
            let guns = if luck(sim.ticks + d.id) < 0.5 { [left, right] } else { [right, left] };
            stings(fx, guns, moves, to);
        }
        Style::Hunters => harpoon(fx, left.lerp(right, 0.5), moves, to),
        // (its bomb goes off by itself: see `bombed`)
        Style::Bombers => {}
    }
}

/// Whether a drone has just let go of a bomb that goes off there.
pub fn dropped(sim: &Sim, at: Pos, radius: f32) -> bool {
    sim.drones.iter().any(|d| {
        let pad = sim.tower(d.tower).filter(|t| t.stats.radius == radius);
        pad.is_some_and(|t| style(sim, d) == Style::Bombers && d.waits() > 1.0 / t.stats.rate - 0.2 && d.at.distance(at) < NEAR + 0.2)
    })
}

/// A bomb of a drone goes off: a green ring that runs out as far as it does harm, and in it a small fire. The one it
/// hit is seen all the time.
pub fn bombed(fx: &mut Effects, at: Vec3, radius: f32) {
    let ground = at.y < 0.5;
    let low = at.with_y(if ground { at.y.max(OVER) } else { at.y });
    let turn = fx.chance() * TAU;
    fx.bit(Bit { at, life: 0.10, size: (radius * 0.55, 0.12), colour: PALE * 1.8, look: Look::Star, turn, ..default() });
    fx.flames(at, 1, radius * 0.42, FIRE);
    fx.show(0.36, move |canvas, t| {
        let far = radius * (0.2 + 0.8 * (1.0 - (1.0 - t).powi(3)));
        let there = (1.0 - t) * (1.0 - t);
        // it is cut in six, and turns as it goes
        for n in 0..6 {
            let a = turn + n as f32 / 6.0 * TAU + t * 0.8;
            let point = |i: usize| {
                let (z, x) = (a + i as f32 * 0.13).sin_cos();
                (low + Vec3::new(x, 0.0, z) * far, 0.075 * (0.3 + (i as f32 / 6.0 * PI).sin()), MINT * (2.4 * there))
            };
            canvas.glow(6, point);
        }
        canvas.pool(true, low, far, MINT * (0.30 * there));
    });
    for n in 0..5 {
        let a = turn + (n as f32 + fx.chance()) / 5.0 * TAU;
        let speed = Vec3::new(a.cos(), 0.7, a.sin()) * fx.between(1.6, 2.6);
        fx.bit(Bit { at, speed, fall: 6.0, life: 0.4, size: (0.06, 0.02), colour: MINT * 3.4, streak: 0.06, ..default() });
    }
    if ground {
        fx.smoke(at, 1, radius * 0.45, LinearRgba::new(0.05, 0.06, 0.06, 0.4));
        fx.mark(Look::Soot, at, radius * 0.5, LinearRgba::new(0.006, 0.008, 0.008, 0.6), 4.0);
    }
}

/// It flies on while it fires: what leaves its guns a moment later leaves from where they are by then.
#[derive(Clone, Copy)]
struct Moves {
    id: u32,
    first: Vec3,
}

impl Moves {
    /// How far they are now from where they were at first.
    fn now(self, canvas: &Canvas) -> Vec3 {
        canvas.guns.get(&self.id).map_or(Vec3::ZERO, |at| *at - self.first)
    }
}

fn hit(fx: &mut Effects, at: Vec3, big: f32) {
    let turn = fx.chance() * PI;
    fx.bit(Bit { at, life: 0.10, size: (0.20 * big, 0.05), colour: MINT.mix(&PALE, 0.5) * 2.8, look: Look::Star, turn, ..default() });
    fx.sparks(at, 1, 1.2, MINT);
}

/// Fire at the end of a gun: a tongue ahead, and a star that one sees from far above too.
fn flares(canvas: &mut Canvas, gun: Vec3, way: Vec3, age: f32, big: f32) {
    let there = way::fades(age, 0.07);
    if there > 0.0 {
        canvas.taper(gun - way * 0.07, gun + way * 0.24 * big, (0.11 * big, 0.0), PALE * (3.4 * there), MINT * (1.6 * there));
        canvas.stamp(true, Look::Star, gun, 0.13 * big, 0.6, MINT.mix(&PALE, 0.6) * (2.8 * there));
    }
}

/// Levels 1 and 2: a tracer out of each of these guns, `volleys` times. It draws a line from the gun to whoever it is
/// for, and that is still seen for a moment. One pricks; two go in side by side and tear a cross.
fn tracers(fx: &mut Effects, guns: &[Vec3], moves: Moves, to: Vec3, volleys: usize) {
    const NEXT: f32 = 0.085;
    const STAYS: f32 = 0.15;
    let guns = guns.to_vec();
    let way = (to - guns[0]).normalize_or(Vec3::NEG_Z);
    let (side, _) = round(way);
    let whole = guns[0].distance(to);
    let time = whole / FAST;
    let life = time + STAYS + NEXT * (volleys - 1) as f32;
    let two = guns.len() > 1;
    fx.show(life, move |canvas, part| {
        let moved = moves.now(canvas);
        for v in 0..volleys {
            let age = part * life - NEXT * v as f32;
            if age < 0.0 {
                continue;
            }
            let on = (age / time).min(1.0);
            let left = way::fades((age - time).max(0.0), STAYS);
            for (n, gun) in guns.iter().enumerate() {
                flares(canvas, *gun + moved, way, age, if two { 0.75 } else { 1.0 });
                let gun = *gun + moved;
                // (two part a little, or one would see only one)
                let goal = to + side * if two { 0.09 * (n as f32 * 2.0 - 1.0) } else { 0.0 };
                let at = |x: f32| gun.lerp(goal, x);
                canvas.taper(at(0.0), at(on), (0.012, 0.045), MINT * (0.3 * left), MINT * (1.8 * left));
                if on < 1.0 {
                    let tail = (on - 0.55 / whole).max(0.0);
                    let slim = if two { 0.085 } else { 0.11 };
                    canvas.glow(8, |i| {
                        let x = i as f32 / 8.0;
                        (at(tail + (on - tail) * x), slim * x * (1.0 - x.powi(5)) * 1.6, MINT.mix(&PALE, x) * (0.6 + 3.4 * x))
                    });
                }
            }
            let there = way::fades(age - time, 0.13);
            if there > 0.0 {
                let far = 0.16 + 0.22 * way::bursts((age - time) / 0.10);
                let light = MINT.mix(&PALE, there) * (3.0 * there);
                if two {
                    // through and out on the other side, one across the other
                    for x in [-1.0, 1.0] {
                        let half = (way.with_y(0.0).normalize_or(Vec3::X) + side * x * 0.9) * far;
                        way::splinter(canvas, to + half, to - half * 0.7, 0.10, light);
                    }
                } else {
                    way::fan(canvas, to, way, 3, 1.5, (far * 0.3, far + 0.10), 0.10, light);
                }
            }
        }
    });
    for v in 0..volleys {
        fx.after(time + NEXT * v as f32, move |fx| hit(fx, to, if two { 0.8 } else { 1.1 }));
    }
}

/// Swarm: five small stings, by turns from the left and the right gun. Each swings out to its own side, and all of
/// them come together again in whoever they are for.
fn stings(fx: &mut Effects, guns: [Vec3; 2], moves: Moves, to: Vec3) {
    const NEXT: f32 = 0.032;
    let way = (to - guns[0]).normalize_or(Vec3::NEG_Z);
    let (side, up) = round(way);
    let whole = guns[0].distance(to);
    let time = whole / (FAST * 0.9);
    let life = time + 4.0 * NEXT + 0.10;
    // (which gun is on which side)
    let first = (guns[0] - guns[1]).dot(side).signum();
    let mut left_at = [None; 5];
    fx.show(life, move |canvas, part| {
        let moved = moves.now(canvas);
        for n in 0..5 {
            let age = part * life - NEXT * n as f32;
            if age < 0.0 {
                continue;
            }
            let (gun, x) = (guns[n % 2], if n % 2 == 0 { first } else { -first });
            flares(canvas, gun + moved, way, age, 0.6);
            let gun = gun + *left_at[n].get_or_insert(moved);
            let bend = side * x * (0.16 + 0.03 * n as f32) + up * 0.05 * (n as f32 - 2.0);
            let fly = way::Way { from: gun, to, bend, time, luck: 0.0 };
            let on = age / time;
            if (0.0..1.0).contains(&on) {
                canvas.glow(6, |i| {
                    let k = i as f32 / 6.0;
                    let wide = 0.09 * (PI * k * k).sin().max(0.0);
                    (fly.at((on - 0.30 / whole * (1.0 - k)).max(0.0)), wide, MINT.mix(&PALE, k * k) * (0.4 + 3.2 * k))
                });
            }
            let there = way::fades(age - time, 0.10);
            if there > 0.0 {
                canvas.stamp(true, Look::Star, to + (side * x + up * (n as f32 - 2.0) * 0.6) * 0.08, 0.12, n as f32, PALE * (2.6 * there));
            }
        }
    });
    fx.after(time, move |fx| hit(fx, to, 0.7));
}

/// Level 3: two darts that wind round each other, and the threads they leave behind them make a braid.
fn braid(fx: &mut Effects, guns: [Vec3; 2], moves: Moves, to: Vec3) {
    let from = guns[0].midpoint(guns[1]);
    let way = to - from;
    let (side, up) = round(way.normalize_or(Vec3::NEG_Z));
    let whole = way.length();
    let time = whole / FAST + 0.02;
    let life = time + 0.20;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let on = (age / time).min(1.0);
        let moved = moves.now(canvas);
        for turn in [0.0, PI] {
            let at = |x: f32| {
                let (sin, cos) = (turn + x * whole * 1.5 * TAU).sin_cos();
                // (they leave their guns, and meet where they hit)
                from + moved * (1.0 - x) + way * x + (side * cos + up * sin) * (0.02 + 0.075 * (x * PI).sin())
            };
            let left = (1.0 - (age - time).max(0.0) / 0.20).powi(2);
            const N: usize = 14;
            canvas.glow(N, |i| {
                let x = i as f32 / N as f32 * on;
                let new = 1.0 - ((on - x) * whole / 1.4).min(1.0);
                (at(x), 0.045, MINT * (left * (0.25 + 1.5 * new * new)))
            });
            if on < 1.0 {
                let back = |far: f32| at((on - far / whole.max(0.3)).max(0.0));
                canvas.taper(back(0.26), back(0.07), (0.01, 0.085), MINT * 1.2, PALE * 3.2);
                canvas.taper(back(0.07), at(on), (0.085, 0.0), PALE * 3.2, PALE * 3.2);
            }
        }
        let hit = (age - time) / 0.20;
        if hit > 0.0 {
            // a knot that comes undone
            way::hoop(canvas, to, 0.07 + 0.20 * hit.sqrt(), 12, 0.0, 0.05, MINT * (2.6 * (1.0 - hit) * (1.0 - hit)));
        }
        let blink = 1.0 - age / 0.05;
        if blink > 0.0 {
            guns.iter().for_each(|g| flares(canvas, *g + moved, way / whole, age, 0.9));
        }
    });
    fx.after(time, move |fx| hit(fx, to, 1.4));
}

/// Hunters: one heavy dart with rings behind it, that goes in and stays there for a moment.
fn harpoon(fx: &mut Effects, first: Vec3, moves: Moves, to: Vec3) {
    let way = (to - first).normalize_or(Vec3::NEG_Z);
    let (side, up) = round(way);
    let whole = first.distance(to);
    let fly = whole / 15.0;
    let life = 0.34;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        // (its star and its wake hang on the gun)
        let from = first + moves.now(canvas);
        let star = way::fades(age, 0.10);
        if star > 0.0 {
            canvas.stamp(true, Look::Star, from, 0.06 + 0.18 * star, 0.0, MINT * (2.8 * star));
        }
        let on = (age / fly).min(1.0);
        let tip = from.lerp(to, on) + way * if on >= 1.0 { 0.08 } else { 0.0 };
        let left = (1.0 - (age - fly).max(0.0) / (life - fly)).powi(2);
        // the shaft, with barbs at its head
        // (as much of it as has left the gun)
        let tail = tip - way * (whole * on).min(0.50);
        canvas.taper(tail, tip, (0.04, 0.11), MINT * (1.2 * left), MINT * (3.0 * left));
        canvas.taper(tail, tip, (0.015, 0.05), PALE * (1.5 * left), PALE * (3.4 * left));
        for x in [-1.0, 1.0] {
            canvas.taper(tip, tip - way * 0.13 + side * 0.13 * x, (0.06, 0.0), PALE * (2.4 * left), MINT * left);
        }
        // its wake: a thread that unwinds
        let steps = (whole * 20.0) as usize + 4;
        let point = |i: usize| {
            let x = i as f32 / steps as f32 * on;
            let (sin, cos) = (x * whole * 2.2 * TAU).sin_cos();
            from.lerp(to, x) + (side * cos + up * sin) * (0.02 + 0.09 * part) * (x * 6.0).min(1.0)
        };
        let light = MINT * (1.3 * (1.0 - part).powi(2));
        canvas.glow(steps, |i| (point(i), 0.032, light));
    });
    fx.after(fly, move |fx| {
        hit(fx, to, 2.0);
        for _ in 0..4 {
            let speed = way * fx.between(1.5, 3.5) + fx.any() * 1.2;
            fx.bit(Bit { at: to, speed, fall: 5.0, life: 0.28, size: (0.06, 0.02), colour: MINT * 3.6, streak: 0.06, ..default() });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bomb_is_down_when_it_goes_off() {
        assert_eq!((fallen(1.0), fallen(FALLS), fallen(0.0)), (0.0, 0.0, 1.0));
        assert!(fallen(FALLS / 2.0) < 0.5, "it gets faster");
    }
}
