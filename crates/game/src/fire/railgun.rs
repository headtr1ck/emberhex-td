//! The railgun: its rails load from back to front, and then there is a lance through everything in a line, at
//! once, which tears the air on its way.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::{Built, Event};

use super::{Stage, aim, hoop, luck, round};
use crate::battle::Battle;
use crate::board::world;
use crate::canvas::Look;
use crate::effects::*;

const WHITE: LinearRgba = LinearRgba::rgb(1.0, 0.93, 0.74);
const GOLD: LinearRgba = LinearRgba::rgb(1.0, 0.66, 0.22);
const COPPER: LinearRgba = LinearRgba::rgb(1.0, 0.30, 0.07);
/// What is left of torn air.
const PALE: LinearRgba = LinearRgba::rgb(0.62, 0.60, 0.68);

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

/// How far it is loaded, from 0 to 1, when it fires every `every` seconds and has to wait so long still.
/// The first part of the time it only cools.
fn loaded(waits: f32, every: f32) -> f32 {
    1.0 - (waits / (every * 0.62).min(0.95)).clamp(0.0, 1.0)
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
    match style {
        Style::Twin => {
            let far = |a: &&Vec3, b: &&Vec3| a.distance(from).total_cmp(&b.distance(from));
            twins(fx, from, guns.iter().max_by(far).copied().unwrap_or(from), to);
        }
        Style::Breaker => cracks(fx, from, to),
        Style::Plain(level) => lance(fx, from, to, 0.10 + 0.02 * f32::from(level), f32::from(level) * 0.12 + 0.45, usize::from(level)),
        Style::Lance => lance(fx, from, to, 0.26, 1.15, 5),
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

/// The lance itself, and the air it has torn: strands that unwind and rings that widen, both drifting off.
fn lance(fx: &mut Effects, from: Vec3, to: Vec3, wide: f32, life: f32, rich: usize) {
    let (long, way) = (from.distance(to), (to - from).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    let (phase, seed) = (fx.chance() * TAU, (fx.chance() * 1000.0) as u32);
    let hoops = (long * 0.55) as usize + rich.min(3);
    let strands = if rich > 1 { 2 } else { 1 };
    let great = rich > 3;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        // It goes out from the mouth on, as if its end flew after it.
        let pieces = (long * 1.6) as usize + 3;
        let gone = |x: f32| ((age - 0.05 - 0.09 * x) / (0.10 + 0.10 * wide)).clamp(0.0, 1.0);
        for i in 0..pieces {
            let (a, b) = (i as f32 / pieces as f32, (i + 1) as f32 / pieces as f32);
            let (p, q) = (from.lerp(to, a), from.lerp(to, b));
            let (ga, gb) = (1.0 - gone(a), 1.0 - gone(b));
            if gb <= 0.0 {
                continue;
            }
            // broad at the mouth, a needle at its end
            let w = |x: f32, g: f32| wide * (1.0 - 0.80 * x) * (0.25 + 0.75 * g) * (0.35 + x * long * 3.0).min(1.0);
            canvas.taper(p, q, (w(a, ga) * 2.4, w(b, gb) * 2.4), GOLD * (1.1 * ga), GOLD * (1.1 * gb));
            canvas.taper(p, q, (w(a, ga) * 0.8, w(b, gb) * 0.8), WHITE * (3.2 * ga), WHITE * (3.2 * gb));
        }
        if great {
            // so much light falls on the ground under it
            let light = GOLD * (0.42 * (1.0 - part * 2.4).max(0.0));
            let pools = long as usize + 1;
            for k in 0..pools {
                canvas.pool(true, from.lerp(to, (k as f32 + 0.5) / pools as f32).with_y(0.25), 1.0, light);
            }
        }
        // the torn air
        let out = (1.0 - part) * (1.0 - part);
        let come = (age / 0.06).min(1.0);
        let spread = 1.0 - (-age * 4.5).exp();
        for k in 0..strands {
            let strand = Strand { from, way, side, up, phase: phase + k as f32 * PI + age * 1.6, turns: if great { 0.85 } else { 1.15 } };
            let tint = if k == 0 { GOLD } else { PALE };
            let steps = (long * if great { 12.0 } else { 14.0 }) as usize + 2;
            let point = |i: usize| {
                let on = long * i as f32 / steps as f32;
                let loose = (luck(seed + i as u32 + 77 * k as u32) - 0.5) * 0.04 * spread;
                strand.at(on, (0.05 + (0.10 + 0.5 * wide) * spread + loose) * (on * 3.0).min(1.0)) + Vec3::Y * 0.12 * part
            };
            let bright = |i: usize| {
                let x = i as f32 / steps as f32;
                // (it frays: some of it lasts longer)
                let last = 0.45 + 0.75 * luck(seed + i as u32 / 3);
                tint * (1.7 * come * out * (1.0 - 0.6 * x) * (1.0 - part / last).max(0.0))
            };
            canvas.ribbon(steps, |i| (point(i), 0.035 + 0.03 * wide, bright(i)));
        }
        for k in 0..hoops {
            let x = (k as f32 + 0.35) / hoops as f32;
            // one after the other, from the mouth on
            let own = ((age - 0.07 * x) / (life * (0.85 - 0.25 * x))).clamp(0.0, 1.0);
            if own <= 0.0 || own >= 1.0 {
                continue;
            }
            let wider = 1.0 - (1.0 - own) * (1.0 - own);
            let radius = 0.05 + (0.13 + 0.9 * wide) * (1.0 - 0.45 * x) * wider;
            let at = from.lerp(to, x) + way * 0.35 * wider;
            hoop(canvas, at, (side, up), radius, 0.05 * (1.0 - own) + 0.018, WHITE.mix(&PALE, own) * (1.5 * (1.0 - own)));
        }
    });
}

/// Twin Rails: a strand from each of its guns, gold and copper, which find each other and wind on together.
fn twins(fx: &mut Effects, from: Vec3, other: Vec3, to: Vec3) {
    let start = from.midpoint(other);
    let (long, way) = (start.distance(to), (to - start).normalize_or(Vec3::NEG_Z));
    let (side, up) = round(way);
    let beside = (from - start).dot(side);
    fx.bit(Bit { at: other, life: 0.12, size: (0.28, 0.08), colour: COPPER * 3.0, look: Look::Star, ..default() });
    let (life, apart) = (0.55, beside.abs());
    let phase = if beside > 0.0 { 0.0 } else { PI };
    fx.show(life, move |canvas, part| {
        let age = part * life;
        let steps = (long * 14.0) as usize + 4;
        for (k, tint) in [GOLD, COPPER].into_iter().enumerate() {
            let strand = Strand { from: start, way, side, up, phase: phase + k as f32 * PI, turns: 0.75 };
            // (its guns are not quite across the way: so far beside it each strand begins)
            let off = [from, other][k] - strand.at(0.0, apart);
            let point = |i: usize| {
                let on = long * i as f32 / steps as f32;
                // from its gun to the other one, and later apart again
                let gun = (1.0 - (on / 0.9).min(1.0)).powi(2);
                strand.at(on, 0.085 + (apart - 0.085) * gun + 0.16 * part * (on / 0.6).min(1.0)) + off * gun
            };
            let light = |i: usize| {
                let x = i as f32 / steps as f32;
                let gone = 1.0 - ((age - 0.04 - 0.10 * x) / 0.16).clamp(0.0, 1.0);
                (gone, gone * 2.6 + 0.55 * (1.0 - part).powi(2) * (1.0 - 0.5 * x))
            };
            // (slim where it leaves the gun, and it runs out in a point)
            let thin = |i: usize| (0.4 + i as f32 * 0.2).min((steps - i) as f32 / steps as f32 * 4.0).min(1.0);
            canvas.ribbon(steps, |i| (point(i), (0.05 + 0.06 * light(i).0) * thin(i), tint * light(i).1));
            canvas.ribbon(steps, |i| (point(i), 0.035 * light(i).0 * thin(i), WHITE * (2.6 * light(i).0)));
        }
    });
}

/// Breaker: the air itself breaks along its way. The cracks hang there for a moment, and then the pieces fall apart.
fn cracks(fx: &mut Effects, from: Vec3, to: Vec3) {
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
        let off = if i == steps { 0.0 } else { fx.between(0.03, 0.12) * there };
        let next = from.lerp(to, x) + side * off + up * fx.between(-0.05, 0.05);
        let fall = fx.any() * 0.35 + side * off * 4.0;
        pieces.push((last, next, 0.17 * (1.0 - 0.7 * x), fall, x));
        // where it bends another crack runs off to the outside
        if i < steps && fx.chance() < 0.75 {
            let far = fx.between(0.14, 0.52) * (1.0 - 0.4 * x);
            let end = next + (side * off.signum() * 0.8 + way * fx.between(0.35, 0.9) + up * fx.between(-0.2, 0.5)).normalize() * far;
            let (elbow, fall) = (next.lerp(end, 0.5) + way * 0.05, fx.any() * 0.6 + side * off * 6.0);
            pieces.push((next, elbow, 0.09, fall, x));
            pieces.push((elbow, end, 0.05, fall * 1.5, x));
        }
        last = next;
    }
    let life = 0.62;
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
        for (a, b, width, fall, x) in &pieces {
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
    fn strands_begin_where_they_are_told() {
        let (side, up) = round(Vec3::NEG_Z);
        let s = Strand { from: Vec3::Y, way: Vec3::NEG_Z, side, up, phase: PI, turns: 0.8 };
        assert!(s.at(0.0, 0.3).distance(Vec3::Y - side * 0.3) < 1e-5);
        assert!((s.at(2.0, 0.1).distance(Vec3::new(0.0, 1.0, -2.0)) - 0.1).abs() < 1e-5);
    }
}
