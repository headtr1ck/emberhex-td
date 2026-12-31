//! Limp bodies: a stiff middle that falls, tumbles and slides, and limbs that hang on it. Only as
//! much physics as it takes to look right from above, and it can't blow up: everything is moved
//! first and then put back where it may be, and its speed is what came of that.

use bevy::prelude::*;

pub const GRAVITY: f32 = 9.0;
/// Steps are no longer than this, in seconds.
const STEP: f32 = 1.0 / 60.0;
/// How much of its speed a body keeps when it hits the ground.
const BOUNCE: f32 = 0.32;
const RUB: f32 = 0.62;
/// Whatever is thrown harder than this goes no faster.
const FASTEST: f32 = 9.0;
/// Slower than this for `RESTS` seconds, and it lies still.
const SLOW: f32 = 0.09;
const RESTS: f32 = 0.25;
/// After so long it lies still in any case.
const PATIENCE: f32 = 3.0;
/// A step in the ground higher than this is a wall.
const WALL: f32 = 0.07;

/// Something round that stands there: nothing lies in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pillar {
    pub at: Vec2,
    pub radius: f32,
    pub top: f32,
}

/// What a body can lie on or run into.
pub trait Solid {
    fn height(&self, at: Vec2) -> f32;
    fn pillars(&self) -> &[Pillar];
}

/// Puts a ball that has moved from `was` to `at` back above the ground. Says whether it touched it.
/// What was `under` it already is left there, or it would be shot out of the ground.
fn touch(land: &impl Solid, near: &[Pillar], was: Vec3, under: f32, at: &mut Vec3, radius: f32) -> bool {
    let mut touched = false;
    for p in near {
        let off = at.xz() - p.at;
        let deep = p.radius + radius - off.length();
        if at.y < p.top && deep > 0.0 {
            // (slowly, if it was inside already: a tower was built on it)
            let out = off.normalize_or(Vec2::X) * deep.min(0.05);
            *at += Vec3::new(out.x, 0.0, out.y);
            touched = true;
        }
    }
    let mut gap = land.height(at.xz()) + radius - at.y;
    if gap > WALL && gap > land.height(was.xz()) + radius - was.y + WALL {
        (at.x, at.z) = (was.x, was.z);
        gap = land.height(at.xz()) + radius - at.y;
        touched = true;
    }
    gap -= under;
    if gap > 0.0 {
        at.y += gap;
        let slide = (*at - was).xz();
        let stop = (RUB * gap / slide.length().max(1e-6)).min(1.0);
        at.x -= slide.x * stop;
        at.z -= slide.y * stop;
        return true;
    }
    touched
}

/// The turn that is closest to what a matrix does, starting from a guess (Müller and others, 2016).
fn turn_of(m: Mat3, mut turn: Quat) -> Quat {
    for _ in 0..8 {
        let r = Mat3::from_quat(turn);
        let off = r.x_axis.cross(m.x_axis) + r.y_axis.cross(m.y_axis) + r.z_axis.cross(m.z_axis);
        let same = r.x_axis.dot(m.x_axis) + r.y_axis.dot(m.y_axis) + r.z_axis.dot(m.z_axis);
        let by = off / (same.abs() + 1e-9);
        let angle = by.length();
        if angle < 1e-4 {
            break;
        }
        turn = (Quat::from_axis_angle(by / angle, angle.min(1.5)) * turn).normalize();
    }
    turn
}

/// A corner of the stiff middle.
#[derive(Clone, Copy, Debug)]
struct Corner {
    /// Where it is, seen from the middle of the body before it is turned.
    rest: Vec3,
    at: Vec3,
    speed: Vec3,
}

/// A bone that hangs limp from the body or from another limb.
#[derive(Clone, Debug)]
pub struct Limb {
    /// The limb it hangs on, which comes before it, or the body.
    pub on: Option<usize>,
    /// Where its joint is, seen from what it hangs on.
    pub joint: Vec3,
    /// How it is turned at rest, seen from what it hangs on. It points along its own y.
    pub rest: Quat,
    pub long: f32,
    pub thick: f32,
    /// How far it bends, in radians.
    pub bends: f32,
    tip: Vec3,
    speed: Vec3,
    /// Where its joint is and how it is turned in the world.
    from: Vec3,
    now: Quat,
}

impl Limb {
    pub fn new(on: Option<usize>, joint: Vec3, rest: Quat, long: f32, thick: f32, bends: f32) -> Self {
        let (tip, speed, from, now) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Quat::IDENTITY);
        Self { on, joint, rest, long: long.max(0.01), thick, bends, tip, speed, from, now }
    }

    /// Where it begins and where it ends.
    pub fn ends(&self) -> (Vec3, Vec3) {
        (self.from, self.tip)
    }

    /// Something draws at its tip.
    pub fn pull(&mut self, speed: Vec3) {
        self.speed += speed;
    }

    /// How it is turned, seen from what it hangs on.
    pub fn bent(&self, all: &[Limb], body: Quat) -> Quat {
        self.on.map_or(body, |i| all[i].now).inverse() * self.now
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    /// The middle of the stiff part, seen from where the model stands.
    middle: Vec3,
    pub at: Vec3,
    pub turn: Quat,
    corners: [Corner; 8],
    pub limbs: Vec<Limb>,
    /// How large the stiff part is, as a ball.
    pub radius: f32,
    age: f32,
    calm: f32,
    pub still: bool,
}

impl Body {
    /// Where the model stands and how it is turned, and the corners of its stiff part, seen from there.
    pub fn new(at: Vec3, turn: Quat, corners: [Vec3; 8], limbs: Vec<Limb>) -> Self {
        let middle = corners.iter().sum::<Vec3>() / 8.0;
        let at = at + turn * middle;
        let radius = corners.iter().map(|c| c.distance(middle)).sum::<f32>() / 8.0 * 0.6;
        let corners = corners.map(|c| Corner { rest: c - middle, at: at + turn * (c - middle), speed: Vec3::ZERO });
        let mut body = Self { middle, at, turn, corners, limbs, radius, age: 0.0, calm: 0.0, still: false };
        body.hang(|limb, from, way| limb.tip = from + way * limb.long);
        body
    }

    /// Where the model stands now.
    pub fn place(&self) -> (Vec3, Quat) {
        (self.at - self.turn * self.middle, self.turn)
    }

    /// Goes through the limbs from the body outwards and turns each towards its tip.
    fn hang(&mut self, mut each: impl FnMut(&mut Limb, Vec3, Vec3)) {
        let (at, turn) = self.place();
        for i in 0..self.limbs.len() {
            let (before, rest) = self.limbs.split_at_mut(i);
            let limb = &mut rest[0];
            let (at, turn) = limb.on.map_or((at, turn), |on| (before[on].from, before[on].now));
            limb.from = at + turn * limb.joint;
            let straight = turn * limb.rest;
            each(limb, limb.from, straight * Vec3::Y);
            let way = (limb.tip - limb.from).normalize_or(straight * Vec3::Y);
            limb.now = (Quat::from_rotation_arc(straight * Vec3::Y, way) * straight).normalize();
        }
    }

    /// It is somewhere else now, and turned another way.
    pub fn put(&mut self, at: Vec3, turn: Quat) {
        let (was, back) = (self.at, turn * self.turn.inverse());
        (self.at, self.turn) = (at + turn * self.middle, turn);
        for c in &mut self.corners {
            c.at = self.at + turn * c.rest;
        }
        for l in &mut self.limbs {
            l.tip = self.at + back * (l.tip - was);
        }
    }

    /// Throws it: `push` is a speed, `spin` a turn in radians a second. Limbs get their share.
    pub fn push(&mut self, push: Vec3, spin: Vec3) {
        (self.still, self.calm, self.age) = (false, 0.0, 0.0);
        for c in &mut self.corners {
            c.speed += push + spin.cross(c.at - self.at);
        }
        for l in &mut self.limbs {
            l.speed += push * 0.8 + spin.cross(l.tip - self.at);
        }
    }

    /// What was its upper side pulls down, and its lower side up, until it lies on its back.
    pub fn turn_over(&mut self, dt: f32) {
        if !self.still {
            self.corners.iter_mut().for_each(|c| c.speed.y -= c.rest.y.signum() * 1.6 * GRAVITY * dt);
        }
    }

    /// Kept from lying in the ball of another body.
    pub fn yield_to(&mut self, at: Vec3, radius: f32, dt: f32) {
        let off = self.at - at;
        let deep = (self.radius + radius) * 0.85 - off.length();
        if deep > 0.0 {
            let away = off.normalize_or(Vec3::X) * deep.min(0.12) * 90.0 * dt;
            for c in &mut self.corners {
                c.speed = c.speed * (1.0 - 5.0 * dt) + away;
            }
        }
    }

    /// Its limbs jerk.
    pub fn jerk(&mut self, mut any: impl FnMut() -> Vec3) {
        for l in &mut self.limbs {
            l.speed += any();
        }
    }

    /// Goes on by so many seconds. Held, only its limbs move.
    pub fn go(&mut self, time: f32, held: bool, land: &impl Solid) {
        if self.still || time <= 0.0 {
            return;
        }
        let near: Vec<Pillar> = land.pillars().iter().filter(|p| p.at.distance(self.at.xz()) < p.radius + 2.0).copied().collect();
        let steps = (time / STEP).ceil().min(8.0);
        for _ in 0..steps as u32 {
            self.step((time / steps).min(STEP), held, land, &near);
        }
    }

    fn step(&mut self, dt: f32, held: bool, land: &impl Solid, near: &[Pillar]) {
        self.age += dt;
        let mut fastest = 0.0f32;
        if !held {
            // whatever is in the ground comes up slowly, and that is no speed
            let deep = self.corners.map(|c| (land.height(c.at.xz()) - c.at.y).max(0.0));
            let up = Vec3::Y * deep.iter().copied().fold(0.0, f32::max).min(0.02);
            let before = self.corners.map(|c| c.at);
            self.corners.iter_mut().for_each(|c| c.at += up);
            let under = deep.map(|d| (d - up.y).max(0.0));
            let was = self.corners.map(|c| c.at);
            let mut hits = [0.0f32; 8];
            for c in &mut self.corners {
                c.speed.y -= GRAVITY * dt;
                c.at += c.speed * dt;
            }
            for _ in 0..2 {
                for (((c, was), under), hit) in self.corners.iter_mut().zip(was).zip(under).zip(&mut hits) {
                    if touch(land, near, was, under, &mut c.at, 0.0) {
                        *hit = hit.max(-c.speed.y);
                    }
                }
                self.stiffen();
            }
            for (((c, was), before), hit) in self.corners.iter_mut().zip(was).zip(before).zip(hits) {
                c.speed = ((c.at - was) / dt * (1.0 - 0.3 * dt)).clamp_length_max(FASTEST);
                if hit > 0.7 {
                    c.speed.y += hit * BOUNCE;
                }
                // (nor is it one to fall back by what it came up: so it goes on forever on the edge of a hex)
                fastest = fastest.max(c.speed.length().min(c.at.distance(before) / dt));
            }
        }
        // a little life is left in them at first
        let tone = 1.5 + 5.0 * (1.0 - self.age * 1.5).max(0.0);
        let stiffer = 2.5 + 4.0 * self.age;
        self.hang(|limb, from, straight| {
            let was = limb.tip;
            limb.speed.y -= GRAVITY * dt;
            limb.speed *= 1.0 - stiffer * dt;
            limb.tip += limb.speed * dt;
            for _ in 0..2 {
                let mut way = (limb.tip - from).normalize_or(straight);
                way = way.lerp(straight, tone * dt * 0.5).normalize_or(straight);
                let bent = way.angle_between(straight);
                if bent > limb.bends {
                    way = straight.lerp(way, limb.bends / bent).normalize_or(straight);
                }
                limb.tip = from + way * limb.long;
                touch(land, near, was, 0.0, &mut limb.tip, limb.thick);
            }
            limb.tip = from + (limb.tip - from).normalize_or(straight) * limb.long;
            limb.speed = ((limb.tip - was) / dt).clamp_length_max(FASTEST);
            fastest = fastest.max(limb.speed.length() * 0.4);
        });
        self.calm = if fastest < SLOW { self.calm + dt } else { 0.0 };
        self.still = !held && (self.calm > RESTS || self.age > PATIENCE);
    }

    /// Puts the corners back into their shape, wherever that has got to.
    fn stiffen(&mut self) {
        self.at = self.corners.iter().map(|c| c.at).sum::<Vec3>() / 8.0;
        let mut m = Mat3::ZERO;
        for c in &self.corners {
            let off = c.at - self.at;
            m += Mat3::from_cols(off * c.rest.x, off * c.rest.y, off * c.rest.z);
        }
        self.turn = turn_of(m, self.turn);
        for c in &mut self.corners {
            c.at = self.at + self.turn * c.rest;
        }
    }

    /// How fast it goes down.
    pub fn falls(&self) -> f32 {
        -self.corners.iter().map(|c| c.speed.y).sum::<f32>() / 8.0
    }

    /// The lowest point of its stiff part.
    pub fn lowest(&self) -> f32 {
        self.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor with a step in it, and a pillar.
    struct Floor(f32, Vec<Pillar>);

    impl Solid for Floor {
        fn height(&self, at: Vec2) -> f32 {
            if at.x > 1.0 { self.0 } else { 0.0 }
        }
        fn pillars(&self) -> &[Pillar] {
            &self.1
        }
    }

    fn brick(at: Vec3, turn: Quat) -> Body {
        let half = Vec3::new(0.15, 0.08, 0.25);
        let corners = std::array::from_fn(|i| {
            let side = |n: usize| if i >> n & 1 == 0 { -1.0 } else { 1.0 };
            Vec3::new(side(0), side(1), side(2)) * half + Vec3::Y * 0.2
        });
        let leg = |x: f32| Limb::new(None, Vec3::new(x * 0.15, 0.2, 0.0), Quat::from_rotation_z(-x * 1.2), 0.2, 0.02, 1.2);
        let shin = |on| Limb::new(Some(on), Vec3::Y * 0.2, Quat::from_rotation_x(0.8), 0.2, 0.02, 1.4);
        Body::new(at, turn, corners, vec![leg(-1.0), leg(1.0), shin(0), shin(1)])
    }

    fn settle(body: &mut Body, land: &Floor) -> f32 {
        let mut time = 0.0;
        while !body.still {
            body.go(1.0 / 60.0, false, land);
            time += 1.0 / 60.0;
            assert!(body.at.is_finite() && body.turn.is_finite() && body.at.length() < 20.0, "{body:?}");
        }
        time
    }

    #[test]
    fn a_body_comes_to_rest_on_the_ground_however_it_is_thrown() {
        let floor = Floor(0.0, vec![]);
        for i in 0..60 {
            let a = i as f32;
            let mut b = brick(Vec3::Y * (a * 0.37).fract(), Quat::from_euler(EulerRot::XYZ, a, a * 1.7, a * 0.3));
            b.push(Vec3::new(a.sin() * 4.0, 3.0, a.cos() * 4.0), Vec3::new(a * 0.2, 5.0, -a * 0.1));
            let time = settle(&mut b, &floor);
            assert!(time < 4.0, "throw {i} took {time} s");
            assert!(b.lowest().abs() < 0.03, "throw {i} lies at {}", b.lowest());
            for l in &b.limbs {
                assert!(l.tip.y > -0.06, "a limb of throw {i} is {} deep", l.tip.y);
            }
        }
    }

    #[test]
    fn at_rest_it_costs_nothing_and_does_not_move() {
        let floor = Floor(0.0, vec![]);
        let mut b = brick(Vec3::ZERO, Quat::IDENTITY);
        settle(&mut b, &floor);
        let place = b.place();
        b.go(1.0, false, &floor);
        assert_eq!(b.place(), place);
        b.push(Vec3::Y * 0.5, Vec3::ZERO);
        assert!(!b.still);
        settle(&mut b, &floor);
        assert!(b.place().0.distance(place.0) < 0.02);
    }

    #[test]
    fn a_step_is_a_wall_from_below_and_none_from_above() {
        let floor = Floor(0.26, vec![]);
        let mut b = brick(Vec3::ZERO, Quat::IDENTITY);
        b.push(Vec3::X * 4.0, Vec3::ZERO);
        settle(&mut b, &floor);
        assert!(b.at.x < 1.05, "it slid up to {}", b.at);
        let mut b = brick(Vec3::new(1.6, 0.26, 0.0), Quat::IDENTITY);
        b.push(Vec3::new(-4.0, 1.0, 0.0), Vec3::ZERO);
        settle(&mut b, &floor);
        assert!(b.at.x < 0.9 && b.lowest() < 0.05, "it lies at {}", b.at);
    }

    #[test]
    fn who_begins_in_the_ground_is_not_shot_out_of_it() {
        let floor = Floor(0.26, vec![]);
        // half of it is in the step
        let mut b = brick(Vec3::X, Quat::from_rotation_y(0.4));
        let mut high = 0.0f32;
        while !b.still {
            b.go(1.0 / 60.0, false, &floor);
            high = high.max(b.at.y);
        }
        assert!(high < 0.42, "it flew {high} high");
        assert!(b.lowest() > -0.01);
    }

    #[test]
    fn nothing_lies_in_a_pillar() {
        let floor = Floor(0.0, vec![Pillar { at: Vec2::ZERO, radius: 0.4, top: 0.8 }]);
        for i in 0..12 {
            let a = i as f32;
            // on top of it, inside it, and thrown against it
            let from = [Vec3::new(0.1, 1.2, 0.05), Vec3::new(0.02, 0.0, 0.1), Vec3::new(-1.5, 0.1, 0.0)][i % 3];
            let mut b = brick(from, Quat::from_rotation_y(a));
            b.push(if i % 3 == 2 { Vec3::X * 5.0 } else { Vec3::ZERO }, Vec3::Y * a);
            settle(&mut b, &floor);
            assert!(b.at.xz().length() > 0.45, "{i} lies at {}", b.at);
        }
    }

    #[test]
    fn two_bodies_do_not_lie_in_one_place() {
        let floor = Floor(0.0, vec![]);
        let mut a = brick(Vec3::ZERO, Quat::IDENTITY);
        settle(&mut a, &floor);
        let mut b = brick(Vec3::new(0.03, 0.6, 0.02), Quat::IDENTITY);
        while !b.still {
            b.yield_to(a.at, a.radius, 1.0 / 60.0);
            b.go(1.0 / 60.0, false, &floor);
        }
        assert!(a.at.distance(b.at) > a.radius, "{} apart", a.at.distance(b.at));
    }

    #[test]
    fn held_it_stays_and_only_its_limbs_jerk() {
        let floor = Floor(0.0, vec![]);
        let mut b = brick(Vec3::Y, Quat::IDENTITY);
        let (place, bent) = (b.place(), b.limbs[0].bent(&b.limbs, b.turn));
        for i in 0..30 {
            b.jerk(|| Vec3::new(0.0, (i % 3) as f32 - 1.0, 1.0));
            b.go(1.0 / 60.0, true, &floor);
        }
        assert_eq!(b.place(), place);
        assert!(b.limbs[0].bent(&b.limbs, b.turn).angle_between(bent) > 0.05);
    }
}
