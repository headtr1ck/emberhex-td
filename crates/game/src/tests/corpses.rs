//! What is left of the dead: they come to rest, their shells fade until the next wave, and are gone then.

use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, Tower};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::board::world;
use crate::corpses::{Corpse, FALLING, MOST, SPARE, Stains};
use crate::deaths::BOSS_DIES;
use crate::shells::{FADES, GOES, HEAPED, Heap, Seen, WAITS};

/// How many still fall.
fn falling(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    world.query::<&Corpse>().iter(world).count()
}

/// What lies there.
fn shells(g: &mut Game) -> Vec<Seen> {
    let world = g.app.world_mut();
    world.query::<&Heap>().iter(world).flat_map(Heap::seen).collect()
}

/// Some come, walk for a while, and all die of the same.
fn dead(level: usize, who: &[(Enemy, u32)], walk: f32, harm: Harm, cold: bool) -> Game {
    let mut g = Game::with(&veteran(level + 1));
    at_level(&mut g, level, &[Tower::Pulse]);
    send(&mut g, who);
    g.seconds(walk);
    kill_all(&mut g, harm, cold);
    g.frames(2);
    g
}

/// The next wave begins, and nobody is in it.
fn next_wave(g: &mut Game) {
    send(g, &[]);
    g.frames(2);
}

#[test]
fn a_body_comes_to_rest_on_the_ground_and_its_shell_stays_until_the_next_wave() {
    let mut g = dead(0, &[(Enemy::Crawler, 3), (Enemy::Spore, 2)], 3.0, Harm::Shot, false);
    assert_eq!((falling(&mut g), shells(&mut g).len()), (5, 0), "they fall first");
    g.seconds(5.0);
    assert_eq!((falling(&mut g), shells(&mut g).len()), (0, 5));
    for s in shells(&mut g) {
        assert!(s.above > -0.3 && s.above < 0.2, "{s:?}");
        assert!(!s.hurries, "there is no hurry");
    }
    assert!(g.get::<Stains>().count() >= 5);
    next_wave(&mut g);
    assert!(shells(&mut g).iter().all(|s| s.hurries));
    g.seconds(WAITS + GOES + 0.5);
    assert_eq!(shells(&mut g).len(), 0);
    assert_eq!(g.get::<Stains>().count(), 0);
}

#[test]
fn a_shell_fades_evenly_from_the_moment_it_rests() {
    let mut g = dead(0, &[(Enemy::Crawler, 1)], 3.0, Harm::Fire, false);
    g.until("a shell", |g| !shells(g).is_empty());
    let mut was = shells(&mut g)[0].gone;
    assert!(was < 0.01);
    for _ in 0..3 {
        g.seconds(1.0);
        let now = shells(&mut g)[0].gone;
        assert!((now - was - 1.0 / FADES).abs() < 0.005, "from {was} to {now}");
        was = now;
    }
}

#[test]
fn shells_are_no_entities_and_few_triangles() {
    let mut g = dead(0, &[(Enemy::Crawler, 12)], 5.0, Harm::Shot, false);
    let before = g.app.world().entities().count_spawned();
    g.seconds(5.0);
    assert_eq!(shells(&mut g).len(), 12);
    let after = g.app.world().entities().count_spawned();
    assert!(after + 12 * 17 < before, "{before} entities before, {after} after");
    let world = g.app.world_mut();
    let drawn: Vec<AssetId<Mesh>> =
        world.query::<(&Heap, &Mesh3d, &Visibility)>().iter(world).filter(|h| h.2 != Visibility::Hidden).map(|h| h.1.id()).collect();
    assert_eq!(drawn.len(), 2, "ten share a mesh");
    let triangles: usize = drawn.iter().map(|m| world.resource::<Assets<Mesh>>().get(*m).unwrap().indices().unwrap().len() / 3).sum();
    assert_eq!(triangles, 12 * 420);
}

/// All kinds die in one way: something is seen of each, and nothing but the bosses is left after the next wave.
fn all_kinds(harm: Harm, cold: bool) {
    let mut g = dead(30, &ENEMIES.map(|e| (e, 1)), 7.0, harm, cold);
    for _ in 0..8 {
        // some leave others behind, and some get up again
        g.seconds(0.5);
        kill_all(&mut g, harm, cold);
    }
    g.seconds(7.0);
    assert!(g.get::<Battle>().sim.creatures.is_empty());
    assert_eq!(falling(&mut g), 0, "some never come to rest");
    let left = shells(&mut g);
    assert!(left.len() >= 5, "only {} are left", left.len());
    assert!(left.iter().all(|s| s.at.is_finite() && s.above.is_finite()));
    next_wave(&mut g);
    g.seconds(WAITS + GOES + 1.0);
    assert_eq!(falling(&mut g), 0);
    assert!(shells(&mut g).iter().all(|s| s.kind.spec().boss), "{:?}", shells(&mut g));
    assert_eq!(g.get::<Stains>().count(), 0);
}

#[test]
fn all_kinds_leave_something_when_shot() {
    all_kinds(HARMS[0], false);
}

#[test]
fn all_kinds_leave_something_when_blown_up() {
    all_kinds(HARMS[1], false);
}

#[test]
fn all_kinds_leave_something_when_shocked() {
    all_kinds(HARMS[2], false);
}

#[test]
fn all_kinds_leave_something_when_burnt() {
    all_kinds(HARMS[3], false);
}

#[test]
fn all_kinds_leave_something_when_melted() {
    all_kinds(HARMS[4], false);
}

#[test]
fn all_kinds_leave_something_when_frozen() {
    all_kinds(HARMS[0], true);
}

#[test]
fn there_are_never_too_many() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.change::<Battle>().speed = 3;
    send(&mut g, &[(Enemy::Swarmling, 120), (Enemy::Titan, 1), (Enemy::Crawler, 40)]);
    let mut most = 0;
    while g.get::<Battle>().sim.killed < 161 {
        g.seconds(0.3);
        kill_all(&mut g, Harm::Shot, false);
        g.frame();
        let falls = falling(&mut g);
        most = most.max(falls + shells(&mut g).len());
        assert!(falls <= FALLING, "{falls} fall");
        assert!(most <= FALLING + MOST + SPARE, "{most} corpses");
    }
    // (three times as fast, and the next wave comes after 8)
    g.seconds(2.4);
    let left = shells(&mut g);
    // (of those that lie in one place only so many stay)
    assert!(left.len() <= MOST && left.len() > HEAPED, "{} of {most}", left.len());
    assert!(left.iter().any(|s| s.kind == Enemy::Titan), "the largest is still there");
}

#[test]
fn who_dies_as_the_next_wave_begins_falls_and_goes() {
    let mut g = dead(0, &[(Enemy::Crawler, 1), (Enemy::Titan, 1), (Enemy::Spore, 1)], 2.0, Harm::Shot, false);
    next_wave(&mut g);
    assert_eq!(falling(&mut g), 3);
    g.seconds(BOSS_DIES + GOES + 5.5);
    assert_eq!(falling(&mut g), 0);
    // (what is left of a boss is not swept away)
    let left = shells(&mut g);
    assert!(!left.is_empty() && left.iter().all(|s| s.kind == Enemy::Titan), "{left:?}");
}

#[test]
fn a_shell_makes_room_for_a_tower() {
    let mut g = dead(0, &[(Enemy::Crawler, 1)], 3.0, Harm::Shot, false);
    g.seconds(5.0);
    // it is put where one can build
    let hex = beside_the_way(&g);
    {
        let world_ = g.app.world_mut();
        let mut heaps = world_.query::<&mut Heap>();
        heaps.iter_mut(world_).find(|h| h.seen().count() > 0).unwrap().put(world(hex.centre(), 0.1));
    }
    g.change::<Battle>().sim.ember = 1000;
    g.change::<Battle>().sim.build(Tower::Pulse, hex).unwrap();
    g.seconds(1.0);
    assert_eq!(shells(&mut g).len(), 0);
}

#[test]
fn after_the_last_wave_they_stay_and_a_new_field_is_clean() {
    let mut g = dead(0, &[(Enemy::Crawler, 4)], 2.0, Harm::Fire, false);
    g.seconds(6.0);
    g.change::<Battle>().sim.phase = game3_sim::sim::Phase::Won;
    g.frame();
    let was: Vec<f32> = shells(&mut g).iter().map(|s| s.gone).collect();
    assert_eq!(was.len(), 4);
    g.seconds(12.0);
    assert_eq!(shells(&mut g).iter().map(|s| s.gone).collect::<Vec<_>>(), was);
    at_level(&mut g, 1, &[Tower::Pulse]);
    assert_eq!(shells(&mut g).len(), 0);
    assert_eq!(g.get::<Stains>().count(), 0);
}

#[test]
fn in_a_pause_nobody_falls() {
    let mut g = dead(0, &[(Enemy::Crawler, 1)], 2.0, Harm::Blast, false);
    g.frames(5);
    g.change::<Battle>().paused = true;
    g.frame();
    let at = |g: &mut Game| {
        let world = g.app.world_mut();
        *world.query_filtered::<&Transform, With<Corpse>>().single(world).unwrap()
    };
    let (was, stains) = (at(&mut g), g.get::<Stains>().count());
    g.seconds(1.0);
    assert_eq!(at(&mut g), was);
    assert_eq!(g.get::<Stains>().count(), stains);
}
