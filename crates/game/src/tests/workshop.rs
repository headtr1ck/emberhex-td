use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::perks::{MASTERY, MASTERY_PRICE, RANKS, RESEARCH};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use super::game::*;
use crate::save::Progress;
use crate::ui::{Act, Screen};
use crate::workshop::Bench;

fn at_bench(progress: &Progress, bench: Bench) -> Game {
    let mut g = Game::with(progress);
    g.tap(Act::Go(Screen::Workshop));
    g.tap(Act::Bench(bench));
    g
}

#[test]
fn research_gets_dearer_and_can_be_taken_back() {
    let mut g = at_bench(&veteran(4), Bench::Research);
    // twelve stars: one, two, three and four of them, and then five are too many
    (0..5).for_each(|_| g.tap(Act::Buy(1)));
    assert_eq!(g.saved().perks.ranks[1], 4);
    assert!(g.words().contains("TAKE BACK 10 STARS"), "{}", g.words());
    g.find(Act::Buy(RESEARCH.len() - 1));
    assert_eq!(g.saved().perks.ranks[RESEARCH.len() - 1], 1);
    g.tap(Act::Refund);
    assert_eq!(g.saved().perks.spent(), 0);
    assert_eq!(g.saved().free_stars(), 12);
}

#[test]
fn research_has_an_end() {
    let mut progress = veteran(10);
    progress.perks.ranks[0] = RANKS;
    let mut g = at_bench(&progress, Bench::Research);
    assert!(g.words().contains(&format!("{RANKS}/{RANKS}")), "{}", g.words());
    g.tap(Act::Buy(0));
    assert_eq!(g.get::<Progress>().perks.ranks[0], RANKS);
}

#[test]
fn a_tower_is_mastered_until_it_is_as_good_as_it_gets() {
    let mut g = at_bench(&Progress { cinders: MASTERY_PRICE.iter().sum::<u32>() + 7, ..veteran(3) }, Bench::Towers);
    g.tap(Act::ShowTower(Tower::Pulse));
    assert!(g.words().contains("Mastery 3"), "the third form is locked: {}", g.words());
    for rank in 1..=MASTERY {
        g.tap(Act::Master(Tower::Pulse));
        assert_eq!(g.saved().perks.mastered(Tower::Pulse), rank);
    }
    assert_eq!(g.saved().cinders, 7);
    assert!(!g.words().contains("Mastery 3"), "{}", g.words());
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    assert!(g.place(Act::Master(Tower::Pulse)).is_none());
    g.press("CLOSE");
    g.tap(Act::ShowTower(Tower::Mortar));
    g.tap(Act::Master(Tower::Mortar));
    assert_eq!(g.saved().perks.mastered(Tower::Mortar), 0, "seven cinders are not enough");
}

#[test]
fn each_tower_says_what_it_can_do() {
    let mut g = at_bench(&veteran(30), Bench::Towers);
    for t in TOWERS {
        g.find(Act::ShowTower(t));
        let words = g.words();
        assert!(words.contains(t.spec().about) && words.contains("MASTERY"), "{words}");
        assert!(t.spec().forms.iter().all(|f| words.contains(f.0)), "{words}");
        g.press("CLOSE");
    }
}

#[test]
fn a_tower_not_found_yet_can_be_looked_at_but_not_mastered() {
    let mut g = at_bench(&veteran(1), Bench::Towers);
    assert!(g.words().contains("Not found yet"), "{}", g.words());
    g.find(Act::ShowTower(Tower::Dronepad));
    assert!(g.place(Act::Master(Tower::Dronepad)).is_none());
}

#[test]
fn powers_are_raised_with_cinders() {
    let mut g = at_bench(&Progress { cinders: 1000, ..veteran(8) }, Bench::Powers);
    assert!(g.words().contains("Win level 14"), "{}", g.words());
    assert!(g.place(Act::Raise(Power::Surge)).is_none());
    (1..POWER_RANKS).for_each(|_| g.tap(Act::Raise(Power::Lance)));
    assert_eq!(g.saved().perks.power(Power::Lance), POWER_RANKS - 1, "the first rank comes with it");
    assert_eq!(g.saved().cinders, 50);
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    g.tap(Act::Raise(Power::Stasis));
    assert_eq!(g.saved().perks.power(Power::Stasis), 0, "fifty are too few");
}

#[test]
fn each_power_has_a_face_of_its_own() {
    let mut g = at_bench(&veteran(30), Bench::Powers);
    let words = g.words();
    assert!(POWERS.iter().all(|p| words.contains(p.spec().name)), "{words}");
}

#[test]
fn it_is_known_whether_something_can_be_bought() {
    let nothing = Progress { cinders: 0, ..Default::default() };
    assert!(!nothing.can_buy());
    assert!(Progress { stars: vec![1], ..nothing.clone() }.can_buy(), "a star buys research");
    assert!(Progress { cinders: MASTERY_PRICE[0], ..nothing.clone() }.can_buy(), "cinders buy mastery");
    let mut all = Progress { cinders: 100_000, ..veteran(30) };
    all.perks.ranks = [5; 10];
    all.perks.mastery = [MASTERY; 13];
    assert!(all.can_buy(), "powers are left");
    all.perks.powers = [POWER_RANKS - 1; 4];
    assert!(!all.can_buy());
}
