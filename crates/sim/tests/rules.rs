//! What must always hold, played through without a screen.

use game3_sim::bot::play;
use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, Harm, TOP, TOWERS, Tower};
use game3_sim::levels::{DEEP, DEEP_BOSSES, LEVELS, Level, reward, setup, setup_endless, unlocked};
use game3_sim::map::Cell;
use game3_sim::maps::{self, MAPS};
use game3_sim::perks::{MASTERY, Perks, THIRD};
use game3_sim::powers::{POWERS, Power};
use game3_sim::sim::{Event, Group, Phase, Refusal, Setup, Sim, Wave, boosted};
use game3_sim::strengths::ADVISED;

fn field(which: usize, waves: Vec<Wave>) -> Sim {
    Sim::new(Setup { map: maps::load(which), waves, strength: 1.0, rise: (0, 1.0), ember: 10_000, perks: Perks::default() })
}

fn group(enemy: Enemy, count: u32) -> Wave {
    Wave(vec![Group { enemy, count, gap: 0.5, start: 0.0, entrance: 0 }])
}

fn run(sim: &mut Sim, seconds: u32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..seconds * 30 {
        sim.step();
        all.append(&mut sim.events);
    }
    all
}

#[test]
fn every_map_leads_to_the_reactor() {
    for (n, map) in MAPS.iter().enumerate() {
        let sim = field(n, vec![group(Enemy::Crawler, 1)]);
        for e in &sim.setup.map.entrances {
            // in the last sector some doors are near, and it takes a maze to make up for it
            let least = if n >= MAPS.len() - 3 { 8 } else { 15 };
            assert!(sim.field.way(*e).len() >= least, "{} is too short", map.name);
            assert_eq!(sim.field.way(*e).last(), Some(&sim.setup.map.reactor));
        }
    }
}

#[test]
fn without_towers_every_level_is_lost() {
    for n in 0..LEVELS.len() {
        let mut sim = Sim::new(setup(n, Perks::default()));
        sim.call_wave();
        run(&mut sim, 600);
        assert_eq!(sim.phase, Phase::Lost, "level {}", n + 1);
    }
}

#[test]
fn the_same_play_comes_out_the_same() {
    let once = || {
        let (sim, _) = play(setup(7, Perks::default()), &[Tower::Pulse, Tower::Mortar, Tower::Flak]);
        (sim.phase, sim.ticks, sim.ember, sim.integrity, sim.killed)
    };
    assert_eq!(once(), once());
}

#[test]
fn the_last_way_cannot_be_closed() {
    let mut sim = field(1, vec![group(Enemy::Crawler, 1)]);
    let mut refused = 0;
    for col in 0..9 {
        match sim.build(Tower::Pulse, Hex::new(col, 6)) {
            Err(Refusal::ClosesTheWay) => refused += 1,
            Ok(_) => {}
            Err(other) => panic!("{other:?}"),
        }
    }
    assert_eq!(refused, 1);
    assert!(sim.field.steps(sim.setup.map.entrances[0]).is_some());
}

#[test]
fn a_wall_makes_the_way_longer_and_selling_it_shorter() {
    let mut sim = field(1, vec![group(Enemy::Crawler, 1)]);
    let from = sim.setup.map.entrances[0];
    let before = sim.field.way(from).len();
    let ids: Vec<u32> = (0..8).map(|col| sim.build(Tower::Pulse, Hex::new(col, 6)).unwrap()).collect();
    assert!(sim.field.way(from).len() > before);
    let spent = 10_000 - sim.ember;
    ids.into_iter().for_each(|id| sim.sell(id));
    assert_eq!(sim.field.way(from).len(), before);
    assert_eq!(sim.ember, 10_000, "nothing was lost before the first wave, of {spent}");
}

#[test]
fn walkers_go_round_a_tower_built_in_front_of_them() {
    let mut sim = field(1, vec![group(Enemy::Crawler, 6)]);
    sim.call_wave();
    for row in [4, 6, 8, 10, 12] {
        run(&mut sim, 2);
        for col in 0..8 {
            let _ = sim.build(Tower::Relay, Hex::new(if row % 4 == 0 { col } else { col + 1 }, row));
        }
        for c in &sim.creatures {
            assert!(sim.tower_at(c.here).is_none(), "a creature stands in a tower");
        }
    }
    run(&mut sim, 120);
    assert_eq!(sim.integrity, 14, "all six arrive");
}

#[test]
fn selling_after_a_wave_costs_something() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 1), group(Enemy::Crawler, 1)]);
    let hex = Hex::new(4, 2);
    assert_eq!(sim.setup.map.cell(hex), Some(Cell::Plateau));
    let id = sim.build(Tower::Pulse, hex).unwrap();
    assert_eq!(sim.worth(id), 60);
    sim.call_wave();
    assert_eq!(sim.worth(id), 42);
}

/// Every tower that fights kills something it is meant for, at every level and in every form.
#[test]
fn every_tower_works() {
    for kind in TOWERS.into_iter().filter(|t| !matches!(t, Tower::Relay | Tower::Cryo)) {
        for (level, form) in [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)] {
            let enemy = if kind == Tower::Flak { Enemy::Spore } else { Enemy::Crawler };
            let mut sim = field(0, vec![group(enemy, 10)]);
            sim.setup.perks.mastery = [THIRD; 13];
            let id = sim.build(kind, Hex::new(4, 6)).unwrap();
            for _ in 1..level {
                sim.better(id, form).unwrap();
            }
            assert_eq!(
                sim.better(id, 0).err(),
                (level == TOP).then_some(Refusal::AtTheTop).or(sim.tower(id).filter(|t| t.level > level).and(None))
            );
            sim.call_wave();
            run(&mut sim, 60);
            assert_eq!(sim.tower(id).unwrap().form, form);
            assert!(sim.killed > 0, "{kind:?} {level} {form}");
        }
    }
}

#[test]
fn ground_weapons_leave_flyers_alone_and_flak_leaves_walkers() {
    for (kind, enemy) in [
        (Tower::Mortar, Enemy::Spore),
        (Tower::Flamer, Enemy::Manta),
        (Tower::Minelayer, Enemy::Spore),
        (Tower::Toxin, Enemy::Spore),
        (Tower::Flak, Enemy::Crawler),
    ] {
        let mut sim = field(0, vec![group(enemy, 4)]);
        let id = sim.build(kind, Hex::new(4, 6)).unwrap();
        sim.call_wave();
        run(&mut sim, 60);
        assert_eq!(sim.tower(id).unwrap().dealt, 0.0, "{kind:?} against {enemy:?}");
    }
}

#[test]
fn immunities_hold() {
    for (kind, enemy) in [(Tower::Laser, Enemy::Wraith), (Tower::Tesla, Enemy::Wraith), (Tower::Flamer, Enemy::Magmite)] {
        let mut sim = field(0, vec![group(enemy, 4)]);
        let id = sim.build(kind, Hex::new(4, 6)).unwrap();
        sim.call_wave();
        run(&mut sim, 60);
        assert_eq!(sim.tower(id).unwrap().dealt, 0.0, "{kind:?} against {enemy:?}");
    }
}

#[test]
fn cold_slows_all_but_wraiths() {
    let time = |enemy: Enemy, cold: bool| {
        let mut sim = field(0, vec![group(enemy, 1)]);
        sim.integrity = 1000;
        if cold {
            for hex in [Hex::new(4, 2), Hex::new(4, 6), Hex::new(4, 11)] {
                sim.build(Tower::Cryo, hex).unwrap();
            }
        }
        sim.call_wave();
        while sim.phase == Phase::Fighting {
            sim.step();
        }
        sim.ticks
    };
    assert!(time(Enemy::Crawler, true) > time(Enemy::Crawler, false) + 60);
    assert_eq!(time(Enemy::Wraith, true), time(Enemy::Wraith, false));
}

#[test]
fn menders_heal_broods_burst_and_queens_drop_young() {
    let mut sim = field(
        0,
        vec![Wave(vec![
            Group { enemy: Enemy::Crawler, count: 1, gap: 1.0, start: 0.0, entrance: 0 },
            Group { enemy: Enemy::Mender, count: 1, gap: 1.0, start: 0.3, entrance: 0 },
        ])],
    );
    sim.call_wave();
    run(&mut sim, 2);
    sim.creatures[0].health = 10.0;
    run(&mut sim, 3);
    assert!(sim.creatures[0].health > 15.0);

    let mut sim = field(0, vec![group(Enemy::Brood, 1)]);
    sim.call_wave();
    run(&mut sim, 2);
    sim.creatures[0].health = 0.0;
    run(&mut sim, 1);
    assert_eq!(sim.creatures.iter().filter(|c| c.kind == Enemy::Swarmling).count(), 6);

    let mut sim = field(0, vec![group(Enemy::Queen, 1)]);
    sim.call_wave();
    run(&mut sim, 12);
    assert!(sim.creatures.iter().filter(|c| c.kind == Enemy::Spore).count() >= 3);
}

#[test]
fn a_titans_stamp_knocks_towers_out() {
    let mut sim = field(0, vec![group(Enemy::Titan, 1)]);
    for row in 1..5 {
        for col in 0..9 {
            let _ = sim.build(Tower::Relay, Hex::new(col, row));
        }
    }
    sim.call_wave();
    let events = run(&mut sim, 8);
    assert!(events.iter().any(|e| matches!(e, Event::Stamp { .. })));
    assert!(sim.towers.iter().any(|t| t.out > 0.0));
}

/// One creature of a kind, two seconds on its way.
fn lone(enemy: Enemy) -> Sim {
    let mut sim = field(0, vec![group(enemy, 1)]);
    sim.call_wave();
    run(&mut sim, 2);
    sim
}

fn count(sim: &Sim, enemy: Enemy) -> usize {
    sim.creatures.iter().filter(|c| c.kind == enemy).count()
}

#[test]
fn husks_get_up_once_unless_burnt_or_blown_up() {
    for (harm, again) in [(Harm::Shot, true), (Harm::Energy, true), (Harm::Fire, false), (Harm::Blast, false)] {
        let mut sim = lone(Enemy::Husk);
        (sim.creatures[0].health, sim.creatures[0].last) = (0.0, harm);
        let events = run(&mut sim, 3);
        assert_eq!(events.iter().any(|e| matches!(e, Event::Rose { .. })), again, "{harm:?}");
        assert_eq!(count(&sim, Enemy::Husk), usize::from(again), "{harm:?}");
        if again {
            sim.creatures[0].health = 0.0;
            run(&mut sim, 1);
            assert_eq!(count(&sim, Enemy::Husk), 0, "only once");
        }
    }
}

#[test]
fn geodes_burst_and_the_hollowed_sheds_with_every_quarter() {
    let mut sim = lone(Enemy::Geode);
    sim.creatures[0].health = 0.0;
    run(&mut sim, 1);
    assert_eq!(count(&sim, Enemy::Shard), 5);

    let mut sim = lone(Enemy::Hulk);
    let mut shed = 0;
    for part in [0.7, 0.45, 0.2] {
        sim.creatures[0].health = sim.creatures[0].most * part;
        shed += run(&mut sim, 1).iter().filter(|e| matches!(e, Event::Shed { .. })).count();
    }
    assert_eq!((shed, count(&sim, Enemy::Shard)), (3, 24));
}

#[test]
fn wardens_shield_the_others_and_siphons_stop_towers() {
    let one = |enemy, start| Group { enemy, count: 1, gap: 1.0, start, entrance: 0 };
    let mut sim = field(0, vec![Wave(vec![one(Enemy::Crawler, 0.0), one(Enemy::Warden, 0.3)])]);
    sim.call_wave();
    let events = run(&mut sim, 6);
    assert!(events.iter().any(|e| matches!(e, Event::Shielded { .. })));
    let shield = |kind| sim.creatures.iter().find(|c| c.kind == kind).unwrap().shield;
    assert!(shield(Enemy::Crawler) > 0.0);
    assert_eq!(shield(Enemy::Warden), 0.0, "never itself");

    let mut sim = field(0, vec![group(Enemy::Siphon, 1)]);
    for row in 1..5 {
        for col in 0..9 {
            let _ = sim.build(Tower::Relay, Hex::new(col, row));
        }
    }
    sim.call_wave();
    let events = run(&mut sim, 6);
    assert!(events.iter().any(|e| matches!(e, Event::Drained { .. })));
}

#[test]
fn the_hollow_closes_and_calls_the_dead() {
    let mut sim = lone(Enemy::Hollow);
    let events = run(&mut sim, 12);
    let turns: Vec<bool> = events.iter().filter_map(|e| if let Event::Closed { closed, .. } = e { Some(*closed) } else { None }).collect();
    assert_eq!(turns, [true, false]);
    assert_eq!(count(&sim, Enemy::Husk), 4);
}

#[test]
fn a_relay_boosts_only_its_neighbours() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 1)]);
    let next = sim.build(Tower::Pulse, Hex::new(4, 2)).unwrap();
    let far = sim.build(Tower::Pulse, Hex::new(7, 2)).unwrap();
    sim.build(Tower::Relay, Hex::new(5, 2)).unwrap();
    let damage = |id| sim.tower(id).unwrap().stats.damage;
    assert!(damage(next) > damage(far));
    assert_eq!(damage(far), Tower::Pulse.stats(1, 0).damage);
}

#[test]
fn everything_is_unlocked_in_time_and_everyone_shows_up() {
    assert!(TOWERS.iter().all(|t| unlocked(*t, 49)));
    assert_eq!((0..LEVELS.len()).filter_map(reward).count(), 10);
    for e in ENEMIES {
        assert!(LEVELS.iter().any(|l| l.enemies().contains(&e)), "{e:?} never comes");
    }
    for (n, map) in MAPS.iter().enumerate() {
        assert!(LEVELS.iter().any(|l| l.map == n), "{} is never used", map.name);
    }
}

#[test]
fn calling_early_pays() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 1), group(Enemy::Crawler, 1)]);
    sim.call_wave();
    run(&mut sim, 1);
    let before = sim.ember;
    assert!(sim.can_call());
    sim.call_wave();
    assert!(sim.ember > before);
    assert_eq!(sim.wave, 2);
}

/// The proof that the whole campaign can be won, without any research.
#[test]
fn every_level_can_be_won() {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if n >= LEVELS.len() {
                        break;
                    }
                    let six: Vec<Tower> = ADVISED[n].iter().filter_map(|id| Tower::from_id(id)).collect();
                    assert!(six.iter().all(|t| unlocked(*t, n)), "level {} advises what is still locked", n + 1);
                    let (sim, _) = play(setup(n, Perks::default()), &six);
                    assert_eq!(sim.phase, Phase::Won, "level {} {}", n + 1, LEVELS[n].name);
                }
            });
        }
    });
}

#[test]
fn endless_missions_begin_like_the_level_and_go_on() {
    for (n, level) in LEVELS.iter().enumerate() {
        let endless = level.endless(n);
        assert_eq!(endless[..level.waves], level.waves(n)[..], "level {}", n + 1);
        for kind in ENEMIES {
            if kind.hollow() && Level::sector(n) < DEEP {
                assert!(endless.iter().all(|w| w.count(kind) == 0), "{kind:?} comes too soon in level {}", n + 1);
                continue;
            }
            if kind.spec().boss && Level::sector(n) >= DEEP && !DEEP_BOSSES.contains(&kind) {
                continue;
            }
            assert!(endless.iter().take(level.waves + 45).any(|w| w.count(kind) > 0), "{kind:?} never comes in level {}", n + 1);
        }
        assert!(endless.iter().all(|w| !w.0.is_empty()));
    }
}

#[test]
fn an_endless_mission_goes_beyond_the_level_and_ends() {
    let six: Vec<Tower> = ADVISED[4].iter().filter_map(|id| Tower::from_id(id)).collect();
    let (sim, _) = play(setup_endless(4, Perks::default()), &six);
    assert_eq!(sim.phase, Phase::Lost);
    assert!(sim.held() > LEVELS[4].waves && sim.held() < 40, "held {} waves", sim.held());
}

#[test]
fn a_third_form_has_to_be_earned() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 1)]);
    let mut build = |hex| {
        let id = sim.build(Tower::Pulse, hex).unwrap();
        (1..TOP).for_each(|_| sim.better(id, 2).unwrap());
        sim.tower(id).unwrap().form
    };
    assert_eq!(build(Hex::new(4, 2)), 1);
    sim.setup.perks.mastery[Tower::Pulse as usize] = THIRD;
    let id = sim.build(Tower::Pulse, Hex::new(4, 6)).unwrap();
    (1..TOP).for_each(|_| sim.better(id, 2).unwrap());
    assert_eq!(sim.tower(id).unwrap().form, 2);
}

#[test]
fn mastery_makes_every_tower_better() {
    let plain = Perks::default();
    let master = Perks { mastery: [MASTERY; 13], ..Perks::default() };
    for kind in TOWERS {
        let [a, b] = [&plain, &master].map(|p| boosted(kind, 3, 0, Hex::new(4, 2), &[], p));
        assert!(b.damage > a.damage || b.slow > a.slow || b.boost[0] > a.boost[0], "{kind:?}");
    }
}

#[test]
fn powers_need_to_be_owned_and_charged() {
    let mut sim = field(0, vec![group(Enemy::Shellback, 6)]);
    let at = |s: &Sim| s.creatures.first().map_or(Default::default(), |c| c.at);
    sim.call_wave();
    run(&mut sim, 5);
    sim.charge = [0.0; 4];
    assert!(POWERS.iter().all(|p| !sim.power(*p, Default::default())), "none is there at first");
    sim.setup.perks.powers = [1; 4];
    let there = at(&sim);
    assert!(sim.power(Power::Stasis, there));
    assert!(!sim.power(Power::Stasis, there), "it has to charge first");
    assert!(sim.creatures[0].stun > 2.0);
    run(&mut sim, 1);
    assert_eq!(at(&sim), there, "nothing moves");
    let health = sim.creatures[0].health;
    assert!(sim.power(Power::Lance, there));
    run(&mut sim, 1);
    assert!(sim.creatures.first().is_none_or(|c| c.health < health));
}

#[test]
fn the_aegis_keeps_the_reactor_whole_and_a_surge_makes_towers_faster() {
    let mut sim = field(0, vec![group(Enemy::Skitterer, 1)]);
    sim.setup.perks.powers = [1; 4];
    sim.call_wave();
    let whole = sim.integrity;
    for _ in 0..30 * 120 {
        (sim.aegis, sim.charge) = (1.0, [0.0; 4]);
        sim.step();
    }
    assert_eq!((sim.integrity, sim.phase), (whole, Phase::Won));

    let dealt = |surge: bool| {
        let mut sim = field(0, vec![group(Enemy::Titan, 1)]);
        sim.setup.perks.powers = [1; 4];
        let id = sim.build(Tower::Pulse, Hex::new(4, 2)).unwrap();
        sim.call_wave();
        for _ in 0..30 * 25 {
            if surge {
                sim.surge = 1.0;
            }
            sim.step();
        }
        sim.tower(id).unwrap().dealt
    };
    assert!(dealt(true) > dealt(false) * 1.4);
}

#[test]
fn the_first_save_files_can_still_be_read() {
    let old: Perks = serde_json::from_str("[1,2,3,0,0,0,0,0,0,5]").unwrap();
    assert_eq!((old.ranks[2], old.ranks[9], old.mastery), (3, 5, [0; 13]));
    let new = Perks { mastery: [2; 13], ..old };
    assert_eq!(serde_json::from_str::<Perks>(&serde_json::to_string(&new).unwrap()).unwrap(), new);
}
