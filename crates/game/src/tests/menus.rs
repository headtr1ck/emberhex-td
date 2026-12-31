use super::game::*;
use crate::ui::{Act, Screen};

#[test]
fn it_starts_with_the_menu() {
    let mut g = Game::new();
    g.frames(5);
    assert!(g.words().contains("BEGIN"), "{}", g.words());
    g.tap(Act::Go(Screen::Settings));
    assert_eq!(g.screen(), Screen::Settings);
}
