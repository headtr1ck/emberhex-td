//! Creatures that shimmer and their cores, from the field to what is saved.

use game3_sim::cores::carriers;
use game3_sim::kinds::{Enemy, Harm, Tower};
use game3_sim::levels::LEVELS;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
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
    g.until("the core", |g| !g.get::<Battle>().cores.is_empty());
    assert_eq!((g.saved().cores.found[1], g.saved().cores.dry[1], g.saved().cores.dry[0]), (1, 0, 90));
    lose(&mut g);
    let held = g.get::<Battle>().sim.held() as u32;
    assert_eq!((g.saved().cores.dry[1], g.saved().cores.dry[0]), (held, 90 + held));
}
