use bevy::prelude::*;
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, PER_SECTOR, reward};
use game3_sim::powers::{POWERS, Power};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::menus::Nav;
use crate::sound::Sounds;
use crate::story;
use crate::ui::{Act, Screen, Setting};

/// The words on the sheet after a level was won for the first time.
fn after_winning(level: usize) -> (Game, String) {
    let mut g = Game::with(&veteran(level));
    at_level(&mut g, level, &[Tower::Pulse]);
    win(&mut g);
    let words = g.words();
    (g, words)
}

#[test]
fn the_end_says_what_the_other_stars_ask_for() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 3, &[Tower::Pulse]);
    win(&mut g);
    assert!(g.words().contains("HELD") && g.words().contains("nothing lost, and with only 0 towers"), "{}", g.words());
    assert_eq!(g.saved().stars(3), 3);

    at_level(&mut g, 3, &[Tower::Pulse]);
    let few = g.get::<Battle>().sim.setup.few;
    g.change::<Battle>().sim.stood = few + 1;
    win(&mut g);
    assert!(g.words().contains(&format!("asks for no more than {few}")), "{}", g.words());

    at_level(&mut g, 3, &[Tower::Pulse]);
    g.change::<Battle>().sim.integrity -= 1;
    win(&mut g);
    assert!(g.words().contains("ask for a reactor that loses nothing"), "{}", g.words());
    assert_eq!(g.saved().stars(3), 3, "the best stays");
}

#[test]
fn the_earned_stars_fall_into_their_places() {
    let (mut g, _) = after_winning(3);
    let turned = |g: &mut Game| {
        let world = g.app.world_mut();
        world.query::<(&ImageNode, &UiTransform)>().iter(world).filter(|(_, t)| t.scale == Vec2::ZERO).count()
    };
    assert!(turned(&mut g) > 0, "some are still to come");
    g.seconds(2.5);
    assert_eq!(turned(&mut g), 0);
}

#[test]
fn a_new_power_is_shown_when_it_is_won() {
    let level = Power::Lance.spec().after - 1;
    let (_, words) = after_winning(level);
    assert!(words.contains("New power") && words.contains(Power::Lance.spec().about), "{words}");
}

#[test]
fn a_new_tower_is_shown_when_it_is_won() {
    let level = (0..LEVELS.len()).find(|l| reward(*l).is_some() && !POWERS.iter().any(|p| p.spec().after == l + 1)).unwrap();
    let (_, words) = after_winning(level);
    assert!(words.contains("New tower") && words.contains(reward(level).unwrap().spec().about), "{words}");
    assert!(!words.contains("New power"), "{words}");
}

#[test]
fn after_a_victory_the_next_level_waits() {
    let (mut g, words) = after_winning(PER_SECTOR - 1);
    assert!(words.contains("The next sector is open."), "{words}");
    g.tap(Act::Next);
    assert_eq!((g.get::<Nav>().level, g.get::<Nav>().sector), (PER_SECTOR, 1));
    assert_eq!(g.screen(), Screen::Briefing);
    g.until("a fight behind it", |g| g.get::<Battle>().demo.is_some());
}

#[test]
fn before_a_level_with_a_talk_the_talk_comes_first() {
    let level = (1..LEVELS.len()).find(|l| story::before(*l).is_some()).unwrap();
    let mut progress = veteran(level - 1);
    progress.heard.clear();
    let mut g = Game::with(&progress);
    at_level(&mut g, level - 1, &[Tower::Pulse]);
    win(&mut g);
    g.tap(Act::Next);
    assert_eq!(g.screen(), Screen::Story);
    g.tap(Act::Skip);
    assert_eq!(g.screen(), Screen::Briefing);
}

#[test]
fn after_the_last_level_it_is_quiet() {
    let (mut g, words) = after_winning(LEVELS.len() - 1);
    assert!(words.contains("IT IS QUIET") && words.contains("AND THEN?"), "{words}");
    g.tap(Act::Next);
    assert_eq!(g.screen(), Screen::Story);
    assert!(g.words().contains("AFTERWARDS"), "{}", g.words());
    g.tap(Act::Skip);
    assert_eq!(g.screen(), Screen::Menu);
}

#[test]
fn who_loses_is_told_how_far_they_got() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 1, &[Tower::Pulse]);
    lose(&mut g);
    assert!(g.words().contains("REACTOR LOST") && g.words().contains("They broke through in wave 1 of"), "{}", g.words());
    assert!(g.place(Act::Next).is_none());
    g.tap(Act::Leave);
    assert_eq!(g.screen(), Screen::Levels);
}

#[test]
fn an_endless_mission_keeps_its_record() {
    let mut progress = veteran(3);
    progress.hold(1, 4);
    let mut g = Game::with(&progress);
    enter(&mut g, 1, &[Tower::Pulse], true);
    assert!(!g.words().contains(" of "), "no star asks for few towers here: {}", g.words());
    g.tap(Act::Call);
    g.change::<Battle>().sim.wave = 7;
    g.frames(2);
    assert_eq!(g.saved().held(1), 6, "it is written down at once");
    lose(&mut g);
    assert!(g.words().contains("NEW RECORD") && g.words().contains("6 waves"), "{}", g.words());

    g.tap(Act::Again);
    g.until("another try", |g| g.get::<Battle>().record == Some(6));
    g.until("the buttons", |g| g.place(Act::Call).is_some());
    lose(&mut g);
    assert!(g.words().contains("OVERRUN") && g.words().contains("Your best here is 6 waves"), "{}", g.words());
    assert_eq!(g.saved().stars.len(), 3);
}

#[test]
fn from_the_pause_one_can_go_on_start_over_or_leave() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 2, &[Tower::Pulse]);
    g.tap(Act::Pause);
    assert!(g.words().contains("PAUSED") && g.words().contains("Level 3: Open Ground"), "{}", g.words());
    g.press("RESUME");
    assert!(!g.get::<Battle>().paused && !g.words().contains("PAUSED"));
    g.tap(Act::Pause);
    g.press("SETTINGS");
    assert_eq!(g.screen(), Screen::Settings);
    g.find(Act::Set(Setting::Shake, 0));
    assert!(g.get::<Battle>().paused, "the fight waits");
    g.key(KeyCode::Escape);
    assert!(g.screen() == Screen::Battle && g.words().contains("PAUSED"), "{}", g.words());
    assert!(g.get::<Battle>().paused && !g.saved().settings.shake);
    let number = g.get::<Battle>().number;
    g.tap(Act::Again);
    g.until("another try", |g| g.get::<Battle>().number > number);
    g.frames(2);
    assert!(!g.words().contains("PAUSED"), "{}", g.words());
    g.tap(Act::Pause);
    g.tap(Act::Leave);
    assert_eq!((g.screen(), g.get::<Nav>().sector), (Screen::Levels, 0));
}

#[test]
fn the_last_boss_is_seen_dying_before_it_is_over() {
    use game3_sim::kinds::{Enemy, Harm};
    let mut g = Game::with(&veteran(10));
    at_level(&mut g, 9, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Burrower, 1)]);
    g.frames(5);
    assert!(g.words().contains("BURROWER"), "it is announced: {}", g.words());
    assert_eq!(g.get::<Sounds>().music, "boss_music");
    g.change::<Battle>().sim.setup.waves.truncate(1);
    kill_all(&mut g, Harm::Shot, false);
    g.frames(4);
    assert!(g.get::<Battle>().over < 0.0);
    g.until("the end", |g| g.words().contains("HELD"));
}
