//! The rockets one sees in a tower are those that fly, and there is a new one in time.

use std::collections::HashMap;

use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, LAST, TOP, Tower};
use game3_sim::perks::MASTERY;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::breech::before;
use crate::view::{Parts, TowerView, suits};

/// One tower, and a crowd before it that doesn't die.
pub fn range(kind: Tower, level: u8, form: u8) -> Game {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[kind]);
    {
        let sim = &mut g.change::<Battle>().sim;
        sim.setup.perks.mastery = [MASTERY; 13];
        sim.setup.strength = 1e6;
        (sim.integrity, sim.most_integrity) = (1_000_000, 1_000_000);
    }
    build_along(&mut g, &[kind], level, form);
    g.until("its model", |g| !tubes(g).is_empty());
    send(&mut g, &[(Enemy::Crawler, 40), (Enemy::Spore, 20)]);
    g
}

struct Seen {
    full: f32,
    shown: bool,
    at: Vec3,
    mesh: AssetId<Mesh>,
}

/// All tubes of all towers, also those of other levels.
fn tubes(g: &mut Game) -> HashMap<Entity, Seen> {
    let world = g.app.world_mut();
    let all: Vec<_> = world.query::<&Parts>().iter(world).flat_map(|p| p.tubes.iter().map(|t| (t.node, t.full, t.wears.0.id()))).collect();
    let look = |(e, full, mesh)| {
        let shown = *world.get::<Visibility>(e).unwrap() != Visibility::Hidden;
        (e, Seen { full, shown, at: world.get::<GlobalTransform>(e).unwrap().translation(), mesh })
    };
    all.into_iter().map(look).collect()
}

/// What flies and looks like something from a tube: where it is, and its shape.
pub fn flying(g: &mut Game) -> HashMap<Entity, (Vec3, AssetId<Mesh>)> {
    let world = g.app.world_mut();
    let mut all = world.query_filtered::<(Entity, &Transform, &Mesh3d), (Without<Name>, Without<ChildOf>)>();
    let shapes: Vec<_> = world.query::<&Parts>().iter(world).flat_map(|p| p.tubes.iter().map(|t| t.wears.0.id())).collect();
    all.iter(world).filter(|(_, _, m)| shapes.contains(&m.0.id())).map(|(e, t, m)| (e, (t.translation, m.0.id()))).collect()
}

/// Watches it for some seconds: whatever leaves was there and takes its place in the air. Gives how many left.
fn watch(g: &mut Game, seconds: f32) -> usize {
    let (mut before, mut flew) = (tubes(g), flying(g));
    let mut left = 0;
    for _ in 0..(seconds / FRAME) as u32 {
        g.frame();
        let (now, fly) = (tubes(g), flying(g));
        for (e, t) in &now {
            let was = &before[e];
            if t.full >= was.full {
                continue;
            }
            left += 1;
            assert!(was.shown && was.full > 0.9, "it was not there yet: {}", was.full);
            assert!(!t.shown, "it is still there");
            let new = fly.iter().filter(|(f, _)| !flew.contains_key(*f)).map(|f| f.1);
            let near = new.filter(|f| f.1 == t.mesh).map(|f| f.0.distance(was.at)).min_by(f32::total_cmp);
            assert!(near.is_some_and(|d| d < 0.25), "nothing flies from there: {near:?}");
        }
        (before, flew) = (now, fly);
    }
    left
}

#[test]
fn every_rocket_that_flies_was_in_its_tube() {
    let steps = [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2), (LAST, 3), (LAST, 6), (LAST, 4), (LAST, 7), (LAST, 5)];
    for (level, form) in steps {
        let mut g = range(Tower::Rockets, level, form);
        assert!(tubes(&mut g).values().all(|t| t.full == 1.0 && t.shown), "it comes with all its rockets");
        g.until("the first shot", |g| !flying(g).is_empty());
        let left = watch(&mut g, 8.0);
        assert!(left > 0, "nothing left in form {form} of level {level}");
    }
}

#[test]
fn a_rocket_is_out_of_its_tube_before_it_turns() {
    for (level, form) in [(1, 0), (TOP, 0), (TOP, 2), (LAST, 5)] {
        let mut g = range(Tower::Rockets, level, form);
        g.until("the first shot", |g| !flying(g).is_empty());
        let (rocket, (first, _)) = flying(&mut g).into_iter().next().unwrap();
        let way: Vec<Vec3> = (0..5).filter_map(|_| (g.frame(), flying(&mut g).get(&rocket).map(|f| f.0 - first)).1).collect();
        let off = way[4].angle_between(way[1]).to_degrees();
        assert!(way[4].length() > 0.2 && off < 2.0, "{level} {form}: it went {} and turned by {off}", way[4].length());
    }
}

#[test]
fn the_ways_of_a_salvo_do_not_cross() {
    let way = |degrees: f32| Quat::from_rotation_y((150.0 + degrees).to_radians()) * Vec3::X;
    let tubes = [-40.0, -24.0, -8.0, 8.0, 24.0, 40.0].map(way);
    // each takes the goal that lies as it does, also where the angles start anew
    assert_eq!(suits(&tubes, &[60.0, -50.0, 10.0, 35.0, -5.0, -20.0].map(way)), [1, 5, 4, 2, 3, 0]);
    // some go to the same one
    assert_eq!(suits(&tubes, &[-30.0, 30.0, 0.0, -30.0, 30.0, 0.0].map(way)), [0, 3, 2, 5, 1, 4]);
}

#[test]
fn a_faster_tower_is_loaded_faster() {
    // three relays that make it faster, power from the reactor, and the clock at three times its speed
    for form in [3, 6] {
        let mut g = range(Tower::Rockets, LAST, form);
        let (plain, hex) = {
            let t = &g.get::<Battle>().sim.towers[0];
            (t.stats.rate, t.hex)
        };
        {
            let sim = &mut g.change::<Battle>().sim;
            let spots: Vec<Hex> = hex.neighbours().into_iter().filter(|h| sim.room(*h).is_ok()).collect();
            for h in spots {
                sim.ember = 100_000;
                let id = sim.build(Tower::Relay, h).unwrap();
                (2..=TOP).for_each(|_| sim.better(id, 1).unwrap());
            }
            assert!(sim.towers[0].stats.rate > plain * 1.05);
        }
        g.until("the first shot", |g| !flying(g).is_empty());
        g.seconds(2.0);
        assert!(watch(&mut g, 4.0) > 0);
        g.change::<Battle>().sim.surge = 100.0;
        g.seconds(1.0);
        assert!(watch(&mut g, 3.0) > 0);
        g.change::<Battle>().sim.surge = 0.0;
        g.change::<Battle>().speed = 3;
        g.seconds(1.0);
        assert!(watch(&mut g, 3.0) > 0);
    }
}

#[test]
fn bombs_that_are_seen_are_thrown_too() {
    for (level, form) in [(TOP, 1), (LAST, 3), (LAST, 6), (LAST, 4), (LAST, 7)] {
        let mut g = range(Tower::Mortar, level, form);
        g.seconds(4.0);
        assert_eq!(watch(&mut g, 8.0) > 0, form != 3, "form {form} of level {level}");
    }
}

#[test]
fn in_a_pause_nothing_moves() {
    let mut g = range(Tower::Rockets, 3, 0);
    g.until("one that is being loaded", |g| tubes(g).values().any(|t| t.full > 0.3 && t.full < 0.6) && !flying(g).is_empty());
    g.change::<Battle>().paused = true;
    g.frames(2);
    let look = |g: &mut Game| -> Vec<(Entity, Vec3)> {
        let mut all: Vec<_> = tubes(g).into_iter().map(|(e, t)| (e, t.at)).chain(flying(g).into_iter().map(|(e, f)| (e, f.0))).collect();
        all.sort_by_key(|a| a.0);
        all
    };
    let was = look(&mut g);
    g.seconds(1.0);
    assert_eq!(look(&mut g), was);
}

#[test]
fn a_rocket_flies_on_when_its_tower_is_gone_and_a_better_tower_is_full() {
    let mut g = range(Tower::Rockets, TOP, 0);
    g.until("a salvo", |g| !flying(g).is_empty());
    let id = g.get::<Battle>().sim.towers[0].id;
    {
        let sim = &mut g.change::<Battle>().sim;
        sim.ember = 100_000;
        sim.better(id, 0).unwrap();
    }
    g.frames(2);
    assert!(tubes(&mut g).values().filter(|t| t.shown).all(|t| t.full > 0.9 || t.full == 0.0));
    g.until("another salvo", |g| flying(g).len() > 1);
    g.change::<Battle>().sim.sell(id);
    g.frames(2);
    assert!(g.get::<Battle>().sim.shots.iter().any(|s| s.flown > 0.0));
    g.seconds(3.0);
    assert!(g.get::<Battle>().sim.shots.is_empty());
}

/// How far back it reaches.
fn tail(mesh: &Mesh) -> f32 {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    at.iter().map(|p| p[2]).fold(f32::MIN, f32::max)
}

#[test]
fn a_new_rocket_is_never_seen_behind_its_breech() {
    let forms = [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2), (LAST, 3), (LAST, 4), (LAST, 5), (LAST, 6), (LAST, 7)];
    for (level, form) in forms {
        let mut g = range(Tower::Rockets, level, form);
        g.until("the first rocket", |g| !flying(g).is_empty());
        // (the great bomb comes up through the hatch in its carriage)
        let (mut cut, below) = (0, form == 4);
        for _ in 0..(4.0 / FRAME) as u32 {
            g.frame();
            let world = g.app.world_mut();
            let all: Vec<_> = world
                .query::<&Parts>()
                .iter(world)
                .flat_map(|p| &p.tubes)
                .map(|t| (t.node, t.body, t.rest, t.wears.0.clone(), t.full))
                .collect();
            for (node, body, rest, whole, full) in all {
                let (worn, meshes) = (&world.get::<Mesh3d>(body).unwrap().0, world.resource::<Assets<Mesh>>());
                if full == 1.0 {
                    assert_eq!(*worn, whole, "it is whole when it can be fired");
                }
                if *world.get::<Visibility>(node).unwrap() == Visibility::Hidden {
                    continue;
                }
                let back = (world.get::<Transform>(node).unwrap().translation - rest.translation).dot(rest.rotation * Vec3::Z);
                let out = back + tail(meshes.get(worn).unwrap()) - tail(meshes.get(&whole).unwrap());
                assert!(out < 0.06 || below, "{out} of it is seen behind the breech: form {form} of level {level}");
                cut += u32::from(*worn != whole);
            }
        }
        assert_eq!(cut > 0, !below, "form {form} of level {level}");
    }
}

#[test]
fn a_mesh_is_cut_straight() {
    let whole = Mesh::from(Cuboid::new(0.2, 0.2, 1.0));
    let part = before(&whole, 0.3).unwrap();
    assert!((tail(&part) - 0.2).abs() < 1e-5);
    let tip = |m: &Mesh| m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| p[2]).fold(f32::MAX, f32::min);
    assert_eq!(tip(&part), tip(&whole));
    assert_eq!(before(&whole, 1.5).unwrap().count_vertices(), 0);
}

/// The meshes of the only tower that are awake, all it has, and those one sees.
fn worn(g: &mut Game) -> (usize, usize, usize) {
    let world = g.app.world_mut();
    let tower = world.query_filtered::<Entity, With<Parts>>().iter(world).find(|e| world.get::<TowerView>(*e).is_some()).unwrap();
    let (mut awake, mut all, mut seen, mut next) = (0, 0, 0, vec![tower]);
    while let Some(e) = next.pop() {
        next.extend(world.get::<Children>(e).into_iter().flatten().copied());
        if world.get::<Mesh3d>(e).is_some() {
            all += 1;
            let wakes = world.get::<Disabled>(e).is_none();
            awake += usize::from(wakes);
            seen += usize::from(wakes && world.get::<InheritedVisibility>(e).is_some_and(|v| v.get()));
        }
    }
    (awake, all, seen)
}

#[test]
fn what_a_tower_does_not_wear_sleeps_until_it_does() {
    let mut g = range(Tower::Rockets, 1, 0);
    g.seconds(0.5);
    let (first, all, _) = worn(&mut g);
    assert!(first > 3 && first < all / 4, "{first} of {all}");
    for (level, form) in [(2, 0), (3, 0), (TOP, 2)] {
        let t = &mut g.change::<Battle>().sim.towers[0];
        (t.level, t.form) = (level, form);
        g.frames(3);
        let (now, same, seen) = worn(&mut g);
        assert!(same == all && now > 3 && now < all / 2, "level {level}: {now} of {same}");
        // (a rocket or two may have left already)
        assert!(4 * seen >= 3 * now, "level {level}: {seen} of {now} are seen");
    }
}
