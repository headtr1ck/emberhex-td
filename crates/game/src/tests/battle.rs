use bevy::window::AppLifecycle;
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, TOWERS, Tower};
use game3_sim::map::Cell;
use game3_sim::sim::{Breed, Group, Phase, Wave};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::bloom::{Choice, Control};
use crate::save::Progress;
use crate::ui::{Act, Screen};

#[test]
fn the_first_touch_shows_the_reach_and_the_second_builds() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Mortar]);
    let at = g.on_screen(Hex::new(4, 2));
    g.tap_at(at);
    let petal = |g: &Game, kind| g.get::<Control>().bloom.as_ref().unwrap().place(Choice::Build(kind)).unwrap() * g.scale();
    let (pulse, mortar) = (petal(&g, Tower::Pulse), petal(&g, Tower::Mortar));
    g.tap_at(pulse);
    assert!(g.words().contains("Touch it again to build"), "{}", g.words());
    g.tap_at(mortar);
    assert!(g.get::<Battle>().sim.towers.is_empty(), "another petal is looked at, not built");
    g.change::<Battle>().sim.ember = 500;
    g.tap_at(mortar);
    assert_eq!(g.get::<Battle>().sim.towers[0].kind, Tower::Mortar);
}

#[test]
fn a_tower_is_built_bettered_aimed_and_sold_with_a_finger() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Mortar]);
    let hex = Hex::new(4, 2);
    choose(&mut g, hex, Choice::Build(Tower::Pulse));
    assert_eq!(g.get::<Battle>().sim.towers.len(), 1);
    choose(&mut g, hex, Choice::Better(0));
    assert_eq!(g.get::<Battle>().sim.towers[0].level, 2);
    let was = g.get::<Battle>().sim.towers[0].aim;
    choose(&mut g, hex, Choice::Aim);
    assert_ne!(g.get::<Battle>().sim.towers[0].aim, was);
    g.change::<Control>().bloom = None;
    let ember = g.get::<Battle>().sim.ember;
    choose(&mut g, hex, Choice::Sell);
    assert!(g.get::<Battle>().sim.towers.is_empty());
    assert!(g.get::<Battle>().sim.ember > ember);
}

#[test]
fn a_tower_can_also_be_slid_to() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Mortar]);
    let hex = Hex::new(4, 2);
    let at = g.on_screen(hex);
    g.tap_at(at);
    let petal = g.get::<Control>().bloom.as_ref().unwrap().place(Choice::Build(Tower::Mortar)).unwrap() * g.scale();
    g.change::<Control>().bloom = None;
    g.change::<Battle>().sim.ember = 500;
    g.drag(at, petal);
    assert_eq!(g.get::<Battle>().sim.towers.iter().map(|t| t.kind).collect::<Vec<_>>(), [Tower::Mortar]);
}

#[test]
fn a_level_is_lost_by_doing_nothing_and_can_be_begun_again() {
    let mut g = Game::with(&veteran(1));
    at_level(&mut g, 0, &[Tower::Pulse]);
    assert_eq!(g.get::<Battle>().sim.phase, Phase::Before);
    g.tap(Act::Call);
    assert_eq!(g.get::<Battle>().sim.phase, Phase::Fighting);
    g.tap(Act::Speed);
    assert_eq!(g.get::<Battle>().speed, 2);
    g.seconds(2.0);
    assert!(!g.get::<Battle>().sim.creatures.is_empty());
    g.tap(Act::Pause);
    assert!(g.get::<Battle>().paused);
    let ticks = g.get::<Battle>().sim.ticks;
    g.seconds(0.5);
    assert_eq!(g.get::<Battle>().sim.ticks, ticks);
    g.tap(Act::Pause);
    // (nobody waits for the rest)
    g.change::<Battle>().sim.integrity = 1;
    g.change::<Battle>().speed = 3;
    g.until("the end", |g| g.place(Act::Again).is_some() && g.get::<Battle>().over > 0.0);
    g.seconds(1.0);
    assert_eq!(g.get::<Battle>().sim.phase, Phase::Lost);
    let number = g.get::<Battle>().number;
    g.tap(Act::Again);
    g.until("another try", |g| g.get::<Battle>().number > number);
    assert_eq!(g.get::<Battle>().sim.phase, Phase::Before);
}

#[test]
fn whoever_leaves_when_it_is_over_finds_no_pause() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 3, &[Tower::Pulse]);
    win(&mut g);
    g.app.world_mut().write_message(AppLifecycle::WillSuspend);
    g.frames(3);
    assert!(!g.get::<Battle>().paused);
    assert!(g.words().contains("HELD") && !g.words().contains("PAUSED"), "{}", g.words());
}

#[test]
fn a_victory_is_counted_and_saved() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 3, &[Tower::Pulse]);
    {
        let mut b = g.change::<Battle>();
        let last = b.sim.setup.waves.len() - 1;
        b.sim.setup.waves.drain(1..=last);
        b.sim.setup.each = vec![0.01];
        b.sim.ember = 5000;
        b.speed = 3;
    }
    let hex = beside_the_way(&g);
    choose(&mut g, hex, Choice::Build(Tower::Pulse));
    g.tap(Act::Call);
    g.until("the end", |g| g.place(Act::Again).is_some() && g.get::<Battle>().over > 0.0);
    g.seconds(1.0);
    assert_eq!(g.get::<Battle>().sim.phase, Phase::Won);
    let saved = g.saved();
    assert_eq!(saved.stars.len(), 4);
    assert!(saved.stars[3] >= 1 && saved.cinders > 10_000);
    g.tap(Act::Leave);
    assert_ne!(g.screen(), Screen::Battle);
}

#[test]
fn it_is_said_why_something_can_not_be_done() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 2, &[Tower::Pulse, Tower::Mortar]);
    let hex = Hex::new(4, 4);
    let open = |g: &mut Game| {
        g.change::<Control>().bloom = None;
        g.frames(1);
        let at = g.on_screen(hex);
        g.tap_at(at);
    };
    let refused = |g: &mut Game, what: Choice, why: &str| {
        let petal = g.get::<Control>().bloom.as_ref().unwrap().place(what).unwrap() * g.scale();
        g.tap_at(petal);
        g.tap_at(petal);
        assert!(g.words().contains(why), "{why}: {}", g.words());
        g.seconds(2.0);
        assert!(!g.words().contains(why), "it is said for a while only");
    };
    open(&mut g);
    g.change::<Battle>().sim.ember = 0;
    refused(&mut g, Choice::Build(Tower::Pulse), "Not enough ember");
    g.change::<Battle>().sim.ember = 5000;

    // someone else was faster
    open(&mut g);
    let id = g.change::<Battle>().sim.build(Tower::Pulse, hex).unwrap();
    refused(&mut g, Choice::Build(Tower::Mortar), "There is a tower already");
    g.change::<Battle>().sim.sell(id);
    g.frames(2);

    // all the others of its row are taken already
    let row: Vec<Hex> = (0..9).map(|col| Hex::new(col, 4)).filter(|h| *h != hex).collect();
    for h in &row {
        g.change::<Battle>().sim.ember = 5000;
        let _ = g.change::<Battle>().sim.build(Tower::Pulse, *h);
    }
    open(&mut g);
    refused(&mut g, Choice::Build(Tower::Pulse), "That would close the last way in");
    let ids: Vec<u32> = g.get::<Battle>().sim.towers.iter().map(|t| t.id).collect();
    ids.iter().for_each(|id| g.change::<Battle>().sim.sell(*id));

    // somebody comes by and stops there
    send(&mut g, &[(Enemy::Crawler, 1)]);
    g.until("somebody on the way", |g| {
        let sim = &g.get::<Battle>().sim;
        sim.creatures.iter().any(|c| sim.setup.map.cell(c.here) == Some(Cell::Ground))
    });
    let c = &mut g.change::<Battle>().sim.creatures[0];
    c.stun = 100.0;
    let here = c.here;
    g.change::<Control>().bloom = None;
    let at = g.on_screen(here);
    g.tap_at(at);
    refused(&mut g, Choice::Build(Tower::Pulse), "Something is standing there");
}

#[test]
fn nothing_opens_where_nothing_can_stand() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let entrance = g.get::<Battle>().sim.setup.map.entrances[0];
    let at = g.on_screen(entrance);
    g.tap_at(at);
    assert!(g.get::<Control>().bloom.is_none());
}

#[test]
fn the_flower_closes_when_it_is_left() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse, Tower::Mortar]);
    let at = g.on_screen(Hex::new(4, 2));
    // out onto nothing and let go
    g.drag(at, at + bevy::prelude::Vec2::new(0.0, 160.0));
    assert!(g.get::<Control>().bloom.is_none());
    // a second touch on the same hex closes it as well
    g.tap_at(at);
    assert!(g.get::<Control>().bloom.is_some());
    let hex_again = g.on_screen(Hex::new(4, 2));
    g.tap_at(hex_again);
    assert!(g.get::<Control>().bloom.is_none());
}

#[test]
fn a_flower_goes_with_the_tower_it_was_opened_on() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let hex = Hex::new(4, 2);
    choose(&mut g, hex, Choice::Build(Tower::Pulse));
    let at = g.on_screen(hex);
    g.tap_at(at);
    assert!(g.words().contains("Pulse"), "{}", g.words());
    let id = g.get::<Battle>().sim.towers[0].id;
    g.change::<Battle>().sim.sell(id);
    g.frames(2);
    assert!(g.get::<Control>().bloom.is_none());
}

#[test]
fn every_tower_tells_what_it_would_be() {
    let mut g = Game::with(&veteran(30));
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.change::<Battle>().sim.setup.perks.mastery = [5; 13];
    let hex = beside_the_way(&g);
    let look = |g: &mut Game, what: Choice| {
        let petal = g.get::<Control>().bloom.as_ref().unwrap().place(what).unwrap() * g.scale();
        g.tap_at(petal);
        g.words()
    };
    for kind in TOWERS {
        {
            let mut b = g.change::<Battle>();
            b.loadout = vec![kind];
            b.sim.ember = 100_000;
            let old = b.sim.towers.first().map_or(0, |t| t.id);
            b.sim.sell(old);
        }
        g.frames(2);
        let at = g.on_screen(hex);
        g.tap_at(at);
        let words = look(&mut g, Choice::Build(kind));
        assert!(words.contains(kind.spec().about), "{words}");
        look(&mut g, Choice::Build(kind));
        assert_eq!(g.get::<Battle>().sim.towers.len(), 1);
        g.tap_at(at);
        let words = look(&mut g, Choice::Better(0));
        assert!(words.contains("level 1 > 2"), "{words}");
        let id = g.get::<Battle>().sim.towers[0].id;
        (0..2).for_each(|_| g.change::<Battle>().sim.better(id, 0).unwrap());
        g.change::<Control>().bloom = None;
        g.frames(1);
        g.tap_at(at);
        for form in 0..3 {
            let words = look(&mut g, Choice::Better(form));
            assert!(words.contains(kind.spec().forms[form as usize].1), "{words}");
        }
        look(&mut g, Choice::Better(2));
        assert_eq!((g.get::<Battle>().sim.towers[0].level, g.get::<Battle>().sim.towers[0].form), (4, 2));
        g.tap_at(at);
        assert!(g.words().contains(kind.spec().forms[2].0), "{}", g.words());
        let words = look(&mut g, Choice::Sell);
        assert!(words.contains("Sell it for all it cost"), "{words}");
    }
}

#[test]
fn a_tower_that_has_fought_is_worth_less() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let hex = Hex::new(4, 2);
    choose(&mut g, hex, Choice::Build(Tower::Pulse));
    g.tap(Act::Call);
    let at = g.on_screen(hex);
    g.tap_at(at);
    let petal = g.get::<Control>().bloom.as_ref().unwrap().place(Choice::Sell).unwrap() * g.scale();
    g.tap_at(petal);
    assert!(g.words().contains("Sell it for 70%"), "{}", g.words());
}

#[test]
fn the_first_level_teaches_how_to_play() {
    let mut g = Game::new();
    at_level(&mut g, 0, &[Tower::Pulse]);
    let says = |g: &mut Game, what: &str| assert!(g.words().contains(what), "{what}: {}", g.words());
    says(&mut g, "Touch a raised hex to build");
    let hex = Hex::new(4, 2);
    let at = g.on_screen(hex);
    g.tap_at(at);
    says(&mut g, "Touch a tower to see how far it reaches");
    g.change::<Control>().bloom = None;
    choose(&mut g, hex, Choice::Build(Tower::Pulse));
    says(&mut g, "then press START");
    g.tap(Act::Call);
    g.change::<Battle>().sim.ember = 500;
    g.frames(2);
    says(&mut g, "Touch a tower to make it better");
    let at = g.on_screen(hex);
    g.tap_at(at);
    let petal = g.get::<Control>().bloom.as_ref().unwrap().place(Choice::Better(0)).unwrap() * g.scale();
    g.tap_at(petal);
    says(&mut g, "Touch it again to make it better");
    g.tap_at(petal);
    assert_eq!(g.get::<Progress>().taught, 2);
    assert!(!g.words().contains("Touch a"), "{}", g.words());
}

#[test]
fn who_comes_next_is_seen_above_the_field() {
    let mut g = Game::with(&veteran(10));
    at_level(&mut g, 5, &[Tower::Pulse]);
    let group = |enemy, count, alpha| Group { enemy, count, gap: 0.1, start: 0.0, entrance: 0, alpha, breed: Breed::Leader };
    let next = Wave(vec![group(Enemy::Crawler, 7, 1.0), group(Enemy::Spore, 5, 1.0), group(Enemy::Shellback, 1, 3.0)]);
    g.change::<Battle>().sim.setup.waves[1] = next.clone();
    g.tap(Act::Call);
    let words = g.words();
    assert!(["7", "5", "ALPHA", "air"].iter().all(|w| words.lines().any(|l| l == *w)), "{words}");
    send_wave(&mut g, next);
    g.seconds(0.3);
    for says in ["ALPHA\nSHELLBACK", "Large and tough."] {
        assert!(g.words().contains(says), "{}", g.words());
    }
    g.seconds(4.0);
    assert!(!g.words().contains("ALPHA\nSHELLBACK"), "it is said for a while only: {}", g.words());
}

#[test]
fn the_next_wave_can_be_called_when_the_last_has_come() {
    let mut g = Game::with(&veteran(10));
    at_level(&mut g, 0, &[Tower::Pulse]);
    assert!(g.words().contains("START"), "{}", g.words());
    g.tap(Act::Call);
    assert!(g.words().contains("THEY ARE COMING"), "{}", g.words());
    g.tap(Act::Call);
    assert_eq!(g.get::<Battle>().sim.wave, 1, "not yet");
    g.change::<Battle>().speed = 3;
    g.until("the pause", |g| g.words().contains("NEXT WAVE IN"));
    g.tap(Act::Call);
    assert_eq!(g.get::<Battle>().sim.wave, 2);
    let last = g.get::<Battle>().sim.setup.waves.len();
    g.change::<Battle>().sim.wave = last;
    g.frames(2);
    assert!(g.words().contains("LAST WAVE"), "{}", g.words());
}

#[test]
fn the_mouse_does_as_well_as_a_finger() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    let at = g.on_screen(Hex::new(4, 2));
    g.click_at(at);
    let petal = g.get::<Control>().bloom.as_ref().unwrap().place(Choice::Build(Tower::Pulse)).unwrap() * g.scale();
    g.click_at(petal);
    g.click_at(petal);
    assert_eq!(g.get::<Battle>().sim.towers.len(), 1);
    let speed = g.place(Act::Speed).unwrap();
    g.click_at(speed);
    assert_eq!(g.get::<Battle>().speed, 2);
}
