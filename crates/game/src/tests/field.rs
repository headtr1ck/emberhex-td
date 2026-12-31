//! What the tests do on the field: enter it, build, send creatures, and end it.

use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, Harm, Tower, choice};
use game3_sim::sim::{Breed, Group, Phase, Wave};

use super::game::*;
use crate::battle::{Battle, Begin};
use crate::bloom::{Choice, Control};
use crate::menus::Nav;
use crate::ui::{Act, Screen};

/// In the middle of a level, with nothing built.
pub fn at_level(g: &mut Game, level: usize, loadout: &[Tower]) {
    enter(g, level, loadout, false);
}

/// The same, in an endless mission if that is asked for.
pub fn enter(g: &mut Game, level: usize, loadout: &[Tower], endless: bool) {
    let before = g.get::<Battle>().number;
    g.app.world_mut().insert_resource(Begin { level, loadout: loadout.to_vec(), demo: false, endless });
    {
        let mut nav = g.change::<Nav>();
        (nav.screen, nav.level, nav.dirty) = (Screen::Battle, level, true);
    }
    g.until("the field", |g| g.get::<Battle>().number > before && g.get::<Battle>().demo.is_none());
    g.until("the buttons", |g| g.place(Act::Call).is_some());
    g.frames(3);
}

/// A place to build on beside their way, about half way down.
pub fn beside_the_way(g: &Game) -> Hex {
    let sim = &g.get::<Battle>().sim;
    let way = sim.field.way(sim.setup.map.entrances[0]);
    let near = way[way.len() / 2..].iter().flat_map(|h| h.neighbours());
    near.into_iter().find(|h| sim.setup.map.cell(*h).is_some_and(|c| c.buildable()) && !way.contains(h)).unwrap()
}

/// Touches a hex, so that its flower opens, and then one of the petals.
pub fn choose(g: &mut Game, hex: Hex, what: Choice) {
    let at = g.on_screen(hex);
    g.tap_at(at);
    let bloom = g.get::<Control>().bloom.clone().unwrap_or_else(|| panic!("nothing opened on {hex:?}"));
    let petal = bloom.place(what).unwrap_or_else(|| panic!("no {what:?} on {hex:?}"));
    let petal = petal * g.scale();
    g.tap_at(petal);
    if what != Choice::Aim {
        // the first touch only shows what it would be
        assert_eq!(g.get::<Control>().bloom.as_ref().and_then(|b| b.choice()), Some(what));
        g.tap_at(petal);
    }
}

/// Whoever is sent comes now, and none of them dies of what the towers do. The fight goes on after them.
pub fn send(g: &mut Game, who: &[(Enemy, u32)]) {
    let group =
        |&(enemy, count): &(Enemy, u32)| Group { enemy, count, gap: 0.25, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader };
    send_wave(g, Wave(who.iter().map(group).collect()));
}

pub fn send_wave(g: &mut Game, wave: Wave) {
    let mut b = g.change::<Battle>();
    let sim = &mut b.sim;
    let now = sim.wave;
    sim.setup.waves.truncate(now);
    // somebody who never comes: so it isn't won
    let never = Group { enemy: Enemy::Crawler, count: 1, gap: 0.0, start: 1e9, entrance: 0, alpha: 1.0, breed: Breed::Leader };
    sim.setup.waves.extend([wave, Wave(vec![never])]);
    sim.setup.strength = 1e6;
    (sim.integrity, sim.most_integrity) = (1_000_000, 1_000_000);
    sim.phase = Phase::Before;
    sim.call_wave();
}

/// All who are there die, of this harm and perhaps in the cold.
pub fn kill_all(g: &mut Game, harm: Harm, cold: bool) {
    for c in &mut g.change::<Battle>().sim.creatures {
        if c.rising <= 0.0 {
            (c.health, c.last, c.brittle_time) = (0.0, harm, if cold { 1.0 } else { 0.0 });
        }
    }
}

/// The last wave is one in which nobody comes, and it is called.
pub fn win(g: &mut Game) {
    {
        let sim = &mut g.change::<Battle>().sim;
        sim.setup.waves = vec![Wave(vec![])];
        (sim.wave, sim.phase) = (0, Phase::Before);
        sim.call_wave();
    }
    g.until("the end", |g| g.place(Act::Again).is_some() && g.get::<Battle>().over > 0.0);
    g.frames(3);
}

/// The reactor has nothing left.
pub fn lose(g: &mut Game) {
    {
        let sim = &mut g.change::<Battle>().sim;
        if sim.phase == Phase::Before {
            sim.call_wave();
        }
        sim.integrity = 0;
    }
    g.until("the end", |g| g.place(Act::Again).is_some() && g.get::<Battle>().over > 0.0);
    g.frames(3);
}

/// Builds as many as there are kinds given, along the way from its middle outwards, for nothing.
pub fn build_along(g: &mut Game, kinds: &[Tower], level: u8, form: u8) {
    let mut b = g.change::<Battle>();
    let sim = &mut b.sim;
    let way = sim.field.way(sim.setup.map.entrances[0]);
    let mut spots: Vec<Hex> = vec![];
    let middle = way.len() / 2;
    let mut order: Vec<usize> = (0..way.len()).collect();
    order.sort_by_key(|i| i.abs_diff(middle));
    for i in order {
        for h in way[i].neighbours() {
            if !spots.contains(&h) && !way.contains(&h) && sim.room(h).is_ok() {
                spots.push(h);
            }
        }
    }
    for (kind, hex) in kinds.iter().zip(spots) {
        sim.ember = 100_000;
        let id = sim.build(*kind, hex).unwrap();
        (2..=level.min(kind.last())).for_each(|n| sim.better(id, choice(n, form)).unwrap());
    }
    assert_eq!(sim.towers.len(), kinds.len(), "there was no room for all of them");
}
