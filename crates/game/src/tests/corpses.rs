//! What is left of the dead: they come to rest, lie there until the next wave, and are gone then.

use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, Tower};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::board::{Land, world};
use crate::corpses::{Corpse, LINGERS, MOST, SPARE, Stains};
use crate::ragdoll::Solid;

fn count(g: &mut Game, which: impl Fn(&Corpse) -> bool) -> usize {
    let world = g.app.world_mut();
    world.query::<&Corpse>().iter(world).filter(|c| which(c)).count()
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
fn a_corpse_comes_to_rest_on_the_ground_and_stays_until_the_next_wave() {
    let mut g = dead(0, &[(Enemy::Crawler, 3), (Enemy::Spore, 2)], 3.0, Harm::Shot, false);
    assert_eq!(count(&mut g, |_| true), 5);
    assert_eq!(count(&mut g, |c| c.rests()), 0, "they fall first");
    g.seconds(5.0);
    assert_eq!(count(&mut g, |c| c.rests() && !c.goes()), 5);
    let lie: Vec<(Vec3, f32)> = {
        let world = g.app.world_mut();
        world.query::<&Corpse>().iter(world).map(|c| (c.middle().unwrap(), c.lowest().unwrap())).collect()
    };
    for (at, low) in &lie {
        let ground = g.get::<Land>().height(at.xz());
        assert!(*low > ground - 0.3 && *low < ground + 0.35, "one lies {low} high where the ground is {ground}");
    }
    // (the next wave comes by itself 8 seconds after the last of them died)
    g.seconds(2.5);
    assert_eq!(count(&mut g, |c| c.rests() && !c.goes()), 5, "there is no hurry");
    assert!(g.get::<Stains>().count() >= 5);
    next_wave(&mut g);
    assert_eq!(count(&mut g, |c| c.goes()), 5);
    g.seconds(6.0);
    assert_eq!(count(&mut g, |_| true), 0);
    assert_eq!(g.get::<Stains>().count(), 0);
}

#[test]
fn at_rest_no_bone_moves() {
    let mut g = dead(0, &[(Enemy::Titan, 1), (Enemy::Manta, 1)], 2.0, Harm::Blast, false);
    g.seconds(7.5);
    assert_eq!(count(&mut g, |c| c.rests() && !c.goes()), 2);
    #[derive(Resource, Default)]
    struct Moved(usize);
    g.app.init_resource::<Moved>();
    let look =
        |moved: Query<Entity, Changed<Transform>>, corpses: Query<Entity, With<Corpse>>, all: Query<&Children>, mut n: ResMut<Moved>| {
            n.0 = corpses.iter().flat_map(|c| all.iter_descendants(c).chain([c])).filter(|e| moved.contains(*e)).count();
        };
    g.app.add_systems(Last, look);
    g.frames(3);
    assert_eq!(g.get::<Moved>().0, 0);
}

/// All kinds die in one way: something is seen of each, and nothing is left after the next wave.
fn all_kinds(harm: Harm, cold: bool) {
    let mut g = dead(30, &ENEMIES.map(|e| (e, 1)), 7.0, harm, cold);
    for _ in 0..8 {
        // some leave others behind, and some get up again
        g.seconds(0.5);
        kill_all(&mut g, harm, cold);
    }
    g.seconds(7.0);
    assert!(g.get::<Battle>().sim.creatures.is_empty());
    let left = count(&mut g, |_| true);
    assert!(left >= 5, "only {left} are left");
    assert_eq!(count(&mut g, |c| !c.rests()), 0, "some never come to rest");
    let world = g.app.world_mut();
    assert!(world.query_filtered::<&Transform, With<Corpse>>().iter(world).all(|t| t.is_finite()));
    next_wave(&mut g);
    g.seconds(6.0);
    assert_eq!(count(&mut g, |_| true), 0);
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
    send(&mut g, &[(Enemy::Swarmling, 260), (Enemy::Titan, 1), (Enemy::Crawler, 40)]);
    let mut most = 0;
    while g.get::<Battle>().sim.killed < 301 {
        g.seconds(0.3);
        kill_all(&mut g, Harm::Shot, false);
        most = most.max(count(&mut g, |_| true));
        assert!(most <= MOST + SPARE, "{most} corpses");
    }
    g.seconds(1.5);
    assert_eq!(count(&mut g, |_| true), MOST, "of {most}");
    assert_eq!(count(&mut g, |c| c.kind == Enemy::Titan), 1, "the largest is still there");
}

#[test]
fn who_dies_as_the_next_wave_begins_falls_and_goes() {
    let mut g = dead(0, &[(Enemy::Crawler, 1), (Enemy::Titan, 1), (Enemy::Spore, 1)], 2.0, Harm::Shot, false);
    next_wave(&mut g);
    g.seconds(1.0);
    assert_eq!(count(&mut g, |_| true), 3);
    g.seconds(LINGERS + 5.0);
    assert_eq!(count(&mut g, |_| true), 0);
}

#[test]
fn a_tower_is_not_built_on_a_corpse() {
    let mut g = dead(0, &[(Enemy::Crawler, 1)], 3.0, Harm::Shot, false);
    g.seconds(5.0);
    let at = |g: &mut Game| {
        let world = g.app.world_mut();
        world.query::<&Corpse>().single(world).unwrap().middle().unwrap()
    };
    // it is put where one can build
    let hex = beside_the_way(&g);
    let lies = at(&mut g);
    {
        let world_at = world(hex.centre(), 0.0);
        let world = g.app.world_mut();
        let mut c = world.query::<&mut Corpse>().single_mut(world).unwrap();
        c.put(world_at.with_y(lies.y + 0.3) + Vec3::X * 0.05);
    }
    g.change::<Battle>().sim.ember = 1000;
    g.change::<Battle>().sim.build(Tower::Pulse, hex).unwrap();
    g.seconds(5.0);
    let away = at(&mut g).xz().distance(world(hex.centre(), 0.0).xz());
    assert!(away > 0.4, "it lies {away} from the middle of the tower");
}

#[test]
fn after_the_last_wave_they_stay_and_a_new_field_is_clean() {
    let mut g = dead(0, &[(Enemy::Crawler, 4)], 2.0, Harm::Fire, false);
    g.change::<Battle>().sim.phase = game3_sim::sim::Phase::Won;
    g.seconds(12.0);
    assert_eq!(count(&mut g, |c| c.rests() && !c.goes()), 4);
    at_level(&mut g, 1, &[Tower::Pulse]);
    assert_eq!(count(&mut g, |_| true), 0);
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
