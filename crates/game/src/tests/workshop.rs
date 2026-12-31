use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::perks::{MASTERY, MASTERY_PRICE, RANKS, RESEARCH};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use super::game::*;
use crate::save::Progress;
use crate::ui::{Act, Screen};
use crate::workshop::{Bench, place};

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
    g.tap(Act::Choose(1));
    (0..5).for_each(|_| g.tap(Act::Buy(1)));
    assert_eq!(g.saved().perks.ranks[1], 4);
    assert!(g.words().contains("10 stars"), "{}", g.words());
    g.tap(Act::Choose(RESEARCH.len() - 1));
    g.tap(Act::Buy(RESEARCH.len() - 1));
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
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    assert!(g.place(Act::Buy(0)).is_none());
}

#[test]
fn a_tower_is_mastered_until_it_is_as_good_as_it_gets() {
    let mut g = at_bench(&Progress { cinders: MASTERY_PRICE.iter().sum::<u32>() + 7, ..veteran(3) }, Bench::Towers);
    let locked = |g: &mut Game| {
        g.tap(Act::ShowTower(Tower::Pulse));
        let words = g.words();
        g.press("CLOSE");
        words.contains("Mastery 3")
    };
    g.tap(Act::Choose(place(Tower::Pulse)));
    assert!(locked(&mut g), "the third form has to be earned");
    for rank in 1..=MASTERY {
        g.tap(Act::Master(Tower::Pulse));
        assert_eq!(g.saved().perks.mastered(Tower::Pulse), rank);
    }
    assert_eq!(g.saved().cinders, 7);
    assert!(!locked(&mut g));
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    assert!(g.place(Act::Master(Tower::Pulse)).is_none());
    g.tap(Act::Choose(place(Tower::Mortar)));
    g.tap(Act::Master(Tower::Mortar));
    assert_eq!(g.saved().perks.mastered(Tower::Mortar), 0, "seven cinders are not enough");
}

#[test]
fn each_tower_says_what_it_can_do() {
    let mut g = at_bench(&veteran(30), Bench::Towers);
    for t in TOWERS {
        g.tap(Act::Choose(place(t)));
        assert!(g.words().contains("Each step"), "{}", g.words());
        g.tap(Act::ShowTower(t));
        let words = g.words();
        assert!(words.contains(t.spec().about), "{words}");
        assert!(t.spec().forms.iter().all(|f| words.contains(f.0)), "{words}");
        g.press("CLOSE");
    }
}

#[test]
fn a_tower_not_found_yet_can_be_looked_at_but_not_mastered() {
    let mut g = at_bench(&veteran(1), Bench::Towers);
    g.tap(Act::Choose(place(Tower::Dronepad)));
    assert!(g.words().contains("Not found yet") && g.words().contains("Win level 28"), "{}", g.words());
    assert!(g.place(Act::Master(Tower::Dronepad)).is_none());
    g.tap(Act::ShowTower(Tower::Dronepad));
    assert!(g.words().contains(Tower::Dronepad.spec().about), "{}", g.words());
}

#[test]
fn powers_are_raised_with_cinders() {
    let mut g = at_bench(&Progress { cinders: 1000, ..veteran(8) }, Bench::Powers);
    g.tap(Act::Choose(Power::Surge as usize));
    assert!(g.words().contains("Win level 14"), "{}", g.words());
    assert!(g.place(Act::Raise(Power::Surge)).is_none());
    g.tap(Act::Choose(Power::Lance as usize));
    (1..POWER_RANKS).for_each(|_| g.tap(Act::Raise(Power::Lance)));
    assert_eq!(g.saved().perks.power(Power::Lance), POWER_RANKS - 1, "the first rank comes with it");
    assert_eq!(g.saved().cinders, 50);
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    g.tap(Act::Choose(Power::Stasis as usize));
    g.tap(Act::Raise(Power::Stasis));
    assert_eq!(g.saved().perks.power(Power::Stasis), 0, "fifty are too few");
}

#[test]
fn each_power_has_a_face_of_its_own() {
    let mut g = at_bench(&veteran(30), Bench::Powers);
    for p in POWERS {
        g.tap(Act::Choose(p as usize));
        assert!(g.words().contains(p.spec().name) && g.words().contains(p.spec().about), "{}", g.words());
    }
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
