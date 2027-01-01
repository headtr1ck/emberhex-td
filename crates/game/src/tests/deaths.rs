//! Each weapon has a death of its own, and all kinds of creatures can die all of them.

use std::collections::HashMap;

use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, LAST, TOP, TOWERS, Tower, ending, path};
use game3_sim::powers::Power;
use game3_sim::sim::Weapon;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::board::world;
use crate::corpses::{Corpse, Rim};
use crate::deaths::{End, HALVES, LOSES, MANY, tone};
use crate::effects::Effects;
use crate::shells::{HEAPED, Heap, PLACE, Part, Rehearsal, Seen};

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

fn corpses(g: &mut Game) -> Vec<(End, Option<Part>, Transform)> {
    let world = g.app.world_mut();
    world.query::<(&Corpse, &Transform)>().iter(world).map(|(c, t)| (c.end, c.part, *t)).collect()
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
    assert_eq!(of(Tower::Flamer, ending(1, 1), Harm::Fire), End::Peels);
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
    assert_eq!([0.1, 0.5, 0.9].map(|l| cold(Tower::Mortar, l)), [End::Cracks, End::Shatters, End::Tossed]);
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
        assert_eq!(
            (
                halves.iter().filter(|p| matches!(p, Part::Side(_, false))).count(),
                halves.iter().filter(|p| matches!(p, Part::Side(_, true))).count(),
                halves.len()
            ),
            (1, 1, 2),
            "{kind:?}"
        );
        g.seconds(5.0);
        let left = shells(&mut g);
        assert_eq!((corpses(&mut g).len(), left.len()), (0, 3), "{kind:?}");
        let half = |n| left.iter().find(|s| matches!(s.part, Some(Part::Side(_, second)) if second == n)).unwrap();
        let apart = half(false).at.distance(half(true).at);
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
    println!("{most} at once");
    assert!(most < 600, "{most}");
}

#[test]
fn mines_and_drones_leave_most_of_them_on_their_backs() {
    for (kind, harm, end) in [(Tower::Minelayer, Harm::Blast, End::Flipped), (Tower::Dronepad, Harm::Shot, End::Stung)] {
        let mut g = dead(&[(Enemy::Crawler, 10)], 5.0, weapon(kind, 1, 0), harm);
        let n = corpses(&mut g).len();
        let mut up = HashMap::new();
        for _ in 0..200 {
            g.frame();
            let world = g.app.world_mut();
            for (e, c, t) in world.query::<(Entity, &Corpse, &Transform)>().iter(world) {
                if c.part.is_some() {
                    // (a leg)
                    continue;
                }
                assert_eq!(c.end, end);
                up.insert(e, (t.rotation * Vec3::Y).y);
            }
        }
        let over = up.values().filter(|y| **y < 0.0).count();
        assert!(over * 10 >= n * 7, "{kind:?}: {over} of {n}: {:?}", up.values().collect::<Vec<_>>());
    }
}

#[test]
fn the_cut_goes_along_the_beam_whichever_way_that_is() {
    for i in 0..40 {
        let a = i as f32 * 0.41;
        let beam = Vec3::new(a.cos(), 0.0, a.sin());
        for second in [false, true] {
            let out = Part::Side(Part::along(beam), second).out();
            assert!(out.is_normalized() && out.dot(beam).abs() < 0.21, "{beam} and {out}");
        }
    }
    // and the halves slip off to both sides of it
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, weapon(Tower::Laser, 1, 0), Harm::Energy);
    let world = g.app.world_mut();
    let beam = world.query::<&Corpse>().iter(world).next().unwrap().beam();
    g.seconds(4.0);
    let left = shells(&mut g);
    assert_eq!(left.len(), 2, "{left:?} {:?}", corpses(&mut g));
    let apart = (left[0].at - left[1].at).with_y(0.0);
    assert!(apart.normalize().dot(beam).abs() < 0.4, "{apart} along {beam}");
}

#[test]
fn ice_that_is_hit_never_stays_whole() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let mut large = 0;
    for _ in 0..6 {
        send(&mut g, &[(Enemy::Crawler, 3), (Enemy::Swarmling, 2)]);
        g.seconds(3.5);
        g.change::<Battle>().sim.creatures.iter_mut().for_each(|c| c.brittle_time = 9.0);
        kill_by(&mut g, |_| (Some(weapon(Tower::Pulse, 1, 0)), Harm::Shot));
        let cracks: Vec<_> = corpses(&mut g).into_iter().filter(|c| c.0 == End::Cracks).collect();
        g.seconds(0.4);
        let now = corpses(&mut g);
        assert!(now.iter().all(|c| c.0 != End::Cracks || c.1.is_some()), "{now:?}");
        assert!(now.iter().filter(|c| c.0 == End::Cracks).count() <= cracks.len() * 2);
        large += now.iter().filter(|c| c.0 == End::Cracks).count();
        g.seconds(5.0);
        g.change::<Battle>().sim.creatures.clear();
    }
    assert!(large > 1, "{large}");
}

#[test]
fn who_is_seen_as_ice_always_breaks() {
    let mut g = Game::with(&veteran(30));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 14)]);
    g.seconds(6.0);
    let sim = &mut g.change::<Battle>().sim;
    sim.creatures.retain(|c| c.rising <= 0.0);
    for i in 0..sim.creatures.len() {
        sim.charge = [0.0; 4];
        assert!(sim.power(Power::Stasis, sim.creatures[i].at));
    }
    g.frames(3);
    kill_by(&mut g, |_| (Some(weapon(Tower::Mortar, 1, 0)), Harm::Blast));
    let ends: Vec<End> = corpses(&mut g).iter().map(|c| c.0).collect();
    assert!(ends.len() > 4 && ends.iter().all(|e| matches!(e, End::Cracks | End::Shatters)), "{ends:?}");
}

#[test]
fn blue_fire_peels_them_away_until_nothing_is_left() {
    let mut g = dead(&[(Enemy::Shellback, 1)], 4.0, weapon(Tower::Flamer, LAST, ending(1, 1)), Harm::Fire);
    g.seconds(0.4);
    let left = shells(&mut g);
    assert!(left.len() == 1 && left[0].peels && left[0].gone < 0.6, "{left:?}");
    // (not even the end of the wave holds that up)
    g.seconds(1.2);
    assert!(shells(&mut g).is_empty());
}

#[test]
fn nobody_is_thrown_out_of_sight() {
    let all = weapons();
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let mut far: HashMap<Entity, (Vec3, Vec3, End)> = HashMap::new();
    for round in 0..all.len().div_ceil(8) {
        // (so few at once that each dies as it should)
        send(&mut g, &[(Enemy::Crawler, 8)]);
        g.seconds(6.0);
        kill_by(&mut g, |i| all[(round * 8 + i) % all.len()]);
        for _ in 0..90 {
            g.frame();
            let world = g.app.world_mut();
            for (e, c) in world.query::<(Entity, &Corpse)>().iter(world) {
                if let Some(body) = &c.body {
                    far.entry(e).or_insert((c.from.translation, body.at, c.end)).1 = body.at;
                }
            }
        }
        g.change::<Battle>().sim.creatures.clear();
        g.seconds(3.0);
    }
    let mut far: Vec<(f32, End)> = far.values().map(|(a, b, end)| (a.xz().distance(b.xz()), *end)).collect();
    far.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(far.len() > 40 && far[0].0 < 1.4 && far[far.len() / 4].0 < 0.9, "{far:?}");
}

#[test]
fn a_rim_is_seen_round_the_dark_ones_only() {
    let rims = |g: &mut Game| -> Vec<Visibility> {
        let world = g.app.world_mut();
        world.query_filtered::<&Visibility, With<Rim>>().iter(world).copied().collect()
    };
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, weapon(Tower::Pulse, 1, 0), Harm::Shot);
    g.seconds(0.4);
    assert_eq!(rims(&mut g), [Visibility::Inherited]);
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, weapon(Tower::Rockets, 1, 0), Harm::Blast);
    g.seconds(0.4);
    // (one for each half, and none of the whole)
    assert_eq!(rims(&mut g), [Visibility::Inherited; 2]);
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, weapon(Tower::Cryo, 1, 0), Harm::Energy);
    g.seconds(0.1);
    assert_eq!(rims(&mut g), [Visibility::Hidden]);
    g.seconds(5.0);
    assert!(rims(&mut g).is_empty());
}

#[test]
fn a_boss_breaks_piece_by_piece_and_what_is_left_of_it_stays() {
    for kind in [Enemy::Queen, Enemy::Titan, Enemy::Hollow] {
        let mut g = Game::with(&veteran(31));
        at_level(&mut g, 0, &[Tower::Pulse]);
        send(&mut g, &[(kind, 1)]);
        g.until("it is announced", |g| g.get::<Battle>().boss.is_some());
        g.until("it is there", |g| g.get::<Battle>().sim.creatures.iter().any(|c| c.rising <= 0.0 && c.inside <= 0.0));
        g.change::<Battle>().boss = Some((kind, None, 3.0));
        kill_by(&mut g, |_| (Some(weapon(Tower::Railgun, 1, 0)), Harm::Shot));
        assert!(g.get::<Battle>().boss.is_none(), "it is still said to be coming");
        // one after the other (and one of them stays on its knees, on two of its legs)
        let kneels = kind == Enemy::Titan;
        let limbs = if kneels { 4 } else { LOSES.len() };
        let mut parts = vec![];
        for _ in 0..5 {
            g.seconds(0.5);
            let off = |g: &mut Game| {
                corpses(g).iter().filter(|c| matches!(c.1, Some(Part::Limb(_)))).count()
                    + shells(g).iter().filter(|s| matches!(s.part, Some(Part::Limb(_)))).count()
            };
            parts.push(off(&mut g));
        }
        assert!(parts[0] == 1 && parts.is_sorted() && parts[4] == limbs, "{kind:?}: {parts:?}");
        g.seconds(7.0);
        let all = limbs + if kneels { 1 } else { 2 };
        assert_eq!((corpses(&mut g).len(), shells(&mut g).len()), (0, all), "{kind:?}");
        // the next wave doesn't sweep it away
        send(&mut g, &[(Enemy::Crawler, 1)]);
        g.seconds(6.0);
        let left = shells(&mut g);
        assert!(left.len() == all && left.iter().all(|s| s.gone < 0.3 && s.reach < 1.6 && s.at.is_finite()), "{kind:?}: {left:?}");
    }
}

#[test]
fn the_more_die_the_less_is_made_of_each() {
    let bright = |n: u32| {
        let mut g = Game::with(&veteran(5));
        at_level(&mut g, 0, &[Tower::Pulse]);
        send(&mut g, &[(Enemy::Crawler, n)]);
        g.seconds(9.0);
        kill_by(&mut g, |_| (Some(weapon(Tower::Rockets, 1, 0)), Harm::Blast));
        let there = corpses(&mut g).iter().filter(|c| c.1 != Some(Part::Side(0, true))).count();
        g.get::<Effects>().spread() / there as f32
    };
    let (few, many) = (bright(2), bright(30));
    assert!(many < few * 0.6, "{few} and {many}");
}

#[test]
fn the_shots_of_drones_take_legs_off() {
    let legs = |g: &mut Game| corpses(g).iter().filter(|c| matches!(c.1, Some(Part::Limb(_)))).count();
    let mut g = dead(&[(Enemy::Crawler, 1)], 4.0, weapon(Tower::Dronepad, 1, 0), Harm::Shot);
    assert_eq!(legs(&mut g), 0);
    g.seconds(0.4);
    assert_eq!(legs(&mut g), 3);
    g.seconds(6.0);
    assert_eq!((corpses(&mut g).len(), shells(&mut g).len()), (0, 4));
    // where many die there is no time for that
    let mut g = dead(&[(Enemy::Crawler, 30)], 9.0, weapon(Tower::Dronepad, 1, 0), Harm::Shot);
    g.seconds(0.4);
    assert!(legs(&mut g) <= HALVES, "{}", legs(&mut g));
}

#[test]
fn a_flyer_comes_down_away_from_the_gun_and_its_wreck_stays() {
    for kind in [Enemy::Spore, Enemy::Manta] {
        let mut g = Game::with(&veteran(30));
        at_level(&mut g, 0, &[Tower::Pulse]);
        send(&mut g, &[(kind, 1)]);
        g.seconds(5.0);
        let c = &g.get::<Battle>().sim.creatures[0];
        let at = c.at;
        build_along(&mut g, &[Tower::Flak], 1, 0);
        let sim = &mut g.change::<Battle>().sim;
        let (gun, id) = (&mut sim.towers[0], 0);
        gun.at = at + game3_sim::hex::Pos::new(1.2, 0.0);
        let by = Weapon { id: gun.id, ..weapon(Tower::Flak, 1, id) };
        kill_by(&mut g, |_| (Some(by), Harm::Blast));
        g.seconds(8.0);
        let left = shells(&mut g);
        assert!(left.len() == 1 && corpses(&mut g).is_empty(), "{kind:?}: {left:?}");
        let off = left[0].at - world(at, 0.0);
        assert!(off.x < 0.0 && off.xz().length() < 1.7 && left[0].gone < 0.3, "{kind:?}: {off}");
    }
}

#[test]
fn in_one_place_only_so_many_lie() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    for _ in 0..3 {
        send(&mut g, &[(Enemy::Crawler, 8)]);
        g.seconds(4.0);
        let sim = &mut g.change::<Battle>().sim;
        let Some(at) = sim.creatures.first().map(|c| c.at) else { continue };
        sim.creatures.iter_mut().for_each(|c| c.at = at);
        kill_by(&mut g, |_| (Some(weapon(Tower::Tesla, 1, 0)), Harm::Energy));
        g.seconds(7.0);
    }
    let all = shells(&mut g);
    assert!(all.len() > 3, "{all:?}");
    for s in &all {
        let n = all.iter().filter(|o| !o.hurries && o.at.xz().distance(s.at.xz()) < PLACE / 2.0).count();
        assert!(n <= HEAPED, "{n} in one place");
    }
}

#[test]
fn a_ball_of_fire_turns_into_smoke() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.seconds(1.0);
    g.change::<Effects>().clear();
    g.change::<Effects>().flames(Vec3::Y * 0.3, 1, 0.5, crate::effects::FIRE);
    let n = g.get::<Effects>().bits();
    // (each flame lasts as long as it likes, so one may be gone before another smokes)
    let smokes = (0..20).any(|_| {
        g.seconds(0.05);
        g.get::<Effects>().bits() > n
    });
    assert!(smokes, "it is gone without smoke");
    g.seconds(2.0);
    assert_eq!(g.get::<Effects>().bits(), 0);
}

#[test]
fn what_the_dead_wear_is_drawn_once_before_and_then_gone() {
    let mut g = Game::with(&veteran(5));
    let count = |g: &mut Game| {
        let world = g.app.world_mut();
        world.query::<&Rehearsal>().iter(world).count()
    };
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.seconds(1.0);
    assert_eq!(count(&mut g), 7);
    g.seconds(6.0);
    assert_eq!(count(&mut g), 0);
}
