//! What the alphas wear, and what it does.

use bevy::prelude::*;
use game3_sim::kinds::{Enemy, Harm, Tower};
use game3_sim::sim::{BREEDS, Breed, Group, Wave};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::dress::{Dressed, Part, portrait};

const WALKERS: [Enemy; 9] = [
    Enemy::Crawler,
    Enemy::Skitterer,
    Enemy::Shellback,
    Enemy::Brood,
    Enemy::Magmite,
    Enemy::Wraith,
    Enemy::Husk,
    Enemy::Shard,
    Enemy::Geode,
];

/// Alphas on an empty field, dressed.
fn alphas(who: &[(Enemy, Breed)]) -> Game {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let group = |&(enemy, breed): &(Enemy, Breed)| Group { enemy, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha: 8.0, breed };
    send_wave(&mut g, Wave(who.iter().map(group).collect()));
    let n = who.len();
    g.until("the dresses", |g| all(g, |d| d.parts.len()).iter().filter(|n| **n > 0).count() == n);
    g
}

fn all<T>(g: &mut Game, what: impl Fn(&Dressed) -> T) -> Vec<T> {
    let world = g.app.world_mut();
    world.query::<&Dressed>().iter(world).map(what).collect()
}

/// The parts that are seen.
fn seen(g: &mut Game, which: impl Fn(Part) -> bool) -> usize {
    let parts = all(g, |d| d.parts.clone()).concat();
    let world = g.app.world();
    parts.iter().filter(|p| which(p.0) && *world.get::<Visibility>(p.1).unwrap() != Visibility::Hidden).count()
}

/// Whoever leads them has this part of its health.
fn wound(g: &mut Game, part: f32) {
    g.change::<Battle>().sim.creatures.iter_mut().filter(|c| c.alpha > 1.0).for_each(|c| c.health = c.most * part);
}

fn light(g: &mut Game) -> f32 {
    all(g, |d| d.light)[0]
}

#[test]
fn every_kind_that_leads_has_a_dress_for_each_sort() {
    let on_foot = BREEDS.into_iter().filter(|b| *b != Breed::Drifter);
    let mut who: Vec<_> = on_foot.flat_map(|b| WALKERS.map(|e| (e, b))).collect();
    who.extend([(Enemy::Spore, Breed::Drifter), (Enemy::Manta, Breed::Drifter)]);
    for (enemy, breed) in &who {
        let icon = format!("{}/../../assets/icons/{}.png", env!("CARGO_MANIFEST_DIR"), portrait(*enemy, Some(*breed)));
        assert!(std::path::Path::new(&icon).exists(), "{icon}");
    }
    let mut g = alphas(&who);
    g.seconds(1.0);
    // and all of it goes when they do
    let hung = all(&mut g, |d| d.parts.clone()).concat();
    for _ in 0..12 {
        // (husks get up again)
        kill_all(&mut g, Harm::Shot, false);
        g.seconds(0.4);
    }
    g.seconds(1.5);
    assert!(hung.iter().all(|p| g.app.world().get_entity(p.1).is_err()));
}

#[test]
fn an_ordinary_one_or_one_without_a_dress_has_its_usual_portrait() {
    assert_eq!(portrait(Enemy::Crawler, None), "crawler");
    assert_eq!(portrait(Enemy::Crawler, Some(Breed::Drifter)), "crawler");
    assert_eq!(portrait(Enemy::Spore, Some(Breed::Leader)), "spore");
}

#[test]
fn the_sacs_burst_row_by_row() {
    let mut g = alphas(&[(Enemy::Crawler, Breed::Brooding)]);
    let sac = |p| matches!(p, Part::Sac(_));
    let torn = |p| matches!(p, Part::Torn(_));
    g.until("it is out", |g| g.get::<Battle>().sim.creatures[0].inside <= 0.0);
    assert_eq!((seen(&mut g, sac), seen(&mut g, torn)), (9, 0));
    for (n, part) in [(1, 0.7), (2, 0.45), (3, 0.2)] {
        wound(&mut g, part);
        g.seconds(0.3);
        assert_eq!((seen(&mut g, sac), seen(&mut g, torn)), (9 - 3 * n, 3 * n));
        assert_eq!(all(&mut g, |d| usize::from(d.burst)), [n]);
    }
}

#[test]
fn a_mending_one_glows_while_it_heals_and_goes_dark_in_fire() {
    let mut g = alphas(&[(Enemy::Shellback, Breed::Mending)]);
    let wounds = |g: &mut Game| seen(g, |p| matches!(p, Part::Wound(_)));
    g.seconds(1.0);
    let calm = light(&mut g);
    assert_eq!(wounds(&mut g), 0);
    wound(&mut g, 0.3);
    g.seconds(1.0);
    assert!(light(&mut g) > calm + 0.3);
    let open = wounds(&mut g);
    assert!(open >= 4, "{open}");
    g.change::<Battle>().sim.creatures[0].burn_time = 30.0;
    g.seconds(1.0);
    assert!(light(&mut g) < 0.05);
    assert!(wounds(&mut g) >= open);
    // without the fire they close
    g.change::<Battle>().sim.creatures[0].burn_time = 0.0;
    wound(&mut g, 0.99);
    g.seconds(1.5);
    assert_eq!(wounds(&mut g), 0);
}

#[test]
fn shots_glance_off_plates() {
    let mut g = alphas(&[(Enemy::Crawler, Breed::Plated)]);
    build_along(&mut g, &[Tower::Pulse, Tower::Mortar], 1, 0);
    g.change::<Battle>().speed = 3;
    g.until("a hit", |g| g.get::<Battle>().sim.towers.iter().all(|t| t.dealt > 0.0));
    let b = g.get::<Battle>();
    let c = &b.sim.creatures[0];
    assert!(crate::dress::plates_at(&b.sim, c.at, 0.1).is_some());
    assert!(crate::dress::plates_at(&b.sim, c.at + game3_sim::hex::Pos::new(1.0, 0.0), 0.1).is_none());
}

#[test]
fn a_drifting_one_hangs_where_flyers_are_hit() {
    let mut g = alphas(&[(Enemy::Spore, Breed::Drifter)]);
    g.until("it is out", |g| g.get::<Battle>().sim.creatures[0].inside <= 0.0);
    g.seconds(1.0);
    let world = g.app.world_mut();
    let bag = world.query::<&Dressed>().single(world).unwrap().parts.iter().find(|p| p.0 == Part::Bladder).unwrap().1;
    let up = world.get::<GlobalTransform>(bag).unwrap().translation().y;
    assert!((0.8..1.9).contains(&up), "{up}");
}
