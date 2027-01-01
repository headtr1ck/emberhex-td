//! What is seen of bombs, rockets and mines, from the tube to the hole in the ground.

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Ending, Enemy, Harm, LAST, TOP, Tower, ending, path};
use game3_sim::sim::Event;

use super::field::*;
use super::game::*;
use super::guns::{alone, drawn, forms};
use super::tubes::{flying, range};
use crate::aim::FLIES;
use crate::battle::Battle;
use crate::board::world;
use crate::effects::Effects;
use crate::fire::ground::Floor;
use crate::fire::minelayer::{self, Laid};
use crate::fire::smoke::{self, Strand, Trail};
use crate::fire::{Landed, Make, drones, lands, mortar, own_burst, rockets};
use crate::models::Models;

const OURS: [Tower; 3] = [Tower::Mortar, Tower::Rockets, Tower::Minelayer];

fn make(kind: Tower, level: u8, form: u8) -> Make {
    let stats = kind.stats(level, form);
    Make { kind, level, path: (level >= TOP).then_some(path(form)), ending: stats.ending, radius: stats.radius }
}

fn landed(make: Make, high: bool) -> Landed {
    Landed { make, at: Pos::default(), high, low: 0.0, way: Vec3::new(0.6, -0.8, 0.0), mine: make.kind == Tower::Minelayer }
}

#[test]
fn every_blast_is_seen_and_none_is_dear() {
    let mut g = alone(Tower::Pulse, 1, 0);
    for kind in OURS {
        for (level, form) in forms(kind) {
            let make = make(kind, level, form);
            for high in [false, true] {
                if high && kind != Tower::Rockets {
                    continue;
                }
                let mut fx = g.change::<Effects>();
                fx.clear();
                match kind {
                    Tower::Mortar => mortar::leaves(&mut fx, &make, Vec3::Y, Vec3::Y),
                    Tower::Rockets => {
                        rockets::leaves(&mut fx, &make, Vec3::Y, Vec3::X, 0.6);
                        rockets::ignites(&mut fx, &make, Vec3::Y, Vec3::NEG_X);
                    }
                    _ => minelayer::fires(&mut fx, Vec3::Y, Vec3::X, &make),
                }
                let left = fx.load();
                fx.clear();
                lands(&mut fx, &landed(make, high), Vec3::Y * 0.05, make.radius);
                // (some of it comes a moment later)
                let mut hit = fx.load();
                for _ in 0..(0.9 / FRAME) as u32 {
                    g.frame();
                    let now = g.get::<Effects>().load();
                    hit = (hit.0.max(now.0), hit.1.max(now.1));
                }
                assert!(left.0 + left.1 > 0 && hit.0 + hit.1 > 2, "nothing is seen of {make:?}");
                let rare = matches!(make.ending, Some(Ending::Cataclysm | Ending::Eruption)) || make.path == Some(0);
                assert!(left.0 + hit.0 <= if rare { 60 } else { 40 }, "{make:?} is too dear: {left:?} {hit:?}");
                assert!(left.1 + hit.1 <= 8, "{make:?} draws too much: {left:?} {hit:?}");
                // it also comes to an end
                g.seconds(3.0);
                assert_eq!(g.get::<Effects>().load(), (0, 0), "{make:?}");
            }
        }
    }
}

#[test]
fn what_flies_ends_where_it_bursts() {
    for kind in [Tower::Mortar, Tower::Rockets] {
        for (level, form) in forms(kind) {
            let mut g = range(kind, level, form);
            g.until("the first shot", |g| !flying(g).is_empty());
            let (mut before, mut ends) = (flying(&mut g), 0);
            for _ in 0..(5.0 / FRAME) as u32 {
                g.frame();
                let now = flying(&mut g);
                let bursts: Vec<Pos> = g
                    .get::<Battle>()
                    .events
                    .iter()
                    .filter_map(|e| if let Event::Burst { at, .. } = e { Some(*at) } else { None })
                    .collect();
                let gone: Vec<Vec3> = before.iter().filter(|(e, _)| !now.contains_key(*e)).map(|(_, (at, _))| *at).collect();
                for at in gone.iter().filter(|_| !bursts.is_empty()) {
                    let far = bursts.iter().map(|b| (world(*b, at.y) - *at).length()).fold(f32::MAX, f32::min);
                    // (it is as long as it is, and flies a bit in each step)
                    assert!(far < 1.2, "{kind:?} {level} {form} was {far} away when it burst");
                    ends += 1;
                }
                before = now;
            }
            assert!(ends > 0, "{kind:?} {level} {form} never landed");
        }
    }
}

#[test]
fn every_mine_is_laid_and_goes_off() {
    for (level, form) in forms(Tower::Minelayer) {
        let mut g = alone(Tower::Minelayer, level, form);
        send(&mut g, &[(Enemy::Crawler, 20)]);
        g.until("a mine", |g| !g.get::<Battle>().sim.mines.is_empty());
        g.until("one that lies there", |g| g.get::<Battle>().sim.mines.iter().any(|m| m.arming <= 0.0));
        g.until("a blast", |g| g.get::<Battle>().events.iter().any(|e| matches!(e, Event::Burst { .. })));
        assert!(g.get::<Effects>().bits() > 2);
    }
}

#[test]
fn a_mine_tumbles_there_digs_itself_in_and_is_armed() {
    let mut g = alone(Tower::Pulse, 1, 0);
    let (from, to) = (Vec3::new(0.0, 0.5, 0.0), Vec3::new(2.0, 0.0, 0.0));
    for (level, form) in forms(Tower::Minelayer) {
        let mut mine = Laid::new(make(Tower::Minelayer, level, form), Some(from), to);
        assert!(mine.place(FLIES).translation.distance(from) < 0.01);
        assert!(mine.place(0.35).translation.y > 0.5, "it goes up first");
        assert!(mine.place(0.0).translation.distance(to) < 0.01);
        let way: Vec<Vec3> = (0..=45).map(|n| mine.place(FLIES - n as f32 * 0.01).translation).collect();
        assert!(way.windows(2).all(|w| w[0].distance(w[1]) < 0.17), "it never jumps");
        // earth when it digs, light when it is armed, and each only once
        let mut fx = g.change::<Effects>();
        fx.clear();
        let mut seen = vec![];
        for arming in [0.4, 0.11, 0.1, 0.0, 0.0] {
            mine.moves(&mut fx, arming);
            let (bits, shows) = fx.load();
            seen.push(bits + shows);
        }
        assert!(seen[0] == 0 && seen[1] > 0 && seen[2] == seen[1] && seen[3] > seen[2] && seen[4] == seen[3], "{seen:?}");
    }
    // each looks as it did on its slip, and all of them have a model
    let looks = [0, 1, 2].map(|form| Laid::new(make(Tower::Minelayer, TOP, form), Some(from), to).model());
    assert_eq!(looks, ["mine", "mine_shock", "mine_cryo"]);
    assert!(looks.iter().all(|l| g.get::<Models>().get(l).is_some()));
    // a bomb that stays there is in its place at once
    let sleeper = Laid::new(make(Tower::Mortar, LAST, ending(1, 1)), None, to);
    assert!(sleeper.place(0.3).translation.distance(to) < 0.1);
}

#[test]
fn a_motor_catches_fire_after_the_rocket_has_left() {
    assert_eq!((rockets::power(0.0), rockets::power(rockets::COASTS)), (0.0, 0.0));
    assert!(rockets::power(rockets::COASTS + 0.07) > 1.3, "at first it burns too strong");
    assert_eq!(rockets::power(1.0), 1.0);
}

#[test]
fn a_trail_is_there_until_its_last_smoke_is_gone() {
    let strand = Strand::smoke(0.5, 0.1, 0.2, smoke::HOT, smoke::WHITE);
    let mut trail = Trail::new(vec![strand, Strand::glow(0.2, 0.1, smoke::HOT, smoke::HOT)], Vec3::ZERO, 1.0);
    for n in 1..=20 {
        assert!(trail.passes(0.05), "it still flies");
        trail.to(Vec3::X * n as f32 * 0.3);
    }
    assert!(trail.passes(0.4) && !trail.passes(0.2));
}

#[test]
fn each_form_leaves_a_trail_of_its_own() {
    for kind in [Tower::Mortar, Tower::Rockets] {
        let all: Vec<String> = forms(kind).into_iter().map(|(level, form)| format!("{:?}", make(kind, level, form).trail())).collect();
        for (n, one) in all.iter().enumerate() {
            assert!(!all[..n].contains(one), "{kind:?}: {:?} looks like another", forms(kind)[n]);
        }
    }
}

#[test]
fn a_bomb_bursts_as_its_tower_was_made_when_that_is_gone() {
    let mut g = range(Tower::Mortar, TOP, 2);
    g.until("a bomb in the air", |g| g.get::<Battle>().sim.shots.iter().any(|s| s.flown > 0.3));
    let id = g.get::<Battle>().sim.towers[0].id;
    g.change::<Battle>().sim.sell(id);
    g.until("the blast", |g| g.get::<Battle>().events.iter().any(|e| matches!(e, Event::Burst { .. })));
    assert!(g.get::<Effects>().load().1 > 0);
}

#[test]
fn many_blasts_at_once_hold_back_their_light() {
    assert_eq!((smoke::calm(0), smoke::calm(100), smoke::calm(5000)), (1.0, 1.0, 0.25));
    let mut g = alone(Tower::Pulse, 1, 0);
    let mut fx = g.change::<Effects>();
    fx.clear();
    let mut costs = vec![];
    for _ in 0..80 {
        let before = fx.bits();
        smoke::blast(&mut fx, Vec3::ZERO, 1.0, 8, false);
        costs.push(fx.bits() - before);
    }
    assert!(costs.windows(2).all(|c| c[1] <= c[0]) && costs[0] == 10 && costs[79] == 4, "{costs:?}");
}

#[test]
fn lava_lies_where_something_molten_fell_and_flames_where_a_rocket_did() {
    let all = [
        (Tower::Mortar, TOP, 2, Floor::Lava),
        (Tower::Mortar, LAST, ending(2, 0), Floor::Boiling),
        (Tower::Rockets, LAST, ending(2, 0), Floor::Carpet),
    ];
    for (kind, level, form, floor) in all {
        let mut g = alone(kind, level, form);
        let before = drawn(&mut g);
        send(&mut g, &[(Enemy::Crawler, 40)]);
        g.until("ground that burns", |g| !g.get::<Battle>().sim.zones.is_empty());
        assert_eq!(Floor::of(&g.get::<Battle>().sim.zones[0]), floor);
        let mut most = 0;
        for _ in 0..40 {
            g.seconds(0.1);
            most = most.max(drawn(&mut g));
        }
        assert!(most > before + 300 && most < before + 9000, "{floor:?}: {most} corners, {before} before");
        // it goes on in a pause, but nothing new comes up from it
        g.change::<Battle>().paused = true;
        g.seconds(3.0);
        assert_eq!(g.get::<Effects>().bits(), 0);
        g.change::<Battle>().paused = false;
        g.change::<Battle>().sim.creatures.clear();
        g.until("the end of it", |g| g.get::<Battle>().sim.zones.is_empty());
    }
}

#[test]
fn the_bomb_of_a_drone_has_a_blast_of_its_own() {
    for (form, own) in [(2, true), (1, false)] {
        let mut g = alone(Tower::Dronepad, TOP, form);
        send(&mut g, &[(Enemy::Crawler, 12)]);
        g.until("a shot", |g| g.get::<Battle>().sim.drones.iter().any(|d| d.shot));
        let (at, radius) = {
            let sim = &g.get::<Battle>().sim;
            (sim.drones.iter().find(|d| d.shot).unwrap().at, sim.towers[0].stats.radius)
        };
        assert_eq!(drones::dropped(&g.get::<Battle>().sim, at, radius), own);
        assert!(!drones::dropped(&g.get::<Battle>().sim, at, radius + 0.5), "that was another one");
        assert!(!drones::dropped(&g.get::<Battle>().sim, Pos::new(-20.0, 0.0), radius));
        let burst = Event::Burst { at, high: false, radius, harm: Harm::Blast, by: None };
        g.change::<Battle>().events = vec![burst];
        let world = g.app.world_mut();
        let seen = world.resource_scope(|world, mut fx: Mut<Effects>| own_burst(world.resource::<Battle>(), &mut fx, 0));
        assert_eq!(seen, own);
    }
}
