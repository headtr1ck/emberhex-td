//! The tesla coil: a charge climbs its windings, and then lightning strikes, two or three times along nearly
//! the same way, and leaps on from one to the next.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::Built;

use super::{Stage, chance, hoop, round};
use crate::canvas::{Canvas, Look};
use crate::effects::*;

const WHITE: LinearRgba = LinearRgba::rgb(0.90, 0.82, 1.0);
const DEEP: LinearRgba = LinearRgba::rgb(0.42, 0.20, 1.0);
/// (Rose is for the hollow ones: this has as much blue as red.)
const MAGENTA: LinearRgba = LinearRgba::rgb(0.85, 0.12, 1.0);

/// Seconds from one victim to the next.
const LEAP: f32 = 0.022;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Plain(u8),
    /// Many thin ones, from all its coils.
    Storm,
    /// One that is as thick as an arm, and holds.
    Overload,
    /// It eats armour away.
    Ions,
}

fn style(t: &Built) -> Style {
    match path(t.form) {
        _ if t.level < TOP => Style::Plain(t.level),
        0 => Style::Storm,
        1 => Style::Overload,
        _ => Style::Ions,
    }
}

impl Style {
    /// When it strikes, in seconds after the first time, and how strongly.
    fn strikes(self) -> &'static [(f32, f32)] {
        match self {
            Self::Plain(1) => &[(0.0, 1.0), (0.085, 0.7)],
            Self::Plain(_) => &[(0.0, 1.0), (0.075, 0.6), (0.150, 0.8)],
            Self::Storm => &[(0.0, 0.8), (0.055, 0.6), (0.110, 0.7), (0.190, 0.5)],
            Self::Overload => &[(0.0, 1.0), (0.04, 0.95), (0.08, 0.95), (0.12, 0.9), (0.16, 0.85), (0.20, 0.8)],
            Self::Ions => &[(0.0, 1.0), (0.110, 0.9)],
        }
    }
    fn width(self) -> f32 {
        match self {
            Self::Plain(n) => 0.045 + 0.008 * f32::from(n),
            Self::Storm => 0.045,
            Self::Overload => 0.13,
            Self::Ions => 0.075,
        }
    }
    fn tint(self) -> LinearRgba {
        if self == Self::Ions { MAGENTA } else { DEEP }
    }
}

/// How bright a stroke is so long after it began: it is there at once, and is gone quickly.
fn stroke(age: f32) -> f32 {
    if age < 0.0 { 0.0 } else { (-age / 0.032).exp() }
}

/// Between two shots: the charge climbs up the coil, turn by turn.
pub fn charges(s: &mut Stage) {
    let (waits, style) = (s.waits(), style(s.t));
    let muzzles = s.muzzles.clone();
    let first = s.muzzle();
    let Stage { b, t, at, now, going, canvas, .. } = s;
    let (at, now) = (*at, *now);
    // (with nobody there it stays quiet)
    let time = 0.55_f32.min(0.7 / t.stats.rate);
    let full = 1.0 - (waits / time).clamp(0.0, 1.0);
    if full <= 0.0 || !*going || !b.sim.sees(t) {
        return;
    }
    let (tint, beat) = (style.tint(), (now * 22.0) as u32);
    let top = muzzles.iter().map(|m| m.y).fold(first.y, f32::max);
    let middle = at.with_y(top);
    // rings of sparks: they close on the coil from its foot, and climb it
    for k in 0..3 {
        let part = full * 1.25 - k as f32 * 0.16;
        if !(0.0..=1.0).contains(&part) {
            continue;
        }
        let height = 0.12 + (top - at.y - 0.10) * part;
        let light = tint.mix(&WHITE, part * 0.6) * (2.4 - 0.6 * k as f32);
        crackling(canvas, at + Vec3::Y * height, 0.60 - 0.42 * part, 17, beat + k * 5, light);
    }
    let near = ((full - 0.35) / 0.65).max(0.0);
    match style {
        Style::Storm => {
            // sparks run round from coil to coil, faster and faster
            for (n, m) in muzzles.iter().enumerate() {
                let next = muzzles[(n + 1) % muzzles.len()];
                let on = chance(beat * 3 + n as u32) < full * 0.8;
                if on {
                    let mid = m.lerp(next, 0.5) + Vec3::new(0.0, chance(beat + n as u32) * 0.16, 0.0);
                    canvas.taper(*m, mid, (0.03, 0.03), tint * 2.0, WHITE * 1.8);
                    canvas.taper(mid, next, (0.03, 0.03), WHITE * 1.8, tint * 2.0);
                }
                canvas.spot(true, *m, 0.05 + 0.05 * full, tint * (1.4 * full));
            }
        }
        Style::Overload => {
            // the ball swells
            let shiver = 1.0 + 0.12 * (chance(beat) - 0.5);
            canvas.spot(true, middle, (0.10 + 0.24 * near * near) * shiver, tint * (0.8 + 1.4 * near));
            canvas.spot(true, middle, (0.05 + 0.13 * near * near) * shiver, WHITE * (1.6 * near));
            for k in 0..3 {
                crackling(canvas, middle + Vec3::Y * 0.02, 0.12 + 0.16 * near + 0.03 * k as f32, 7, beat + 9 * k, WHITE * (1.1 * near));
            }
        }
        Style::Ions => {
            // from its horns into the core
            for k in 0..3 {
                let a = k as f32 / 3.0 * TAU + TAU / 4.0;
                let horn = middle + Vec3::new(a.cos() * 0.34, 0.08, a.sin() * 0.34);
                let mid = horn.lerp(middle, 0.5) + Vec3::Y * (chance(beat + k) - 0.3) * 0.2;
                canvas.taper(horn, mid, (0.02, 0.045), tint * (1.5 * full), tint * (2.2 * full));
                canvas.taper(mid, middle, (0.045, 0.02), tint * (2.2 * full), WHITE * (2.0 * full));
            }
            canvas.spot(true, middle, 0.08 + 0.12 * near, tint * (1.6 * near));
        }
        Style::Plain(_) => {
            canvas.spot(true, middle, 0.10 + 0.14 * near, tint * (0.6 + 1.8 * near));
            canvas.spot(true, middle, 0.03 + 0.05 * near, WHITE * (1.5 * near));
        }
    }
}

/// A ring that jumps about, and has gaps.
fn crackling(canvas: &mut Canvas, at: Vec3, radius: f32, n: u32, seed: u32, colour: LinearRgba) {
    let point = |i: u32| {
        let i = i % n;
        let a = (i as f32 + 0.8 * chance(seed * 13 + i)) / n as f32 * TAU;
        at + Vec3::new(a.cos(), (chance(seed * 17 + i) - 0.5) * 0.5, a.sin()) * radius * (0.76 + 0.48 * chance(seed * 19 + i))
    };
    for i in (0..n).filter(|i| chance(seed * 23 + i / 2) < 0.68) {
        canvas.line(true, point(i), point(i + 1), 0.032, colour, colour);
    }
}

/// A crooked way from here to there: large bends, and small ones on them.
fn crooked(fx: &mut Effects, from: Vec3, to: Vec3, wild: f32) -> Vec<Vec3> {
    let mut all = vec![from, to];
    let mut far = from.distance(to) * wild;
    let halvings = if from.distance(to) > 1.0 { 4 } else { 3 };
    for _ in 0..halvings {
        let mut next = Vec::with_capacity(all.len() * 2);
        for w in all.windows(2) {
            next.push(w[0]);
            next.push(w[0].lerp(w[1], 0.5) + fx.any() * far);
        }
        next.push(to);
        (all, far) = (next, far * 0.55);
    }
    all
}

/// One stroke from one to another, with its forks.
struct Stroke {
    /// When it comes and how bright it is.
    when: f32,
    strong: f32,
    width: f32,
    way: Vec<Vec3>,
    forks: Vec<Vec<Vec3>>,
    /// Another one follows on the same way.
    more: bool,
}

/// `points` are those it hits, one after the other.
pub fn fires(fx: &mut Effects, t: &Built, from: Vec3, points: &[Vec3]) {
    let style = style(t);
    let (tint, strikes) = (style.tint(), style.strikes());
    let Some(first) = points.first().copied() else { return };
    let mut strokes = vec![];
    let mut last = from;
    for (hop, to) in points.iter().enumerate() {
        let less = 0.92_f32.powi(hop as i32);
        // (further on it strikes less often)
        let often = strikes.len().saturating_sub(hop / 3).max(1);
        for (n, (when, strong)) in strikes.iter().take(often).enumerate() {
            let way = crooked(fx, last, *to, if style == Style::Overload { 0.09 } else { 0.15 });
            let forks = if hop < 3 || fx.chance() < 0.4 { usize::from(n % 2 == 0) + usize::from(hop == 0) } else { 0 };
            let forks = (0..forks).map(|_| fork(fx, &way, last, *to)).collect();
            let when = when + hop as f32 * LEAP;
            strokes.push(Stroke { when, strong: strong * less, width: style.width() * less, way, forks, more: n + 1 < often });
        }
        last = *to;
    }
    if style == Style::Storm {
        // its other coils feed it
        for turn in [1.0, 2.0] {
            let foot = crate::board::world(t.at, from.y);
            let other = foot + Quat::from_rotation_y(turn * TAU / 3.0) * (from - foot);
            for (when, strong) in [(0.03, 0.7), (0.13, 0.6)] {
                let way = crooked(fx, other, first, 0.20);
                strokes.push(Stroke { when: when * turn, strong, width: 0.04, way, forks: vec![], more: false });
            }
        }
    }
    let victims: Vec<Vec3> = points.to_vec();
    let holds = t.stats.stun.clamp(0.28, 1.2);
    let life = (strikes[strikes.len() - 1].0 + 0.22).max(holds) + points.len() as f32 * LEAP;
    let seed = (fx.chance() * 5000.0) as u32;
    let steady = style == Style::Overload;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        for s in &strokes {
            let since = age - s.when;
            if since < 0.0 {
                continue;
            }
            // it flares up, and glows on in magenta until it is gone
            let now = stroke(since) * s.strong;
            let after = if s.more { 0.0 } else { (1.0 - since / 0.20).max(0.0).powi(2) * 0.55 };
            if now + after < 0.03 {
                continue;
            }
            let (sheath, core) = (tint * (2.6 * now) + MAGENTA * after, WHITE * (3.6 * now));
            canvas.ribbon(s.way.len() - 1, |i| (s.way[i], s.width * (1.5 + 1.2 * now), sheath));
            if now > 0.08 {
                canvas.ribbon(s.way.len() - 1, |i| (s.way[i], s.width * 0.55, core));
            }
            for f in &s.forks {
                let c = MAGENTA * (3.0 * now + 0.6 * after);
                let left = |i: usize| 1.0 - i as f32 / f.len() as f32;
                canvas.ribbon(f.len() - 1, |i| (f[i], s.width * 0.9 * left(i), c * left(i)));
            }
        }
        // where it came from
        let burst = stroke(age * 0.6);
        canvas.spot(true, from, 0.16 + style.width(), tint * (2.2 * burst));
        // and it crackles on round whoever is held
        let beat = seed + (age * 20.0) as u32;
        for (k, at) in victims.iter().enumerate() {
            let since = age - k as f32 * LEAP;
            if since < 0.0 || since > holds {
                continue;
            }
            let left = 1.0 - since / holds;
            let light = tint.mix(&MAGENTA, 0.35) * (0.5 + 1.1 * left);
            let own = beat + 40 * k as u32;
            canvas.spot(true, *at, 0.16 + 0.10 * stroke(since), tint * (0.35 * left + 1.6 * stroke(since * 0.7)));
            if steady {
                // a cage of it stands round them, and it closes
                for bar in 0..5 {
                    let a = bar as f32 / 5.0 * TAU + since * 2.5 + 0.5 * chance(own + bar);
                    let wide = 0.24 + 0.05 * left;
                    let point = |i: usize| {
                        let up = i as f32 / 6.0;
                        let a = a + (chance(own * 3 + bar * 7 + i as u32) - 0.5) * 0.5;
                        *at + Vec3::new(a.cos(), 0.0, a.sin()) * wide * (0.25 + up * PI * 0.92).sin().max(0.1)
                            + Vec3::Y * (up * 0.50 - 0.10)
                    };
                    let glow = light.mix(&WHITE, 0.4) * (0.6 + 1.0 * chance(own + 3 * bar));
                    canvas.ribbon(6, |i| (point(i), 0.034, glow));
                }
                // which began with a blow
                let blow = since / 0.30;
                if blow < 1.0 {
                    let out = 1.0 - (1.0 - blow) * (1.0 - blow);
                    hoop(
                        canvas,
                        at.with_y(0.10),
                        (Vec3::X, Vec3::Z),
                        0.08 + 0.55 * out,
                        0.09 * (1.0 - blow) + 0.02,
                        tint * (2.2 * (1.0 - blow)),
                    );
                }
            } else {
                crackling(canvas, *at + Vec3::Y * (0.18 * chance(own)), 0.20, 7, own, light);
            }
        }
    });

    fx.flash(first.with_y(0.05), 1.1, tint * 0.5, 0.22);
    for (k, at) in points.iter().enumerate() {
        let at = *at;
        fx.after(k as f32 * LEAP, move |fx| {
            fx.sparks(at, if k < 4 { 3 } else { 1 }, 1.4, tint.mix(&WHITE, 0.3));
            if style == Style::Ions {
                peels(fx, at);
            }
        });
    }
}

/// A fork: it leaves the way somewhere, and most of them go down into the ground.
fn fork(fx: &mut Effects, way: &[Vec3], from: Vec3, to: Vec3) -> Vec<Vec3> {
    let at = way[(fx.between(0.15, 0.8) * way.len() as f32) as usize];
    let (side, _) = round((to - from).normalize_or(Vec3::X));
    let out = side * if fx.chance() < 0.5 { 1.0 } else { -1.0 } + (to - from).normalize_or_zero() * 0.6;
    let far = fx.between(0.30, 0.65);
    let end = at + out * far;
    let end = if fx.chance() < 0.7 { end.with_y(0.04) } else { end + Vec3::Y * 0.2 };
    let mut all = crooked(fx, at, end, 0.17);
    // (three points of four are enough for something so small)
    all.truncate(all.len().max(4));
    all
}

/// Ion Storm: glowing scales come off whoever it hits.
fn peels(fx: &mut Effects, at: Vec3) {
    for _ in 0..3 {
        let way = fx.any();
        let (turn, spin, life) = (fx.chance() * TAU, (fx.chance() - 0.5) * 18.0, fx.between(0.45, 0.8));
        fx.bit(Bit {
            at: at + way * 0.10,
            speed: Vec3::new(way.x * 0.9, 1.2 + way.y.abs(), way.z * 0.9),
            fall: 4.0,
            life,
            size: (0.085, 0.05),
            colour: MAGENTA.mix(&WHITE, 0.3) * 2.4,
            to: Some(rgb(0.35, 0.03, 0.5)),
            look: Look::Shard,
            turn,
            spin,
            ..default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_strikes_more_than_once() {
        for style in [Style::Plain(1), Style::Plain(3), Style::Storm, Style::Overload, Style::Ions] {
            let all = style.strikes();
            assert!(all.len() >= 2 && all[0].0 == 0.0, "{style:?}: at once, and again");
            assert!(all.windows(2).all(|w| w[0].0 < w[1].0));
            assert!(all[all.len() - 1].0 < 0.25, "it is one shot");
        }
        assert!(stroke(-0.1) == 0.0 && stroke(0.0) == 1.0 && stroke(0.07) < 0.15);
    }

    #[test]
    fn lightning_begins_and_ends_where_it_should() {
        let mut fx = Effects::default();
        let (from, to) = (Vec3::Y, Vec3::new(2.0, 0.1, -1.0));
        let way = crooked(&mut fx, from, to, 0.15);
        assert_eq!((way[0], way[way.len() - 1], way.len()), (from, to, 17));
        let off = way.iter().map(|p| (*p - from).cross((to - from).normalize()).length()).fold(0.0, f32::max);
        assert!(off > 0.05 && off < 0.9, "{off}");
    }
}
