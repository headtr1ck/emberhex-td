//! What is seen of the fight: every tower, every creature, and every way to die.

use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, Harm, LAST, TOP, TOWERS, Tower, ending};
use game3_sim::perks::MASTERY;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::board::{into_ground, world};
use crate::canvas::Shown;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::view::CreatureView;

/// How many corners all that glows has now.
fn lights(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    let light = world.query::<(&Shown, &Mesh3d)>().iter(world).find(|(s, _)| **s == Shown::Light).unwrap().1.0.clone();
    world.resource::<Assets<Mesh>>().get(&light).unwrap().count_vertices()
}

/// How many models stand on the field.
fn models(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    world.query::<&WorldAssetRoot>().iter(world).count()
}

/// Every tower stands along the way, and a crowd of those who walk and fly comes by.
fn all_fire(level: usize, step: u8, form: u8) -> Game {
    let mut g = Game::with(&veteran(level + 1));
    at_level(&mut g, level, &[Tower::Pulse]);
    g.change::<Battle>().sim.setup.perks.mastery = [MASTERY; 13];
    let dark = lights(&mut g);
    let kinds: Vec<Tower> = TOWERS.into_iter().filter(|t| step <= t.last()).collect();
    build_along(&mut g, &kinds, step, form);
    g.change::<Battle>().speed = 3;
    send(&mut g, &[(Enemy::Crawler, 30), (Enemy::Spore, 30), (Enemy::Shellback, 10)]);
    // (these two harm nobody, or only in one form)
    let idle = |g: &Game| {
        let all = g.get::<Battle>().sim.towers.iter();
        all.filter(|t| t.dealt == 0.0 && !matches!(t.kind, Tower::Relay | Tower::Cryo)).map(|t| t.kind).collect::<Vec<_>>()
    };
    let (mut slowed, mut bright) = (false, 0);
    for _ in 0..40 {
        g.seconds(0.5);
        slowed |= g.get::<Battle>().sim.creatures.iter().any(|c| c.slow > 0.0);
        bright = bright.max(lights(&mut g));
        if idle(&g).is_empty() {
            break;
        }
    }
    assert_eq!(idle(&g), vec![], "in form {form} of level {step}");
    assert!(slowed || step == LAST);
    // (at its brightest: between two salvos there may be little)
    assert!(bright > dark * 2, "nothing glows");
    g
}

#[test]
fn every_tower_fires_at_its_first_level() {
    all_fire(0, 1, 0);
}

#[test]
fn every_tower_fires_in_its_first_form() {
    all_fire(0, TOP, 0);
}

#[test]
fn every_tower_fires_in_its_second_form() {
    all_fire(0, TOP, 1);
}

#[test]
fn every_tower_fires_in_its_third_form() {
    let mut g = all_fire(0, TOP, 2);
    // what burns on the ground burns out
    g.seconds(3.0);
    // and it all goes on in a pause and with every effect at once
    g.change::<Battle>().sim.surge = 5.0;
    g.change::<Battle>().sim.aegis = 1.5;
    g.seconds(0.3);
    g.change::<Battle>().paused = true;
    g.seconds(0.3);
    let stood = models(&mut g);
    let first = g.get::<Battle>().sim.towers[0].id;
    g.change::<Battle>().sim.sell(first);
    g.frames(3);
    assert_eq!(models(&mut g), stood - 1);
}

#[test]
fn every_ending_fires_and_looks_like_itself() {
    for (path, end) in [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)] {
        let mut g = all_fire(0, LAST, ending(path, end));
        let own = format!("end_{path}_{end}");
        let world = g.app.world_mut();
        let seen = |n: &Name, v: &Visibility, what: &str| n.contains(what) && !n.ends_with("_mesh") && *v != Visibility::Hidden;
        let parts: Vec<(Name, Visibility)> = world.query::<(&Name, &Visibility)>().iter(world).map(|(n, v)| (n.clone(), *v)).collect();
        assert!(parts.iter().any(|(n, v)| seen(n, v, &format!("head_{own}")) || seen(n, v, &format!("barrels_{own}"))), "{own}");
        assert!(!parts.iter().any(|(n, v)| seen(n, v, "head_path_") || seen(n, v, "barrels_path_")), "{own}");
    }
}

#[test]
fn a_tower_that_gets_better_changes_its_look() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    build_along(&mut g, &TOWERS, 1, 0);
    let hidden = |g: &mut Game| {
        let world = g.app.world_mut();
        world.query::<(&Name, &Visibility)>().iter(world).filter(|(n, v)| n.contains("level_3") && **v == Visibility::Hidden).count()
    };
    g.until("the models", |g| hidden(g) > 0);
    g.seconds(0.5);
    let was = hidden(&mut g);
    let ids: Vec<u32> = g.get::<Battle>().sim.towers.iter().map(|t| t.id).collect();
    for id in ids {
        let sim = &mut g.change::<Battle>().sim;
        sim.ember = 10_000;
        (0..2).for_each(|_| sim.better(id, 0).unwrap());
    }
    g.frames(3);
    assert!(hidden(&mut g) < was);
}

/// All kinds come, and all of them die of the same.
fn all_die(level: usize, harm: Harm, cold: bool) -> Game {
    let mut g = Game::with(&veteran(level + 1));
    at_level(&mut g, level, &[Tower::Pulse]);
    let empty = models(&mut g);
    g.change::<Battle>().speed = 2;
    send(&mut g, &ENEMIES.map(|e| (e, 1)));
    g.seconds(1.2);
    assert_eq!(models(&mut g), empty + ENEMIES.len(), "each has a model");
    kill_all(&mut g, harm, cold);
    g.seconds(1.0);
    for _ in 0..12 {
        // some leave others behind, and some get up again
        kill_all(&mut g, harm, cold);
        g.seconds(0.4);
    }
    assert!(g.get::<Battle>().sim.creatures.is_empty());
    let progress = g.get::<Progress>();
    ENEMIES.iter().for_each(|e| assert!(progress.kills(*e) > 0, "{e:?} didn't die of {harm:?}"));
    send(&mut g, &[]);
    g.seconds(crate::corpses::LINGERS + 5.0);
    assert_eq!(models(&mut g), empty, "the dead are gone when the next wave has come");
    g
}

#[test]
fn they_die_of_shots_and_blasts() {
    all_die(0, Harm::Shot, false);
}

#[test]
fn they_are_thrown_by_blasts() {
    all_die(42, Harm::Blast, false);
}

#[test]
fn they_go_up_in_light() {
    all_die(55, Harm::Energy, false);
}

#[test]
fn they_burn_to_ash() {
    all_die(12, Harm::Fire, true);
}

#[test]
fn they_melt() {
    all_die(22, Harm::Toxin, false);
}

#[test]
fn they_break_like_ice() {
    all_die(61, Harm::Shot, true);
}

#[test]
fn who_dies_at_once_is_not_left_standing() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let empty = models(&mut g);
    send(&mut g, &[(Enemy::Crawler, 1), (Enemy::Titan, 1)]);
    // they have hardly climbed out of the ground
    g.until("they", |g| g.get::<Battle>().sim.creatures.len() == 2);
    g.frame();
    kill_all(&mut g, Harm::Shot, false);
    g.frames(3);
    assert_eq!(models(&mut g), empty + 2, "they are seen falling");
    g.seconds(3.0);
    assert_eq!(models(&mut g), empty + 2, "and lie there");
    send(&mut g, &[]);
    g.seconds(crate::corpses::LINGERS + 5.0);
    assert_eq!(models(&mut g), empty);
}

#[test]
fn every_kind_does_what_it_does() {
    let mut g = Game::with(&veteran(60));
    at_level(&mut g, 0, &[Tower::Pulse]);
    build_along(&mut g, &[Tower::Pulse; 9], 1, 0);
    g.change::<Battle>().speed = 3;
    let who = [Enemy::Hollow, Enemy::Mender, Enemy::Burrower, Enemy::Queen, Enemy::Titan, Enemy::Warden, Enemy::Siphon, Enemy::Hulk];
    send(&mut g, &who.map(|e| (e, 1)));
    g.seconds(0.5);
    for c in &mut g.change::<Battle>().sim.creatures {
        c.health = c.most * 0.7;
    }
    assert_eq!(g.get::<Sounds>().music, "finale");
    let (mut dived, mut shielded, mut drained, mut closed) = (false, false, false, false);
    for _ in 0..60 {
        g.frames(5);
        let sim = &g.get::<Battle>().sim;
        dived |= sim.creatures.iter().any(|c| c.under);
        shielded |= sim.creatures.iter().any(|c| c.shield > 0.0);
        drained |= sim.towers.iter().any(|t| t.out > 0.0);
        closed |= sim.creatures.iter().any(|c| c.closed);
    }
    assert!(dived && shielded && drained && closed, "{dived} {shielded} {drained} {closed}");
}

#[test]
fn what_gets_through_hurts_the_reactor() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.change::<Battle>().speed = 3;
    send(&mut g, &[(Enemy::Skitterer, 1)]);
    let whole = g.get::<Battle>().sim.integrity;
    g.until("the reactor", |g| g.get::<Battle>().sim.integrity < whole);
    g.frames(2);
    assert!(g.get::<Battle>().hurt > 0.0);
}

#[test]
fn a_great_fight_does_not_grow_without_end() {
    let mut g = Game::with(&veteran(60));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 5)]);
    for c in HARMS {
        // more bosses at once than there ever are
        send(&mut g, &[(Enemy::Titan, 12)]);
        g.change::<Battle>().speed = 3;
        g.seconds(1.2);
        kill_all(&mut g, c, false);
    }
    g.seconds(1.5);
    assert!(lights(&mut g) < 200_000);
}

#[test]
fn creatures_are_out_of_the_ground_when_they_reach_the_entrance() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Crawler, 1)]);
    let (door, down) = {
        let map = &g.get::<Battle>().sim.setup.map;
        let door = map.entrances[0];
        (world(door.centre(), 0.0), world(into_ground(map, door), 0.0) - world(Default::default(), 0.0))
    };
    let (mut below, mut near) = (0.0f32, 0);
    for _ in 0..90 {
        g.frames(1);
        let all = g.app.world_mut();
        for (_, at) in all.query::<(&CreatureView, &Transform)>().iter(all) {
            below = below.min(at.translation.y);
            // (how far it still is from the entrance, on the way up)
            let behind = (at.translation - door).dot(down);
            if (-0.3..0.3).contains(&behind) {
                near += 1;
                assert!(at.translation.y > -0.2, "it still is in the ground: {}", at.translation.y);
            }
        }
    }
    assert!(below < -0.5 && near > 0, "it came from below ({below}), and by the entrance ({near})");
}

#[test]
fn they_face_where_they_go_and_climb_over_the_large_ones() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Shellback, 4), (Enemy::Skitterer, 12)]);
    let (mut high, mut seen, mut last) = (0.0f32, 0, std::collections::HashMap::new());
    for _ in 0..500 {
        g.frames(1);
        let all = g.app.world_mut();
        let there: Vec<_> = all.query::<(Entity, &CreatureView, &Transform)>().iter(all).map(|(e, _, t)| (e, *t)).collect();
        for (e, now) in there {
            high = high.max(now.translation.y);
            assert!(now.scale.x < 1.0);
            let Some(before) = last.insert(e, now) else { continue };
            let (went, ahead) = ((now.translation - before.translation).with_y(0.0), now.rotation * Vec3::NEG_Z);
            // (on the way out of the cave it is pulled as well)
            if went.length() > 0.02 && now.translation.z > -5.0 {
                seen += 1;
                assert!(went.normalize().dot(ahead) > 0.75, "it goes {went} and looks {ahead}");
            }
        }
    }
    assert!(seen > 100 && high > 0.1, "{seen} steps, and as high as {high}");
}
