use bevy::prelude::*;
use game3_sim::kinds::Tower;

use super::field::*;
use super::game::*;
use crate::bloom::Control;
use crate::save::{Progress, Settings};
use crate::ui::{Act, Blocks, Notch, Screen, Setting};

fn settings(progress: &Progress) -> Game {
    let mut g = Game::with(progress);
    g.tap(Act::Go(Screen::Settings));
    g
}

#[test]
fn every_switch_goes_over_and_back() {
    let mut g = settings(&Progress::default());
    g.find(Act::Set(Setting::Shake, 0));
    assert!(!g.saved().settings.shake);
    g.find(Act::Go(Screen::Graphics));
    let all = [Setting::Glow, Setting::Shadows, Setting::Smooth, Setting::Fine];
    let now = |g: &Game| {
        let s = g.saved().settings;
        [s.glow, s.shadows, s.smooth, s.fine]
    };
    let was = now(&g);
    for what in all {
        g.find(Act::Set(what, 0));
    }
    assert_eq!(now(&g), was.map(|on| !on));
    for what in all {
        g.find(Act::Set(what, 0));
    }
    assert_eq!(now(&g), was);
}

#[test]
fn music_and_sounds_go_from_nothing_to_ten() {
    let mut g = settings(&Progress { settings: Settings { music: 9, sound: 1, ..Default::default() }, ..Default::default() });
    (0..3).for_each(|_| g.tap(Act::Set(Setting::Music, 1)));
    (0..3).for_each(|_| g.tap(Act::Set(Setting::Sound, -1)));
    assert_eq!((g.saved().settings.music, g.saved().settings.sound), (10, 0));
}

#[test]
fn a_new_look_has_to_prove_that_it_works() {
    let mut g = settings(&Progress { settings: Settings { proven: true, ..Default::default() }, ..Default::default() });
    assert!(!g.saved().settings.trying);
    g.find(Act::Go(Screen::Graphics));
    g.tap(Act::Set(Setting::Glow, 0));
    assert!(g.saved().settings.trying);
    g.seconds(4.5);
    assert!(!g.saved().settings.trying && g.saved().settings.proven);
}

#[test]
fn the_very_first_look_has_to_prove_itself_as_well() {
    let mut g = Game::new();
    assert!(g.saved().settings.trying);
    g.seconds(4.5);
    assert!(!g.saved().settings.trying && g.saved().settings.proven);
}

#[test]
fn a_look_that_made_the_game_fall_over_is_gone_at_the_next_start() {
    let bad = Settings { glow: true, shadows: true, smooth: true, fine: true, trying: true, proven: true, ..Default::default() };
    let g = Game::with(&Progress { settings: bad, ..Default::default() });
    let s = g.saved().settings;
    assert!(!s.glow && !s.shadows && !s.smooth && !s.fine && !s.trying);
}

#[test]
fn frames_are_counted_when_asked_for() {
    let mut g = settings(&Progress::default());
    assert!(!g.words().contains(" FPS\n") && !g.words().ends_with(" FPS"));
    g.find(Act::Go(Screen::Advanced));
    g.find(Act::Set(Setting::Fps, 0));
    g.seconds(1.1);
    assert!(g.words().contains("60 FPS"), "{}", g.words());
}

#[test]
fn a_large_screen_is_drawn_smaller_unless_it_should_be_fine() {
    set("GAME3_SIZE", "1280x2856");
    let mut g = Game::with(&Progress { settings: Settings { fine: false, ..Default::default() }, ..veteran(3) });
    let drawn = |g: &mut Game| {
        let world = g.app.world_mut();
        let camera = world.query_filtered::<&Camera, With<Camera3d>>().single(world).unwrap();
        (camera.physical_target_size().unwrap(), camera.logical_target_size().unwrap().round())
    };
    assert_eq!(drawn(&mut g), (UVec2::new(880, 1964), Vec2::new(1280.0, 2857.0)));
    // what is touched is still where it is seen
    at_level(&mut g, 2, &[Tower::Pulse]);
    let hex = beside_the_way(&g);
    let at = g.on_screen(hex);
    g.tap_at(at);
    assert_eq!(g.get::<Control>().bloom.as_ref().unwrap().hex, hex);
    g.change::<Progress>().settings.fine = true;
    g.frames(3);
    assert_eq!(drawn(&mut g), (UVec2::new(1280, 2856), Vec2::new(1280.0, 2856.0)));
}

#[test]
fn the_overlay_tells_how_long_the_game_works() {
    let mut g = settings(&Progress::default());
    assert!(!g.words().contains("game: works"));
    assert!(!g.words().contains("Debug overlay"), "only who looks for it finds it");
    g.find(Act::Go(Screen::Advanced));
    g.find(Act::Set(Setting::Debug, 0));
    g.seconds(1.5);
    let words = g.words();
    assert!(words.contains("game: works") && words.contains("meshes drawn"), "{words}");
    assert!(words.contains("engine: PostUpdate") && words.contains("all threads"), "{words}");
    // (nobody asks the graphics chip before the next start)
    assert!(words.contains("after a restart"), "{words}");
}

#[test]
fn the_overlay_has_to_prove_that_it_works() {
    let mut g = Game::with(&Progress { settings: Settings { debug: true, proven: true, ..Default::default() }, ..Default::default() });
    assert!(g.saved().settings.trying, "no driver is sure to like it");
    g.seconds(5.0);
    assert!(!g.saved().settings.trying && g.saved().settings.debug);
}

#[test]
fn the_comparison_tries_each_setting_and_puts_them_back() {
    let mine = Settings { debug: true, proven: true, glow: true, shadows: true, fine: true, ..Default::default() };
    let mut g = Game::with(&Progress { settings: mine, stars: vec![3; 6], ..Default::default() });
    at_level(&mut g, 5, &[Tower::Pulse]);
    g.find(Act::Pause);
    g.seconds(1.0);
    g.find(Act::Compare);
    g.seconds(1.5);
    assert!(g.words().contains("COMPARING 1 OF 9") && g.words().contains("Now: as it is"), "{}", g.words());
    g.seconds(10.5);
    assert!(
        !g.get::<Progress>().settings.smooth || !g.get::<Progress>().settings.glow,
        "the glow is the third at the latest, {}",
        g.words()
    );
    g.seconds(40.0);
    let words = g.words();
    assert!(words.contains("no shadows") && words.contains("as it is, again") && words.contains("Done"), "{words}");
    let s = g.get::<Progress>().settings.clone();
    assert!(s.glow && s.shadows && s.fine);
    // it stops when one goes on
    g.find(Act::Compare);
    g.seconds(12.0);
    g.find(Act::Pause);
    g.seconds(1.5);
    assert!(g.get::<Progress>().settings.glow && g.words().contains("game: works"), "{}", g.words());
}

#[test]
fn from_the_advanced_page_one_gets_back_to_the_fight() {
    let mut g = Game::with(&Progress { stars: vec![3; 6], ..Default::default() });
    at_level(&mut g, 2, &[Tower::Pulse]);
    g.find(Act::Pause);
    g.tap(Act::Go(Screen::Settings));
    g.find(Act::Go(Screen::Advanced));
    g.find(Act::Set(Setting::Debug, 0));
    assert!(g.saved().settings.debug);
    g.find(Act::Set(Setting::Debug, 0));
    assert!(!g.saved().settings.debug);
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Settings);
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Battle);
}

/// With a camera that looks through there, in the menu and in a fight.
fn holed(hole: &str) -> (Game, f32) {
    set("GAME3_HOLE", hole);
    let mut g = Game::with(&Progress { stars: vec![3; 6], ..Default::default() });
    g.tap(Act::Go(Screen::Settings));
    let back = g.place(Act::Go(Screen::Menu)).unwrap().y;
    at_level(&mut g, 2, &[Tower::Pulse]);
    g.frame();
    (g, back)
}

#[test]
fn nothing_hides_behind_a_wide_notch() {
    let (mut g, back) = holed("60 0 340 90 0");
    assert!(back - 20.0 > 90.0 && g.place(Act::Pause).unwrap().y - 20.0 > 90.0, "{back} {:?}", g.place(Act::Pause));
    assert_eq!(g.get::<Notch>().gap, None);
}

#[test]
fn beside_a_small_hole_there_are_two_boxes_on_each_side() {
    let (mut g, back) = holed("190 15 222 50 48");
    assert!(back - 20.0 > 50.0, "{back}");
    let pause = g.place(Act::Pause).unwrap();
    assert!(pause.y < 45.0 && pause.x > 300.0, "{pause}");
    let one = g.get::<UiScale>().0;
    let world = g.app.world_mut();
    let mut all = world.query_filtered::<(&ComputedNode, &UiGlobalTransform), With<Blocks>>();
    let hole = Rect::new(190.0, 15.0, 222.0, 50.0);
    let boxes: Vec<Rect> = all
        .iter(world)
        .map(|(n, at)| Rect::from_center_size(at.translation * n.inverse_scale_factor() * one, n.size() * n.inverse_scale_factor() * one))
        .filter(|b| b.max.y < 80.0)
        .collect();
    assert_eq!(boxes.len(), 3, "{boxes:?}");
    assert!(boxes.iter().all(|b| b.intersect(hole).is_empty() && b.min.x >= 8.0 && b.max.x < 412.0), "{boxes:?}");
    assert_eq!(boxes.iter().filter(|b| b.max.x < 190.0).count(), 2, "{boxes:?}");
    // a wide one and a narrow one on the left, and the wide one beside the pause button
    let mut wide: Vec<(f32, f32)> = boxes.iter().map(|b| (b.min.x, b.width())).collect();
    wide.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(wide[0].1 > wide[1].1 && wide[2].1 > 52.0 * one, "{wide:?}");
    // the corners of the screen are a bit rounder than Android says, and still take nothing off them
    let (most, least) = (48.0 * 1.15, 12.0 * one);
    for b in &boxes {
        let aside = b.min.x.min(412.0 - b.max.x) + least;
        let off = Vec2::new(most - aside, most - b.min.y - least).max(Vec2::ZERO);
        assert!(off.length() + least < most, "{b:?}");
    }
}
