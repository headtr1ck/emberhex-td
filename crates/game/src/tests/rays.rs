//! Railgun, laser, tesla coil and drones: all of their looks, and what they cost.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Enemy, TOP, Tower};
use game3_sim::perks::MASTERY;

use super::field::*;
use super::game::*;
use crate::aim::Mount;
use crate::battle::Battle;
use crate::board::world;
use crate::canvas::Shown;
use crate::effects::Effects;
use crate::fire;
use crate::view;

/// All levels and forms before the last step.
const LOOKS: [(u8, u8); 6] = [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)];

/// One tower beside the way, and nobody yet.
fn alone(kind: Tower, (level, form): (u8, u8)) -> Game {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[kind]);
    g.change::<Battle>().sim.setup.perks.mastery = [MASTERY; 13];
    build_along(&mut g, &[kind], level, form);
    g
}

/// How many corners all that glows has now.
fn lights(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    let light = world.query::<(&Shown, &Mesh3d)>().iter(world).find(|(s, _)| **s == Shown::Light).unwrap().1.0.clone();
    world.resource::<Assets<Mesh>>().get(&light).unwrap().count_vertices()
}

/// One shot by itself: how many bits and shows it takes.
fn cost(g: &mut Game, fire: impl FnOnce(&mut Effects, &Battle)) -> (usize, usize) {
    g.app.world_mut().resource_scope(|w, mut fx: Mut<Effects>| {
        fx.clear();
        fire(&mut fx, w.resource::<Battle>());
    });
    let mut most = g.get::<Effects>().load();
    for _ in 0..40 {
        // (the impact and what comes after it count as well)
        g.frame();
        let now = g.get::<Effects>().load();
        most = (most.0.max(now.0), most.1.max(now.1));
    }
    most
}

/// How many are out of their tunnel.
fn field(g: &Game) -> usize {
    g.get::<Battle>().sim.creatures.iter().filter(|c| c.inside <= 0.0).count()
}

#[test]
fn a_shot_of_the_railgun_is_not_dear() {
    for look in LOOKS {
        let mut g = alone(Tower::Railgun, look);
        send(&mut g, &[(Enemy::Crawler, 12)]);
        g.until("them to come", |g| field(g) > 9);
        g.change::<Battle>().paused = true;
        let (bits, shows) = cost(&mut g, |fx, b| {
            // through all who are there
            let (t, c) = (&b.sim.towers[0], &b.sim.creatures[0]);
            let to = c.at + (c.at - t.at).unit() * 2.0;
            let guns = [-0.3, 0.3].map(|x| world(t.at, 0.5) + Vec3::X * x);
            fire::railgun::fires(fx, b, t, guns[1], &guns, world(to, 0.3));
        });
        println!("railgun {look:?}: {bits} bits, {shows} shows");
        assert!((20..=60).contains(&bits) && shows == 1, "{look:?}: {bits} bits, {shows} shows");
    }
}

#[test]
fn a_shot_of_the_tesla_coil_is_not_dear() {
    for look in LOOKS {
        let mut g = alone(Tower::Tesla, look);
        g.change::<Battle>().paused = true;
        let (bits, shows) = cost(&mut g, |fx, b| {
            let t = &b.sim.towers[0];
            let chain: Vec<Vec3> = (1..=t.stats.count + 1).map(|n| world(t.at + Pos::new(n as f32 * 0.8, 1.0), 0.12)).collect();
            fire::tesla::fires(fx, b, t, world(t.at, 0.8), &chain);
            // and nothing comes of a shot at nobody
            fire::tesla::fires(fx, b, t, world(t.at, 0.8), &[]);
        });
        println!("tesla {look:?}: {bits} bits, {shows} shows");
        assert!((5..=60).contains(&bits) && shows == 1, "{look:?}: {bits} bits, {shows} shows");
    }
}

#[test]
fn a_shot_of_a_drone_is_cheap() {
    for look in LOOKS {
        let mut g = alone(Tower::Dronepad, look);
        g.until("the drones", |g| !g.get::<Battle>().sim.drones.is_empty() || !step(g));
        g.change::<Battle>().paused = true;
        let (bits, shows) = cost(&mut g, |fx, b| {
            let d = &b.sim.drones[0];
            if look == (TOP, 2) {
                return fire::drones::bombed(fx, world(d.at, 0.05), 0.75);
            }
            fire::drones::fires(fx, &b.sim, d, Transform::from_translation(world(d.at, 1.1)), world(d.at + Pos::new(0.6, 0.0), 0.15));
        });
        println!("drone {look:?}: {bits} bits, {shows} shows");
        assert!((1..=15).contains(&bits) && shows <= 1, "{look:?}: {bits} bits, {shows} shows");
    }
}

/// The rules go on by one step; there are drones only then.
fn step(g: &mut Game) -> bool {
    g.change::<Battle>().sim.step();
    true
}

#[test]
fn the_railgun_and_the_coil_load_before_they_fire() {
    for (kind, look) in [(Tower::Railgun, (1, 0)), (Tower::Railgun, (TOP, 1)), (Tower::Tesla, (3, 0)), (Tower::Tesla, (TOP, 0))] {
        let mut g = alone(kind, look);
        send(&mut g, &[(Enemy::Shellback, 6)]);
        g.until("a shot", |g| g.get::<Battle>().sim.towers[0].waits() > 0.0);
        let every = 1.0 / g.get::<Battle>().sim.towers[0].stats.rate;
        // nothing else is seen of it than what it does itself
        let mut seen = vec![];
        while g.get::<Battle>().sim.towers[0].waits() > 0.05 {
            g.change::<Effects>().clear();
            g.frame();
            let waits = g.get::<Battle>().sim.towers[0].waits();
            seen.push((waits / every, lights(&mut g)));
        }
        let most = |from: f32, to: f32| seen.iter().filter(|s| (from..to).contains(&s.0)).map(|s| s.1).max().unwrap_or(0);
        let (cool, full) = (most(0.72, 0.95), most(0.0, 0.25));
        assert!(full > cool, "{kind:?} {look:?}: {cool} corners at first, {full} at the end");
    }
}

#[test]
fn a_laser_comes_burns_and_goes_out() {
    for look in LOOKS {
        let mut g = alone(Tower::Laser, look);
        send(&mut g, &[(Enemy::Shellback, 6)]);
        g.until("its beam", |g| !g.get::<Battle>().sim.towers[0].on.is_empty());
        let count = g.get::<Battle>().sim.towers[0].stats.count.max(1) as usize;
        g.seconds(1.5);
        let burning = lights(&mut g);
        assert!(g.get::<Battle>().sim.towers[0].on.len() <= count);
        let (bits, shows) = g.get::<Effects>().load();
        println!("laser {look:?}: {bits} bits, {shows} shows at a time");
        assert!(bits > 0 && bits < 50 && shows == 0, "{look:?}: {bits} bits, {shows} shows");
        // all are gone: it runs out, and does not stay
        g.change::<Battle>().sim.creatures.clear();
        g.seconds(3.0);
        assert!(lights(&mut g) < burning, "{look:?}");
    }
}

#[test]
fn a_drone_fires_once_for_each_shot() {
    let mut g = alone(Tower::Dronepad, (TOP, 1));
    send(&mut g, &[(Enemy::Shellback, 3)]);
    g.until("a shot", |g| g.get::<Battle>().sim.drones.iter().any(|d| d.shot));
    // time all but stands still: it says that it has shot in many pictures
    g.app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME * 0.02)));
    g.frames(3);
    g.change::<Effects>().clear();
    g.frames(10);
    assert!(g.get::<Battle>().sim.drones.iter().any(|d| d.shot), "it still says so");
    assert_eq!(g.get::<Effects>().load().1, 0);
}

#[test]
fn a_drone_keeps_off_whoever_it_shoots_at() {
    for look in LOOKS {
        let mut g = alone(Tower::Dronepad, look);
        send(&mut g, &[(Enemy::Shellback, 3)]);
        let mut far = vec![];
        for _ in 0..(20.0 / FRAME) as u32 {
            g.frame();
            let shown = g.get::<view::Shown>();
            for id in g.get::<Battle>().sim.drones.iter().map(|d| d.id) {
                let gun = shown.others.get(&id).and_then(|e| g.app.world().get::<Mount>(*e));
                far.extend(gun.into_iter().flat_map(|g| &g.fired).map(|f| (f.goal - f.from).with_y(0.0).length()));
            }
        }
        far.sort_by(f32::total_cmp);
        println!("{look:?}: {} shots from {:?}", far.len(), far.first());
        // (those that drop bombs are right above; a first shot may come while it still goes there)
        assert!(look == (TOP, 2) || far.len() > 5 && far[far.len() / 5] > 0.6, "{look:?}: {far:?}");
    }
}
