use std::collections::HashMap;

use bevy::prelude::*;
use game3_sim::kinds::{Enemy, LAST, TOP, TOWERS, Tower};
use game3_sim::perks::MASTERY;

use super::field::*;
use super::game::*;
use crate::aim::{Fires, Mount, ours, sent};
use crate::battle::Battle;
use crate::board::{height, world};
use crate::effects::Effects;
use crate::fire::toxin::{arc, left};
use crate::view::{HIGH, Shown};

#[test]
fn no_two_strikes_from_the_sky_look_the_same() {
    use crate::strike::{FORMS, next, strike};

    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[]);
    let mut fx = g.change::<Effects>();
    let forms: Vec<_> = (0..60).map(|_| next(&mut fx)).collect();
    assert!(forms.windows(2).all(|f| f[0] != f[1]));
    assert!(FORMS.iter().all(|f| forms.contains(f)));
    for form in FORMS {
        strike(&mut g.change::<Effects>(), bevy::math::Vec3::new(0.0, 0.05, 0.0), 1.2, form);
        g.seconds(0.3);
        assert!(g.get::<Effects>().bits() > 12, "{form:?}");
        g.seconds(4.0);
        assert!(g.get::<Effects>().bits() < 5, "{form:?} comes to an end");
    }
}

#[test]
fn an_effect_can_draw_itself_and_do_something_later() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[]);
    let (drawn, done) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
    let (d, e) = (drawn.clone(), done.clone());
    let mut fx = g.change::<Effects>();
    fx.show(0.3, move |canvas, part| {
        assert!((0.0..1.0).contains(&part));
        canvas.spot(true, bevy::math::Vec3::ZERO, 0.1, crate::effects::FIRE);
        d.fetch_add(1, Relaxed);
    });
    fx.after(0.5, move |_| {
        e.fetch_add(1, Relaxed);
    });
    g.seconds(0.4);
    let seen = drawn.load(Relaxed);
    assert!(seen > 3 && done.load(Relaxed) == 0);
    g.seconds(0.4);
    assert_eq!((drawn.load(Relaxed), done.load(Relaxed)), (seen, 1), "it is over, and the other came once");
}

/// All steps that a tower can take, as level and form.
const STEPS: [(u8, u8); 11] = [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2), (LAST, 3), (LAST, 6), (LAST, 4), (LAST, 7), (LAST, 5)];

/// Those that shoot, all at that step, and a crowd before them that doesn't die.
fn shooters(g: &mut Game, level: u8, form: u8) {
    let all: Vec<Tower> = TOWERS.into_iter().filter(|k| k.last() >= level && !matches!(k, Tower::Cryo | Tower::Relay)).collect();
    at_level(g, 0, &all);
    g.change::<Battle>().sim.setup.perks.mastery = [MASTERY; 13];
    build_along(g, &all, level, form);
    g.seconds(0.5);
    send(g, &[(Enemy::Crawler, 40), (Enemy::Spore, 30), (Enemy::Skitterer, 14)]);
}

/// How far a shot leaves from where its muzzle is drawn, and by how many degrees it goes elsewhere than that points.
#[derive(Default)]
struct Off {
    shots: u32,
    place: f32,
    angle: f32,
    tilt: (f32, f32),
    yaw: Option<f32>,
    /// How far its head had to jump in the picture of a shot.
    jumps: Vec<f32>,
}

impl Off {
    fn add(&mut self, place: f32, angle: f32) {
        (self.shots, self.place, self.angle) = (self.shots + 1, self.place.max(place), self.angle.max(angle.to_degrees()));
    }
}

fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.0)
}

/// Looks at all that is fired in the picture that has just been drawn.
fn look(g: &Game, found: &mut HashMap<Tower, Off>, thrown: &mut Vec<u32>) {
    let (b, shown) = (g.get::<Battle>(), g.get::<Shown>());
    let drawn = |e: Entity| g.app.world().get::<GlobalTransform>(e).unwrap();
    for t in &b.sim.towers {
        let mount = g.app.world().get::<Mount>(shown.towers[&t.id]).unwrap();
        let off = found.entry(t.kind).or_default();
        off.tilt = (off.tilt.0.min(mount.pitch.to_degrees()), off.tilt.1.max(mount.pitch.to_degrees()));
        let was = off.yaw.replace(mount.yaw).unwrap_or(mount.yaw);
        if !mount.fired.is_empty() {
            off.jumps.push(Vec2::from_angle(was).angle_to(Vec2::from_angle(mount.yaw)).abs().to_degrees());
        }
        let mouth = |i: usize| (drawn(mount.muzzles[i].node), mount.muzzles[i].now.translation);
        // where a shot begins: at the mouth, or for a flyer right above the tower further back in the barrel
        let begins = |f: &Fires| {
            let (muzzle, now) = mouth(f.muzzle);
            let off = f.from - muzzle.translation();
            let behind = (-off.dot(*muzzle.forward())).max(0.0);
            assert!(behind < 0.001 || f.goal.distance(muzzle.translation()) < behind + 0.13, "it begins too far back");
            (muzzle, now.distance(muzzle.translation()).max((off + muzzle.forward() * behind).length()))
        };
        // what is there at once
        let shots: Vec<Vec3> = b.events.iter().filter(|e| ours(e, t.id)).filter_map(|e| sent(b, t.kind, e)).collect();
        if !matches!(t.kind, Tower::Minelayer | Tower::Laser) {
            assert_eq!(shots.len(), mount.fired.len(), "a shot of {:?} without a muzzle", t.kind);
        }
        for shot in mount.fired.iter().filter(|_| t.kind != Tower::Laser) {
            assert!(shots.contains(&shot.goal));
            let (muzzle, place) = begins(shot);
            if t.kind == Tower::Toxin {
                let glob = b.sim.shots.iter().rev().find(|s| s.tower == t.id).unwrap();
                let kept = &g.get::<Effects>().kept[&glob.id];
                assert!(left(kept) == shot.from && world(glob.goal, 0.0) == shot.goal, "it flies another way");
            }
            let way = shot.goal - shot.from;
            let angle = match t.kind {
                Tower::Toxin => muzzle.forward().angle_between(arc(shot.from, shot.goal, 0.01) - shot.from),
                // these are thrown up, and find their way from there
                Tower::Mortar | Tower::Rockets => flat(*muzzle.forward()).angle_between(flat(way)),
                // lightning goes where it likes
                Tower::Tesla => 0.0,
                _ => muzzle.forward().angle_between(way),
            };
            // (several rockets or bombs at once stand side by side)
            let angle = if t.stats.count > 1 && matches!(t.kind, Tower::Mortar | Tower::Rockets) { 0.0 } else { angle };
            off.add(place, angle);
        }
        // what lasts
        for (n, id) in t.on.iter().enumerate().filter(|_| t.kind == Tower::Laser) {
            let c = b.sim.creatures.iter().find(|c| c.id == *id).unwrap();
            let goal = world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.12 });
            let (muzzle, place) = begins(&mount.fired[n]);
            assert_eq!(mount.mouths(t)[n], mount.fired[n].from);
            off.add(place, muzzle.forward().angle_between(goal - mount.fired[n].from));
        }
        if t.kind == Tower::Flamer && !t.on.is_empty() && t.stats.count == 1 {
            let (muzzle, from) = mouth(mount.active(t)[0]);
            // (that is how `fire::flamer` draws it)
            let way = Vec3::new(t.way.x, 0.0, t.way.y) * (t.stats.range - 0.3);
            let foot = height(b.sim.setup.map.cell(t.hex)) + 0.12;
            off.add(muzzle.translation().distance(from), muzzle.forward().angle_between(way.with_y(foot - from.y)));
        }
        // mines that have just left it
        for m in b.sim.mines.iter().filter(|m| m.tower == t.id && m.from != m.at) {
            let Some((from, _)) = shown.starts.get(&m.id).filter(|_| !thrown.contains(&m.id)) else { continue };
            thrown.push(m.id);
            let active = mount.active(t);
            let (muzzle, _) = mouth(active[(mount.turn - 1) % active.len()]);
            off.add(muzzle.translation().distance(*from), flat(*muzzle.forward()).angle_between(flat(world(m.at, 0.0) - *from)));
        }
    }
    for d in &b.sim.drones {
        let Some(gun) = shown.others.get(&d.id).and_then(|e| g.app.world().get::<Mount>(*e)) else { continue };
        for shot in &gun.fired {
            let muzzle = drawn(gun.muzzles[shot.muzzle].node);
            let way = muzzle.forward().angle_between(shot.goal - shot.from);
            found.entry(Tower::Dronepad).or_default().add(muzzle.translation().distance(shot.from), way);
        }
    }
}

#[test]
fn every_shot_leaves_its_muzzle_the_way_the_barrel_points() {
    let mut g = Game::with(&veteran(3));
    let mut bad = vec![];
    for (level, form) in STEPS {
        shooters(&mut g, level, form);
        let (mut found, mut thrown) = (HashMap::new(), vec![]);
        for _ in 0..(12.0 / FRAME) as u32 {
            g.frame();
            look(&g, &mut found, &mut thrown);
        }
        for (kind, mut off) in found {
            // it was already turned there, but for a few times when somebody else is suddenly the first
            off.jumps.sort_by(f32::total_cmp);
            let jump = off.jumps.get(off.jumps.len() / 2).copied().unwrap_or_default();
            println!(
                "{:10} L{level} F{form}: {:4} shots, start off {:.3}, angle off {:5.1}, tilt {:.0?}, jump {jump:.1}",
                kind.spec().id,
                off.shots,
                off.place,
                off.angle,
                off.tilt
            );
            assert!(off.shots > 0 || kind == Tower::Flamer, "{kind:?} never fired");
            // (each shot goes for another place on a body, so a gun that fires fast turns a little from one to the next)
            if off.place > 0.002 || off.angle > 6.0 || jump > 7.0 {
                bad.push((kind, level, form, off.place, off.angle, jump));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
