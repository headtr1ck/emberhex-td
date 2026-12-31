//! What the lance from the sky does where it hits: never twice the same.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::canvas::Look;
use crate::effects::*;

/// The shapes a fireball can have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// A ball that rises on a stem and rolls up into a cap.
    Mushroom,
    /// A column of fire that shoots up the way the beam came down.
    Pillar,
    /// It bursts low, and fire runs over the ground in a ring.
    Crown,
    /// One blow after another, in a row or round about.
    Chain,
    /// Jets that break out to a few sides, with burning lumps that fall far off.
    Jets,
}

pub const FORMS: [Form; 5] = [Form::Mushroom, Form::Pillar, Form::Crown, Form::Chain, Form::Jets];

const SOOT: LinearRgba = LinearRgba::new(0.07, 0.06, 0.075, 0.75);

fn round(turn: f32) -> Vec3 {
    Vec3::new(turn.cos(), 0.0, turn.sin())
}

/// A ball of fire of its own turn, film and time.
fn ball(fx: &mut Effects, at: Vec3, speed: Vec3, size: f32, life: f32) {
    let (turn, spin, which) = (fx.chance() * TAU, (fx.chance() - 0.5) * 1.4, (fx.chance() * 8.0) as u32);
    let (life, size) = (life * fx.between(0.8, 1.25), size * fx.between(0.8, 1.2));
    let warm = fx.between(1.5, 2.1);
    fx.bit(Bit {
        at,
        speed,
        life,
        size: (size * 0.45, size),
        colour: rgb(warm, warm * 0.92, warm * 0.86).with_alpha(0.88),
        look: Look::Blaze,
        turn,
        spin,
        drag: 2.4,
        which,
        ..default()
    });
}

/// A lump that burns as it flies, and leaves a small fire where it falls.
fn lump(fx: &mut Effects, from: Vec3, way: Vec3) {
    const FALL: f32 = 7.0;
    let time = (way.y + (way.y * way.y + 2.0 * FALL * from.y.max(0.0)).sqrt()) / FALL;
    let steps = (time / 0.045) as u32;
    for i in 0..steps {
        let t = i as f32 * 0.045;
        let at = from + way * t - Vec3::Y * (FALL * t * t / 2.0);
        fx.after(t, move |fx| {
            ball(fx, at, Vec3::Y * 0.2, 0.17, 0.34);
            fx.bit(Bit { at, life: 0.12, size: (0.16, 0.05), colour: rgb(1.0, 0.6, 0.2) * 1.6, ..default() });
        });
    }
    let end = from + way * time - Vec3::Y * (FALL * time * time / 2.0);
    fx.after(time, move |fx| {
        fx.kindle(end.with_y(0.04));
        fx.sparks(end.with_y(0.1), 5, 1.2, FIRE);
    });
}

/// The next shape: any but the last one.
pub fn next(fx: &mut Effects) -> Form {
    let more = 1 + (fx.chance() * (FORMS.len() - 1) as f32) as usize;
    fx.struck = (fx.struck + more) % FORMS.len();
    FORMS[fx.struck]
}

pub fn strike(fx: &mut Effects, ground: Vec3, radius: f32, form: Form) {
    fx.show(0.55, move |canvas, part| {
        let (sky, foot, end) = (ground + Vec3::Y * 18.0, ground + Vec3::Y * radius, ground - Vec3::Y * radius * 0.35);
        let out = (1.0 - part) * (1.0 - part);
        let core = (1.0 - part * 1.4).max(0.0).powi(2);
        for (wide, colour) in [(1.5, CYAN * 1.3 * out), (0.6, rgb(0.7, 0.95, 1.0) * 2.4 * core), (0.25, LinearRgba::WHITE * 3.0 * core)] {
            // (it fades into the ground: cut off, its foot would be a straight line)
            let wide = radius * wide * (1.0 + part);
            canvas.line(true, sky, foot, wide, colour, colour);
            canvas.line(true, foot, end, wide, colour, colour * 0.0);
        }
    });
    // the beam's own light is always the same: that is how one knows it
    let at = ground + Vec3::Y * 0.15;
    let turn = fx.chance() * TAU;
    fx.bit(Bit {
        at,
        life: 0.16,
        size: (radius * 2.2, radius * 1.2),
        colour: rgb(0.7, 1.1, 1.3) * 2.0,
        look: Look::Star,
        turn,
        ..default()
    });
    fx.wave(ground, 0.2, radius * 2.6, CYAN * 2.6, 0.5);
    fx.flash(ground, radius * 4.5, CYAN, 0.5);
    fx.sparks(at, 14, 1.6 + radius * 1.7, CYAN);
    let (soot, stones) = (fx.between(0.95, 1.35), fx.between(4.0, 9.0));
    fx.mark(Look::Soot, ground, radius * soot, LinearRgba::new(0.006, 0.005, 0.008, 0.8), 9.0);
    fx.shards(at, (radius * stones) as u32, 1.6 + radius * 1.6, 0.05 + radius * 0.028, LinearRgba::new(0.05, 0.04, 0.055, 1.0));
    fx.shake = 0.9;
    match form {
        Form::Mushroom => mushroom(fx, at, radius),
        Form::Pillar => pillar(fx, at, radius),
        Form::Crown => crown(fx, at, radius),
        Form::Chain => chain(fx, at, radius),
        Form::Jets => jets(fx, at, radius),
    }
}

fn mushroom(fx: &mut Effects, at: Vec3, radius: f32) {
    let lean = fx.any().with_y(0.0) * 0.25;
    fx.smoke(at, 5, radius * 0.9, SOOT);
    for _ in 0..5 {
        let way = fx.any().with_y(0.0);
        ball(fx, at + way * radius * 0.2, way * radius * 0.9 + Vec3::Y * 0.5, radius * 0.75, 0.6);
    }
    let up = fx.between(1.5, 2.1) * radius;
    for i in 0..5 {
        let part = i as f32 / 5.0;
        let stem = at + (Vec3::Y + lean) * up * part * 0.8;
        fx.after(0.06 + part * 0.2, move |fx| ball(fx, stem, Vec3::Y * radius * 1.1, radius * 0.42, 0.65));
    }
    let top = at + (Vec3::Y + lean) * up * 0.7;
    let turn = fx.chance() * TAU;
    fx.after(0.2, move |fx| {
        for i in 0..8 {
            let way = round(turn + i as f32 / 8.0 * TAU);
            ball(fx, top + way * radius * 0.25, way * radius * 1.1 + Vec3::Y * radius * 0.9, radius * 0.62, 0.95);
        }
        ball(fx, top + Vec3::Y * radius * 0.2, Vec3::Y * radius * 1.1, radius * 0.95, 1.1);
    });
    fx.after(0.55, move |fx| fx.smoke(top + Vec3::Y * radius * 0.4, 8, radius, SOOT));
}

fn pillar(fx: &mut Effects, at: Vec3, radius: f32) {
    let (high, twist, turn) = (fx.between(2.4, 3.4) * radius, fx.between(2.0, 5.0), fx.chance() * TAU);
    for i in 0..13 {
        let part = i as f32 / 12.0;
        fx.after(part * 0.26, move |fx| {
            let off = round(turn + part * twist) * radius * 0.28 * (1.0 - part * 0.5);
            let size = radius * (0.85 - 0.45 * part);
            ball(fx, at + off + Vec3::Y * high * part, off * 1.5 + Vec3::Y * radius * 1.6, size, 0.55 + 0.25 * part);
        });
    }
    fx.after(0.12, move |fx| {
        fx.wave(at, radius * 0.3, radius * 1.3, FIRE * 2.2, 0.35);
        fx.ember(at + Vec3::Y * high * 0.5, 6);
    });
    fx.after(0.45, move |fx| fx.smoke(at + Vec3::Y * high * 0.7, 6, radius * 0.7, SOOT));
}

fn crown(fx: &mut Effects, at: Vec3, radius: f32) {
    let (turn, tongues) = (fx.chance() * TAU, 9 + (fx.chance() * 5.0) as u32);
    for i in 0..tongues {
        let way = round(turn + i as f32 / tongues as f32 * TAU);
        for (late, far, size) in [(0.0, 0.35, 0.50), (0.07, 0.75, 0.46), (0.15, 1.15, 0.36)] {
            let reach = far * fx.between(0.85, 1.2);
            fx.after(late, move |fx| ball(fx, at + way * radius * reach, way * radius * 1.4 + Vec3::Y * 0.7, radius * size, 0.5));
        }
    }
    ball(fx, at, Vec3::Y * 0.6, radius * 0.9, 0.5);
    fx.wave(at, radius * 0.3, radius * 1.7, FIRE * 2.6, 0.4);
    fx.after(0.3, move |fx| fx.smoke(at, 9, radius * 1.3, SOOT));
}

fn chain(fx: &mut Effects, at: Vec3, radius: f32) {
    let (turn, row, blows) = (fx.chance() * TAU, fx.chance() < 0.5, 4 + (fx.chance() * 3.0) as u32);
    for i in 0..blows {
        let part = i as f32 / (blows - 1) as f32;
        // through the middle from one side to the other, or outwards in a spiral
        let off = if row { round(turn) * (part - 0.5) * 1.7 } else { round(turn + part * TAU * 0.85) * (0.25 + 0.6 * part) };
        let (size, high) = (radius * fx.between(0.45, 0.85), fx.between(0.0, 0.5));
        let place = at + off * radius + Vec3::Y * high;
        fx.after(i as f32 * 0.085, move |fx| {
            fx.explosion(place, size * 0.75, FIRE);
            for _ in 0..3 {
                let way = fx.any();
                ball(fx, place + way * size * 0.2, way.with_y(way.y.abs() + 0.5) * size, size * 0.8, 0.6);
            }
            fx.shake = fx.shake.max(0.55);
        });
    }
}

fn jets(fx: &mut Effects, at: Vec3, radius: f32) {
    let (turn, arms) = (fx.chance() * TAU, 3 + (fx.chance() * 3.0) as u32);
    for _ in 0..4 {
        let way = fx.any();
        ball(fx, at + way * radius * 0.2, way.with_y(way.y.abs() + 0.4) * radius, radius * 0.75, 0.55);
    }
    for i in 0..arms {
        let round = round(turn + (i as f32 + fx.between(-0.25, 0.25)) / arms as f32 * TAU);
        let way = (round + Vec3::Y * fx.between(0.35, 1.1)).normalize();
        let far = radius * fx.between(1.3, 2.0);
        for k in 0..6 {
            let part = k as f32 / 5.0;
            fx.after(part * 0.13, move |fx| {
                ball(fx, at + way * far * part, way * radius * 2.0, radius * (0.55 - 0.33 * part), 0.42 + 0.15 * part);
            });
        }
        let throw = round * fx.between(1.2, 2.2) + Vec3::Y * fx.between(2.4, 3.6);
        lump(fx, at + way * far * 0.3, throw);
    }
    fx.after(0.3, move |fx| fx.smoke(at, 6, radius, SOOT));
}
