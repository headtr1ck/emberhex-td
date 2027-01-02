//! Creatures that shimmer and their cores, from the field to what is saved.

use bevy::prelude::*;
use game3_sim::cores::{SUBJECTS, carriers};
use game3_sim::kinds::{Enemy, HARMS, Harm, Tower};
use game3_sim::levels::LEVELS;
use game3_sim::sim::Event;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::cores::{Core, Counter};
use crate::pearl::{Pearl, Shell};
use crate::save::Progress;

/// Somebody for whom a shellback is due.
fn waiting() -> Progress {
    let mut progress = veteran(20);
    progress.cores.dry = [90; 10];
    progress.cores.dry[1] = 400;
    progress
}

/// One of a kind comes, and it has a core.
fn send_with_core(g: &mut Game, who: &[(Enemy, u32)], carrier: Enemy) {
    let now = g.get::<Battle>().sim.wave;
    g.change::<Battle>().sim.setup.carriers = vec![(now, carrier)];
    send(g, who);
}

#[test]
fn who_has_a_core_is_settled_before_the_mission() {
    let progress = waiting();
    let mut g = Game::with(&progress);
    assert!(g.get::<Battle>().sim.setup.carriers.is_empty(), "nobody shimmers behind the menu");
    at_level(&mut g, 20, &[Tower::Pulse]);
    let given = g.get::<Battle>().sim.setup.carriers.clone();
    assert!(given.iter().any(|c| c.1 == Enemy::Shellback), "{given:?}");
    let level = &LEVELS[20];
    assert_eq!(given, carriers(&level.waves(20), level.waves, &progress.cores, progress.cores.chance(20)));
}

#[test]
fn a_core_is_saved_at_once_and_the_waves_at_the_end() {
    let mut g = Game::with(&waiting());
    at_level(&mut g, 20, &[Tower::Pulse]);
    send_with_core(&mut g, &[(Enemy::Shellback, 1)], Enemy::Shellback);
    g.until("it is there", |g| g.get::<Battle>().sim.creatures.iter().any(|c| c.shiny()));
    kill_all(&mut g, Harm::Shot, false);
    g.until("the core", |g| g.get::<Battle>().cores > 0);
    assert_eq!((g.saved().cores.found[1], g.saved().cores.dry[1], g.saved().cores.dry[0]), (1, 0, 90));
    lose(&mut g);
    let held = g.get::<Battle>().sim.held() as u32;
    assert_eq!((g.saved().cores.dry[1], g.saved().cores.dry[0]), (held, 90 + held));
}

fn count<C: Component>(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    world.query::<&C>().iter(world).count()
}

/// It comes, and wears its shell.
fn arrives(g: &mut Game, kind: Enemy) {
    send_with_core(g, &[(kind, 2)], kind);
    g.until("its shell", |g| count::<Shell>(g) == 1);
}

#[test]
fn a_shell_covers_each_kind_and_is_gone_with_its_death() {
    let mut g = Game::with(&veteran(40));
    at_level(&mut g, 20, &[Tower::Pulse]);
    for (i, kind) in SUBJECTS.into_iter().filter(|e| !e.spec().boss).enumerate() {
        arrives(&mut g, kind);
        assert!(count::<MeshMaterial3d<Pearl>>(&mut g) > count::<Core>(&mut g), "{kind:?}");
        // each of them by another harm, and some in the cold
        kill_all(&mut g, HARMS[i % HARMS.len()], i % 2 == 0);
        g.until("the core", |g| count::<Core>(g) == 1);
        assert_eq!(count::<Shell>(&mut g), 0, "{kind:?}");
        g.frames(2);
        assert_eq!(count::<MeshMaterial3d<Pearl>>(&mut g), 1, "{kind:?}: only the jewel is left of it");
        g.until("it is counted and gone", |g| count::<Core>(g) == 0 && count::<Counter>(g) == 0);
        assert_eq!(g.saved().cores.found.iter().sum::<u32>(), i as u32 + 1);
        kill_all(&mut g, Harm::Shot, false);
        g.frames(2);
    }
}

#[test]
fn the_counter_counts_up_when_the_core_is_there() {
    let mut progress = veteran(20);
    progress.cores.found[0] = 40;
    let mut g = Game::with(&progress);
    at_level(&mut g, 20, &[Tower::Pulse]);
    arrives(&mut g, Enemy::Crawler);
    let shows = |g: &mut Game, n: &str| g.words().split_whitespace().any(|w| w == n);
    kill_all(&mut g, Harm::Fire, false);
    g.until("the counter", |g| count::<Counter>(g) == 1);
    assert!(shows(&mut g, "40") && !shows(&mut g, "41"), "{}", g.words());
    g.seconds(3.2);
    assert!(shows(&mut g, "41") && !shows(&mut g, "40"), "{}", g.words());
}

#[test]
fn two_cores_at_once_have_a_counter_each() {
    let mut g = Game::with(&veteran(20));
    at_level(&mut g, 20, &[Tower::Pulse]);
    let now = g.get::<Battle>().sim.wave;
    g.change::<Battle>().sim.setup.carriers = vec![(now, Enemy::Crawler), (now, Enemy::Mender)];
    send(&mut g, &[(Enemy::Crawler, 1), (Enemy::Mender, 1)]);
    g.until("both shells", |g| count::<Shell>(g) == 2);
    kill_all(&mut g, Harm::Blast, false);
    g.until("both counters", |g| count::<Counter>(g) == 2);
    // one is counted after the other
    g.seconds(3.2);
    let shown: Vec<String> = g.words().split_whitespace().map(String::from).collect();
    assert!(["1", "2"].iter().all(|n| shown.iter().any(|w| w == n)), "{shown:?}");
    let world = g.app.world_mut();
    let tops: Vec<Val> = world.query_filtered::<&Node, With<Counter>>().iter(world).map(|n| n.top).collect();
    assert_ne!(tops[0], tops[1]);
}

#[test]
fn it_is_said_who_shimmers_and_who_got_away() {
    let mut g = Game::with(&veteran(20));
    at_level(&mut g, 20, &[Tower::Pulse]);
    arrives(&mut g, Enemy::Crawler);
    g.frames(2);
    assert!(g.words().contains("has a core in it"), "the first one is explained: {}", g.words());
    g.change::<Battle>().sim.events.push(Event::Leaked { enemy: Enemy::Crawler, bite: 1, core: true });
    g.until("it got away", |g| g.words().contains("It got away"));
    assert_eq!((count::<Core>(&mut g), g.saved().cores.found), (0, [0; 10]));
    // the next ones are no news
    g.change::<Progress>().cores.found[3] = 1;
    send_with_core(&mut g, &[(Enemy::Spore, 2)], Enemy::Spore);
    g.until("the next", |g| g.words().contains("A shimmering Spore"));
}

#[test]
fn a_burrower_says_that_it_has_one() {
    let mut g = Game::with(&veteran(20));
    at_level(&mut g, 20, &[Tower::Pulse]);
    send_with_core(&mut g, &[(Enemy::Burrower, 1)], Enemy::Burrower);
    g.until("it is announced", |g| g.words().contains("BURROWER"));
    assert!(g.words().contains("with a core in it"), "{}", g.words());
    assert_eq!(count::<Shell>(&mut g), 0);
}

#[test]
fn the_end_counts_the_cores() {
    let mut g = Game::with(&veteran(20));
    at_level(&mut g, 20, &[Tower::Pulse]);
    g.change::<Battle>().cores = 3;
    win(&mut g);
    let words = g.words();
    assert!(words.contains("+3 cores"), "{words}");
}

#[test]
fn nobody_wins_before_the_last_core_is_counted() {
    let mut g = Game::with(&veteran(20));
    at_level(&mut g, 20, &[Tower::Pulse]);
    arrives(&mut g, Enemy::Crawler);
    {
        let sim = &mut g.change::<Battle>().sim;
        sim.setup.waves.truncate(sim.wave);
    }
    kill_all(&mut g, Harm::Shot, false);
    g.until("the core", |g| count::<Core>(g) == 1);
    g.until("the end", |g| g.get::<Battle>().counted);
    assert!(g.words().contains("+1 core") || count::<Counter>(&mut g) == 1);
    assert_eq!(g.saved().cores.found[0], 1);
}
