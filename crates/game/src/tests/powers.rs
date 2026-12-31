use bevy::prelude::*;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::powers::Power;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::bloom::Control;
use crate::ui::Act;

/// In a fight with all powers charged.
fn armed() -> Game {
    let mut g = Game::with(&veteran(30));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Mortar]);
    build_along(&mut g, &[Tower::Pulse, Tower::Mortar], 1, 0);
    send(&mut g, &[(Enemy::Crawler, 6)]);
    g.change::<Battle>().speed = 3;
    g.seconds(1.5);
    g.change::<Battle>().speed = 1;
    g.change::<Battle>().sim.charge = [0.0; 4];
    g.frames(2);
    g
}

/// Where the button of a power is: its name stands at the foot of it.
fn button(g: &mut Game, name: &str) -> Vec2 {
    g.word(name) - Vec2::Y * 30.0 * g.scale()
}

/// Where a creature is seen.
fn foremost(g: &mut Game) -> Vec2 {
    let hex = g.get::<Battle>().sim.creatures[0].here;
    g.on_screen(hex)
}

fn charge(g: &Game, power: Power) -> f32 {
    g.get::<Battle>().sim.charge[power as usize]
}

#[test]
fn the_lance_is_aimed_with_a_second_touch() {
    let mut g = armed();
    let lance = button(&mut g, "Lance");
    g.tap_at(lance);
    assert_eq!(g.get::<Control>().aiming, Some(Power::Lance));
    assert!(g.words().contains("Touch the spot to hit"), "{}", g.words());
    g.seconds(0.4);
    assert!(g.get::<Battle>().pace < 0.5, "time runs slowly while one aims");
    let at = foremost(&mut g);
    g.tap_at(at);
    assert_eq!(g.get::<Control>().aiming, None);
    assert!(charge(&g, Power::Lance) > 30.0);
    assert!(g.words().contains("40 s"), "{}", g.words());
    g.seconds(1.0);
    assert_eq!(g.get::<Battle>().pace, 1.0);
    assert!(g.get::<Battle>().sim.killed > 0, "it hit nobody");
}

#[test]
fn a_power_can_also_be_slid_to_its_place() {
    let mut g = armed();
    let (stasis, at) = (button(&mut g, "Stasis"), foremost(&mut g));
    g.drag(stasis, at);
    assert!(charge(&g, Power::Stasis) > 30.0);
    assert!(g.get::<Battle>().sim.creatures.iter().any(|c| c.stun > 0.0));
    // they are ice for as long as it lasts, and then themselves again
    g.seconds(5.0);
    assert!(g.get::<Battle>().sim.creatures.iter().all(|c| c.stun == 0.0));
}

#[test]
fn some_powers_need_no_place() {
    let mut g = armed();
    let (surge, aegis) = (button(&mut g, "Surge"), button(&mut g, "Aegis"));
    g.tap_at(surge);
    g.tap_at(aegis);
    assert!(g.get::<Battle>().sim.surge > 0.0 && g.get::<Battle>().sim.aegis > 0.0);
    g.seconds(1.0);
    // whoever reaches the reactor now burns up
    let whole = g.get::<Battle>().sim.integrity;
    g.change::<Battle>().speed = 3;
    send(&mut g, &[(Enemy::Skitterer, 1)]);
    g.change::<Battle>().sim.aegis = 1000.0;
    let there = |g: &Game| g.get::<Battle>().sim.creatures.len();
    g.until("the reactor", |g| there(g) == 0);
    assert_eq!(g.get::<Battle>().sim.integrity, whole);
}

#[test]
fn aiming_ends_with_another_touch_or_another_button() {
    let mut g = armed();
    let lance = button(&mut g, "Lance");
    g.tap_at(lance);
    g.tap_at(lance);
    assert_eq!(g.get::<Control>().aiming, None);
    g.tap_at(lance);
    g.tap(Act::Speed);
    assert_eq!(g.get::<Control>().aiming, None);
    g.tap_at(lance);
    g.tap(Act::Pause);
    assert_eq!(g.get::<Control>().aiming, None);
    assert_eq!(charge(&g, Power::Lance), 0.0);
}

#[test]
fn a_power_that_is_not_charged_does_nothing() {
    let mut g = armed();
    g.change::<Battle>().sim.charge = [9.0; 4];
    let (lance, surge) = (button(&mut g, "Lance"), button(&mut g, "Surge"));
    g.tap_at(lance);
    g.tap_at(surge);
    assert_eq!(g.get::<Control>().aiming, None);
    assert_eq!(g.get::<Battle>().sim.surge, 0.0);
}

#[test]
fn powers_make_way_for_the_petals() {
    let mut g = armed();
    let hex = g.get::<Battle>().sim.towers[0].hex;
    let at = g.on_screen(hex);
    g.tap_at(at);
    assert!(g.get::<Control>().bloom.is_some());
    let lance = button(&mut g, "Lance");
    g.tap_at(lance);
    assert!(g.get::<Control>().bloom.is_none(), "a power closes the flower");
    assert_eq!(g.get::<Control>().aiming, Some(Power::Lance));
}
