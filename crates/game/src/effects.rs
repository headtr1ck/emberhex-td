//! Sparks, smoke, beams and waves of light, all drawn on the canvas.

use bevy::prelude::*;

use crate::canvas::Canvas;

pub fn rgb(r: f32, g: f32, b: f32) -> LinearRgba {
    LinearRgba::rgb(r, g, b)
}

pub const CYAN: LinearRgba = LinearRgba::rgb(0.1, 0.75, 1.0);
pub const EMBER: LinearRgba = LinearRgba::rgb(1.0, 0.28, 0.04);
pub const FIRE: LinearRgba = LinearRgba::rgb(1.0, 0.30, 0.03);
pub const VIOLET: LinearRgba = LinearRgba::rgb(0.55, 0.4, 1.0);
pub const POISON: LinearRgba = LinearRgba::rgb(0.35, 1.0, 0.12);
pub const FROST: LinearRgba = LinearRgba::rgb(0.55, 0.88, 1.0);
pub const HEAL: LinearRgba = LinearRgba::rgb(0.3, 1.0, 0.55);

#[derive(Clone, Copy)]
pub struct Bit {
    pub at: Vec3,
    pub speed: Vec3,
    pub fall: f32,
    pub age: f32,
    pub life: f32,
    pub size: (f32, f32),
    pub colour: LinearRgba,
    pub light: bool,
    /// Drawn as a streak along its way this long, in seconds of travel.
    pub streak: f32,
}

impl Default for Bit {
    fn default() -> Self {
        Self {
            at: Vec3::ZERO,
            speed: Vec3::ZERO,
            fall: 0.0,
            age: 0.0,
            life: 0.5,
            size: (0.1, 0.0),
            colour: LinearRgba::WHITE,
            light: true,
            streak: 0.0,
        }
    }
}

struct Beam {
    points: Vec<Vec3>,
    width: f32,
    colour: LinearRgba,
    age: f32,
    life: f32,
}

struct Wave {
    at: Vec3,
    from: f32,
    to: f32,
    colour: LinearRgba,
    age: f32,
    life: f32,
}

/// More than this many bits at once and new ones are left out.
const MOST: usize = 900;

#[derive(Resource)]
pub struct Effects {
    bits: Vec<Bit>,
    beams: Vec<Beam>,
    waves: Vec<Wave>,
    luck: u32,
    pub shake: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self { bits: vec![], beams: vec![], waves: vec![], luck: 0x1234_5678, shake: 0.0 }
    }
}

impl Effects {
    pub fn clear(&mut self) {
        self.bits.clear();
        self.beams.clear();
        self.waves.clear();
        self.shake = 0.0;
    }

    pub fn chance(&mut self) -> f32 {
        self.luck ^= self.luck << 13;
        self.luck ^= self.luck >> 17;
        self.luck ^= self.luck << 5;
        (self.luck >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn any(&mut self) -> Vec3 {
        Vec3::new(self.chance() - 0.5, self.chance() - 0.5, self.chance() - 0.5) * 2.0
    }

    pub fn bit(&mut self, bit: Bit) {
        if self.bits.len() < MOST {
            self.bits.push(bit);
        }
    }

    pub fn beam(&mut self, points: Vec<Vec3>, width: f32, colour: LinearRgba, life: f32) {
        self.beams.push(Beam { points, width, colour, age: 0.0, life });
    }

    pub fn wave(&mut self, at: Vec3, from: f32, to: f32, colour: LinearRgba, life: f32) {
        self.waves.push(Wave { at, from, to, colour, age: 0.0, life });
    }

    pub fn sparks(&mut self, at: Vec3, n: u32, speed: f32, colour: LinearRgba) {
        for _ in 0..n {
            let way = (self.any() + Vec3::Y * 0.6) * speed;
            let life = 0.2 + 0.3 * self.chance();
            self.bit(Bit { at, speed: way, fall: 5.0, life, size: (0.05, 0.02), colour: colour * 4.0, streak: 0.05, ..default() });
        }
    }

    pub fn explosion(&mut self, at: Vec3, radius: f32, colour: LinearRgba) {
        self.bit(Bit {
            at: at + Vec3::Y * 0.1,
            life: 0.16,
            size: (radius * 1.5, radius * 0.7),
            colour: (colour + rgb(0.35, 0.22, 0.12)) * 1.8,
            ..default()
        });
        for _ in 0..(5.0 + radius * 7.0) as u32 {
            let way = self.any();
            let life = 0.25 + 0.3 * self.chance();
            self.bit(Bit {
                at: at + way * radius * 0.2,
                speed: Vec3::new(way.x, way.y.abs() * 0.8 + 0.2, way.z) * radius * 2.4,
                life,
                size: (radius * 0.38, radius * 0.1),
                colour: colour * 2.6,
                ..default()
            });
        }
        for _ in 0..(3.0 + radius * 3.0) as u32 {
            let way = self.any();
            let life = 0.6 + 0.5 * self.chance();
            self.bit(Bit {
                at: at + way * radius * 0.35 + Vec3::Y * 0.1,
                speed: way * 0.3 + Vec3::Y * 0.6,
                life,
                size: (radius * 0.35, radius * 0.75),
                colour: LinearRgba::new(0.03, 0.025, 0.035, 0.5),
                light: false,
                ..default()
            });
        }
        self.sparks(at, (radius * 7.0) as u32, 1.2 + radius * 1.4, colour);
        self.wave(at, radius * 0.2, radius, colour * 2.0, 0.28);
    }
}

fn run(mut fx: ResMut<Effects>, mut canvas: ResMut<Canvas>, time: Res<Time>) {
    let dt = time.delta_secs();
    let fx = &mut *fx;
    fx.shake = (fx.shake - dt * 2.4).max(0.0);
    fx.bits.retain_mut(|b| {
        b.age += dt;
        b.speed.y -= b.fall * dt;
        b.speed *= 1.0 - (1.8 * dt).min(0.5);
        b.at += b.speed * dt;
        if b.at.y < 0.02 && b.fall > 0.0 {
            b.at.y = 0.02;
            b.speed.y = b.speed.y.abs() * 0.4;
        }
        let t = b.age / b.life;
        if t >= 1.0 {
            return false;
        }
        let size = b.size.0 + (b.size.1 - b.size.0) * t;
        let out = (1.0 - t) * (1.0 - t).sqrt();
        if b.light {
            let colour = (b.colour * out).with_alpha(1.0);
            if b.streak > 0.0 {
                canvas.line(true, b.at - b.speed * b.streak, b.at, size, colour * 0.1, colour);
            } else {
                canvas.spot(true, b.at, size, colour);
            }
        } else {
            canvas.spot(false, b.at, size, b.colour.with_alpha(b.colour.alpha * (1.0 - t)));
        }
        true
    });
    fx.beams.retain_mut(|b| {
        b.age += dt;
        let t = b.age / b.life;
        if t >= 1.0 {
            return false;
        }
        let out = (1.0 - t) * (1.0 - t);
        for w in b.points.windows(2) {
            canvas.line(true, w[0], w[1], b.width * (1.0 + t), b.colour * out, b.colour * out);
            canvas.line(true, w[0], w[1], b.width * 0.35, LinearRgba::WHITE * out * 3.0, LinearRgba::WHITE * out * 3.0);
        }
        true
    });
    fx.waves.retain_mut(|w| {
        w.age += dt;
        let t = w.age / w.life;
        if t >= 1.0 {
            return false;
        }
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        canvas.ring(true, w.at + Vec3::Y * 0.04, w.from + (w.to - w.from) * eased, 0.16, w.colour * (1.0 - t));
        true
    });
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Effects>().add_systems(PostUpdate, run.before(crate::canvas::show));
}
