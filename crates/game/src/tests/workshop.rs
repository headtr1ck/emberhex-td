use bevy::prelude::*;
use game3_sim::cores::{ALL, Cores, SUBJECTS};
use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::levels::{LEVELS, unlocked};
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

/// So many cores, and all levels won that it takes to have met every creature.
fn collector(cores: u32) -> Progress {
    Progress { cores: some(cores), ..veteran(LEVELS.len()) }
}

/// Found in all kinds of creatures.
fn some(cores: u32) -> Cores {
    Cores { found: std::array::from_fn(|i| (cores + 9 - i as u32) / 10), ..default() }
}

#[test]
fn cores_go_into_whatever_research_one_likes_and_can_be_taken_back() {
    let mut g = at_bench(&collector(13), Bench::Research);
    // one, two, three and four of them, and then five are too many
    g.tap(Act::Choose(1));
    (0..5).for_each(|_| g.tap(Act::Buy(1)));
    assert_eq!((g.saved().perks.ranks[1], g.saved().free_cores()), (4, 3));
    assert!(g.words().contains("10 cores"), "{}", g.words());
    g.tap(Act::Choose(9));
    (0..3).for_each(|_| g.tap(Act::Buy(9)));
    assert_eq!((g.saved().perks.ranks[9], g.saved().free_cores()), (2, 0));
    g.tap(Act::Choose(0));
    g.tap(Act::Buy(0));
    assert_eq!(g.saved().perks.ranks[0], 0, "none are left");
    g.tap(Act::Refund);
    assert_eq!((g.saved().perks.ranks, g.saved().free_cores()), ([0; 10], 13));
}

#[test]
fn all_research_is_called_by_its_name() {
    let mut g = at_bench(&collector(0), Bench::Research);
    let words = g.words();
    assert!(RESEARCH.iter().all(|r| words.contains(r.0)), "{words}");
}

#[test]
fn research_has_an_end() {
    let mut progress = collector(ALL);
    progress.perks.ranks[0] = RANKS;
    let mut g = at_bench(&progress, Bench::Research);
    assert!(g.words().contains(&format!("{RANKS}/{RANKS}")), "{}", g.words());
    assert!(g.words().contains("As good as it gets"), "{}", g.words());
    assert!(g.place(Act::Buy(0)).is_none());
}

#[test]
fn a_creature_not_met_yet_cannot_be_touched() {
    let progress = veteran(4);
    let mut g = at_bench(&progress, Bench::Research);
    let met: Vec<bool> = SUBJECTS.iter().map(|e| progress.met(*e)).collect();
    assert!(met.contains(&true) && met.contains(&false));
    for (i, met) in met.into_iter().enumerate() {
        assert_eq!(g.place(Act::Choose(i)).is_some(), met, "{:?}", SUBJECTS[i]);
    }
}

#[test]
fn each_room_shows_only_what_counts_there() {
    let progress = Progress { cinders: 7321, ..collector(17) };
    let mut g = at_bench(&progress, Bench::Towers);
    let counts = |g: &mut Game| ["7321", "210", "17"].map(|n| g.words().split_whitespace().any(|w| w == n));
    assert_eq!(counts(&mut g), [true, false, false], "{}", g.words());
    g.tap(Act::Bench(Bench::Research));
    assert_eq!(counts(&mut g), [false, false, true], "{}", g.words());
    g.tap(Act::Bench(Bench::Powers));
    assert_eq!(counts(&mut g), [false, true, false], "{}", g.words());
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
fn a_tower_not_found_yet_cannot_be_touched() {
    let mut g = at_bench(&veteran(1), Bench::Towers);
    for t in TOWERS {
        assert_eq!(g.place(Act::Choose(place(t))).is_some(), unlocked(t, 1), "{t:?}");
    }
}

#[test]
fn powers_are_raised_with_stars_and_can_be_taken_back() {
    // thirteen levels: thirty-nine stars
    let mut g = at_bench(&veteran(13), Bench::Powers);
    g.tap(Act::Choose(Power::Surge as usize));
    assert!(g.words().contains("Win level 14"), "{}", g.words());
    assert!(g.place(Act::Raise(Power::Surge)).is_none());
    g.tap(Act::Choose(Power::Lance as usize));
    (1..POWER_RANKS).for_each(|_| g.tap(Act::Raise(Power::Lance)));
    assert_eq!(g.saved().perks.power(Power::Lance), POWER_RANKS - 1, "the first rank comes with it");
    assert_eq!((g.saved().free_stars(), g.saved().cinders), (4, 10_000));
    assert!(g.words().contains("As good as it gets") && !g.words().contains("Next:"), "{}", g.words());
    g.tap(Act::Choose(Power::Stasis as usize));
    g.tap(Act::Raise(Power::Stasis));
    assert_eq!(g.saved().perks.power(Power::Stasis), 0, "four are too few");
    assert!(g.words().contains("35 stars"), "{}", g.words());
    g.tap(Act::Refund);
    assert_eq!((g.saved().perks.powers, g.saved().free_stars()), ([0; 4], 39));
    g.tap(Act::Raise(Power::Stasis));
    assert_eq!(g.saved().perks.power(Power::Stasis), 1);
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
    assert!(!Progress { stars: vec![3], ..nothing.clone() }.can_buy(), "stars are for powers, and there are none yet");
    assert!(Progress { stars: vec![3; 4], ..nothing.clone() }.can_buy(), "the lance is there");
    assert!(Progress { cinders: MASTERY_PRICE[0], ..nothing.clone() }.can_buy(), "cinders buy mastery");
    let met = Progress { seen: [SUBJECTS[0].spec().id.to_string()].into(), ..nothing.clone() };
    assert!(Progress { cores: some(1), ..met }.can_buy(), "a core buys research");
    assert!(!Progress { cores: some(1), ..nothing.clone() }.can_buy(), "nobody was met yet");
    let mut all = Progress { cinders: 100_000, ..collector(ALL) };
    all.perks.ranks = [RANKS; 10];
    all.perks.mastery = [MASTERY; 13];
    assert!(all.can_buy(), "powers are left");
    all.perks.powers = [POWER_RANKS - 1; 4];
    assert!(!all.can_buy());
}
