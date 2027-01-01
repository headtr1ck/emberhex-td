use game3_sim::levels::LEVELS;

use super::game::*;
use crate::save::Progress;
use crate::story::{self, NOTES, Voice};
use crate::ui::{Act, Screen};

#[test]
fn the_first_talk_comes_before_the_first_level() {
    let mut g = Game::new();
    g.tap(Act::Continue);
    assert_eq!(g.screen(), Screen::Story);
    let first = story::before(0).unwrap();
    let lines = NOTES[first].lines;
    assert!(g.words().contains("BEFORE LEVEL 1"), "{}", g.words());
    assert!(!g.words().contains(lines[0].1), "it isn't all typed at once");
    g.until("the end of it", |g| !g.get::<Voice>().speaks());
    g.frame();
    assert!(g.words().contains(lines[0].1), "{}", g.words());
    for (_, text) in &lines[1..] {
        g.tap(Act::Hear);
        g.until("the end of it", |g| !g.get::<Voice>().speaks());
        g.frame();
        assert!(g.words().contains(text), "{}", g.words());
    }
    assert!(g.place(Act::Skip).is_none(), "there is nothing left to skip");
    g.tap(Act::Hear);
    assert_eq!(g.screen(), Screen::Briefing);
    assert!(g.saved().heard.contains(&first));
    g.tap(Act::Go(Screen::Levels));
    g.tap(Act::Level(0));
    assert_eq!(g.screen(), Screen::Briefing, "nobody has to hear it twice");
}

#[test]
fn a_talk_can_be_skipped() {
    let mut g = Game::new();
    g.tap(Act::Continue);
    g.tap(Act::Skip);
    assert_eq!(g.screen(), Screen::Briefing);
}

#[test]
fn talks_are_known_once_their_time_has_come() {
    let known = |p: &Progress| (0..NOTES.len()).filter(|n| story::known(*n, p)).count();
    assert_eq!(known(&Progress::default()), 0);
    let mut one = Progress::default();
    one.heard.insert(story::before(4).unwrap_or(0));
    assert_eq!(known(&one), 1);
    let all = veteran(LEVELS.len());
    assert_eq!(known(&all), NOTES.len());
    // the last one asks for every star there is
    let mut few = all.clone();
    few.stars[0] = 2;
    assert!(known(&few) < NOTES.len());
}
