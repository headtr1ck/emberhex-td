use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, Tower, path};
use game3_sim::sim::{Breed, Phase};

use super::game::*;
use crate::battle::Battle;
use crate::camera::Near;
use crate::save::Progress;
use crate::ui::Screen;

fn told(script: &str, progress: &Progress) -> Game {
    set("GAME3_SCRIPT", script);
    set("GAME3_FAST", "1");
    Game::with(progress)
}

fn fighting(g: &mut Game) -> bool {
    g.screen() == Screen::Battle && g.get::<Battle>().demo.is_none()
}

#[test]
fn a_script_touches_what_it_is_told_to() {
    // to the level map and there onto the first sector's first hexagon, by hand; then it leaves
    let mut g =
        told("wait 0.2; press 10 300; move 20 310; release 20 310; won 2; cinders 77; fps; dance; tap 60 860; wait 0.2; quit", &veteran(0));
    g.until("the end", |g| g.ended.is_some());
    assert_eq!(g.ended, Some(AppExit::Success));
    assert_eq!((g.get::<Progress>().won(), g.get::<Progress>().cinders), (2, 77));
}

#[test]
fn a_script_builds_and_fights() {
    let script = "level 1; wait 0.3; give 1000; put mortar 4 2 4 1; put nothing 4 3 1 0; hex 5 2; wait 0.3; bot 20; charged; slow 0.5; shot nowhere.png; wait 0.1; fps";
    let mut g = told(script, &veteran(5));
    g.until("the level", fighting);
    g.until("the slow", |g| g.get::<Time<Virtual>>().relative_speed() == 0.5);
    let sim = &g.get::<Battle>().sim;
    assert_eq!(sim.phase, Phase::Fighting);
    let mortar = sim.towers.iter().find(|t| t.kind == Tower::Mortar).unwrap();
    // (the scripted player may have made even more of it)
    assert!(mortar.level >= 4 && path(mortar.form) == 1);
    assert_eq!(sim.charge, [0.0; 4]);
    g.seconds(1.0);
}

#[test]
fn a_script_sends_whom_it_wants() {
    let mut g = told("endless 3; wait 0.3; row 0 3 0.1 4 2 0.1; wait 0.5; kill 3 1", &veteran(5));
    g.until("the level", fighting);
    assert_eq!(g.get::<Battle>().record, Some(0));
    g.until("one is dead", |g| g.get::<Battle>().sim.killed == 1);
    assert_eq!(g.get::<Battle>().sim.creatures.len(), 4);
}

#[test]
fn a_script_looks_closely_at_a_giant() {
    let mut g = told("level 1; wait 0.3; giants 3 1 1; skip 12; look 4 4 9", &veteran(5));
    g.until("a look at it", |g| g.app.world().contains_resource::<Near>());
    g.frames(2);
    let c = g.get::<Battle>().sim.creatures[0].clone();
    assert!(c.boss() && c.progress() > 0.1);
    // it is in the middle of the picture
    let at = g.on_screen(Hex::at(c.at));
    let whole = Vec2::new(412.0, 915.0) * g.scale();
    assert!((at / whole - 0.5).abs().max_element() < 0.4, "{at}");
}

#[test]
fn a_script_shows_them_all_one_after_the_other() {
    let mut g = told("level 3; wait 0.3; parade 0.1", &veteran(5));
    g.until("the level", fighting);
    g.until("the parade", |g| g.get::<Battle>().sim.creatures.len() > 15);
}

#[test]
fn a_script_sends_alphas_and_hurts_them() {
    let mut g = told("level 3; wait 0.3; alpha shellback mending nobody plated crawler plated; wait 0.5; wound 0.5; burn 9", &veteran(5));
    g.until("the fire", |g| fighting(g) && g.get::<Battle>().sim.creatures.iter().any(|c| c.burn_time > 0.0));
    let first = &g.get::<Battle>().sim.creatures[0];
    assert_eq!((first.kind, first.breed), (Enemy::Shellback, Breed::Mending));
    assert!(first.health < first.most * 0.51 && first.alpha > 1.0);
}

#[test]
fn a_crowd_comes_that_nobody_can_stop() {
    let mut g = told("level 1; wait 0.3; crowd 30", &veteran(5));
    g.until("the crowd", |g| fighting(g) && g.get::<Battle>().sim.creatures.len() > 10);
    let sim = &g.get::<Battle>().sim;
    assert_eq!((sim.phase, sim.lost()), (Phase::Fighting, 0));
}

#[test]
fn a_script_lets_them_die_by_a_weapon() {
    let all = "kill pulse 1 0; kill railgun 5 3; kill tesla 1 0; kill mortar 1 0; kill flamer 1 0; kill lance";
    let mut g = told(&format!("level 1; wait 0.3; row 0 8 0.1; skip 5; look 4 4 9; {all}"), &veteran(5));
    g.until("six are dead", |g| g.get::<Battle>().sim.killed == 6);
    // and the others at the first shot
    let mut g = told("level 1; wait 0.3; row 0 2 5; until 4 7; weak", &veteran(5));
    let tired = |g: &mut Game| g.get::<Battle>().sim.creatures.iter().any(|c| c.health <= 0.01);
    g.until("one is there and has no health left", |g| fighting(g) && tired(g));
    let sim = &g.get::<Battle>().sim;
    assert!(sim.creatures.iter().any(|c| c.at.distance(Hex::new(4, 7).centre()) < 0.5));
}

#[test]
fn a_script_sends_one_kind_and_waits_for_a_shot_and_a_blast() {
    let script = "level 1; wait 0.3; put mortar 5 8 1 0; crowd 20 0; fired; slow 0.5; bursts; slow 0.25";
    let mut g = told(script, &veteran(5));
    let speed = |g: &Game| g.get::<Time<Virtual>>().relative_speed();
    g.until("the shot", |g| speed(g) == 0.5);
    let sim = &g.get::<Battle>().sim;
    assert!(sim.creatures.iter().all(|c| c.kind == Enemy::Crawler) && !sim.creatures.is_empty());
    assert!(!sim.shots.is_empty());
    g.until("the blast", |g| speed(g) == 0.25);
}

#[test]
fn a_script_waits_until_just_before_a_shot() {
    let mut g = told("level 1; wait 0.3; put railgun 5 8 1 0; crowd 2 0; fired; nearly 0.3; slow 0.5", &veteran(5));
    g.until("the time before the next shot", |g| g.get::<Time<Virtual>>().relative_speed() == 0.5);
    let sim = &g.get::<Battle>().sim;
    let t = &sim.towers[0];
    assert!(sim.sees(t) && t.waits() <= 0.3 && t.waits() > 0.0, "{}", t.waits());
}

#[test]
fn a_script_makes_one_shimmer_or_sends_it() {
    let mut g = told("cores 7; endless 3; wait 0.3; row 0 3 0.1; wait 1; shiny crawler; wait 0.2; shiny manta; wait 0.5", &veteran(5));
    g.until("the level", fighting);
    assert_eq!(g.get::<Progress>().cores.found, [7; 10]);
    g.until("a crawler", |g| g.get::<Battle>().sim.creatures.iter().any(|c| c.shiny() && c.kind == Enemy::Crawler));
    g.until("a manta", |g| g.get::<Battle>().sim.creatures.iter().any(|c| c.shiny() && c.kind == Enemy::Manta));
    assert_eq!(g.get::<Battle>().sim.creatures.iter().filter(|c| c.core).count(), 2);
}
