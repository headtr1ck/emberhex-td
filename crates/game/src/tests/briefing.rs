use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, PER_SECTOR, SECTORS};
use game3_sim::strengths::{ADVISED, FEW};

use super::game::*;
use crate::battle::Battle;
use crate::menus::LOADOUT;
use crate::save::Progress;
use crate::ui::{Act, Screen};

fn briefing(progress: &Progress, level: usize) -> Game {
    let mut g = Game::with(progress);
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Sector(level / PER_SECTOR));
    g.tap(Act::Level(level));
    assert_eq!(g.screen(), Screen::Briefing);
    g
}

fn loadout(g: &Game) -> Vec<Tower> {
    g.get::<Progress>().loadout.clone()
}

#[test]
fn six_towers_are_picked_and_a_seventh_is_not() {
    let mut g = briefing(&veteran(30), 30);
    let six = loadout(&g);
    assert_eq!(six.len(), LOADOUT);
    let other = g.get::<Progress>().towers().into_iter().find(|t| !six.contains(t)).unwrap();
    g.find(Act::Pick(other));
    assert_eq!(loadout(&g), six);
    g.find(Act::Pick(six[0]));
    assert_eq!(loadout(&g), six[1..]);
    assert!(g.words().contains("YOUR TOWERS  5/6"), "{}", g.words());
    g.find(Act::Pick(other));
    assert!(loadout(&g).contains(&other));
    g.find(Act::Advised);
    let advised: Vec<_> = ADVISED[30].iter().filter_map(|id| Tower::from_id(id)).collect();
    assert_eq!(loadout(&g).len(), LOADOUT);
    assert!(advised.iter().all(|t| loadout(&g).contains(t)), "{:?} {advised:?}", loadout(&g));
}

#[test]
fn nobody_starts_without_a_tower() {
    let mut g = briefing(&veteran(1), 0);
    for t in loadout(&g) {
        g.find(Act::Pick(t));
    }
    assert!(loadout(&g).is_empty());
    g.tap(Act::Start);
    g.tap(Act::Endless);
    assert_eq!(g.screen(), Screen::Briefing);
}

#[test]
fn what_the_stars_ask_for_is_written_there() {
    let mut progress = veteran(12);
    progress.stars[4] = 1;
    let mut g = briefing(&progress, 4);
    let words = g.words();
    for says in ["Survive", "Lose nothing", &format!("With {} towers at most", FEW[4])] {
        assert!(words.contains(says), "{words}");
    }
    assert!(words.contains("Open ground: your towers are walls"), "{words}");
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Level(0));
    assert!(g.words().contains("Canyon: they keep to the path"), "{}", g.words());
}

#[test]
fn who_is_coming_can_be_read_about() {
    let mut g = briefing(&veteran(10), 9);
    let boss = LEVELS[9].enemies().into_iter().find(|e| e.spec().boss).unwrap();
    g.find(Act::ShowEnemy(boss));
    assert!(g.words().contains(boss.spec().about), "{}", g.words());
    g.press("CLOSE");
    assert!(!g.words().contains(boss.spec().about));
}

#[test]
fn an_endless_mission_is_for_places_that_were_held() {
    let mut g = briefing(&veteran(3), 3);
    assert!(g.place(Act::Endless).is_none());
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Level(1));
    assert!(g.words().contains("How long can you hold?"), "{}", g.words());
    g.tap(Act::Endless);
    g.until("the field", |g| g.get::<Battle>().record == Some(0));
    assert_eq!((g.screen(), g.get::<Battle>().level), (Screen::Battle, 1));
}

#[test]
fn the_best_so_far_is_written_on_the_button() {
    let mut progress = veteran(3);
    progress.hold(2, 31);
    let mut g = briefing(&progress, 2);
    assert!(g.words().contains("Best: 31 waves"), "{}", g.words());
}

#[test]
fn every_sector_can_be_looked_at() {
    let mut g = Game::with(&veteran(25));
    g.tap(Act::Go(Screen::Levels));
    assert!(g.words().contains(SECTORS[2].0), "it opens where the next level is: {}", g.words());
    for (n, (name, about)) in SECTORS.iter().enumerate() {
        g.tap(Act::Sector(n));
        let words = g.words();
        assert!(words.contains(name), "{words}");
        assert_eq!(words.contains(about), n < 3, "{words}");
        assert_eq!(words.contains(&format!("Opens when level {} is won", n * PER_SECTOR)), n >= 3, "{words}");
    }
}

#[test]
fn every_level_has_a_briefing() {
    let mut g = Game::with(&veteran(LEVELS.len()));
    g.tap(Act::Go(Screen::Levels));
    for n in (0..LEVELS.len()).step_by(7) {
        g.tap(Act::Sector(n / PER_SECTOR));
        g.tap(Act::Level(n));
        assert!(g.words().contains(LEVELS[n].briefing), "{}", g.words());
        g.tap(Act::Go(Screen::Levels));
    }
}
