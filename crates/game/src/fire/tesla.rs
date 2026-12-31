//! The tesla coil: a charge climbs its windings, and then lightning strikes, two or three times along nearly
//! the same way, and leaps on from one to the next. It holds on to whoever it struck, wherever they go.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;
use game3_sim::sim::Built;

use super::{Stage, hoop, luck, round};
use crate::battle::Battle;
use crate::board::world;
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
    /// It charges the air above them, and from there it strikes them all.
    Storm,
    /// One that is as thick as an arm, and holds.
    Overload,
    /// It eats armour away: no lightning, but smooth arcs that bow out from one to the other, with beads on them.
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
            Self::Plain(1) => &[(0.0, 1.0)],
            Self::Plain(2) => &[(0.0, 1.0), (0.085, 0.7)],
            Self::Plain(_) => &[(0.0, 1.0), (0.075, 0.6), (0.150, 0.8)],
            Self::Storm => &[(0.0, 1.0), (0.10, 0.8)],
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
                let on = luck(beat * 3 + n as u32) < full * 0.8;
                if on {
                    let mid = m.lerp(next, 0.5) + Vec3::new(0.0, luck(beat + n as u32) * 0.16, 0.0);
                    canvas.taper(*m, mid, (0.03, 0.03), tint * 2.0, WHITE * 1.8);
                    canvas.taper(mid, next, (0.03, 0.03), WHITE * 1.8, tint * 2.0);
                }
                canvas.spot(true, *m, 0.05 + 0.05 * full, tint * (1.4 * full));
            }
        }
        Style::Overload => {
            // the ball swells
            let shiver = 1.0 + 0.12 * (luck(beat) - 0.5);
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
                let mid = horn.lerp(middle, 0.5) + Vec3::Y * (luck(beat + k) - 0.3) * 0.2;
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
        let a = (i as f32 + 0.8 * luck(seed * 13 + i)) / n as f32 * TAU;
        at + Vec3::new(a.cos(), (luck(seed * 17 + i) - 0.5) * 0.5, a.sin()) * radius * (0.76 + 0.48 * luck(seed * 19 + i))
    };
    for i in (0..n).filter(|i| luck(seed * 23 + i / 2) < 0.68) {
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

/// Whoever it struck: who that is, and where they were last seen.
struct Victim {
    id: Option<u32>,
    first: Vec3,
    at: Vec3,
    /// How long they have been gone, in seconds.
    gone: f32,
}

impl Victim {
    fn of(b: &Battle, at: Vec3) -> Self {
        let there = b.sim.creatures.iter().find(|c| world(c.at, at.y).distance(at) < 0.12);
        Self { id: there.map(|c| c.id), first: at, at, gone: 0.0 }
    }

    /// `dt` later it looks where they are now.
    fn follow(&mut self, canvas: &Canvas, dt: f32) {
        match self.id.and_then(|id| canvas.there.get(&id)) {
            Some(at) => self.at = *at,
            None => self.gone += dt,
        }
    }
}

/// One stroke from one to another, with its forks.
struct Stroke {
    /// Which of the victims it goes to. It comes from the one before.
    hop: usize,
    /// It comes from the coil, whichever that is.
    fresh: bool,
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
pub fn fires(fx: &mut Effects, b: &Battle, t: &Built, from: Vec3, points: &[Vec3]) {
    let style = style(t);
    let (tint, strikes) = (style.tint(), style.strikes());
    let Some(first) = points.first().copied() else { return };
    let mut strokes = vec![];
    let mut last = from;
    for (hop, to) in points.iter().enumerate().filter(|_| !matches!(style, Style::Ions | Style::Storm)) {
        let less = 0.92_f32.powi(hop as i32);
        // (further on it strikes less often)
        let often = strikes.len().saturating_sub(hop / 3).max(1);
        for (n, (when, strong)) in strikes.iter().take(often).enumerate() {
            let mut way = crooked(fx, last, *to, if style == Style::Overload { 0.09 } else { 0.15 });
            let one = style == Style::Plain(1);
            if one {
                // a single spark, which jumps from one to the next in high bounds
                let (long, high) = (way.len() as f32 - 1.0, if hop == 0 { 0.18 } else { 0.55 } * last.distance(*to));
                way.iter_mut().enumerate().for_each(|(i, p)| p.y += (i as f32 / long * PI).sin() * high);
            }
            let forks = if one {
                0
            } else if hop < 3 || fx.chance() < 0.4 {
                usize::from(n % 2 == 0) + usize::from(hop == 0)
            } else {
                0
            };
            let forks = (0..forks).map(|_| fork(fx, &way, last, *to)).collect();
            let when = when + hop as f32 * LEAP;
            let (strong, width) = (strong * less, style.width() * less);
            if style == Style::Plain(3) && hop == 0 {
                // and it reaches for the first of them with three fingers
                let side = round((*to - last).normalize_or(Vec3::X)).0 * last.distance(*to) * fx.between(0.22, 0.30);
                for out in [-side, side] {
                    let elbow = last.lerp(*to, 0.45) + out;
                    let mut way = crooked(fx, last, elbow, 0.13);
                    way.extend(crooked(fx, elbow, *to, 0.13).into_iter().skip(1));
                    let forks = vec![fork(fx, &way, last, *to)];
                    strokes.push(Stroke {
                        hop,
                        fresh: true,
                        when: when + 0.012,
                        strong: strong * 0.8,
                        width: width * 0.7,
                        way,
                        forks,
                        more: false,
                    });
                }
            }
            strokes.push(Stroke { hop, fresh: hop == 0, when, strong, width, way, forks, more: n + 1 < often });
        }
        last = *to;
    }
    // a storm gathers above them, so high over each
    let above: Vec<Vec3> =
        points.iter().filter(|_| style == Style::Storm).map(|p| p.with_y(p.y.max(0.3) + 0.95) + fx.any() * 0.12).collect();
    if !above.is_empty() {
        let middle = above.iter().sum::<Vec3>() / above.len() as f32;
        // three of its coils charge it
        for turn in [0.0, 1.0, 2.0] {
            let foot = world(t.at, from.y);
            let coil = foot + Quat::from_rotation_y(turn * TAU / 3.0) * (from - foot);
            let goal = *above.get(turn as usize).unwrap_or(&middle);
            for (when, strong) in [(0.0, 0.9), (0.09, 0.7)] {
                let (way, when) = (crooked(fx, coil, goal, 0.16), when + 0.012 * turn);
                strokes.push(Stroke { hop: 0, fresh: true, when, strong, width: 0.05, way, forks: vec![], more: false });
            }
        }
        // and it comes down on every one of them
        for (hop, (top, to)) in above.iter().zip(points).enumerate() {
            for (n, (when, strong)) in strikes.iter().enumerate() {
                let way = crooked(fx, *top, *to, 0.17);
                let forks = if n == 0 && hop < 6 { vec![fork(fx, &way, *top, *to)] } else { vec![] };
                let (when, more) = (when + 0.03 + hop as f32 * LEAP, n + 1 < strikes.len());
                strokes.push(Stroke { hop, fresh: true, when, strong: *strong, width: 0.055, way, forks, more });
            }
        }
    }
    let mut victims: Vec<Victim> = points.iter().map(|at| Victim::of(b, *at)).collect();
    let holds = t.stats.stun.clamp(0.28, 1.2);
    let lasts = if style == Style::Ions { BOWS } else { strikes[strikes.len() - 1].0 + 0.22 };
    let life = lasts.max(holds) + points.len() as f32 * LEAP;
    let seed = (fx.chance() * 5000.0) as u32;
    let mut before = 0.0;
    fx.show(life, move |canvas, part| {
        let age = part * life;
        victims.iter_mut().for_each(|v| v.follow(canvas, age - before));
        before = age;
        for s in &strokes {
            // its ends go with those it holds
            let moved = |v: &Victim| v.at - v.first;
            let back = if s.fresh { Vec3::ZERO } else { moved(&victims[s.hop - 1]) };
            strikes_down(canvas, s, age - s.when, tint, (back, moved(&victims[s.hop])));
        }
        for (k, top) in above.iter().enumerate() {
            // (it hangs there as a glow, and flickers)
            let left = (1.0 - age / 0.42).max(0.0) * (age / 0.02).min(1.0);
            let beat = 0.55 + 0.45 * luck(seed + (age * 26.0) as u32 * 7 + k as u32);
            canvas.spot(true, *top, 0.30, tint * (1.1 * left * beat));
            canvas.spot(true, *top, 0.10, WHITE * (0.9 * left * beat));
            canvas.stamp(true, Look::Fire, *top, 0.36, k as f32 * 2.1 + age, tint.mix(&WHITE, 0.3) * (1.5 * left * beat));
        }
        if style == Style::Ions {
            let mut last = from;
            for (hop, v) in victims.iter().enumerate() {
                bows(canvas, last, v.at, age - hop as f32 * LEAP, hop, seed);
                last = v.at;
            }
        }
        // where it came from
        let burst = stroke(age * 0.6);
        canvas.spot(true, from, 0.16 + style.width(), tint * (2.2 * burst));
        // and it crackles on round whoever is held
        for (k, v) in victims.iter().enumerate() {
            let since = age - k as f32 * LEAP;
            let left = (1.0 - since / holds) * (1.0 - v.gone / 0.10);
            if since < 0.0 || left <= 0.0 {
                continue;
            }
            canvas.spot(true, v.at, 0.16 + 0.10 * stroke(since), tint * (0.35 * left + 1.6 * stroke(since * 0.7)));
            let own = seed + (age * 20.0) as u32 + 40 * k as u32;
            match style {
                Style::Overload => cage(canvas, v.at, since, left, own),
                Style::Ions => orbits(canvas, v.at, since, left),
                _ => crawls(canvas, v.at, left, own),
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

/// A stroke, `since` seconds after it began. Its two ends have moved so far.
fn strikes_down(canvas: &mut Canvas, s: &Stroke, since: f32, tint: LinearRgba, (back, ahead): (Vec3, Vec3)) {
    if since < 0.0 {
        return;
    }
    // it flares up, and glows on in magenta until it is gone
    let now = stroke(since) * s.strong;
    let after = if s.more { 0.0 } else { (1.0 - since / 0.20).max(0.0).powi(2) * 0.55 };
    if now + after < 0.03 {
        return;
    }
    let n = s.way.len() - 1;
    let point = |i: usize| s.way[i] + back.lerp(ahead, i as f32 / n as f32);
    let (sheath, core) = (tint * (2.6 * now) + MAGENTA * after, WHITE * (3.6 * now));
    canvas.glow(n, |i| (point(i), s.width * (1.5 + 1.2 * now), sheath));
    if now > 0.08 {
        canvas.glow(n, |i| (point(i), s.width * 0.55, core));
    }
    for f in &s.forks {
        let c = MAGENTA * (3.0 * now + 0.6 * after);
        let left = |i: usize| 1.0 - i as f32 / f.len() as f32;
        canvas.glow(f.len() - 1, |i| (f[i] + back.midpoint(ahead), s.width * 0.9 * left(i), c * left(i)));
    }
}

/// Small sparks that run down a victim into the ground.
fn crawls(canvas: &mut Canvas, at: Vec3, left: f32, seed: u32) {
    let light = DEEP.mix(&WHITE, 0.45) * (0.7 + 1.5 * left);
    for k in 0..3 {
        let any = |n: u32| luck(seed * 11 + k * 37 + n);
        let a = any(1) * TAU;
        let out = |far: f32, turn: f32| Vec3::new((a + turn).cos(), 0.0, (a + turn).sin()) * far;
        let bend = any(2) - 0.5;
        let way = [
            at + Vec3::Y * (0.12 + 0.08 * any(3)),
            at + out(0.12, bend * 1.6) + Vec3::Y * 0.10,
            at + out(0.18, -bend * 1.2) + Vec3::Y * 0.01,
            at + out(0.24 + 0.08 * any(4), bend) - Vec3::Y * 0.09,
        ];
        canvas.glow(3, |i| (way[i], 0.036 - 0.006 * i as f32, light * (1.0 - 0.2 * i as f32)));
    }
}

/// Overload: a cage of it stands round them, and it closes. It began with a blow.
fn cage(canvas: &mut Canvas, at: Vec3, since: f32, left: f32, own: u32) {
    let light = DEEP.mix(&MAGENTA, 0.35) * (0.5 + 1.1 * left);
    for bar in 0..5 {
        let a = bar as f32 / 5.0 * TAU + since * 2.5 + 0.5 * luck(own + bar);
        let wide = 0.24 + 0.05 * left;
        let point = |i: usize| {
            let up = i as f32 / 6.0;
            let a = a + (luck(own * 3 + bar * 7 + i as u32) - 0.5) * 0.5;
            at + Vec3::new(a.cos(), 0.0, a.sin()) * wide * (0.25 + up * PI * 0.92).sin().max(0.1) + Vec3::Y * (up * 0.50 - 0.10)
        };
        let glow = light.mix(&WHITE, 0.4) * (0.6 + 1.0 * luck(own + 3 * bar));
        canvas.glow(6, |i| (point(i), 0.034, glow));
    }
    let blow = since / 0.30;
    if blow < 1.0 {
        let out = 1.0 - (1.0 - blow) * (1.0 - blow);
        let flat = (Vec3::X, Vec3::Z);
        hoop(canvas, at.with_y(0.10), flat, 0.08 + 0.55 * out, 0.09 * (1.0 - blow) + 0.02, DEEP * (2.2 * (1.0 - blow)));
    }
}

/// So long the arcs of an ion storm stand, in seconds.
const BOWS: f32 = 0.36;

/// How far the arcs of an ion storm bow out so long after they came, and how bright they are: they leap open,
/// and in the end they snap together.
fn bowed(age: f32) -> (f32, f32) {
    let part = (age / BOWS).clamp(0.0, 1.0);
    let open = 1.0 - (1.0 - (part / 0.35).min(1.0)).powi(3);
    let shut = ((part - 0.6) / 0.4).max(0.0);
    (open * (1.0 - shut * shut), if part >= 1.0 { 0.0 } else { 1.0 - 0.45 * part })
}

/// Ion Storm: arcs as between the poles of a magnet, and ions that run along them.
fn bows(canvas: &mut Canvas, from: Vec3, to: Vec3, age: f32, hop: usize, seed: u32) {
    let (bow, bright) = bowed(age);
    if age < 0.0 || bright <= 0.0 {
        return;
    }
    let long = from.distance(to);
    let (side, up) = round((to - from).normalize_or(Vec3::X));
    // (further on there are fewer)
    let arcs = if hop < 3 { 3 } else { 2 };
    let less = 0.92_f32.powi(hop as i32);
    for k in 0..arcs {
        let a = k as f32 / arcs as f32 * TAU + 0.5 + seed as f32 + age * 2.0;
        let out = (side * a.cos() + up * a.sin() * 0.8) * (0.10 + 0.24 * long) * bow;
        let on = |x: f32| from.lerp(to, x) + out * (x * PI).sin().powf(0.8);
        let n = (long * 7.0) as usize + 5;
        let thin = |i: usize| 0.6 + 0.4 * (i as f32 / n as f32 * PI).sin();
        canvas.glow(n, |i| (on(i as f32 / n as f32), 0.085 * thin(i) * less, MAGENTA * (1.5 * bright)));
        canvas.glow(n, |i| (on(i as f32 / n as f32), 0.026 * less, WHITE * (2.2 * bright)));
        for bead in 0..2 {
            let x = (age * 5.5 + k as f32 / 3.0 + bead as f32 * 0.5).fract();
            let glow = (x * 8.0).min(1.0) * ((1.0 - x) * 8.0).min(1.0) * bright;
            canvas.spot(true, on(x), 0.095 * less, MAGENTA * (2.4 * glow));
            canvas.spot(true, on(x), 0.045 * less, WHITE * (4.0 * glow));
        }
    }
}

/// And the ions go round whoever they struck, closer and closer.
fn orbits(canvas: &mut Canvas, at: Vec3, since: f32, left: f32) {
    let far = 0.15 + 0.13 * left;
    for k in 0..2 {
        let tilt = Quat::from_rotation_z(if k == 0 { 0.5 } else { -0.5 });
        let (side, up) = (tilt * Vec3::X, Vec3::Z);
        hoop(canvas, at + Vec3::Y * 0.06, (side, up), far, 0.022, MAGENTA * (1.3 * left));
        let (sin, cos) = (since * 17.0 + k as f32 * 2.5).sin_cos();
        let ion = at + Vec3::Y * 0.06 + (side * cos + up * sin) * far;
        canvas.spot(true, ion, 0.075, MAGENTA * (2.2 * left));
        canvas.spot(true, ion, 0.035, WHITE * (3.4 * left));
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
    fn it_strikes_more_than_once_and_only_the_first_level_once() {
        assert_eq!(Style::Plain(1).strikes(), [(0.0, 1.0)]);
        for style in [Style::Plain(2), Style::Plain(3), Style::Storm, Style::Overload, Style::Ions] {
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

    #[test]
    fn arcs_leap_open_and_snap_shut() {
        assert!(bowed(0.0).0 == 0.0 && bowed(BOWS).0 < 0.001 && bowed(BOWS).1 == 0.0);
        assert!(bowed(0.08).0 > 0.9 && bowed(0.16).0 == 1.0 && bowed(BOWS * 0.95).0 < 0.3);
        assert!((0..30).map(|i| bowed(i as f32 * BOWS / 30.0)).all(|(bow, bright)| (0.0..=1.0).contains(&bow) && bright > 0.5));
    }

    #[test]
    fn it_holds_on_to_whoever_goes_on() {
        let mut canvas = Canvas::default();
        let mut v = Victim { id: Some(7), first: Vec3::ZERO, at: Vec3::ZERO, gone: 0.0 };
        canvas.there.insert(7, Vec3::X);
        v.follow(&canvas, 0.1);
        assert_eq!((v.at, v.first, v.gone), (Vec3::X, Vec3::ZERO, 0.0));
        // and stays where they died
        canvas.there.clear();
        v.follow(&canvas, 0.1);
        assert_eq!((v.at, v.gone), (Vec3::X, 0.1));
    }
}
