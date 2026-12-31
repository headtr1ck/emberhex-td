//! What is seen of the shots of the pulse gun and the flak.

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Ending, Enemy, Harm, LAST, TOP, Tower, ending};
use game3_sim::perks::MASTERY;
use game3_sim::sim::Event;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::canvas::Shown;
use crate::effects::Effects;
use crate::fire::{aim, own_burst};
use crate::view::HIGH;

/// How many corners all that glows or covers has now.
pub fn drawn(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    let sheets: Vec<_> = world.query::<(&Shown, &Mesh3d)>().iter(world).map(|(s, m)| (*s, m.0.clone())).collect();
    let meshes = world.resource::<Assets<Mesh>>();
    let there = sheets.iter().filter(|(s, _)| matches!(s, Shown::Light | Shown::Cover));
    there.map(|(_, m)| meshes.get(m).unwrap().count_vertices()).sum()
}

/// One tower beside the way, and nobody there yet.
pub fn alone(kind: Tower, level: u8, form: u8) -> Game {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[kind]);
    g.change::<Battle>().sim.setup.perks.mastery = [MASTERY; 13];
    build_along(&mut g, &[kind], level, form);
    g.seconds(1.0);
    g
}

/// Every level, path and ending.
pub fn forms(kind: Tower) -> Vec<(u8, u8)> {
    let ends = [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)].map(|(path, end)| (LAST, ending(path, end)));
    let below = [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)];
    below.into_iter().chain(ends).filter(|(level, _)| *level <= kind.last()).collect()
}

/// Each shot of it is seen, and none is dear: `most` corners more than without it at any time.
fn each_form_is_seen(kind: Tower, most: usize) {
    for (level, form) in forms(kind) {
        let mut g = alone(kind, level, form);
        send(&mut g, &[(Enemy::Spore, 12)]);
        g.until("a shot", |g| g.get::<Battle>().events.iter().any(|e| matches!(e, Event::Fired { .. })));
        // (creatures glow too, but the same before and after)
        let mut seen = vec![];
        for _ in 0..40 {
            g.frame();
            seen.push(drawn(&mut g));
        }
        let (least, all) = (*seen.iter().min().unwrap(), *seen.iter().max().unwrap());
        assert!(all > least + 30, "nothing is seen of {kind:?} {level} in form {form}: {least} to {all}");
        assert!(all < least + most, "{kind:?} {level} in form {form} is too dear: {least} to {all}");
    }
}

#[test]
fn every_form_of_the_pulse_gun_is_seen_and_cheap() {
    each_form_is_seen(Tower::Pulse, 1600);
}

#[test]
fn every_form_of_the_flak_is_seen_and_cheap() {
    each_form_is_seen(Tower::Flak, 1600);
}

#[test]
fn a_flyer_is_hit_up_there_also_when_it_dies_of_it() {
    let mut g = alone(Tower::Pulse, 1, 0);
    let (here, there) = (Pos::new(3.0, 3.0), Pos::new(5.0, 3.0));
    let died = |enemy, at| Event::Died { id: 1, enemy, at, ember: 0, harm: Harm::Shot, cold: false, way: Pos::default() };
    g.change::<Battle>().events = vec![died(Enemy::Spore, here), died(Enemy::Crawler, there)];
    let b = g.get::<Battle>();
    assert_eq!(aim(b, here).y, HIGH);
    assert!(aim(b, there).y < 0.2);
}

#[test]
fn a_burst_of_the_flak_and_of_a_powder_keg_have_a_look_of_their_own() {
    let mut g = alone(Tower::Flak, 1, 0);
    let flak = g.get::<Battle>().sim.towers[0].id;
    let at = Pos::new(4.0, 4.0);
    let burst = |by| Event::Burst { at, high: true, radius: 1.15, harm: Harm::Blast, by };
    let died = Event::Died { id: 1, enemy: Enemy::Crawler, at, ember: 0, harm: Harm::Fire, cold: false, way: Pos::default() };
    let own = |g: &mut Game, events: Vec<Event>, n: usize| {
        g.change::<Battle>().events = events;
        let world = g.app.world_mut();
        world.resource_scope(|world, mut fx: Mut<Effects>| own_burst(world.resource::<Battle>(), &mut fx, n))
    };
    assert!(own(&mut g, vec![burst(None), Event::Fired { tower: flak, at }], 0));
    assert!(!own(&mut g, vec![burst(None), Event::Fired { tower: flak, at: Pos::default() }], 0), "that shot went elsewhere");
    assert!(!own(&mut g, vec![burst(Some(Ending::Earthshaker))], 0) && !own(&mut g, vec![died.clone()], 0));
    // (without such a gun nobody dies like that)
    assert!(!own(&mut g, vec![died.clone(), burst(None)], 1));
    g.change::<Battle>().sim.towers[0].stats.ending = Some(Ending::PowderKeg);
    assert!(own(&mut g, vec![died.clone(), burst(None)], 1));
    assert!(!own(&mut g, vec![burst(None), died], 0), "that one died of the burst");
    let before = drawn(&mut g);
    g.frames(3);
    assert!(drawn(&mut g) > before + 100, "it blows up");
}

#[test]
fn the_disc_of_a_ricochet_jumps_on_when_it_has_arrived() {
    let mut g = alone(Tower::Pulse, 1, 0);
    let before = drawn(&mut g);
    let mut fx = g.change::<Effects>();
    crate::fire::pulse::bounces(&mut fx, Vec3::ZERO, Vec3::X, 0);
    crate::fire::pulse::bounces(&mut fx, Vec3::X, Vec3::Z, 1);
    g.seconds(0.05);
    // (some sign on the field may come and go)
    let same = |n: usize| n.abs_diff(before) < 24;
    assert!(same(drawn(&mut g)), "the shot itself is still on its way");
    g.seconds(0.08);
    assert!(!same(drawn(&mut g)));
    g.seconds(0.6);
    assert!(same(drawn(&mut g)));
}
