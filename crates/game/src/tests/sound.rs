use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource};
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::{setup, setup_endless};
use game3_sim::perks::Perks;
use game3_sim::sim::{Breed, Group, Wave};

use super::field::*;
use super::game::*;
use crate::battle::Battle;
use crate::save::{Progress, Settings};
use crate::sound::{Music, Sounds, tuned};
use crate::ui::{Act, Screen};
use crate::view::call;

fn playing(g: &mut Game) -> usize {
    let world = g.app.world_mut();
    world.query::<&AudioPlayer<AudioSource>>().iter(world).count()
}

#[test]
fn each_place_has_its_music() {
    let mut g = Game::with(&veteran(60));
    assert_eq!(g.get::<Sounds>().music, "menu");
    for (level, piece) in [(0, "field"), (10, "deep"), (50, "cold")] {
        at_level(&mut g, level, &[Tower::Pulse]);
        assert_eq!(g.get::<Sounds>().music, piece);
        g.seconds(1.5);
        assert_eq!(playing(&mut g), 1, "the last piece has faded away");
    }
}

/// The pieces that are there, and how much of each is heard.
fn pieces(g: &mut Game) -> Vec<(&'static str, f32)> {
    let world = g.app.world_mut();
    let mut all: Vec<_> = world.query::<&Music>().iter(world).map(|m| (m.name, m.now)).collect();
    all.sort_by_key(|m| m.0);
    all
}

#[test]
fn the_music_of_a_place_waits_for_the_boss_to_go() {
    let mut g = Game::with(&veteran(60));
    at_level(&mut g, 10, &[Tower::Pulse]);
    g.seconds(2.0);
    assert_eq!(pieces(&mut g), [("deep", 1.0)]);
    let world = g.app.world_mut();
    let place = world.query_filtered::<Entity, With<Music>>().single(world).unwrap();
    send(&mut g, &[(Enemy::Burrower, 1)]);
    g.seconds(2.0);
    assert_eq!(pieces(&mut g), [("boss_music", 1.0), ("deep", 0.0)]);
    // it doesn't stop at once: the next one may be close behind
    g.change::<Battle>().sim.creatures.clear();
    g.seconds(2.0);
    assert_eq!(g.get::<Sounds>().music, "boss_music");
    g.seconds(6.0);
    assert_eq!(pieces(&mut g), [("deep", 1.0)]);
    assert!(g.app.world().get_entity(place).is_ok(), "it is the same one, and goes on where it was");
    // and whoever leaves during a boss leaves both behind
    send(&mut g, &[(Enemy::Burrower, 1)]);
    g.seconds(2.0);
    g.tap(Act::Pause);
    g.tap(Act::Leave);
    g.seconds(2.0);
    assert_eq!(pieces(&mut g), [("menu", 1.0)]);
}

#[test]
fn what_has_notes_is_in_tune_with_the_music() {
    assert_eq!((tuned("field"), tuned("")), (1.0, 1.0));
    // from A down to G sharp, and up to C
    assert!((440.0 * tuned("deep") - 415.3).abs() < 0.1);
    assert!((440.0 * tuned("cold") - 523.25).abs() < 0.1);
}

#[test]
fn without_sounds_only_the_music_plays() {
    let quiet = Settings { sound: 0, ..Default::default() };
    let mut g = Game::with(&Progress { settings: quiet, ..Default::default() });
    g.until("the music", |g| playing(g) == 1);
    g.tap(Act::Go(Screen::Settings));
    assert_eq!((g.screen(), playing(&mut g)), (Screen::Settings, 1));
}

#[test]
fn too_many_sounds_at_once_are_left_out() {
    let mut g = Game::new();
    g.until("the music", |g| playing(g) == 1);
    let all = [
        "tap",
        "open",
        "refuse",
        "build",
        "upgrade",
        "sell",
        "gather",
        "star",
        "pulse",
        "mortar",
        "burst",
        "burst_big",
        "flak",
        "rail",
        "tesla",
        "rocket",
        "glob",
        "freeze",
        "lay",
        "drone",
        "beam",
        "flame",
        "die",
        "die_big",
        "boss",
        "no such sound",
    ];
    all.into_iter().for_each(|name| g.change::<Sounds>().play(name));
    g.frames(1);
    let now = playing(&mut g) - 1;
    assert!((15..=20).contains(&now), "{now}");
}

#[test]
fn the_fight_waits_and_all_is_still_while_another_app_is_in_front() {
    // a device that takes every sound and plays none
    let config = std::env::temp_dir().join(format!("emberhex-asound-{}.conf", std::process::id()));
    std::fs::write(&config, "pcm.!default { type null }\nctl.!default { type null }\n").unwrap();
    set("ALSA_CONFIG_PATH", &config);
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    g.seconds(0.5);
    let sinks = |g: &mut Game| {
        let world = g.app.world_mut();
        world.query::<&AudioSink>().iter(world).map(|s| s.is_paused()).collect::<Vec<_>>()
    };
    assert!(!sinks(&mut g).is_empty(), "nothing plays");
    g.app.world_mut().write_message(AppLifecycle::WillSuspend);
    g.frames(1);
    assert!(g.get::<Battle>().paused);
    assert!(sinks(&mut g).iter().all(|paused| *paused));
    for now in [AppLifecycle::Idle, AppLifecycle::Running] {
        g.app.world_mut().write_message(now);
    }
    g.frames(1);
    assert!(sinks(&mut g).iter().all(|paused| !*paused));
    assert!(g.get::<Battle>().paused, "whoever comes back finds it as they left it");
    let _ = std::fs::remove_file(config);
}

#[test]
fn the_horn_is_kept_for_the_first_wave_and_the_last() {
    for level in [0, 5, 10, 60] {
        let waves = setup(level, Perks::default()).waves;
        let last = waves.len() - 1;
        assert_eq!((call(&waves, 0, false), call(&waves, last, false)), (Some("horn"), Some("horn")), "level {level}");
        for (n, wave) in waves.iter().enumerate().take(last).skip(1) {
            let led = wave.0.iter().any(|g| g.enemy.spec().boss || g.alpha > 1.0);
            assert_eq!(call(&waves, n, false), (!led).then_some("wave"), "wave {n} of level {level}");
        }
    }
    let waves = setup_endless(0, Perks::default()).waves;
    assert_ne!(call(&waves, waves.len() - 1, true), Some("horn"), "that is not the end");
    assert_eq!(call(&waves, waves.len(), true), None);
    // never two at once: who comes at the very start is heard himself
    let boss =
        |start| [Wave(vec![Group { enemy: Enemy::Burrower, count: 1, gap: 1.0, start, entrance: 0, alpha: 1.0, breed: Breed::Leader }])];
    assert_eq!((call(&boss(0.0), 0, false), call(&boss(6.0), 0, false)), (None, Some("horn")));
}
