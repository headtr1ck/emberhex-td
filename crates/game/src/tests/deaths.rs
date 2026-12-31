//! Each weapon has a death of its own, and all kinds of creatures can die all of them.

use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, LAST, TOP, TOWERS, Tower, ending, path};
use game3_sim::sim::Weapon;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::corpses::Corpse;
use crate::deaths::{End, HALVES, MANY, tone};
use crate::effects::Effects;
use crate::shells::{Heap, Seen};

fn weapon(kind: Tower, level: u8, form: u8) -> Weapon {
    Weapon { id: 0, kind, level, form }
}

/// All weapons there are, and with each what they kill with. Without one it is a power.
fn weapons() -> Vec<(Option<Weapon>, Harm)> {
    let mut all = vec![(None, Harm::Blast)];
    for kind in TOWERS.into_iter().filter(|t| *t != Tower::Relay) {
        let ends = (0..3).flat_map(|p| (0..kind.spec().ends[p as usize].len() as u8).map(move |e| (LAST, ending(p, e))));
        for (level, form) in [(1, 0), (TOP, 0), (TOP, 1), (TOP, 2)].into_iter().chain(ends) {
            let usual = if kind == Tower::Dronepad { Harm::Shot } else { kind.spec().harm };
            all.push((Some(weapon(kind, level, form)), usual));
            let burns = matches!((kind, path(form)), (Tower::Pulse, 1) | (Tower::Mortar | Tower::Rockets, 2));
            if level >= TOP && burns {
                all.push((Some(weapon(kind, level, form)), Harm::Fire));
            }
        }
        if kind == Tower::Pulse {
            // the blast of a powder keg
            all.push((Some(weapon(kind, LAST, ending(1, 1))), Harm::Blast));
        }
    }
    all
}

/// Everybody dies now, each of what is said for it.
fn kill_by(g: &mut Game, how: impl Fn(usize) -> (Option<Weapon>, Harm)) {
    for (i, c) in g.change::<Battle>().sim.creatures.iter_mut().filter(|c| c.rising <= 0.0).enumerate() {
        let (by, harm) = how(i);
        (c.health, c.by, c.last) = (0.0, by, harm);
    }
    g.frames(2);
}

fn corpses(g: &mut Game) -> Vec<(End, Option<usize>, Transform)> {
    let world = g.app.world_mut();
    world.query::<(&Corpse, &Transform)>().iter(world).map(|(c, t)| (c.end, c.half, *t)).collect()
}

fn shells(g: &mut Game) -> Vec<Seen> {
    let world = g.app.world_mut();
    world.query::<&Heap>().iter(world).flat_map(Heap::seen).collect()
}

/// Some come, walk for a while, and die of one weapon.
fn dead(who: &[(Enemy, u32)], walk: f32, by: Weapon, harm: Harm) -> Game {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, who);
    g.seconds(walk);
    kill_by(&mut g, |_| (Some(by), harm));
    g
}

#[test]
fn no_two_towers_kill_in_the_same_way() {
    let end = |kind: Tower| {
        let enemy = if kind == Tower::Flak { Enemy::Spore } else { Enemy::Crawler };
        let harm = if kind == Tower::Dronepad { Harm::Shot } else { kind.spec().harm };
        End::of(enemy, Some(weapon(kind, 1, 0)), harm, false, false, 0.5)
    };
    let all: Vec<(Tower, End)> = TOWERS.into_iter().filter(|t| *t != Tower::Relay).map(|t| (t, end(t))).collect();
    for (n, (a, x)) in all.iter().enumerate() {
        for (b, y) in &all[n + 1..] {
            assert_ne!(x, y, "{a:?} and {b:?}");
            assert_ne!(tone(Some(weapon(*a, 1, 0)), 0), LinearRgba::BLACK);
        }
    }
}

#[test]
fn some_forms_and_powers_kill_as_no_other() {
    let of = |kind, form, harm| End::of(Enemy::Crawler, Some(weapon(kind, LAST, form)), harm, false, false, 0.9);
    assert_eq!(of(Tower::Rockets, ending(1, 0), Harm::Blast), End::Shadow);
    assert_eq!(of(Tower::Rockets, ending(1, 1), Harm::Blast), End::Carried);
    assert_eq!(of(Tower::Pulse, ending(0, 1), Harm::Shot), End::Spun);
    assert_eq!(of(Tower::Pulse, ending(1, 0), Harm::Fire), End::Slumps);
    assert_eq!(of(Tower::Flamer, ending(1, 1), Harm::Fire), End::Slumps);
    assert_eq!(of(Tower::Mortar, ending(0, 0), Harm::Blast), End::Quaked);
    assert_eq!(of(Tower::Mortar, ending(0, 1), Harm::Blast), End::Crushed);
    // the keg itself is blown apart, and who stood beside it is thrown
    assert_eq!(of(Tower::Pulse, ending(1, 1), Harm::Fire), End::Blown);
    assert_eq!(of(Tower::Pulse, ending(1, 1), Harm::Blast), End::Thrown);
    // pools of fire are fire, whoever made them
    assert_eq!(of(Tower::Mortar, ending(2, 0), Harm::Fire), End::Runs);
    assert_eq!(End::of(Enemy::Crawler, None, Harm::Blast, false, true, 0.5), End::Lifted);
    assert_eq!(End::of(Enemy::Titan, None, Harm::Blast, false, true, 0.5), End::Huge);
    // the frozen break when they are hit, but not each time, and never of fire
    let cold = |kind: Tower, luck| End::of(Enemy::Crawler, Some(weapon(kind, 1, 0)), kind.spec().harm, true, false, luck);
    assert_eq!([0.1, 0.5, 0.9].map(|l| cold(Tower::Mortar, l)), [End::Topples, End::Shatters, End::Tossed]);
    assert_eq!([0.1, 0.5, 0.9].map(|l| cold(Tower::Flamer, l)), [End::Runs; 3]);
}

/// All kinds of creatures die, wave after wave, and each time of other weapons.
fn all_ways(first: usize) {
    let mut g = Game::with(&veteran(31));
    at_level(&mut g, 30, &[Tower::Pulse]);
    let all = weapons();
    let mut seen: Vec<End> = vec![];
    for round in (first..all.len()).step_by(4) {
        send(&mut g, &ENEMIES.map(|e| (e, 1)));
        g.seconds(4.0);
        for more in 0..4 {
            // (some leave others behind, and some get up again)
            kill_by(&mut g, |i| all[(round + i * 5 + more) % all.len()]);
            seen.extend(corpses(&mut g).iter().map(|c| c.0));
            g.seconds(0.7);
            for (end, _, place) in corpses(&mut g) {
                assert!(place.is_finite() && place.translation.length() < 40.0, "{end:?}: {place:?}");
            }
        }
        g.change::<Battle>().sim.creatures.clear();
    }
    g.seconds(8.0);
    assert_eq!(corpses(&mut g).len(), 0, "some never come to rest");
    let left = shells(&mut g);
    // (no bone is drawn out; how high it is says little, since a leg may hang over a shaft)
    let odd: Vec<_> = left.iter().filter(|s| !(s.at.is_finite() && s.above.is_finite() && s.reach < 1.6)).collect();
    assert!(odd.is_empty(), "{odd:?}");
    seen.sort_by_key(|e| *e as u8);
    seen.dedup();
    assert!(seen.len() >= 15, "only {seen:?}");
}

#[test]
fn all_kinds_die_of_all_weapons_1() {
    all_ways(0);
}

#[test]
fn all_kinds_die_of_all_weapons_2() {
    all_ways(1);
}

#[test]
fn all_kinds_die_of_all_weapons_3() {
    all_ways(2);
}

#[test]
fn all_kinds_die_of_all_weapons_4() {
    all_ways(3);
}

#[test]
fn a_laser_cuts_them_in_two_and_the_halves_lie_there() {
    for (kind, harm) in [(Tower::Laser, Harm::Energy), (Tower::Railgun, Harm::Shot), (Tower::Rockets, Harm::Blast)] {
        let mut g = dead(&[(Enemy::Crawler, 1), (Enemy::Swarmling, 1)], 3.0, weapon(kind, 1, 0), harm);
        g.seconds(0.4);
        let halves: Vec<_> = corpses(&mut g).into_iter().filter_map(|c| c.1).collect();
        assert_eq!((halves.contains(&0), halves.contains(&1), halves.len()), (true, true, 2), "{kind:?}");
        g.seconds(5.0);
        let left = shells(&mut g);
        assert_eq!((corpses(&mut g).len(), left.len()), (0, 3), "{kind:?}");
        let half = |n| left.iter().find(|s| s.half == Some(n)).unwrap();
        let apart = half(0).at.distance(half(1).at);
        // a cut throws nothing
        assert!(if kind == Tower::Laser { apart > 0.12 && apart < 0.8 } else { apart > 0.3 }, "{kind:?}: {apart}");
        assert!(left.iter().all(|s| s.above > -0.3 && s.above < 0.2));
    }
}

#[test]
fn of_a_cataclysm_only_a_shadow_is_left() {
    let by = weapon(Tower::Rockets, LAST, ending(1, 0));
    let mut g = dead(&[(Enemy::Crawler, 1), (Enemy::Spore, 1)], 3.0, by, Harm::Blast);
    g.seconds(0.6);
    let left = shells(&mut g);
    assert_eq!(left.len(), 2);
    // (over the edge of a hex one lies partly deeper)
    assert!(left.iter().any(|s| s.tall - s.above < 0.02) && left.iter().all(|s| s.at.y < 0.2), "{left:?}");
    // and it is seen: the soot of the blast and the ash round it don't cover it
    assert!(left.iter().all(|s| s.at.y > 0.08), "{left:?}");
}

#[test]
fn flak_brings_them_down_in_a_spiral() {
    let mut g = dead(&[(Enemy::Manta, 1)], 3.0, weapon(Tower::Flak, 1, 0), Harm::Blast);
    let mut turned = 0.0;
    let mut last = corpses(&mut g)[0].2.rotation;
    for _ in 0..40 {
        g.frame();
        let Some(c) = corpses(&mut g).first().copied() else { break };
        turned += last.angle_between(c.2.rotation);
        last = c.2.rotation;
    }
    assert!(turned > 5.0, "{turned}");
    // with one wing it still comes to rest, and soon
    g.seconds(3.0);
    assert!(shells(&mut g)[0].at.y < 0.4);
}

#[test]
fn who_burns_runs_on_but_not_into_a_tower() {
    let by = weapon(Tower::Flamer, 1, 0);
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, by, Harm::Fire);
    let from = corpses(&mut g)[0].2.translation;
    g.seconds(0.5);
    let far = corpses(&mut g)[0].2.translation.distance(from);
    assert!(far > 0.15 && far < 1.0, "{far}");
    g.seconds(5.0);
    let pillars = crate::ragdoll::Solid::pillars(g.get::<crate::board::Land>()).to_vec();
    let at = shells(&mut g)[0].at;
    assert!(pillars.iter().all(|p| p.at.distance(at.xz()) > p.radius));
}

#[test]
fn when_many_die_at_once_each_does_so_more_simply() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 40)]);
    g.seconds(11.0);
    let n = g.get::<Battle>().sim.creatures.len();
    assert!(n > MANY + 8, "{n}");
    kill_by(&mut g, |_| (Some(weapon(Tower::Toxin, 1, 0)), Harm::Toxin));
    let ends: Vec<End> = corpses(&mut g).iter().map(|c| c.0).collect();
    assert_eq!(ends.iter().filter(|e| **e == End::Swells).count(), MANY);
    assert_eq!(ends.iter().filter(|e| **e == End::Melts).count(), n - MANY);
    g.seconds(4.0);
    send(&mut g, &[(Enemy::Crawler, 40)]);
    g.seconds(11.0);
    kill_by(&mut g, |_| (Some(weapon(Tower::Laser, 1, 0)), Harm::Energy));
    g.seconds(0.4);
    let halves = corpses(&mut g).iter().filter(|c| c.1.is_some()).count();
    assert!(halves > 2 && halves <= HALVES, "{halves}");
}

#[test]
fn a_boss_dies_as_large_as_ever_whatever_killed_it() {
    for harm in HARMS {
        assert_eq!(End::of(Enemy::Queen, Some(weapon(Tower::Pulse, 1, 0)), harm, true, false, 0.2), End::Huge);
        assert_eq!(End::Huge.plain(), End::Huge);
    }
}

#[test]
fn the_lance_lifts_them_into_its_light() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 1), (Enemy::Shellback, 1)]);
    g.seconds(4.0);
    {
        let sim = &mut g.change::<Battle>().sim;
        (sim.setup.perks.powers, sim.charge) = ([3; 4], [0.0; 4]);
        sim.creatures.iter_mut().for_each(|c| c.health = 0.1);
        let at = sim.creatures[0].at;
        assert!(sim.power(game3_sim::powers::Power::Lance, at));
    }
    g.until("the lance", |g| !corpses(g).is_empty());
    assert!(corpses(&mut g).iter().all(|c| c.0 == End::Lifted), "{:?}", corpses(&mut g));
    g.seconds(0.4);
    assert!(corpses(&mut g)[0].2.translation.y > 0.2);
}

/// The most pieces that are in the air at once within a second and a half.
fn most_bits(g: &mut Game) -> usize {
    (0..45)
        .map(|_| {
            g.frames(2);
            g.get::<Effects>().bits()
        })
        .max()
        .unwrap()
}

#[test]
fn a_death_is_cheap() {
    for (by, harm) in weapons().into_iter().skip(1) {
        let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, by.unwrap(), harm);
        let most = most_bits(&mut g);
        assert!(most < 90, "{by:?}, {harm:?}: {most}");
    }
}

#[test]
fn thirty_deaths_within_two_seconds_are_cheap() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 40)]);
    g.seconds(11.0);
    let all = weapons();
    let mut most = 0;
    for i in 0..30 {
        let (by, harm) = all[1 + i * 5 % (all.len() - 1)];
        let sim = &mut g.change::<Battle>().sim;
        let c = sim.creatures.iter_mut().find(|c| c.health > 0.0).unwrap();
        (c.health, c.by, c.last) = (0.0, by, harm);
        g.frames(4);
        most = most.max(g.get::<Effects>().bits());
    }
    assert!(most < 600, "{most}");
}

#[test]
fn a_mine_leaves_most_of_them_on_their_backs() {
    let mut g = dead(&[(Enemy::Crawler, 10)], 5.0, weapon(Tower::Minelayer, 1, 0), Harm::Blast);
    let n = corpses(&mut g).len();
    let mut up = std::collections::HashMap::new();
    for _ in 0..180 {
        g.frame();
        let world = g.app.world_mut();
        for (e, c, t) in world.query::<(Entity, &Corpse, &Transform)>().iter(world) {
            assert_eq!(c.end, End::Flipped);
            up.insert(e, (t.rotation * Vec3::Y).y);
        }
    }
    let over = up.values().filter(|y| **y < 0.0).count();
    println!("{over} of {n}: {:?}", up.values().collect::<Vec<_>>());
    assert!(over * 10 >= n * 7, "{over} of {n}");
}
