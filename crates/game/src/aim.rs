//! How the towers aim: each turns to whoever is next while it loads, so that at the moment of a shot the
//! barrel it leaves points where it goes. And where their muzzles are, in the picture that is drawn now.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use game3_sim::kinds::{Ending, Tower};
use game3_sim::sim::{Built, Creature, Event, GLOB, SHELL};

use crate::battle::Battle;
use crate::board::{height, world};
use crate::fire::{self, toxin::loft};
use crate::view::{HIGH, Parts, Shown, Step, TowerView};

/// Where shots leave a tower.
pub(crate) struct Muzzle {
    pub step: Step,
    pub number: u8,
    pub node: Entity,
    /// Which of the arms it is on, if it is on one.
    pub arm: Option<usize>,
    /// Where it is on that arm, or else on the barrels or the head. It points where its shots go.
    pub rest: Transform,
    /// Where it is in the world, in the picture that is drawn now.
    pub now: Transform,
}

/// A barrel, or several, that can turn by itself on the barrels of its tower.
pub(crate) struct Arm {
    pub node: Entity,
    pub rest: Transform,
    /// How far to the left it points, and how far up.
    pub turned: (f32, f32),
}

/// A shot of this picture, or a beam.
pub(crate) struct Fires {
    pub muzzle: usize,
    pub goal: Vec3,
    /// Where it begins.
    pub from: Vec3,
}

/// What of a tower can turn, and where it points.
#[derive(Component, Default)]
pub(crate) struct Mount {
    pub head: Option<(Entity, Vec3)>,
    pub barrels: Option<(Entity, Transform)>,
    pub arms: Vec<Arm>,
    /// In their order.
    pub muzzles: Vec<Muzzle>,
    /// Where the barrels hang when they point up, or else down, if that is not at their own point. For the
    /// muzzles of that step, and as seen from the barrels.
    pub hinges: Vec<(Step, bool, Vec3)>,
    pub yaw: f32,
    pub pitch: f32,
    /// How many shots have left it: they take the muzzles in turn.
    pub turn: usize,
    /// It keeps still for so long after a shot, while one sees where that went.
    pub hold: f32,
    /// The shots of this picture, or the beams, in their order.
    pub fired: Vec<Fires>,
    /// Of a drone: how far beside its place on the map it is seen, and whether a shot has just thrown it back.
    pub away: Vec3,
    pub kicked: bool,
    /// And where its guns end now.
    pub ends: Vec3,
}

impl Mount {
    /// Those it uses now: a form or a level that brings muzzles of its own uses only those.
    pub fn active(&self, t: &Built) -> Vec<usize> {
        let best = self.muzzles.iter().map(|m| m.step).filter(|s| s.there(t.level, t.form)).max();
        (0..self.muzzles.len()).filter(|i| Some(self.muzzles[*i].step) == best).collect()
    }

    /// The muzzle whose turn it is.
    pub fn next(&self, t: &Built) -> Option<&Muzzle> {
        let active = self.active(t);
        active.get(self.turn % active.len().max(1)).map(|i| &self.muzzles[*i])
    }

    /// Where its barrels hang while they point up, or down.
    fn hinge(&self, step: Step, up: bool) -> Vec3 {
        self.hinges.iter().find(|h| (h.0, h.1) == (step, up)).map_or(Vec3::ZERO, |h| h.2)
    }

    /// Where its barrels point.
    pub fn ahead(&self, t: &Built) -> Vec3 {
        self.active(t).first().map_or(Vec3::NEG_Z, |i| *self.muzzles[*i].now.forward())
    }

    /// Where its lasting fire comes from: for each beam its own muzzle, or simply all of them.
    pub fn mouths(&self, t: &Built) -> Vec<Vec3> {
        if t.kind == Tower::Laser && !self.fired.is_empty() {
            return self.fired.iter().map(|f| f.from).collect();
        }
        self.active(t).iter().map(|i| self.muzzles[*i].now.translation).collect()
    }

    /// And which way each of those that it uses now points.
    pub fn ways(&self, t: &Built) -> Vec<Vec3> {
        self.active(t).iter().map(|i| *self.muzzles[*i].now.forward()).collect()
    }
}

/// How it gets to its goal.
#[derive(Clone, Copy, PartialEq)]
enum Pace {
    /// It is there: a shot leaves now.
    Now,
    /// It has to be there in so many seconds.
    Within(f32),
    /// While it loads: quickly, and then it follows.
    Soon,
    /// Nobody is there.
    Rest,
}

/// A mine leaves its slip so long before it is armed. Until then the layer turns to where it shall lie.
pub(crate) const FLIES: f32 = 0.48;
/// So far beyond its range a tower looks for whoever comes next.
const AHEAD: f32 = 1.2;
/// How far down and up barrels go: a little over the upright, for a flyer between the axle and the hinge.
const PITCH: (f32, f32) = (-1.0, 2.0);

/// How far up the guns under a drone point, for a goal as seen from their hinge.
pub(crate) fn down(goal: Vec3, muzzles: &[Muzzle]) -> f32 {
    muzzles.first().map_or(0.0, |m| pitch_to((-goal.z, goal.y), &m.rest).clamp(-1.7, 0.3))
}

/// How far up a barrel has to point for a glob to leave it along its way to `goal`.
fn thrown(goal: Vec3, muzzle: &Transform) -> f32 {
    let own = muzzle.forward().y.clamp(-1.0, 1.0).asin();
    // (where the mouth is depends on that again)
    (0..12).fold(0.7, |up, _| {
        let way = goal - Quat::from_rotation_x(up) * muzzle.translation.with_x(0.0);
        (up + f32::atan2(way.y + PI * loft(way.length()), (-way.z).max(0.05)) - own) / 2.0
    })
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// So far an offset is seen from a distance. (Close by it can't be made up for.)
fn aside(off: f32, far: f32) -> f32 {
    (off / far.max(0.01)).clamp(-0.95, 0.95).asin()
}

/// How far to the left something has to turn about its middle for what leaves `muzzle` on it to go to `goal`.
fn yaw_to(goal: Vec3, muzzle: &Transform) -> f32 {
    let out = muzzle.forward();
    let own = f32::atan2(-out.x, -out.z);
    let side = muzzle.translation.dot(Vec3::new(own.cos(), 0.0, -own.sin()));
    f32::atan2(-goal.x, -goal.z) - own + aside(side, goal.xz().length())
}

/// The same for how far up, with a goal that is so `far` ahead of the hinge and so `high` above it.
fn pitch_to((far, high): (f32, f32), muzzle: &Transform) -> f32 {
    let own = muzzle.forward().y.clamp(-1.0, 1.0).asin();
    let over = muzzle.translation.y * own.cos() + muzzle.translation.z * own.sin();
    f32::atan2(high, far) - aside(over, far.hypot(high)) - own
}

/// A part of the way from one angle to another, the short way round.
fn swing(from: f32, to: f32, pace: Pace, run: f32) -> f32 {
    let far = wrap(to - from);
    from + match pace {
        Pace::Now => far,
        Pace::Within(left) => far * (run / (left + run).max(1e-4)),
        // (it neither creeps up to its goal nor jumps there)
        Pace::Soon => {
            let step = (far.abs() * (1.0 - (-13.0 * run).exp())).clamp(1.6 * run, 18.0 * run);
            step.min(far.abs()).copysign(far)
        }
        Pace::Rest => far * (1.0 - (-2.5 * run).exp()),
    }
}

/// Which arm takes which goal, so that they don't cross: both are given by how far to the left they are.
pub(crate) fn share(arms: &[f32], goals: &[f32]) -> Vec<usize> {
    let order = |of: &[f32]| {
        let mut order: Vec<usize> = (0..of.len()).collect();
        order.sort_by(|a, b| of[*a].total_cmp(&of[*b]));
        order
    };
    let (left, right) = (order(arms), order(goals));
    let mut takes = vec![0; arms.len()];
    for (n, arm) in left.into_iter().enumerate() {
        takes[arm] = right[n * goals.len() / arms.len()];
    }
    takes
}

/// The middle of the narrowest view that has all of these in it.
fn between(ways: &[f32]) -> f32 {
    let mut ways: Vec<f32> = ways.iter().map(|w| w.rem_euclid(TAU)).collect();
    ways.sort_by(f32::total_cmp);
    let gap = |i: usize| (ways[(i + 1) % ways.len()] - ways[i]).rem_euclid(TAU);
    let widest = (0..ways.len()).max_by(|a, b| gap(*a).total_cmp(&gap(*b))).unwrap_or(0);
    let gap = if ways.len() == 1 { TAU } else { gap(widest) };
    ways[widest] + gap + (TAU - gap) / 2.0
}

/// Whether it is a shot of this tower.
pub(crate) fn ours(event: &Event, id: u32) -> bool {
    matches!(event, Event::Fired { tower, .. } | Event::Ray { tower, .. } | Event::Arc { tower, .. } if *tower == id)
}

/// Where a tower sends what it fires at a place on the map.
pub(crate) fn sent(b: &Battle, kind: Tower, event: &Event) -> Option<Vec3> {
    match event {
        // (a glob falls to the ground)
        Event::Fired { at, .. } if kind == Tower::Toxin => Some(world(*at, 0.0)),
        Event::Fired { at, .. } => Some(fire::spot(b, *at)),
        Event::Ray { to, .. } => Some(world(*to, 0.3)),
        Event::Arc { points, .. } => points.get(1).map(|p| fire::spot(b, *p)),
        _ => None,
    }
}

/// What it will aim at next, and how much time it has to turn there.
fn next(b: &Battle, t: &Built, mine: Option<(Vec3, f32)>) -> (Vec<Vec3>, Pace) {
    let sim = &b.sim;
    let ahead = Vec3::new(t.way.x, 0.0, t.way.y);
    let spot = |c: &Creature| world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.12 });
    match t.kind {
        Tower::Minelayer => return mine.map_or((vec![], Pace::Soon), |(at, left)| (vec![at], Pace::Within(left))),
        // these burn all the time, and are never anywhere else
        Tower::Flamer if t.wall.is_some() || !t.on.is_empty() => {
            // (the end of a cone is as far from its mouth as its range says)
            let foot = height(sim.setup.map.cell(t.hex)) + 0.12;
            return (vec![world(t.at, foot) + ahead * (t.stats.range + 0.3)], Pace::Now);
        }
        Tower::Laser if !t.on.is_empty() => {
            let on = t.on.iter().filter_map(|id| sim.creatures.iter().find(|c| c.id == *id));
            return (on.map(spot).collect(), Pace::Now);
        }
        _ => {}
    }
    let mut found = sim.sights(t, 0.0);
    if found.is_empty() {
        // whoever will be there first
        let near = |c: &&Creature| c.at.distance(t.at);
        found = sim.sights(t, AHEAD).into_iter().min_by(|a, b| near(a).total_cmp(&near(b))).into_iter().collect();
    }
    if found.is_empty() {
        return (vec![], Pace::Rest);
    }
    let goals = found.into_iter().take(if several(t) || spreads(t) { t.stats.count as usize } else { 1 }).map(|c| match t.kind {
        // the shot goes to where it will be, and a ray through it as far as it reaches
        Tower::Mortar => fire::aim(b, sim.ahead(c, SHELL)),
        Tower::Toxin => world(sim.ahead(c, GLOB), 0.0),
        Tower::Railgun => world(t.at + (c.at - t.at).unit() * t.stats.range, 0.3),
        _ => spot(c),
    });
    (goals.collect(), Pace::Soon)
}

/// Whether it fires at several at once, with an arm for each.
fn several(t: &Built) -> bool {
    matches!(t.kind, Tower::Pulse | Tower::Laser) && t.stats.count > 1
}

/// Whether each rocket of a salvo goes to somebody else: then it looks at the middle of them.
fn spreads(t: &Built) -> bool {
    t.kind == Tower::Rockets && t.stats.count > 2 && t.stats.ending != Some(Ending::Barrage)
}

/// How much of the time between two salvos one takes, if there is enough left to load any tube anew until the next:
/// then each rocket can have the tube that points to its goal.
pub(crate) fn fans(t: &Built) -> Option<f32> {
    let part = 0.12 * t.stats.count as f32 * t.stats.rate;
    (spreads(t) && part < 0.6).then_some(part)
}

/// Whether its barrels go up and down to aim. (The others throw, and their shots find their way.)
fn tilts(t: &Built) -> bool {
    match t.kind {
        Tower::Pulse | Tower::Laser | Tower::Railgun | Tower::Flak | Tower::Toxin => true,
        // (neither a ring nor a wall)
        Tower::Flamer => t.stats.count == 1,
        _ => false,
    }
}

/// Turns heads, barrels and arms, and says which muzzle each shot leaves.
pub(crate) fn turns(
    battle: Option<Res<Battle>>,
    shown: Res<Shown>,
    mut views: Query<(&TowerView, &mut Mount, &Transform)>,
    mut nodes: Query<&mut Transform, Without<Mount>>,
    time: Res<Time>,
) {
    let _part = crate::debug::part("barrels turn");
    let Some(b) = battle else { return };
    let run = b.passes(time.delta_secs());
    for t in &b.sim.towers {
        let Some((view, mut mount, place)) = shown.towers.get(&t.id).and_then(|e| views.get_mut(*e).ok()) else { continue };
        let m = &mut *mount;
        let active = m.active(t);
        m.fired.clear();
        if active.is_empty() {
            continue;
        }
        let shots: Vec<Vec3> = b.events.iter().filter(|e| ours(e, t.id)).filter_map(|e| sent(&b, t.kind, e)).collect();
        // in the frame of the tower, which may still be springing up
        let own = |at: Vec3| (at - place.translation) / place.scale.max(Vec3::splat(0.05));

        let mine = b.sim.mines.iter().find(|x| x.tower == t.id && x.from != x.at && !shown.starts.contains_key(&x.id));
        let mine = mine.map(|x| (world(x.at, 0.1), (x.arming - FLIES).max(0.0)));
        let (goals, pace) = if shots.is_empty() || t.kind == Tower::Minelayer {
            next(&b, t, mine)
        } else if spreads(t) {
            let waits = b.sim.shots.iter().filter(|s| s.tower == t.id && s.flown <= 0.0);
            (waits.map(|s| world(s.goal, 0.12)).chain(shots.last().copied()).collect(), Pace::Now)
        } else if several(t) {
            (shots[shots.len().saturating_sub(t.stats.count as usize)..].to_vec(), Pace::Now)
        } else {
            (shots[shots.len() - 1..].to_vec(), Pace::Now)
        };
        let still = t.out > 0.0 || b.paused || (m.hold > 0.0 && pace == Pace::Soon);
        // (rockets leave one after the other)
        let all = if t.kind == Tower::Rockets { (0.12 * t.stats.count as f32).min(0.5 / t.stats.rate) } else { 0.0 };
        m.hold = if pace == Pace::Now { (0.35 / t.stats.rate).min(0.3).max(all) } else { m.hold - run };

        // which muzzles they leave, if that doesn't depend on where the arms point
        let lasts = t.kind == Tower::Laser && !t.on.is_empty();
        let shots = if lasts { goals.clone() } else { shots };
        if t.kind != Tower::Minelayer && !several(t) {
            for goal in &shots {
                let muzzle = if m.head.is_none() {
                    // it has no front: whichever is nearest
                    let near = |i: &usize| m.muzzles[*i].rest.translation.distance(own(*goal));
                    active.iter().copied().min_by(|a, b| near(a).total_cmp(&near(b))).unwrap_or_default()
                } else {
                    active[m.turn % active.len()]
                };
                m.fired.push(Fires { muzzle, goal: *goal, from: *goal });
                m.turn += 1;
            }
        }
        // the one that has to point there: the last that fired, or the next that will
        let which = m.fired.last().map_or(active[m.turn % active.len()], |f| f.muzzle);
        let mut from = m.muzzles[which].rest;
        if m.muzzles[which].arm.is_some() || t.stats.count > 1 && t.kind != Tower::Minelayer {
            // an arm makes up for its place itself, and of several at once none is in the middle
            from = Transform::from_translation(from.translation.with_x(0.0));
        }

        let Some((head, neck)) = m.head else { continue };
        let goals: Vec<Vec3> = goals.into_iter().map(own).collect();
        let (barrels, rest) = m.barrels.unzip();
        let rest = rest.unwrap_or_default();
        let level = rest.forward().y.asin();
        let step = m.muzzles[which].step;
        if !still {
            let turned = if several(t) { Transform::IDENTITY } else { rest * from };
            if !goals.is_empty() {
                let ways: Vec<f32> = goals.iter().map(|g| yaw_to(*g - neck, &turned)).collect();
                m.yaw = swing(m.yaw, between(&ways), pace, run);
            }
            let pitch = match goals.first() {
                Some(goal) if tilts(t) && !several(t) => {
                    let to = |up: bool| {
                        let hinge = m.hinge(step, up);
                        let goal = Quat::from_rotation_y(-m.yaw) * (*goal - neck) - rest * hinge;
                        let from = Transform { translation: from.translation - hinge, ..from };
                        let up = if t.kind == Tower::Toxin { thrown(goal, &from) } else { pitch_to((-goal.z, goal.y), &from) };
                        up.clamp(PITCH.0, PITCH.1)
                    };
                    // (it is level for both at the same time)
                    Some(to(true)).filter(|p| *p >= level).unwrap_or_else(|| to(false))
                }
                _ => level,
            };
            m.pitch = swing(m.pitch, pitch, if goals.is_empty() { Pace::Rest } else { pace }, run);
        }
        if let Ok(mut head) = nodes.get_mut(head) {
            head.rotation = Quat::from_rotation_y(m.yaw);
        }
        // (the slip of a minelayer flings what lies on it: its end goes up)
        let flung = if t.kind == Tower::Minelayer { 0.42 * (view.kick * PI).sin().max(0.0) } else { 0.0 };
        let look = Quat::from_rotation_x(m.pitch + flung);
        let hinge = m.hinge(step, m.pitch > level);
        let hangs = rest * hinge - look * hinge;
        let kick = view.kick * if t.kind == Tower::Minelayer { 0.18 } else { 0.09 };
        if let Some(Ok(mut barrels)) = barrels.map(|e| nodes.get_mut(e)) {
            barrels.rotation = look;
            barrels.translation = hangs + look * Vec3::Z * kick;
        }

        // and the arms on the barrels, each to its own goal
        let mut arms: Vec<usize> = active.iter().filter_map(|i| m.muzzles[*i].arm).collect();
        arms.sort_unstable();
        arms.dedup();
        let seen: Vec<Vec3> =
            goals.iter().map(|g| look.inverse() * (Quat::from_rotation_y(-m.yaw) * (*g - neck) - hangs) - Vec3::Z * kick).collect();
        let left = |v: Vec3| f32::atan2(-v.x, -v.z);
        let lie: Vec<f32> = arms.iter().map(|a| left(*m.arms[*a].rest.forward())).collect();
        let takes = if goals.is_empty() { vec![] } else { share(&lie, &seen.iter().map(|g| left(*g)).collect::<Vec<_>>()) };
        for (n, a) in arms.iter().enumerate() {
            let on = active.iter().map(|i| &m.muzzles[*i]).filter(|x| x.arm == Some(*a));
            let count = on.clone().count() as f32;
            let middle = on.clone().map(|x| x.rest.translation).sum::<Vec3>() / count;
            // (of two muzzles on it the one that fires now, or both a little)
            let one = Some(&m.muzzles[which]).filter(|x| x.arm == Some(*a) && !several(t)).map(|x| x.rest);
            let from = one.unwrap_or(Transform { translation: middle, ..on.clone().next().map_or(default(), |x| x.rest) });
            let arm = &mut m.arms[*a];
            let out = arm.rest.forward();
            let to = takes.get(n).map_or((left(*out), out.y.asin()), |g| {
                let goal = seen[*g] - arm.rest.translation;
                (yaw_to(goal, &from), pitch_to((goal.xz().length(), goal.y), &from).clamp(PITCH.0, PITCH.1))
            });
            if !still {
                let pace = if goals.is_empty() { Pace::Rest } else { pace };
                arm.turned = (swing(arm.turned.0, to.0, pace, run), swing(arm.turned.1, to.1, pace, run));
            }
            if let Ok(mut node) = nodes.get_mut(arm.node) {
                node.rotation = Quat::from_rotation_y(arm.turned.0) * Quat::from_rotation_x(arm.turned.1);
            }
        }
        if several(t) && !arms.is_empty() {
            // each from an arm that points there
            let of = |i: &usize| arms.iter().position(|a| Some(*a) == m.muzzles[*i].arm).map(|n| takes[n]);
            for goal in shots {
                let near = |g: &usize| goals[*g].distance(own(goal));
                let at = (0..goals.len()).min_by(|a, b| near(a).total_cmp(&near(b)));
                let those: Vec<usize> = active.iter().copied().filter(|i| of(i) == at).collect();
                // (a single beam comes out of the middle)
                let turn = if t.kind == Tower::Laser { those.len() / 2 } else { m.turn };
                m.fired.extend(those.get(turn % those.len().max(1)).map(|i| Fires { muzzle: *i, goal, from: goal }));
                m.turn += 1;
            }
        }
    }
}

/// Where the muzzles are, now that all has turned. (What the engine knows of that is from the last picture.)
pub(crate) fn finds(battle: Option<Res<Battle>>, shown: Res<Shown>, mut views: Query<(&mut Mount, &mut Parts)>, places: TransformHelper) {
    let _part = crate::debug::part("barrels turn");
    let Some(b) = battle else { return };
    for t in &b.sim.towers {
        let Some((mut mount, mut parts)) = shown.towers.get(&t.id).and_then(|e| views.get_mut(*e).ok()) else { continue };
        for i in mount.active(t) {
            let m = &mut mount.muzzles[i];
            if let Ok(place) = places.compute_global_transform(m.node) {
                m.now = place.compute_transform();
            }
        }
        let Mount { fired, muzzles, .. } = &mut *mount;
        for shot in fired {
            // whoever is nearer than the mouth of the barrel (a flyer right above it) is hit out of the barrel
            let mouth = muzzles[shot.muzzle].now;
            let left = (shot.goal - mouth.translation).dot(*mouth.forward());
            let back = if t.kind != Tower::Toxin && tilts(t) { (0.12 - left).clamp(0.0, 1.0) } else { 0.0 };
            shot.from = mouth.translation - mouth.forward() * back;
        }
        for tube in parts.tubes(t.level, t.form).0 {
            if let Ok(place) = places.compute_global_transform(tube.node) {
                tube.now = place.compute_transform();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fire::toxin::arc;

    fn close(a: f32, b: f32) {
        assert!(wrap(a - b).abs() < 0.001, "{a} is not {b}");
    }

    #[test]
    fn a_muzzle_beside_the_middle_points_at_the_goal_all_the_same() {
        let ways = [Quat::IDENTITY, Quat::from_rotation_y(0.4), Quat::from_rotation_x(0.3)];
        for (goal, look) in [Vec3::new(1.0, 0.0, -2.0), Vec3::new(-1.5, 0.0, 0.7), Vec3::new(0.0, 0.0, 1.0)].into_iter().zip(ways) {
            let muzzle = Transform::from_xyz(0.2, 0.1, -0.4).with_rotation(look);
            let turned = Quat::from_rotation_y(yaw_to(goal, &muzzle));
            let (from, out) = (turned * muzzle.translation, turned * *muzzle.forward());
            close((goal - from).with_y(0.0).angle_between(out.with_y(0.0)), 0.0);
        }
        // up and down likewise: ahead, high above, and nearly overhead
        for goal in [Vec3::new(0.0, -0.4, -1.2), Vec3::new(0.0, 0.9, -1.0), Vec3::new(0.0, 1.5, 0.1)] {
            for tilt in [0.0, 0.3] {
                let muzzle = Transform::from_xyz(0.0, 0.1, -0.4).with_rotation(Quat::from_rotation_x(tilt));
                let turned = Quat::from_rotation_x(pitch_to((-goal.z, goal.y), &muzzle));
                close((goal - turned * muzzle.translation).angle_between(turned * *muzzle.forward()), 0.0);
            }
        }
    }

    #[test]
    fn a_glob_leaves_along_the_barrel() {
        let muzzle = Transform::from_xyz(0.0, 0.05, -0.3);
        for far in [0.8, 2.0, 3.5] {
            let goal = Vec3::new(0.0, -0.5, -far);
            let turned = Quat::from_rotation_x(thrown(goal, &muzzle));
            let from = turned * muzzle.translation;
            let off = (arc(from, goal, 0.001) - from).angle_between(turned * *muzzle.forward());
            assert!(off < 0.03, "{off} at {far}");
            assert!(arc(from, goal, 1.0).distance(goal) < 0.001);
        }
    }

    #[test]
    fn it_turns_the_short_way_and_neither_jumps_nor_creeps() {
        let frame = 1.0 / 60.0;
        close(swing(3.0, -3.0, Pace::Now, frame), -3.0);
        assert!(swing(3.0, -3.0, Pace::Soon, frame) > 3.0);
        for pace in [Pace::Soon, Pace::Within(0.15), Pace::Rest] {
            let (mut at, mut most) = (0.0, 0.0_f32);
            for n in 0..240 {
                let left = if let Pace::Within(all) = pace { Pace::Within((all - n as f32 * frame).max(0.0)) } else { pace };
                let then = swing(at, 1.5, left, frame);
                most = most.max(then - at);
                assert!(then > at - 0.0001 && then < 1.501);
                at = then;
            }
            assert!((at - 1.5).abs() < 0.01 && most <= 18.0 * frame + 0.001, "{at} {most}");
        }
        // not at all while the game stands still
        assert_eq!(swing(0.2, 1.5, Pace::Soon, 0.0), 0.2);
        assert_eq!(swing(0.2, 1.5, Pace::Within(0.1), 0.0), 0.2);
    }

    #[test]
    fn arms_do_not_cross() {
        assert_eq!(share(&[-1.0, 0.0, 1.0], &[0.5, 0.1, -0.4]), [2, 1, 0]);
        // fewer goals than arms: neighbours take the same
        assert_eq!(share(&[1.0, -1.0, 0.0, 2.0], &[0.3, -0.3]), [0, 1, 1, 0]);
        assert_eq!(share(&[0.0, 1.0, 2.0], &[0.3]), [0, 0, 0]);
    }

    #[test]
    fn the_head_goes_to_the_middle_of_its_goals() {
        close(between(&[0.7]), 0.7);
        close(between(&[0.2, 1.0, 0.4]), 0.6);
        // also behind it, where the angles start anew
        close(between(&[3.0, -3.0]), PI);
        close(between(&[-0.2, 0.4]), 0.1);
    }
}
