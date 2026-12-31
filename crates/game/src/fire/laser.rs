//! The laser: a beam that lives, and burns hotter the longer it holds.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::*;

use super::{Stage, hoop, luck, round};
use crate::board::world;
use crate::canvas::{Canvas, Look};
use crate::effects::*;
use crate::view::HIGH;

/// What is remembered of all the beams there are, by their towers.
#[derive(Default)]
pub struct Beams {
    battle: u32,
    towers: HashMap<u32, Vec<Beam>>,
}

/// One of a tower's beams.
#[derive(Default)]
struct Beam {
    /// Who it is on.
    on: Option<u32>,
    from: Vec3,
    to: Vec3,
    /// How far it has come out of the lens since it found somebody, from 0 to 1; and it goes out the same way.
    out: f32,
    heat: f32,
    /// What it has burnt into the ground: from where to where, and how old that is.
    scars: Vec<(Vec3, Vec3, f32)>,
    /// Where the last of them ends.
    last: Option<Vec3>,
}

/// Seconds until it is all there, and until it is gone.
const COMES: f32 = 0.10;
const GOES: f32 = 0.16;
/// So long what it burnt into the ground glows, and so far it goes before there is a new piece of that.
const COOLS: f32 = 1.3;
const PIECE: f32 = 0.10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Plain(u8),
    Prism,
    Focus,
    Reclaimer,
}

fn style(level: u8, form: u8) -> Style {
    match path(form) {
        _ if level < TOP => Style::Plain(level),
        0 => Style::Prism,
        1 => Style::Focus,
        _ => Style::Reclaimer,
    }
}

/// Ruby, then orange, then white-gold.
fn heated(heat: f32) -> LinearRgba {
    let (ruby, orange, gold) = (rgb(1.0, 0.035, 0.03), rgb(1.0, 0.24, 0.02), rgb(1.0, 0.62, 0.22));
    if heat < 0.5 { ruby.mix(&orange, heat * 2.0) } else { orange.mix(&gold, heat * 2.0 - 1.0) }
}

/// The colour of beam `n` of a laser.
fn colour(style: Style, n: usize, heat: f32) -> LinearRgba {
    match style {
        // what white light falls apart into
        Style::Prism => [rgb(1.0, 0.05, 0.03), rgb(0.75, 0.85, 0.05), rgb(0.22, 0.12, 1.0)][n % 3].mix(&rgb(1.0, 0.8, 0.6), heat * 0.25),
        Style::Reclaimer => rgb(1.0, 0.20, 0.015).mix(&rgb(1.0, 0.50, 0.08), heat),
        _ => heated(heat),
    }
}

/// Its beams, as long as it has someone in them, and what stays of them for a moment.
pub fn burns(s: &mut Stage, beams: &mut Beams) {
    if beams.battle != s.b.number {
        *beams = Beams { battle: s.b.number, ..default() };
    }
    let first = s.muzzle();
    let Stage { b, t, muzzles, now, dt, going, canvas, fx, sounds, .. } = s;
    let (sim, now, dt, going) = (&b.sim, *now, *dt, *going);
    let style = style(t.level, t.form);
    let mine = beams.towers.entry(t.id).or_default();
    mine.resize_with(mine.len().max(t.on.len()), Beam::default);
    let step = if going { b.passes(dt) } else { 0.0 };
    let whose = share(mine, &t.on);
    for (n, beam) in mine.iter_mut().enumerate() {
        let target = whose[n].and_then(|id| sim.creatures.iter().find(|c| c.id == id));
        if let Some(c) = target {
            // (each leaves the muzzle that points at its own; one that goes out stays where it was)
            beam.from = t.on.iter().position(|id| *id == c.id).and_then(|i| muzzles.get(i).copied()).unwrap_or(first);
            if beam.on != Some(c.id) {
                (beam.on, beam.out, beam.last) = (Some(c.id), 0.0, None);
            }
            beam.to = world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.14 });
            (beam.out, beam.heat) = ((beam.out + dt / COMES).min(1.0), t.heat);
            if !c.spec().flies && going {
                scratch(beam);
            }
        } else {
            (beam.on, beam.last) = (None, None);
            beam.out = (beam.out - dt / GOES).max(0.0);
        }
        let tint = colour(style, n, beam.heat);
        scars(canvas, beam, tint, step);
        if beam.out <= 0.0 {
            continue;
        }
        shine(canvas, beam, style, tint, now + n as f32 * 0.37);
        if target.is_some() {
            boil(canvas, beam, style, tint, now);
            if style == Style::Prism {
                canvas.spot(true, beam.from, 0.11 * (1.0 + 0.4 * beam.heat), tint * (0.8 + beam.heat));
            }
            if style == Style::Reclaimer {
                gathers(canvas, beam, now);
            }
            if going {
                throws(fx, beam, style, tint, dt);
            }
        }
    }
    // the lens glows on for a while after it
    let lens = colour(style, 0, t.heat) * (0.25 + 1.0 * t.heat);
    let wide = if style == Style::Focus { 0.16 } else { 0.13 };
    if t.on.is_empty() {
        canvas.spot(true, first, wide, lens * t.heat);
        return;
    }
    if style != Style::Prism {
        canvas.spot(true, first, wide * (1.0 + 0.4 * t.heat), lens + colour(style, 0, t.heat) * 0.6);
        canvas.stamp(true, Look::Star, first, wide * (1.3 + 0.8 * t.heat), now * 0.7, colour(style, 0, t.heat) * (0.5 + 1.2 * t.heat));
    }
    if going && b.demo.is_none() {
        sounds.play("beam");
    }
}

/// Which beam is on whom: each stays with its own as long as the laser does, whoever else has gone.
fn share(beams: &[Beam], on: &[u32]) -> Vec<Option<u32>> {
    let held = |b: &Beam| b.on.filter(|id| on.contains(id));
    let mut new = on.iter().copied().filter(|id| beams.iter().all(|b| b.on != Some(*id)));
    beams.iter().map(|b| held(b).or_else(|| new.next())).collect()
}

/// The spot has gone on: that much of the ground is burnt.
fn scratch(beam: &mut Beam) {
    let at = beam.to.with_y(0.035);
    let last = *beam.last.get_or_insert(at);
    let far = last.distance(at);
    if far > PIECE {
        // (one that jumps leaves none)
        if far < 0.6 {
            beam.scars.push((last, at, 0.0));
        }
        beam.last = Some(at);
    }
}

fn scars(canvas: &mut Canvas, beam: &mut Beam, tint: LinearRgba, step: f32) {
    beam.scars.retain_mut(|(from, to, age)| {
        *age += step;
        let left = 1.0 - *age / COOLS;
        if left > 0.0 {
            let soot = LinearRgba::new(0.01, 0.006, 0.006, 0.75 * (left * 2.0).min(1.0));
            canvas.strip(false, *from, *to, 0.13, soot, soot);
            // bright where it was a moment ago, then a dull red
            let glow = rgb(0.9, 0.07, 0.01).mix(&tint, left * left) * (left * left * 1.7);
            canvas.strip(true, *from + Vec3::Y * 0.01, *to + Vec3::Y * 0.01, 0.055 + 0.03 * left, glow, glow);
        }
        left > 0.0
    });
}

/// The beam itself: a white core in a sheath, light that runs along it, and what each form makes of that.
fn shine(canvas: &mut Canvas, beam: &Beam, style: Style, tint: LinearRgba, now: f32) {
    let (heat, out) = (beam.heat, beam.out);
    let going = beam.on.is_none();
    // it comes out of the lens, and when it is over its last light runs after it
    let (from, to) = if going { (beam.from.lerp(beam.to, 1.0 - out), beam.to) } else { (beam.from, beam.from.lerp(beam.to, out)) };
    let long = from.distance(to);
    if long < 0.02 {
        return;
    }
    let way = (to - from) / long;
    let (side, up) = round(way);
    let breath = 0.88 + 0.12 * (now * 31.0).sin() * (now * 13.0).cos();
    let wide = match style {
        Style::Plain(n) => 0.026 + 0.006 * f32::from(n),
        Style::Prism => 0.034,
        Style::Focus => 0.032,
        Style::Reclaimer => 0.036,
    } * (1.0 + 1.1 * heat)
        * breath;
    let core = tint.mix(&LinearRgba::WHITE, 0.35 + 0.5 * heat);

    if style == Style::Focus {
        // a cone of light that narrows to a needle, and rings that close on their way down
        let mouth = 0.34;
        canvas.taper(from, to, (mouth, 0.05), tint * (0.45 + 0.40 * heat), tint * (0.9 + 0.8 * heat));
        for x in [-0.42, 0.42] {
            canvas.taper(from + side * mouth * x, to, (0.03, 0.03), tint * 0.6, tint * 1.5);
        }
        canvas.taper(from, to, (wide * 0.5, wide * 1.6), core * (0.6 + 1.2 * heat), core * (1.8 + 1.6 * heat));
        let rings = (long * 1.6) as usize + 2;
        for k in 0..rings {
            let x = (k as f32 / rings as f32 + now * (0.55 + 0.8 * heat)).fract();
            let radius = mouth * 0.5 * (1.0 - x) + 0.02;
            let light = tint.mix(&LinearRgba::WHITE, 0.3) * ((x * 6.0).min(1.0) * (0.7 + 1.3 * x) * (0.7 + 0.8 * heat));
            let at = from.lerp(to, x);
            hoop(canvas, at, (side, up), radius, 0.022, light);
        }
        return;
    }

    // it swells where light runs along it; what a reclaimer takes runs home
    let (every, speed) = (0.75 - 0.15 * heat, if style == Style::Reclaimer { -2.4 } else { 3.6 + 2.0 * heat });
    let steps = (long * 16.0) as usize + 2;
    let on = |i: usize| i as f32 / steps as f32;
    let swell = |i: usize| {
        // (long behind and blunt ahead)
        let part = ((on(i) * long - now * speed) / every).rem_euclid(1.0);
        let part = if speed > 0.0 { part } else { 1.0 - part };
        part.powi(3) * ((1.0 - part) * 5.0).min(1.0) * (on(i) * long * 5.0).min(1.0)
    };
    canvas.ribbon(steps, |i| (from.lerp(to, on(i)), wide * (3.8 + 3.4 * swell(i)), tint * (0.32 + 0.25 * heat + 0.35 * swell(i))));
    canvas.ribbon(steps, |i| (from.lerp(to, on(i)), wide * (1.5 + 2.4 * swell(i)), tint * (1.3 + 0.6 * swell(i))));
    canvas.ribbon(steps, |i| (from.lerp(to, on(i)), wide * (0.6 + 1.5 * swell(i)), core * (1.8 + 1.4 * swell(i))));
    // threads that wind round it: none at first, two in the end
    let threads = match style {
        Style::Plain(n) => usize::from(n) - 1,
        Style::Prism => 1,
        _ => 2,
    };
    let (turns, flow) = if style == Style::Reclaimer { (0.9, 5.0) } else { (1.5, -9.0) };
    for k in 0..threads {
        let point = |i: usize| {
            let x = on(i);
            let (sin, cos) = (x * long * turns * TAU + now * flow + k as f32 * PI).sin_cos();
            // it is tied to the beam at both ends
            let radius = (0.045 + 0.03 * heat + if style == Style::Reclaimer { 0.03 } else { 0.0 }) * (x * (1.0 - x) * 12.0).min(1.0);
            from.lerp(to, x) + (side * cos + up * sin) * radius
        };
        let light = tint * (0.8 + 0.5 * heat);
        canvas.ribbon(steps, |i| (point(i), 0.022, light));
    }
}

/// From a reclaimer's victim the ember flows back, `now` in seconds.
fn gathers(canvas: &mut Canvas, beam: &Beam, now: f32) {
    const MOTES: u32 = 6;
    let run = now * 2.2 / beam.from.distance(beam.to).max(1.0);
    for k in 0..MOTES {
        let on = run + k as f32 / MOTES as f32;
        let (part, own) = (on.fract(), on as u32 * 17 + k * 5);
        // slow at first, and then it is drawn in
        let x = part * part * (3.0 - 2.0 * part);
        let off = Vec3::new(luck(own) - 0.5, luck(own + 1) - 0.5, luck(own + 2) - 0.5) * 0.34;
        let bow = Vec3::Y * 0.30 * (part * PI).sin() + off * (1.0 - part);
        let at = beam.to.lerp(beam.from, x) + bow;
        let glow = (part * 5.0).min(1.0) * ((1.0 - part) * 6.0).min(1.0) * beam.out;
        canvas.stamp(true, Look::Shard, at, 0.075, own as f32 + part * 7.0, rgb(1.0, 0.55, 0.12) * (3.0 * glow));
        canvas.spot(true, at, 0.10, EMBER * (0.8 * glow));
    }
}

/// Where it ends the shell boils.
fn boil(canvas: &mut Canvas, beam: &Beam, style: Style, tint: LinearRgba, now: f32) {
    let (heat, at) = (beam.heat, beam.to);
    let big = (0.10 + 0.10 * heat) * beam.out;
    let beat = (now * 17.0) as u32;
    for k in 0..3 {
        let odd = |n: u32| luck(beat * 7 + k * 31 + n) - 0.5;
        let off = Vec3::new(odd(1), odd(2), odd(3)) * big * 1.3;
        canvas.spot(true, at + off * 1.2, big * (0.42 + 0.4 * odd(4)), tint * (1.1 + 0.6 * heat));
    }
    canvas.spot(true, at, big * 1.1, tint * 0.7);
    canvas.spot(true, at, big * 0.36, tint.mix(&LinearRgba::WHITE, 0.6) * (1.8 + heat));
    canvas.stamp(true, Look::Splash, at, big * 1.7, beat as f32 * 2.4, tint * (0.7 + 0.5 * heat));
    canvas.pool(true, at.with_y(at.y.min(0.24)), big * 4.0, tint * (0.22 + 0.25 * heat));
    if style == Style::Focus {
        // the needle: a star that gets longer and sharper
        canvas.stamp(true, Look::Star, at, 0.16 + 0.26 * heat, -now * 1.3, tint.mix(&LinearRgba::WHITE, 0.5) * (0.8 + 1.8 * heat));
    }
}

/// Drops of what it melts.
fn throws(fx: &mut Effects, beam: &Beam, style: Style, tint: LinearRgba, dt: f32) {
    let (heat, at) = (beam.heat, beam.to);
    let many = if style == Style::Prism { 7.0 } else { 9.0 + 9.0 * heat };
    if fx.chance() < dt * many {
        let way = fx.any();
        let speed = Vec3::new(way.x, 1.1 + 0.6 * way.y, way.z) * fx.between(0.9, 1.7);
        let life = fx.between(0.35, 0.65);
        fx.bit(Bit {
            at,
            speed,
            fall: 6.5,
            life,
            size: (0.06 + 0.02 * heat, 0.02),
            colour: tint.mix(&LinearRgba::WHITE, 0.3) * 3.2,
            to: Some(rgb(0.9, 0.06, 0.01)),
            streak: 0.045,
            drag: 0.5,
            ..default()
        });
    }
    if fx.chance() < dt * (1.5 + 2.0 * heat) {
        let turn = fx.chance() * TAU;
        fx.bit(Bit {
            at: at + Vec3::Y * 0.1,
            speed: Vec3::Y * 0.7,
            life: 0.8,
            size: (0.06, 0.22),
            colour: LinearRgba::new(0.10, 0.08, 0.09, 0.35),
            light: false,
            look: Look::Smoke,
            turn,
            ..default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_from_ruby_over_orange_to_white_gold() {
        let [cold, warm, hot] = [0.0, 0.5, 1.0].map(heated);
        assert!(cold.green < 0.1 && cold.blue < 0.1);
        assert!(warm.green > cold.green * 3.0 && warm.blue < 0.1);
        assert!(hot.green > 0.5 && hot.blue > warm.blue);
        // (rose is the colour of the hollow ones)
        assert!([cold, warm, hot].iter().all(|c| c.blue < c.green + 0.01));
    }

    #[test]
    fn each_beam_of_a_prism_has_its_own_colour() {
        let far = |a: LinearRgba, b: LinearRgba| (a.red - b.red).abs() + (a.green - b.green).abs() + (a.blue - b.blue).abs();
        let of = |n| colour(Style::Prism, n, 0.5);
        assert!(far(of(0), of(1)) > 0.6 && far(of(1), of(2)) > 0.6 && far(of(0), of(2)) > 0.6);
    }

    #[test]
    fn a_beam_stays_with_its_own() {
        let beams = [Some(4), Some(7), Some(9)].map(|on| Beam { on, ..default() });
        assert_eq!(share(&beams, &[7, 9]), [None, Some(7), Some(9)]);
        assert_eq!(share(&beams, &[7, 9, 2]), [Some(2), Some(7), Some(9)]);
    }

    #[test]
    fn the_scratch_follows_the_spot_but_does_not_jump() {
        let mut beam = Beam { to: Vec3::ZERO, ..default() };
        for n in 0..=10 {
            beam.to = Vec3::X * 0.05 * n as f32;
            scratch(&mut beam);
        }
        let n = beam.scars.len();
        assert!((3..=5).contains(&n), "{n}");
        assert!(beam.scars.windows(2).all(|w| w[0].1 == w[1].0), "without a gap");
        beam.to = Vec3::X * 5.0;
        scratch(&mut beam);
        assert_eq!(beam.scars.len(), n);
    }
}
