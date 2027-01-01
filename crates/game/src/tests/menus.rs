use bevy::prelude::*;
use game3_sim::kinds::Tower;

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::ui::{Act, Screen, Setting};
use crate::workshop::Bench;

#[test]
fn it_starts_with_the_menu() {
    let mut g = Game::new();
    g.frames(5);
    assert!(g.words().contains("BEGIN"), "{}", g.words());
    g.tap(Act::Go(Screen::Settings));
    assert_eq!(g.screen(), Screen::Settings);
}

#[test]
fn from_the_menu_into_a_level_and_back() {
    let mut g = Game::with(&veteran(5));
    g.tap(Act::Go(Screen::Levels));
    assert_eq!(g.screen(), Screen::Levels);
    g.tap(Act::Level(2));
    assert_eq!(g.screen(), Screen::Briefing);
    assert!(g.words().contains("Open Ground"), "{}", g.words());
    assert!(g.words().contains("towers"), "the third star says what it asks for: {}", g.words());
    g.tap(Act::Start);
    g.until("the field", |g| g.screen() == Screen::Battle && g.get::<Battle>().demo.is_none());
    g.tap(Act::Pause);
    g.tap(Act::Leave);
    assert_ne!(g.screen(), Screen::Battle);
}

#[test]
fn a_level_that_is_not_open_stays_closed() {
    let mut g = Game::with(&veteran(2));
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Level(6));
    assert_eq!(g.screen(), Screen::Levels);
}

#[test]
fn the_workshop_takes_cores_and_gives_them_back() {
    let mut progress = veteran(12);
    progress.cores.found[0] = 1;
    let mut g = Game::with(&progress);
    g.tap(Act::Go(Screen::Workshop));
    g.tap(Act::Bench(Bench::Research));
    g.tap(Act::Buy(0));
    assert_eq!(g.saved().perks.ranks[0], 1);
    g.tap(Act::Refund);
    assert_eq!(g.saved().perks.ranks[0], 0);
}

#[test]
fn settings_are_kept() {
    let mut g = Game::new();
    g.tap(Act::Go(Screen::Settings));
    let was = g.saved().settings.glow;
    g.find(Act::Go(Screen::Graphics));
    g.tap(Act::Set(Setting::Glow, 0));
    assert_ne!(g.saved().settings.glow, was);
}

#[test]
fn the_back_key_leads_out_of_everywhere() {
    let mut g = Game::with(&veteran(5));
    for screen in [Screen::Levels, Screen::Settings, Screen::Workshop, Screen::Archive] {
        g.tap(Act::Go(screen));
        g.key(KeyCode::Escape);
        assert_eq!(g.screen(), Screen::Menu, "{screen:?}");
    }
    g.tap(Act::Go(Screen::Archive));
    g.tap(Act::Replay(0));
    g.key(KeyCode::BrowserBack);
    assert_eq!(g.screen(), Screen::Archive, "out of a talk");
    g.tap(Act::Go(Screen::Menu));
    g.tap(Act::Go(Screen::Workshop));
    g.tap(Act::Choose(0));
    g.tap(Act::ShowTower(Tower::Pulse));
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Workshop, "a sheet is closed first");
    assert!(g.place(Act::Close).is_none());
    g.key(KeyCode::Escape);
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Level(1));
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Levels, "out of a briefing");
    assert_eq!(g.ended, None);
    g.key(KeyCode::Escape);
    g.key(KeyCode::Escape);
    assert_eq!(g.ended, Some(AppExit::Success));
}

#[test]
fn the_back_key_pauses_a_fight_and_leaves_it_when_it_is_over() {
    let mut g = Game::with(&veteran(5));
    at_level(&mut g, 1, &[Tower::Pulse]);
    g.key(KeyCode::Escape);
    assert!(g.get::<Battle>().paused);
    g.key(KeyCode::Escape);
    assert!(!g.get::<Battle>().paused);
    lose(&mut g);
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Levels);
}

#[test]
fn the_back_key_waits_until_all_is_loaded() {
    let mut g = Game::loading(&veteran(5));
    g.key(KeyCode::Escape);
    assert_eq!((g.screen(), g.ended.clone()), (Screen::Loading, None));
    g.until("the menu", |g| g.screen() == Screen::Menu);
}

#[test]
fn it_goes_on_where_it_was_left() {
    let mut g = Game::with(&veteran(4));
    assert!(g.words().contains("CONTINUE") && g.words().contains("Level 5: Wings"), "{}", g.words());
    g.tap(Act::Continue);
    assert_eq!(g.screen(), Screen::Briefing);
    assert!(g.words().contains("LEVEL 5"), "{}", g.words());
}

#[test]
fn behind_the_menu_one_fight_follows_the_other() {
    let mut g = Game::new();
    let (number, level) = (g.get::<Battle>().number, g.get::<Battle>().level);
    g.seconds(2.0);
    assert!(!g.get::<Battle>().sim.creatures.is_empty());
    g.change::<Battle>().sim.phase = game3_sim::sim::Phase::Won;
    g.until("another fight", |g| g.get::<Battle>().number > number);
    assert_ne!(g.get::<Battle>().level, level);
    assert_eq!(g.screen(), Screen::Menu);
}

#[test]
fn a_window_without_any_size_is_no_trouble() {
    let mut g = Game::new();
    g.size(0.0, 0.0);
    g.frames(3);
    g.size(824.0, 1830.0);
    g.frames(3);
    assert_eq!(g.scale(), 2.0);
    g.tap(Act::Go(Screen::Settings));
    assert_eq!(g.screen(), Screen::Settings);
}

#[test]
fn all_signs_are_there_before_the_menu() {
    let folder = format!("{}/../../assets/ui", env!("CARGO_MANIFEST_DIR"));
    let others = ["effects", "fire", "ground", "ground_relief", "sky"];
    let mut there: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".png").map(String::from))
        .filter(|name| !others.contains(&name.as_str()))
        .collect();
    there.sort();
    assert_eq!(there, crate::models::SIGNS, "a new one belongs into the list, or it appears late");
}
