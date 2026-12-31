//! The towers that breathe: fire, frost, poison, and the light that feeds the others.

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::*;
use game3_sim::perks::MASTERY;
use game3_sim::sim::Event;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::effects::Effects;
use crate::fire::{cryo, flamer, relay, toxin};

/// One tower beside the way, and nobody there yet.
fn alone(kind: Tower, level: u8, form: u8) -> (Game, u32) {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[kind]);
    g.change::<Battle>().sim.setup.perks.mastery = [MASTERY; 13];
    build_along(&mut g, &[kind], level, form);
    g.seconds(0.6);
    let id = g.get::<Battle>().sim.towers[0].id;
    (g, id)
}

fn kept(g: &Game, id: u32) -> [f32; 6] {
    g.get::<Effects>().kept.get(&id).copied().unwrap_or_default()
}

fn stats(kind: Tower, level: u8, form: u8) -> Stats {
    kind.stats(level, form)
}

#[test]
fn a_flame_builds_up_and_dies_back() {
    let (cone, wall, dragon) = (stats(Tower::Flamer, 1, 0), stats(Tower::Flamer, TOP, 1), stats(Tower::Flamer, LAST, ending(2, 0)));
    let after = |s: &Stats, seconds: f32| (0..(seconds * 100.0) as u32).fold(0.0, |p, _| flamer::builds(s, p, true, 0.01));
    assert!(after(&cone, 0.1) > 0.2 && after(&cone, 0.1) < 0.5 && after(&cone, 0.4) == 1.0);
    assert!(after(&cone, 0.2) > after(&dragon, 0.2) && after(&dragon, 0.2) > after(&wall, 0.2), "the larger the slower");
    assert!(flamer::builds(&cone, 1.0, false, 0.1) < 1.0 && flamer::builds(&cone, 0.01, false, 0.1) == 0.0);
    assert_eq!((flamer::crowded(0), flamer::crowded(1), flamer::crowded(40)), (0.0, 0.0, 1.0));

    let (mut g, id) = alone(Tower::Flamer, 1, 0);
    assert_eq!(kept(&g, id)[0], 0.0, "only the small flame burns");
    send(&mut g, &[(Enemy::Crawler, 6)]);
    g.until("fire", |g| kept(g, id)[0] > 0.0);
    assert!(kept(&g, id)[0] < 1.0);
    g.until("all of it", |g| kept(g, id)[0] == 1.0);
    g.change::<Battle>().sim.creatures.clear();
    g.until("the end of it", |g| kept(g, id)[0] == 0.0);
}

#[test]
fn a_wall_burns_as_soon_as_they_come_and_goes_out_in_a_pause() {
    let (mut g, id) = alone(Tower::Flamer, LAST, ending(1, 0));
    assert_eq!(kept(&g, id)[0], 0.0);
    send(&mut g, &[(Enemy::Crawler, 1)]);
    g.until("the wall", |g| kept(g, id)[0] == 1.0);
    g.change::<Battle>().paused = true;
    g.until("no wall", |g| kept(g, id)[0] == 0.0);
}

#[test]
fn a_front_of_frost_creeps_and_fades() {
    let all: Vec<_> = (0..100).map(|n| cryo::front(n as f32 / 100.0)).collect();
    assert!(all[0].0 == 0.0 && all[99].0 == 1.0);
    assert!(all.windows(2).all(|w| w[1].0 >= w[0].0), "it only goes outwards");
    assert!(all[0].1 == 0.0 && all[40].1 == 1.0 && all[99].1 < 0.01);
}

#[test]
fn everything_freezes_again_and_again() {
    let (mut g, id) = alone(Tower::Cryo, TOP, 0);
    send(&mut g, &[(Enemy::Crawler, 40)]);
    // (how long ago it was)
    g.until("the first time", |g| g.get::<Battle>().events.iter().any(|e| matches!(e, Event::Frozen { .. })));
    g.frames(2);
    assert!(kept(&g, id)[2] < 0.5);
    g.until("the last second before the next", |g| kept(g, id)[2] > 4.0);
    g.until("the second time", |g| kept(g, id)[2] < 0.5);
    g.seconds(2.0);
}

#[test]
fn a_glob_goes_from_the_nozzle_to_where_it_lands() {
    let (from, to) = (Vec3::new(0.3, 0.4, 0.1), Vec3::new(2.0, 0.0, 1.0));
    assert!(toxin::arc(from, to, 0.0).distance(from) < 1e-4 && toxin::arc(from, to, 1.0).distance(to) < 1e-4);
    assert!(toxin::arc(from, to, 0.5).y > 0.5);

    for (level, form) in [(1, 0), (TOP, 0), (TOP, 1), (TOP, 2)] {
        let (mut g, id) = alone(Tower::Toxin, level, form);
        send(&mut g, &[(Enemy::Crawler, 20)]);
        g.until("a glob", |g| kept(g, id)[1] > 0.0);
        let (shot, tower) = {
            let sim = &g.get::<Battle>().sim;
            (sim.shots[0].id, crate::board::world(sim.towers[0].at, 0.0))
        };
        let from = Vec3::from_slice(&kept(&g, shot)[..3]);
        let far = from.with_y(0.0).distance(tower);
        assert!((0.3..0.9).contains(&far) && from.y > 0.2, "{far} from the middle of it, in form {form} of level {level}");
        g.until("a cloud", |g| !g.get::<Battle>().sim.zones.is_empty());
        g.seconds(1.5);
        // whoever dies of it gives it on
        kill_all(&mut g, Harm::Toxin, false);
        g.seconds(0.5);
        g.until("the end of the cloud", |g| g.get::<Battle>().sim.zones.is_empty());
    }
}

#[test]
fn a_relay_answers_when_its_neighbour_fires() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Relay]);
    let hex = beside_the_way(&g);
    let beside = {
        let sim = &g.get::<Battle>().sim;
        hex.neighbours().into_iter().find(|h: &Hex| sim.room(*h).is_ok()).unwrap()
    };
    let (gun, id) = {
        let mut b = g.change::<Battle>();
        b.sim.ember = 100_000;
        (b.sim.build(Tower::Pulse, hex).unwrap(), b.sim.build(Tower::Relay, beside).unwrap())
    };
    let way = beside.neighbours().iter().position(|h| *h == hex).unwrap();
    g.seconds(0.5);
    assert_eq!(kept(&g, id), [0.0; 6]);
    send(&mut g, &[(Enemy::Crawler, 10)]);
    g.until("an answer", |g| kept(g, id)[way] > 0.3);
    assert!(kept(&g, id).iter().enumerate().all(|(n, k)| n == way || *k == 0.0), "only the line to the one that fired");

    // who fires rarely makes more of each shot
    let shot = [Event::Fired { tower: gun, at: hex.centre() }];
    let (quick, slow) = {
        let mut o = g.get::<Battle>().sim.tower(gun).unwrap().clone();
        o.stats.rate = 6.0;
        let quick = relay::answers(&o, &shot);
        o.stats.rate = 0.5;
        (quick, relay::answers(&o, &shot))
    };
    assert!(quick > 0.0 && quick < slow && slow <= 1.0);
}

#[test]
fn all_of_them_show_something_at_every_level_and_in_every_form() {
    for (kind, level, form) in
        [Tower::Cryo, Tower::Relay, Tower::Toxin].into_iter().flat_map(|k| [(k, 2, 0), (k, 3, 0), (k, TOP, 0), (k, TOP, 1), (k, TOP, 2)])
    {
        let (mut g, id) = alone(kind, level, form);
        if kind == Tower::Relay {
            let mut b = g.change::<Battle>();
            let beside = b.sim.towers[0].hex.neighbours().into_iter().find(|h| b.sim.room(*h).is_ok()).unwrap();
            b.sim.build(Tower::Pulse, beside).unwrap();
        }
        send(&mut g, &[(Enemy::Crawler, 20), (Enemy::Spore, 10)]);
        g.until("something of it", |g| kept(g, id).iter().any(|k| *k > 0.3));
        g.seconds(1.0);
    }
}

#[test]
fn none_of_them_needs_too_much() {
    let endings = [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)].map(|(p, e)| (Tower::Flamer, LAST, ending(p, e)));
    let forms = [Tower::Flamer, Tower::Cryo, Tower::Toxin].into_iter().flat_map(|k| [(k, 1, 0), (k, TOP, 0), (k, TOP, 1), (k, TOP, 2)]);
    for (kind, level, form) in forms.chain(endings) {
        let (mut g, _) = alone(kind, level, form);
        send(&mut g, &[(Enemy::Crawler, 60)]);
        // (a dragon smokes before it breathes)
        g.until("something of it", |g| match kind {
            Tower::Flamer => !g.get::<Battle>().sim.towers[0].on.is_empty(),
            _ => g.get::<Effects>().load().0 > 0,
        });
        g.seconds(1.0);
        let mut most = (0, 0);
        for _ in 0..50 {
            g.seconds(0.1);
            let (bits, shows) = g.get::<Effects>().load();
            most = (most.0.max(bits), most.1.max(shows));
        }
        // (with all that burn, and there is room for 1300 and 160)
        assert!(most.0 > 0 && most.0 < 400 && most.1 < 40, "{kind:?} in form {form} of level {level}: {most:?}");
    }
}
