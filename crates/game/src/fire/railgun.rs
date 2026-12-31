//! The railgun: its rails load from back to front, and then there is a lance through everything in a line, at
//! once, which tears the air on its way.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::{Built, Event};

use super::{Stage, aim, hoop, luck, round};
use crate::battle::Battle;
use crate::board::world;
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const WHITE: LinearRgba = LinearRgba::rgb(1.0, 0.93, 0.74);
const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
const COPPER: LinearRgba = LinearRgba::rgb(1.0, 0.30, 0.07);

/// How long it glows after a shot, in seconds.
const COOLS: f32 = 0.75;

/// Which of its looks a railgun has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Plain(u8),
    Lance,
    Twin,
    Breaker,
}

fn style(t: &Built) -> Style {
    match path(t.form) {
        _ if t.level < TOP => Style::Plain(t.level),
        0 => Style::Lance,
        1 => Style::Twin,
        _ => Style::Breaker,
    }
}

/// So long it loads for a shot if it fires every `every` seconds.
fn loads(every: f32) -> f32 {
    (every * 0.62).min(0.95)
}

/// And so long what a shot leaves in the air may be seen, at `most`: it is gone before the next one loads.
fn rests(every: f32, most: f32) -> f32 {
    (every - loads(every)).min(most)
}

/// How far it is loaded, from 0 to 1, when it fires every `every` seconds and has to wait so long still.
/// The first part of the time it only cools.
fn loaded(waits: f32, every: f32) -> f32 {
    1.0 - (waits / loads(every)).clamp(0.0, 1.0)
}

/// Its rails between two shots: they cool, and load for the next one from back to front.
pub fn charges(s: &mut Stage) {
    let (waits, every, style) = (s.waits(), 1.0 / s.t.stats.rate, style(s.t));
    let muzzles = if s.muzzles.is_empty() { vec![s.muzzle()] } else { s.muzzles.clone() };
    let Stage { b, t, ahead, now, canvas, .. } = s;
    let (ahead, now) = (*ahead, *now);
    let (side, up) = round(ahead);
    // with nobody there it stays loaded, and only glimmers
    let (full, strong) = if b.sim.sees(t) { (loaded(waits, every), 1.0) } else { (loaded(waits, every), 0.32 + 0.08 * (now * 2.2).sin()) };
    let hot = if waits > 0.0 { (1.0 - (every - waits) / COOLS).clamp(0.0, 1.0) } else { 0.0 };
    let (long, apart, steps) = match style {
        Style::Plain(1) => (0.50, 0.040, 5),
        Style::Plain(2) => (0.58, 0.045, 6),
        Style::Plain(_) => (0.68, 0.050, 7),
        Style::Lance => (0.95, 0.050, 9),
        Style::Twin => (0.68, 0.030, 6),
        Style::Breaker => (0.62, 0.085, 5),
    };
    for (n, tip) in muzzles.iter().enumerate() {
        let back = *tip - ahead * long;
        let tint = if style == Style::Twin && n == 1 { COPPER } else { GOLD };
        for k in 0..steps {
            let (from, to) = (k as f32 / steps as f32, (k as f32 + 0.72) / steps as f32);
            // each lights up brightly and then stays on
            let since = full * (steps as f32 + 0.6) - k as f32;
            let lit = if since <= 0.0 { 0.0 } else { (since * 2.5).min(1.0) * (0.8 + 1.6 * (1.0 - since).max(0.0)) } * strong;
            // (the heat of the last shot goes out from the back as well)
            let glow = tint * (1.5 * lit) + COPPER * (1.5 * hot * hot * (0.35 + 0.65 * to));
            for x in [-apart, apart] {
                canvas.line(true, back + side * x + ahead * long * from, back + side * x + ahead * long * to, 0.045, glow, glow);
            }
            // and a coil of light closes round the barrel there
            if lit > 0.0 {
                let open = 0.12 * (1.0 - since).max(0.0);
                hoop(canvas, back + ahead * long * (from + to) * 0.5, (side, up), apart * 1.4 + 0.045 + open, 0.026, tint * (1.1 * lit));
            }
        }
        if full <= 0.0 || strong < 1.0 {
            continue;
        }
        // the front of it runs along between them, and a spark jumps across there
        let front = back.lerp(*tip, full);
        canvas.spot(true, front, 0.05 + 0.05 * full, tint * (1.2 + full));
        let jump = (luck((now * 24.0) as u32 + n as u32) - 0.5) * 0.10;
        canvas.line(true, front - side * apart, front + side * apart + ahead * jump, 0.022, WHITE * 2.4, WHITE * 2.4);
        // it is drawn in at the mouth
        let near = ((full - 0.45) / 0.55).max(0.0);
        if near > 0.0 {
            let wide = if style == Style::Lance { 0.34 } else { 0.22 };
            for k in 0..2 {
                let part = (full * 3.2 + k as f32 * 0.5).fract();
                hoop(canvas, *tip + ahead * 0.10 * part, (side, up), wide * (1.0 - part) + 0.02, 0.022, tint * (1.6 * near * part));
            }
            canvas.spot(true, *tip, 0.04 + 0.10 * near * near, WHITE * (1.8 * near));
        }
    }
}

/// Where a strand is that winds round the way.
struct Strand {
    from: Vec3,
    way: Vec3,
    side: Vec3,
    up: Vec3,
    phase: f32,
    /// Turns for each unit of the way.
    turns: f32,
}

impl Strand {
    fn at(&self, on: f32, radius: f32) -> Vec3 {
        let (sin, cos) = (self.phase + on * self.turns * TAU).sin_cos();
        self.from + self.way * on + (self.side * cos + self.up * sin) * radius
    }
}

/// Those it goes through.
fn struck(b: &Battle, t: &Built, from: Vec3, to: Vec3) -> Vec<Vec3> {
    let way = (to - from).with_y(0.0).normalize_or_zero();
    let long = (to - from).with_y(0.0).length();
    let near = |at: &Vec3, size: f32| {
        let d = (*at - from).with_y(0.0);
        (0.0..=long + 0.3).contains(&d.dot(way)) && d.cross(way).length() <= t.stats.radius + size * 0.5
    };
    let there = b.sim.creatures.iter().filter(|c| c.inside <= 0.0 && !c.under).map(|c| (c.at, c.size()));
    // (those who died of it are not among them any more)
    let dead = b.events.iter().filter_map(|e| if let Event::Died { enemy, at, .. } = e { Some((*at, enemy.spec().size)) } else { None });
    let mut all: Vec<Vec3> =
        there.chain(dead).map(|(at, size)| (aim(b, at), size)).filter(|(at, size)| near(at, *size)).map(|c| c.0).collect();
    all.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    all.truncate(6);
    all
}

/// It leaves the muzzle at `from`; `guns` are all it has.
pub fn fires(fx: &mut Effects, b: &Battle, t: &Built, from: Vec3, guns: &[Vec3], to: Vec3) {
    let style = style(t);
    let foot = world(t.at, from.y);
    let way = (to - from).normalize_or(Vec3::NEG_Z);
    let (side, up) = round(way);
    // (it jumps back at once, and the beam still comes out of it)
    let mouth = from;
    let from = from - way * 0.09;
    let rests = |most: f32| rests(1.0 / t.stats.rate, most);
    match style {
        Style::Twin => {
            let far = |a: &&Vec3, b: &&Vec3| a.distance(mouth).total_cmp(&b.distance(mouth));
            twins(fx, from, guns.iter().max_by(far).copied().unwrap_or(mouth) - way * 0.09, to, rests(0.55));
        }
        Style::Breaker => cracks(fx, from, to, rests(0.62)),
        Style::Plain(1) => needle(fx, from, to, 0.12, rests(0.58)),
        Style::Plain(2) => wake(fx, from, to, rests(0.66)),
        Style::Plain(_) => drill(fx, from, to, rests(0.8)),
        Style::Lance => spear(fx, from, to, rests(1.1)),
    }

    // the mouth: a star, and the blast to both sides of it
    let big = match style {
        Style::Plain(n) => 0.7 + 0.12 * f32::from(n),
        Style::Twin => 0.75,
        Style::Breaker => 1.1,
        Style::Lance => 1.5,
    };
    fx.bit(Bit { at: from, life: 0.13, size: (0.42 * big, 0.12), colour: WHITE * 2.6, look: Look::Star, turn: 0.4, ..default() });
    fx.flash(from.with_y(0.05), 0.9 * big, GOLD * 0.7, 0.25);
    for n in 0..6 {
        let out = side * if n % 2 == 0 { 1.0 } else { -1.0 } + up * fx.between(-0.2, 0.7) + way * fx.between(-0.1, 0.5);
        let (speed, life) = (out * fx.between(1.6, 3.4) * big, fx.between(0.12, 0.26));
        fx.bit(Bit { at: from, speed, life, size: (0.07, 0.02), colour: GOLD * 3.0, streak: 0.06, drag: 5.0, ..default() });
    }
    // and then it lets the heat out behind
    let back = foot - (from - foot).with_y(0.0) * 0.55;
    fx.after(0.12, move |fx| {
        for x in [-1.0, 1.0] {
            let speed = (side * x * 0.7 - way * 0.5 + Vec3::Y * 0.5) * big;
            let turn = fx.chance() * TAU;
            fx.bit(Bit {
                at: back + side * x * 0.08,
                speed,
                life: 0.7,
                size: (0.06, 0.24 * big),
                colour: LinearRgba::new(0.55, 0.52, 0.50, 0.30),
                light: false,
                look: Look::Smoke,
                turn,
                spin: x,
                ..default()
            });
        }
    });

    // whoever it goes through: it comes out behind them
    for at in struck(b, t, from, to) {
        let on = (at - from).dot(way).max(0.0);
        let at = at.lerp(from + way * on, 0.5);
        fx.bit(Bit {
            at,
            life: 0.16,
            size: (0.30 * big.max(0.9), 0.06),
            colour: WHITE * 2.2,
            look: Look::Star,
            turn: on * 3.0,
            ..default()
        });
        for _ in 0..3 {
            let speed = way * fx.between(2.5, 5.0) + fx.any() * 1.3 + Vec3::Y * 0.8;
            let life = fx.between(0.18, 0.36);
            fx.bit(Bit { at, speed, fall: 6.0, life, size: (0.06, 0.02), colour: GOLD * 3.6, streak: 0.06, ..default() });
        }
        if style == Style::Breaker {
            fx.shards(at, 3, 2.2, 0.07, rgb(1.5, 1.1, 0.55).with_alpha(0.95));
        }
    }
    fx.shake = fx.shake.max(if style == Style::Lance { 0.12 } else { 0.08 });
}

/// The beam itself, `age` seconds after it was there: broad at the mouth and a needle at its end. It goes out from
/// the mouth on, as if its end flew after it.
fn core(canvas: &mut Canvas, from: Vec3, to: Vec3, wide: f32, age: f32) {
    let long = from.distance(to);
    let pieces = (long * 1.6) as usize + 3;
    let on = |i: usize| i as f32 / pieces as f32;
    let there = |x: f32| 1.0 - ((age - 0.05 - 0.09 * x) / (0.10 + 0.10 * wide)).clamp(0.0, 1.0);
    if there(1.0) <= 0.0 {
        return;
    }
    let w = |x: f32| wide * (1.0 - 0.80 * x) * (0.25 + 0.75 * there(x)) * (0.35 + x * long * 3.0).min(1.0);
    canvas.glow(pieces, |i| (from.lerp(to, on(i)), w(on(i)) * 2.4, GOLD * (1.1 * there(on(i)))));
    canvas.glow(pieces, |i| (from.lerp(to, on(i)), w(on(i)) * 0.8, WHITE * (3.2 * there(on(i)))));
}

/// Level 1: a needle, which breaks into a string of glowing beads that shrink, sink and go out from the mouth on.
fn needle(fx: &mut Effects, from: Vec3, to: Vec3, wide: f32, life: f32) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    let seed = (fx.chance() * 1000.0) as u32;
    let beads = (long * 3.4) as usize + 2;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        core(canvas, from, to, wide, age);
        for k in 0..beads {
            let any = |n: usize| luck(seed + (k * 7 + n) as u32);
            let x = (k as f32 + 0.5) / beads as f32;
            let own = (age - 0.05 - 0.07 * x) / ((life - 0.12) * (0.6 + 0.4 * any(0)));
            if !(0.0..1.0).contains(&own) {
                continue;
            }
            // (they pull themselves together out of the needle)
            let half = way * (0.14 * (1.0 - own).powi(2) + 0.012) * (0.7 + 0.6 * any(1));
            let off = (side * (any(2) - 0.5) + up * (any(3) - 0.5)) * 0.10 * own - Vec3::Y * 0.16 * own * own;
            let (at, left) = (from.lerp(to, x) + off, 1.0 - own * own);
            let big = wide * (1.0 - 0.6 * x) * (0.5 + 0.5 * left);
            let colour = GOLD.mix(&COPPER, own);
            canvas.taper(at - half, at, (0.0, big), colour * (1.6 * left), colour * (2.2 * left));
            canvas.taper(at, at + half, (big, 0.0), colour * (2.2 * left), colour * (1.6 * left));
            canvas.spot(true, at, big * 0.42, WHITE * (2.4 * left * left));
        }
    });
}

/// How far to the side the bow wave has come `age` seconds after the shot, at `x` of its way: like that of a ship it
/// begins at a point, and it ends in one.
fn parted(age: f32, x: f32) -> f32 {
    let since = (age - 0.05 * x).max(0.0);
    // (it leaves the mouth in a soft bend)
    let begun = (x * 2.6).min(1.0);
    (1.0 - (-since * 5.5).exp()) * (1.0 - x).powf(0.7) * begun * begun * (3.0 - 2.0 * begun)
}

/// Level 2: a thick bolt that ploughs through the air, and a bow wave that runs off to both sides of its way, with
/// a second one behind it.
fn wake(fx: &mut Effects, from: Vec3, to: Vec3, life: f32) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let side = round(way).0;
    let steps = (long * 7.0) as usize + 6;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        core(canvas, from, to, 0.17, age);
        for (late, far, strong) in [(0.0, 0.62, 1.0), (0.07, 0.36, 0.65)] {
            let left = strong * (1.0 - part).powf(1.4) * ((age - late) / 0.04).clamp(0.0, 1.0);
            for out in [-1.0, 1.0] {
                let point = |i: usize| {
                    let x = i as f32 / steps as f32;
                    let off = far * parted(age - late, x);
                    // (it lags behind the shot, and small waves run along it)
                    let ripple = 0.025 * (x * long * 7.0 - age * 26.0).sin() * (off * 5.0).min(1.0);
                    from.lerp(to, x) + side * out * (off + ripple) - way * (off * 0.45).min(x * long)
                };
                let light = |i: usize| {
                    let x = i as f32 / steps as f32;
                    GOLD.mix(&COPPER, part) * (2.4 * left * (x * 8.0).min(1.0) * (1.0 - 0.5 * x))
                };
                let wide = |i: usize| (0.03 + 0.05 * strong) * (1.0 - 0.6 * i as f32 / steps as f32);
                canvas.glow(steps, |i| (point(i), wide(i) * 1.7, light(i) * 0.45));
                canvas.glow(steps, |i| (point(i), wide(i) * 0.6, light(i)));
            }
        }
    });
}

/// A strand of torn air that gets wider by so much, and frays.
fn unwinds(
    canvas: &mut Canvas,
    strand: &Strand,
    long: f32,
    (tight, wider): (f32, f32),
    (age, part): (f32, f32),
    width: f32,
    tint: LinearRgba,
    seed: u32,
) {
    let (out, come, spread) = ((1.0 - part) * (1.0 - part), (age / 0.06).min(1.0), 1.0 - (-age * 4.5).exp());
    // (as many pieces as its turns need)
    let steps = (long * 14.0_f32.max(strand.turns * 14.0)) as usize + 2;
    let point = |i: usize| {
        let on = long * i as f32 / steps as f32;
        let loose = (luck(seed + i as u32) - 0.5) * 0.04 * spread;
        strand.at(on, (tight + wider * spread + loose) * (on * 3.0).min(1.0)) + Vec3::Y * 0.12 * part
    };
    let bright = |i: usize| {
        let x = i as f32 / steps as f32;
        // (some of it lasts longer)
        let last = 0.45 + 0.75 * luck(seed + i as u32 / 3);
        tint * (1.7 * come * out * (1.0 - 0.6 * x) * (1.0 - part / last).max(0.0))
    };
    canvas.glow(steps, |i| (point(i), width, bright(i)));
}

/// Level 3: a drill. Three strands wound tightly round a thin core bore through the air, turn on, and spring apart.
fn drill(fx: &mut Effects, from: Vec3, to: Vec3, life: f32) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    let (phase, seed) = (fx.chance() * TAU, (fx.chance() * 1000.0) as u32);
    fx.show(life, move |canvas, part| {
        let age = part * life;
        core(canvas, from, to, 0.10, age);
        for (k, tint) in [WHITE, GOLD, COPPER].into_iter().enumerate() {
            let phase = phase + k as f32 / 3.0 * TAU - age * 16.0 * (1.0 - part);
            let strand = Strand { from, way, side, up, phase, turns: 1.5 };
            // (bright as long as it bores)
            let hot = tint * (1.0 + 1.6 * (1.0 - age / 0.16).max(0.0));
            unwinds(canvas, &strand, long, (0.10, 0.20), (age, part), 0.050 + 0.03 * (1.0 - part), hot, seed + 77 * k as u32);
        }
    });
}

/// How wide the head of the lance is at `x` of its way: a blade, slim at the mouth, and it ends in a point.
fn blade(x: f32) -> f32 {
    if x < 0.12 { 0.25 + 0.75 * (x / 0.12 * PI / 2.0).sin() } else { ((1.0 - x) / 0.88).powf(0.8) }
}

/// Lance: a blade of light as long as the field, with a guard at its hilt. The air parts before it to both sides,
/// feather after feather, and a glowing wire stays where it went.
fn spear(fx: &mut Effects, from: Vec3, to: Vec3, life: f32) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let side = round(way).0;
    let feathers = (long * 2.2) as usize + 2;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let n = (long * 2.5) as usize + 8;
        let on = |i: usize| i as f32 / n as f32;
        // it goes out from the hilt on, and gets thin before that
        let there = |x: f32| 1.0 - ((age - 0.09 - 0.12 * x) / 0.16).clamp(0.0, 1.0);
        if there(1.0) > 0.0 {
            let wide = |x: f32| blade(x) * (0.2 + 0.8 * there(x));
            canvas.glow(n, |i| (from.lerp(to, on(i)), 0.80 * wide(on(i)), GOLD * (0.65 * there(on(i)))));
            canvas.glow(n, |i| (from.lerp(to, on(i)), 0.20 * wide(on(i)), WHITE * (3.0 * there(on(i)))));
            // its two edges
            for x in [-0.21, 0.21] {
                let edge = |i: usize| from.lerp(to, on(i)) + side * x * wide(on(i));
                canvas.glow(n, |i| (edge(i), 0.035, WHITE * (1.8 * there(on(i)))));
            }
        }
        // the guard
        let guard = (1.0 - age / 0.22).max(0.0);
        for x in [-1.0, 1.0] {
            let tip = from + (side * x - way * 0.28) * 0.75 * (1.0 - 0.5 * guard);
            canvas.taper(from, tip, (0.16 * guard, 0.0), WHITE * (2.6 * guard), GOLD * guard);
        }
        // so much light falls on the ground under it
        let light = GOLD * (0.42 * (1.0 - part * 2.4).max(0.0));
        let pools = if part < 0.42 { long as usize + 1 } else { 0 };
        for k in 0..pools {
            canvas.pool(true, from.lerp(to, (k as f32 + 0.5) / pools as f32).with_y(0.25), 1.0, light);
        }
        for k in 0..feathers {
            let x = (k as f32 + 0.6) / feathers as f32;
            let own = (age - 0.03 - 0.16 * x) / 0.55;
            if !(0.0..1.0).contains(&own) {
                continue;
            }
            // it folds back, and drifts out
            let (open, big) = (1.0 - (1.0 - own).powi(3), 1.0 - 0.5 * x);
            let glow = (1.0 - own) * (1.0 - own);
            let root = from.lerp(to, x);
            for out in [-1.0, 1.0] {
                let near = root + side * out * (0.05 + 0.20 * open) * big;
                let bend = near + (side * out * 0.26 - way * 0.18) * open * big;
                let tip = bend + (side * out * 0.14 - way * 0.44) * open * big;
                let way = [near, bend, tip];
                let colour = GOLD.mix(&COPPER, own * 0.7) * (2.6 * glow);
                canvas.glow(2, |i| (way[i], [0.05, 0.095, 0.0][i] * big, colour * [0.6, 1.0, 0.7][i]));
            }
        }
        // the wire cools from white to copper, and is gone at the mouth first
        let wire = |i: usize| {
            let left = (1.0 - part * (1.35 - 0.35 * on(i))).max(0.0);
            (from.lerp(to, on(i)) + Vec3::Y * 0.05 * part, 0.03 + 0.02 * left, COPPER.mix(&WHITE, left * left) * (1.5 * left))
        };
        canvas.glow(n, wire);
    });
}

/// How far a strand of the twins has found the other one, so far from its gun: at first it goes straight on.
fn finds(on: f32) -> f32 {
    let part = ((on - 0.15) / 1.05).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Twin Rails: a strand from each of its guns, gold and copper, which find each other and wind on together.
fn twins(fx: &mut Effects, from: Vec3, other: Vec3, to: Vec3, life: f32) {
    let start = from.midpoint(other);
    let (long, way) = (start.distance(to), (to - start).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    // the one on the left begins its turn on the left, and they meet where that brings them together
    let phase = if (from - start).dot(side) > 0.0 { 0.0 } else { PI };
    fx.bit(Bit { at: other, life: 0.12, size: (0.28, 0.08), colour: COPPER * 3.0, look: Look::Star, ..default() });
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let steps = (long * 14.0) as usize + 4;
        for (k, tint) in [GOLD, COPPER].into_iter().enumerate() {
            let strand = Strand { from: start, way, side, up, phase: phase + k as f32 * PI, turns: 0.75 };
            let point = |i: usize| {
                let on = long * i as f32 / steps as f32;
                let gun = [from, other][k] + way * on;
                gun.lerp(strand.at(on, 0.085 + 0.16 * part * (on / 1.2).min(1.0)), finds(on))
            };
            let light = |i: usize| {
                let x = i as f32 / steps as f32;
                let gone = 1.0 - ((age - 0.04 - 0.10 * x) / 0.16).clamp(0.0, 1.0);
                (gone, gone * 2.6 + 0.55 * (1.0 - part).powi(2) * (1.0 - 0.5 * x))
            };
            // (slim where it leaves the gun, and it runs out in a point)
            let thin = |i: usize| (0.4 + i as f32 * 0.2).min((steps - i) as f32 / steps as f32 * 4.0).min(1.0);
            canvas.glow(steps, |i| (point(i), (0.05 + 0.06 * light(i).0) * thin(i), tint * light(i).1));
            canvas.glow(steps, |i| (point(i), 0.035 * light(i).0 * thin(i), WHITE * (2.6 * light(i).0)));
        }
    });
}

/// Breaker: the air itself breaks along its way. The cracks hang there for a moment, and then the pieces fall apart.
fn cracks(fx: &mut Effects, from: Vec3, to: Vec3, life: f32) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    let steps = (long * 2.6) as usize + 2;
    // each piece: from where to where, how wide, and where it falls
    let mut pieces: Vec<(Vec3, Vec3, f32, Vec3, f32)> = vec![];
    let mut last = from;
    for i in 1..=steps {
        let x = i as f32 / steps as f32;
        // (mostly to and fro, but not always)
        let there = if (i % 2 == 0) == (fx.chance() < 0.8) { 1.0 } else { -1.0 };
        // (out of the mouth it goes straight on)
        let straight = i == 1 || i == steps;
        let off = if straight { 0.0 } else { fx.between(0.03, 0.12) * there };
        let next = from.lerp(to, x) + side * off + up * if straight { 0.0 } else { fx.between(-0.05, 0.05) };
        let fall = fx.any() * 0.35 + side * off * 4.0;
        pieces.push((last, next, 0.17 * (1.0 - 0.7 * x), fall, x));
        // where it bends another crack runs off to the outside
        if !straight && fx.chance() < 0.75 {
            let far = fx.between(0.14, 0.52) * (1.0 - 0.4 * x);
            let end = next + (side * off.signum() * 0.8 + way * fx.between(0.35, 0.9) + up * fx.between(-0.2, 0.5)).normalize() * far;
            let (elbow, fall) = (next.lerp(end, 0.5) + way * 0.05, fx.any() * 0.6 + side * off * 6.0);
            pieces.push((next, elbow, 0.09, fall, x));
            pieces.push((elbow, end, 0.05, fall * 1.5, x));
        }
        last = next;
    }
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let loose = ((age - 0.20) / (life - 0.20)).max(0.0);
        let flare = (1.0 - age / 0.12).max(0.0);
        // first it is a spike as thick as a fist
        let spike = 1.0 - age / 0.09;
        if spike > 0.0 {
            let waist = from.lerp(to, 0.12);
            canvas.taper(from, waist, (0.10 * spike, 0.34 * spike), WHITE * (2.6 * spike), WHITE * (3.0 * spike));
            canvas.taper(waist, to, (0.34 * spike, 0.02), WHITE * (3.0 * spike), GOLD * (1.6 * spike));
        }
        for (n, (a, b, width, fall, x)) in pieces.iter().enumerate() {
            if n == 0 {
                // the first of them runs out of the mouth after the rest, or it would hang there when the gun has turned on
                let gone = (age / 0.16).min(1.0);
                canvas.taper(a.lerp(*b, gone), *b, (width * 0.5, *width), GOLD * (1.5 * (1.0 - gone)), GOLD * (2.3 * (1.0 - gone)));
                continue;
            }
            let drop = *fall * loose + Vec3::NEG_Y * 0.35 * loose * loose;
            // (it gets shorter towards its middle)
            let mid = (*a + *b) * 0.5;
            let (p, q) = (mid.lerp(*a, 1.0 - 0.6 * loose) + drop, mid.lerp(*b, 1.0 - 0.6 * loose) + drop);
            let glow = (1.0 - loose) * (0.9 + 1.4 * flare) * (1.0 - 0.3 * x);
            canvas.taper(p, q, (width * (1.0 + flare), width * 0.6 * (1.0 + flare)), GOLD * glow, GOLD * glow);
            canvas.taper(p, q, (width * 0.35, width * 0.2), WHITE * (glow * 1.6), WHITE * (glow * 1.6));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_loads_in_time_for_the_next_shot() {
        for every in [2.0, 0.95, 0.4] {
            assert_eq!(loaded(every, every), 0.0, "first it cools");
            assert_eq!(loaded(0.0, every), 1.0);
            let half = loaded(every * 0.2, every);
            assert!(half > 0.0 && half < loaded(every * 0.1, every));
        }
    }

    #[test]
    fn a_shot_is_gone_before_the_next_one_loads() {
        for every in [2.0, 0.95, 0.4] {
            assert!(rests(every, 5.0) <= every - loads(every) && rests(every, 5.0) > 0.0);
            assert_eq!(loaded(every - rests(every, 5.0), every), 0.0);
        }
        assert_eq!(rests(2.0, 0.5), 0.5);
    }

    #[test]
    fn a_bow_wave_begins_at_a_point_and_runs_off() {
        assert_eq!((parted(0.3, 0.0), parted(0.3, 1.0), parted(-0.1, 0.5)), (0.0, 0.0, 0.0));
        assert!(parted(0.3, 0.3) > parted(0.1, 0.3) && parted(0.3, 0.3) > parted(0.3, 0.8));
    }

    #[test]
    fn strands_begin_where_they_are_told() {
        let (side, up) = round(Vec3::NEG_Z);
        let s = Strand { from: Vec3::Y, way: Vec3::NEG_Z, side, up, phase: PI, turns: 0.8 };
        assert!(s.at(0.0, 0.3).distance(Vec3::Y - side * 0.3) < 1e-5);
        assert!((s.at(2.0, 0.1).distance(Vec3::new(0.0, 1.0, -2.0)) - 0.1).abs() < 1e-5);
    }

    #[test]
    fn twins_go_straight_on_before_they_meet() {
        assert_eq!((finds(0.0), finds(0.1), finds(1.3)), (0.0, 0.0, 1.0));
        assert!(finds(0.3) < 0.1 && finds(0.7) > 0.4);
    }

    #[test]
    fn a_blade_is_slim_at_its_hilt_and_ends_in_a_point() {
        assert!(blade(0.0) < 0.3 && blade(0.12) > 0.99 && blade(1.0) == 0.0);
        assert!((2..10).all(|i| blade(i as f32 / 10.0) > blade((i + 1) as f32 / 10.0)));
    }
}
