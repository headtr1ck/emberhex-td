//! Cores: who has one, what becomes of it, and how many a player finds.

use game3_sim::cores::{ALL, Cores, SUBJECTS, TOUGH, carriers, subject};
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::{LEVELS, setup, setup_endless};
use game3_sim::maps;
use game3_sim::perks::{Perks, RANKS};
use game3_sim::sim::{Breed, Event, Group, Setup, Sim, Wave};

fn group(enemy: Enemy, count: u32) -> Group {
    Group { enemy, count, gap: 0.5, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader }
}

fn field(groups: Vec<Group>, carriers: Vec<(usize, Enemy)>) -> Sim {
    Sim::new(Setup {
        map: maps::load(0),
        waves: vec![Wave(groups)],
        strength: 1.0,
        each: vec![],
        bosses: 1.0,
        rise: (0, 1.0),
        few: 12,
        carriers,
        ember: 10_000,
        perks: Perks::default(),
    })
}

fn run(sim: &mut Sim, seconds: u32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..seconds * 30 {
        sim.step();
        all.append(&mut sim.events);
    }
    all
}

/// What somebody finds who wins each level once.
fn playthrough(player: u32) -> Cores {
    let mut cores = Cores::default();
    for (n, level) in LEVELS.iter().enumerate() {
        for (_, kind) in carriers(&level.waves(n), level.waves, &cores, cores.chance(n) ^ player) {
            cores.find(kind);
        }
        cores.held(level.waves as u32);
    }
    cores
}

#[test]
fn a_shiny_is_one_of_many_with_twice_the_health() {
    let mut sim =
        field(vec![group(Enemy::Crawler, 3), group(Enemy::Shellback, 9), group(Enemy::Shellback, 5)], vec![(0, Enemy::Shellback)]);
    sim.call_wave();
    let events = run(&mut sim, 6);
    assert_eq!(events.iter().filter(|e| matches!(e, Event::Shines(Enemy::Shellback))).count(), 1);
    let shiny: Vec<_> = sim.creatures.iter().filter(|c| c.shiny()).collect();
    assert_eq!(shiny.len(), 1);
    let plain = sim.creatures.iter().find(|c| c.kind == Enemy::Shellback && !c.core).unwrap();
    assert_eq!((shiny[0].kind, shiny[0].most, shiny[0].alpha), (Enemy::Shellback, plain.most * TOUGH, 1.0));
    assert_eq!(shiny[0].armour, plain.armour);
}

#[test]
fn an_alpha_is_never_shiny() {
    let alpha = Group { alpha: 6.0, ..group(Enemy::Crawler, 1) };
    let mut sim = field(vec![alpha], vec![(0, Enemy::Crawler)]);
    sim.call_wave();
    let events = run(&mut sim, 2);
    assert!(!events.iter().any(|e| matches!(e, Event::Shines(_))));
    assert!(sim.creatures.iter().all(|c| !c.core));
}

#[test]
fn whoever_has_a_core_leaves_it_behind() {
    let mut sim = field(vec![group(Enemy::Crawler, 3)], vec![(0, Enemy::Crawler)]);
    for at in [Hex::new(4, 3), Hex::new(4, 5)] {
        let _ = sim.build(Tower::Pulse, at);
    }
    sim.call_wave();
    let events = run(&mut sim, 40);
    let died: Vec<u32> = events.iter().filter_map(|e| if let Event::Died { id, .. } = e { Some(*id) } else { None }).collect();
    let cores: Vec<u32> = events.iter().filter_map(|e| if let Event::Core { id, .. } = e { Some(*id) } else { None }).collect();
    assert_eq!((died.len(), cores.len()), (3, 1), "{died:?}");
    assert!(died.contains(&cores[0]));
}

#[test]
fn past_the_reactor_it_is_gone() {
    let mut sim = field(vec![group(Enemy::Crawler, 1)], vec![(0, Enemy::Crawler)]);
    sim.call_wave();
    let events = run(&mut sim, 120);
    assert!(events.iter().any(|e| matches!(e, Event::Leaked { core: true, .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::Core { .. })));
}

#[test]
fn a_burrower_has_a_core_but_is_no_shiny() {
    let mut sim = field(vec![group(Enemy::Burrower, 1)], vec![(0, Enemy::Burrower)]);
    sim.call_wave();
    let events = run(&mut sim, 2);
    let c = &sim.creatures[0];
    assert!(c.core && !c.shiny());
    assert!(!events.iter().any(|e| matches!(e, Event::Shines(_))));
}

#[test]
fn nobody_has_a_core_unless_it_is_said() {
    for n in [0, 30, 69] {
        assert!(setup(n, Perks::default()).carriers.is_empty());
    }
}

#[test]
fn a_level_brings_two_at_most_and_only_those_that_come() {
    for seed in 0..40 {
        let cores = Cores { dry: [60; 10], ..Cores::default() };
        for (n, level) in LEVELS.iter().enumerate() {
            let waves = level.waves(n);
            let all = carriers(&waves, level.waves, &cores, seed * 7919);
            assert!(all.len() <= 2, "{n}: {all:?}");
            for (wave, kind) in &all {
                assert!(subject(*kind).is_some() && waves[*wave].0.iter().any(|g| g.enemy == *kind && g.alpha == 1.0), "{n}: {all:?}");
                assert!(*wave > 0 || *kind == Enemy::Burrower);
            }
            assert!(all.len() < 2 || all[0].1 != all[1].1);
        }
    }
}

#[test]
fn the_first_mission_has_none_and_starting_over_brings_nothing() {
    let level = &LEVELS[3];
    let mut cores = Cores::default();
    assert!(carriers(&LEVELS[0].waves(0), LEVELS[0].waves, &cores, 5).is_empty());
    cores.held(20);
    // the same player gets the same again
    assert_eq!(
        carriers(&level.waves(3), level.waves, &cores, cores.chance(3)),
        carriers(&level.waves(3), level.waves, &cores, cores.chance(3))
    );
    cores.find(Enemy::Crawler);
    for seed in 0..50 {
        assert!(carriers(&level.waves(3), level.waves, &cores, seed).is_empty());
    }
}

#[test]
fn whoever_has_given_none_for_long_is_likely_to_come() {
    for (i, kind) in SUBJECTS.iter().enumerate() {
        let mut cores = Cores { dry: [30; 10], ..Cores::default() };
        cores.dry[i] = 400;
        let n = (0..LEVELS.len())
            .find(|n| LEVELS[*n].waves(*n).iter().skip(1).any(|w| w.0.iter().any(|g| g.enemy == *kind && g.alpha == 1.0)))
            .unwrap();
        let comes = |seed: u32| carriers(&LEVELS[n].waves(n), LEVELS[n].waves, &cores, seed * 104_729).iter().any(|c| c.1 == *kind);
        let often = (0..50).filter(|s| comes(*s)).count();
        assert!(often >= 40, "{kind:?} comes only {often} times of 50 in level {n}");
    }
}

#[test]
fn one_that_gets_away_stays_due() {
    let mut cores = Cores::default();
    cores.held(80);
    cores.find(Enemy::Mender);
    cores.held(20);
    assert_eq!((cores.dry[2], cores.dry[0], cores.found[2]), (20, 100, 1));
}

#[test]
fn a_long_endless_mission_brings_one_now_and_then() {
    let waves = setup_endless(20, Perks::default()).waves;
    let cores = Cores { dry: [30; 10], ..Cores::default() };
    for seed in 0..20 {
        let all = carriers(&waves, LEVELS[20].waves, &cores, seed * 7919);
        let first = all.iter().filter(|c| c.0 < LEVELS[20].waves + 60).count();
        assert!((3..=10).contains(&first), "{first} in the first 60 waves beyond its own");
    }
}

#[test]
fn a_playthrough_brings_about_half_of_all() {
    let all: Vec<Cores> = (0..40).map(|p| playthrough(p * 7919)).collect();
    for cores in &all {
        assert!((55..=78).contains(&cores.all()), "{cores:?}");
        // it isn't always the same ones that shimmer
        assert!(cores.found.iter().all(|f| (2..16).contains(f)), "{cores:?}");
    }
    let mean = all.iter().map(Cores::all).sum::<u32>() / all.len() as u32;
    assert!((60..=75).contains(&mean), "{mean}");
}

#[test]
fn it_does_not_matter_whose_core_it_was() {
    let mut cores = Cores::default();
    (0..7).for_each(|_| cores.find(Enemy::Manta));
    cores.find(Enemy::Crawler);
    cores.find(Enemy::Titan); // (it has none)
    let mut perks = Perks::default();
    assert_eq!((cores.all(), cores.free(&perks)), (8, 8));
    perks.ranks[0] = 3;
    perks.ranks[9] = 1;
    assert_eq!((perks.spent(), cores.free(&perks)), (7, 1));
    perks.ranks = [RANKS; 10];
    assert_eq!((perks.spent(), cores.free(&perks)), (ALL, 0));
}
