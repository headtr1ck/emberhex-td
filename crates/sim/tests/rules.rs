//! What must always hold, played through without a screen.

use game3_sim::bot::{play, play_best};
use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Ending, Enemy, Harm, LAST, TOP, TOWERS, Tower, choice, end, ending, path};
use game3_sim::levels::{DEEP, DEEP_BOSSES, LEVELS, Level, reward, setup, setup_endless, unlocked};
use game3_sim::map::{Cell, hex_of};
use game3_sim::maps::{self, MAPS, spots};
use game3_sim::perks::{MASTERY, Perks, THIRD};
use game3_sim::powers::{POWERS, Power};
use game3_sim::sim::{
    BREEDS, Breed, Creature, DT, Event, Group, LEFT_OVER, PAUSE, Phase, Refusal, Setup, Sim, Wave, Weapon, boosted, holds,
};
use game3_sim::strengths::ADVISED;

fn field(which: usize, waves: Vec<Wave>) -> Sim {
    Sim::new(Setup { map: maps::load(which), waves, ..plain() })
}

/// The first map, with no waves yet, and all the ember one could want.
fn plain() -> Setup {
    Setup {
        map: maps::load(0),
        waves: vec![],
        strength: 1.0,
        each: vec![],
        bosses: 1.0,
        rise: (0, 1.0),
        few: 12,
        carriers: vec![],
        ember: 10_000,
        perks: Perks::default(),
    }
}

fn group(enemy: Enemy, count: u32) -> Wave {
    Wave(vec![Group { enemy, count, gap: 0.5, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader }])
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
            // in the last sector, and where the reactor is in the middle, some doors are near, and it takes a maze to make up for it
            let least = if (18..24).contains(&n) { 8 } else { 15 };
            assert!(sim.field.way(*e).len() >= least, "{} is too short", map.name);
            assert!(sim.setup.map.core.contains(sim.field.way(*e).last().unwrap()));
        }
    }
}

#[test]
fn neighbouring_levels_of_the_first_sectors_have_different_maps() {
    for (n, level) in LEVELS[..20].iter().enumerate() {
        let near = LEVELS[..n].iter().rev().take(3).any(|l| l.map == level.map);
        assert!(!near, "level {} has the map of one shortly before it: {}", n + 1, level.map_name());
    }
}

#[test]
fn where_two_ways_wind_round_each_other_many_places_serve_both() {
    for name in ["Frozen Fork", "Two Rivers", "Sunken Field", "The Wheel", "Cold Fingers", "The Chain", "Two Eels"] {
        let map = maps::load(MAPS.iter().position(|m| m.name == name).unwrap());
        let mut all = spots(&map);
        let between = all.iter().filter(|s| s.between()).count();
        assert!(between >= 8, "{name} has only {between}");
        // and none is so good that every game would begin there
        all.sort_by_key(|s| std::cmp::Reverse(s.any));
        assert!(all[0].any <= all[4].any + 2, "{name}: {:?} is the best by far", all[0].hex);
        // a tower that serves both serves neither as well as one that is there for one alone
        if !map.is_open() {
            let most = all.iter().filter(|s| s.between()).map(|s| s.apart[0].min(s.apart[1])).max().unwrap();
            assert!(all.iter().any(|s| s.apart.iter().any(|n| *n >= most + 2)), "{name} leaves no choice");
        }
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

/// All endings a tower has, as forms.
fn endings(kind: Tower) -> Vec<u8> {
    (0..3).flat_map(|p| (0..kind.spec().ends[p as usize].len() as u8).map(move |e| ending(p, e))).collect()
}

/// A tower of any level and form, for nothing.
fn put(sim: &mut Sim, kind: Tower, hex: Hex, level: u8, form: u8) -> u32 {
    sim.setup.perks.mastery = [THIRD; 13];
    let id = sim.build(kind, hex).unwrap();
    (2..=level).for_each(|n| sim.better(id, choice(n, form)).unwrap());
    let t = sim.tower(id).unwrap();
    assert_eq!((t.level, t.form), (level, form));
    id
}

/// Every tower that fights kills something it is meant for, at every level, in every form and with every ending.
#[test]
fn every_tower_works() {
    for kind in TOWERS.into_iter().filter(|t| !matches!(t, Tower::Relay | Tower::Cryo)) {
        let ends = endings(kind).into_iter().map(|f| (LAST, f));
        for (level, form) in [(1, 0), (2, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)].into_iter().chain(ends) {
            let enemy = if kind == Tower::Flak { Enemy::Spore } else { Enemy::Crawler };
            let mut sim = field(0, vec![group(enemy, 10)]);
            let id = put(&mut sim, kind, Hex::new(4, 6), level, form);
            if level == kind.last() {
                assert_eq!(sim.better(id, 0), Err(Refusal::AtTheTop));
            }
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

/// The towers that are seen turn to whom these say, so they must be those that are fired at.
#[test]
fn a_tower_fires_at_whom_it_sees_first() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 6)]);
    let id = put(&mut sim, Tower::Pulse, Hex::new(4, 6), 1, 0);
    sim.call_wave();
    let (mut shots, mut early) = (0, 0);
    for _ in 0..30 * 30 {
        let t = sim.tower(id).unwrap().clone();
        let seen = sim.sights(&t, 0.0).first().map(|c| c.id);
        // whoever is only near is not in reach yet
        early += (seen.is_none() && !sim.sights(&t, 1.2).is_empty()) as u32;
        assert!(sim.sights(&t, 1.2).len() >= sim.sights(&t, 0.0).len());
        sim.step();
        for at in sim.events.drain(..).filter_map(|e| if let Event::Fired { at, .. } = e { Some(at) } else { None }) {
            // (they walk before the towers fire)
            let c = sim.creatures.iter().find(|c| Some(c.id) == seen);
            shots += c.is_some_and(|c| c.at.distance(at) < 0.01) as u32;
        }
    }
    assert!(shots > 5 && early > 5, "{shots} {early}");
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
            Group { enemy: Enemy::Crawler, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader },
            Group { enemy: Enemy::Mender, count: 1, gap: 1.0, start: 0.3, entrance: 0, alpha: 1.0, breed: Breed::Leader },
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
    run(&mut sim, 17);
    assert!(sim.creatures.iter().filter(|c| c.kind == Enemy::Spore).count() >= 3);
}

#[test]
fn nothing_reaches_them_in_their_tunnel() {
    for kind in [Enemy::Crawler, Enemy::Manta] {
        let mut sim = field(0, vec![group(kind, 1)]);
        let door = sim.setup.map.entrances[0];
        let near = (0..sim.setup.map.cells.len()).map(hex_of).filter(|h| h.centre().distance(door.centre()) < 2.5);
        for (n, hex) in near.enumerate() {
            let _ = sim.build([Tower::Flak, Tower::Pulse][n % 2], hex);
        }
        sim.call_wave();
        let mut seen = 0;
        while sim.creatures.first().is_none_or(|c| c.inside > 0.0) {
            sim.step();
            let Some(c) = sim.creatures.first() else { continue };
            seen += 1;
            assert!(c.health == c.most || c.inside <= 0.0);
            // it stands at the edge of the first hex all the time, on the side of the tunnel
            let edge = door.centre().lerp(sim.setup.map.tunnels[0].centre(), 0.5);
            assert!(kind.spec().flies || c.at.distance(edge) < 0.45, "{:?}", c.at);
        }
        assert!(seen > 5);
        run(&mut sim, 3);
        assert!(sim.creatures.first().is_none_or(|c| c.health < c.most), "{kind:?} is hit when it is out");
    }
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
    let events = run(&mut sim, 11);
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
    let one = |enemy, start| Group { enemy, count: 1, gap: 1.0, start, entrance: 0, alpha: 1.0, breed: Breed::Leader };
    let mut sim = field(0, vec![Wave(vec![one(Enemy::Crawler, 0.0), one(Enemy::Warden, 0.3)])]);
    sim.call_wave();
    let events = run(&mut sim, 6);
    assert!(events.iter().any(|e| matches!(e, Event::Shielded { .. })));
    let shield = |kind| sim.creatures.iter().find(|c| c.kind == kind).unwrap().shield;
    assert!(shield(Enemy::Crawler) > 0.0);
    assert_eq!(shield(Enemy::Warden), 0.0, "never itself");

    let mut sim = field(0, vec![group(Enemy::Siphon, 1)]);
    for row in 1..9 {
        for col in 0..9 {
            let _ = sim.build(Tower::Relay, Hex::new(col, row));
        }
    }
    sim.call_wave();
    let events = run(&mut sim, 8);
    assert!(events.iter().any(|e| matches!(e, Event::Drained { .. })));
}

#[test]
fn the_hollow_closes_and_calls_the_dead() {
    let mut sim = lone(Enemy::Hollow);
    let events = run(&mut sim, 15);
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
    assert_eq!((0..LEVELS.len()).filter_map(reward).count(), 11);
    for e in ENEMIES {
        assert!(LEVELS.iter().any(|l| l.enemies().contains(&e)), "{e:?} never comes");
    }
    for (n, map) in MAPS.iter().enumerate() {
        assert!(LEVELS.iter().any(|l| l.map == n), "{} is never used", map.name);
    }
}

#[test]
fn a_wall_of_fire_stands_on_the_way_and_burns_all_who_pass() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 6)]);
    let id = sim.build(Tower::Flamer, Hex::new(5, 5)).unwrap();
    for _ in 1..TOP {
        assert_eq!(sim.tower(id).unwrap().wall, None);
        sim.better(id, 1).unwrap();
    }
    let (at, _) = sim.tower(id).unwrap().wall.expect("there is a way in reach");
    assert_eq!(sim.setup.map.cell(Hex::at(at)), Some(Cell::Path));
    sim.call_wave();
    let mut burnt = 0;
    while sim.phase == Phase::Fighting && sim.ticks < 30 * 60 {
        sim.step();
        burnt += sim.creatures.iter().filter(|c| c.health < c.most).count();
        let t = sim.tower(id).unwrap();
        assert!(t.on.iter().all(|id| sim.creatures.iter().all(|c| c.id != *id || c.at.distance(at) < 1.2)));
    }
    assert!(burnt > 0);
}

#[test]
fn the_next_wave_waits_until_hardly_anybody_is_left() {
    let alone = |enemy, alpha| Wave(vec![Group { enemy, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha, breed: Breed::Leader }]);
    let mut sim = field(0, vec![group(Enemy::Crawler, 10), alone(Enemy::Crawler, 4.0), group(Enemy::Crawler, 1)]);
    sim.integrity = 1000;
    sim.call_wave();
    while !sim.can_call() {
        sim.step();
    }
    run(&mut sim, 5);
    assert_eq!((sim.wave, sim.countdown, sim.can_call()), (1, None, true), "all are out, and it waits");
    sim.creatures.truncate(LEFT_OVER);
    run(&mut sim, 2);
    let left = sim.countdown.expect("hardly anybody is left");
    assert!((PAUSE - 2.5..PAUSE).contains(&left), "{left}");
    // an alpha isn't left behind, however alone it is
    run(&mut sim, 2 + left as u32);
    assert_eq!((sim.wave, sim.creatures.iter().filter(|c| c.boss()).count()), (2, 1));
    sim.creatures.retain(Creature::boss);
    run(&mut sim, 3);
    assert_eq!(sim.countdown, None);
    sim.creatures.clear();
    run(&mut sim, 1);
    assert!(sim.countdown.is_some_and(|c| c <= 8.0), "nobody is there any more, and it comes sooner");
}

#[test]
fn a_wave_can_be_called_early_but_nobody_is_paid_to_hurry() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 1), group(Enemy::Crawler, 1)]);
    sim.call_wave();
    run(&mut sim, 1);
    let before = sim.ember;
    assert!(sim.can_call());
    sim.call_wave();
    assert_eq!(sim.ember, before);
    assert_eq!(sim.wave, 2);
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
    let (sim, _) = play_best(&setup_endless(4, Perks::default()), &six);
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
fn the_aegis_stops_only_half_of_a_boss() {
    let lost = |enemy: Enemy, aegis: f32| {
        let mut sim = Sim::new(Setup { waves: vec![group(enemy, 1)], ..plain() });
        sim.call_wave();
        while sim.phase == Phase::Fighting {
            sim.aegis = aegis;
            sim.step();
        }
        sim.lost()
    };
    let bite = Enemy::Burrower.spec().bite;
    assert_eq!((lost(Enemy::Burrower, 0.0), lost(Enemy::Burrower, 1.0)), (bite, bite / 2));
    assert_eq!((lost(Enemy::Crawler, 0.0), lost(Enemy::Crawler, 1.0)), (Enemy::Crawler.spec().bite, 0));
}

#[test]
fn an_alpha_is_never_too_fast_to_be_dealt_with() {
    let after = |alpha: f32| {
        let one = Wave(vec![Group { enemy: Enemy::Skitterer, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha, breed: Breed::Leader }]);
        let mut sim = Sim::new(Setup { waves: vec![one], ..plain() });
        sim.call_wave();
        (0..120).for_each(|_| sim.step());
        sim.creatures[0].progress()
    };
    assert!(after(10.0) < after(1.0) * 0.6);
}

#[test]
fn later_waves_hold_less_ember() {
    assert_eq!((holds(0), holds(6)), (1.0, 1.0));
    assert!((1..60).all(|w| holds(w) <= holds(w - 1) && holds(w) >= 0.6));
}

#[test]
fn a_path_and_its_ending_make_a_form() {
    for (p, e) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)] {
        let form = ending(p, e);
        assert_eq!((path(form), end(form)), (p, Some(e)));
        assert_eq!((choice(TOP, form), choice(LAST, form)), (p, e));
    }
    assert_eq!((path(2), end(2)), (2, None));
    // no two endings are called the same, and each tower's last step is its dearest
    let mut names: Vec<&str> = vec![];
    for kind in TOWERS.into_iter().filter(|t| t.last() == LAST) {
        for form in endings(kind) {
            names.push(kind.ending(LAST, form).unwrap().told().0);
            assert_eq!(kind.ending(TOP, form), None);
        }
        let sim = field(0, vec![]);
        assert!(sim.price(kind, LAST) > sim.price(kind, TOP));
    }
    let all = names.len();
    names.sort();
    names.dedup();
    assert_eq!((names.len(), all), (20, 20));
    // an ending its path doesn't have is the last it does
    let mut sim = field(0, vec![]);
    let id = put(&mut sim, Tower::Pulse, Hex::new(4, 6), TOP, 2);
    sim.better(id, 1).unwrap();
    assert_eq!(sim.tower(id).unwrap().stats.ending, Some(Ending::Hydra));
}

/// What happens to a wave that one tower with an ending stands beside.
fn against(kind: Tower, form: u8, enemy: Enemy, count: u32, seconds: u32) -> (Sim, Vec<Event>, u32) {
    let mut sim = field(0, vec![group(enemy, count)]);
    sim.setup.strength = 8.0;
    let id = put(&mut sim, kind, Hex::new(4, 6), LAST, form);
    sim.call_wave();
    let events = run(&mut sim, seconds);
    (sim, events, id)
}

fn when(events: &[Event], what: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| what(e)).count()
}

#[test]
fn a_storm_of_bullets_gets_faster_and_calms_down() {
    let (mut sim, _, id) = against(Tower::Pulse, ending(0, 0), Enemy::Shellback, 12, 0);
    let mut hottest = 0.0f32;
    for _ in 0..60 {
        run(&mut sim, 1);
        hottest = hottest.max(sim.tower(id).unwrap().heat);
    }
    assert!(hottest > 0.9, "{hottest}");
    sim.creatures.clear();
    run(&mut sim, 5);
    assert_eq!(sim.tower(id).unwrap().heat, 0.0);
}

#[test]
fn ricochets_jump_on() {
    let (_, events, _) = against(Tower::Pulse, ending(0, 1), Enemy::Crawler, 12, 40);
    assert!(when(&events, |e| matches!(e, Event::Bounced { .. })) > 10);
}

#[test]
fn white_heat_melts_armour_and_powder_kegs_blow_up() {
    let (mut sim, ..) = against(Tower::Pulse, ending(1, 0), Enemy::Shellback, 3, 0);
    let melts = (0..60).any(|_| {
        run(&mut sim, 1);
        sim.creatures.iter().any(|c| c.corroded > 0.0)
    });
    assert!(melts);
    let kegs = |form| {
        let (_, events, _) = against(Tower::Pulse, form, Enemy::Crawler, 20, 60);
        when(&events, |e| matches!(e, Event::Burst { .. }))
    };
    assert_eq!(kegs(ending(1, 0)), 0);
    assert!(kegs(ending(1, 1)) > 3);
}

#[test]
fn earthshakers_stun_and_bunker_busters_hurt_armour() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 8)]);
    sim.setup.strength = 50.0;
    put(&mut sim, Tower::Mortar, Hex::new(4, 6), LAST, ending(0, 0));
    sim.call_wave();
    let stunned = (0..40).any(|_| {
        run(&mut sim, 1);
        sim.creatures.iter().any(|c| c.stun > 0.0)
    });
    assert!(stunned);
    let dealt = |form, enemy| {
        let mut sim = field(0, vec![group(enemy, 1)]);
        sim.setup.strength = 1000.0;
        let id = put(&mut sim, Tower::Mortar, Hex::new(4, 6), LAST, form);
        sim.call_wave();
        run(&mut sim, 60);
        sim.tower(id).unwrap().dealt
    };
    assert!(dealt(ending(0, 1), Enemy::Shellback) > 2.0 * dealt(ending(0, 0), Enemy::Shellback));
}

#[test]
fn sleepers_lie_on_their_way_until_someone_comes() {
    let (mut sim, ..) = against(Tower::Mortar, ending(1, 1), Enemy::Shellback, 10, 0);
    let mut most = 0;
    for _ in 0..90 {
        run(&mut sim, 1);
        most = most.max(sim.mines.len());
    }
    assert!((1..=10).contains(&most), "{most}");
    let way = sim.field.way(sim.setup.map.entrances[0]);
    assert!(sim.mines.iter().all(|m| way.contains(&Hex::at(m.at))));
}

#[test]
fn a_wildfire_jumps_from_one_to_the_next() {
    let burning = |form| {
        let (mut sim, _, id) = against(Tower::Flamer, form, Enemy::Crawler, 14, 0);
        let mut far = false;
        for _ in 0..600 {
            sim.step();
            let t = sim.tower(id).unwrap();
            // (nobody walks on for longer than that with an ordinary fire)
            far |= sim.creatures.iter().any(|c| c.burn_time > 0.0 && !t.on.contains(&c.id) && c.at.distance(t.at) > t.stats.range + 0.6);
        }
        far
    };
    assert!(burning(ending(0, 1)));
}

#[test]
fn twin_walls_stand_apart() {
    let (sim, _, id) = against(Tower::Flamer, ending(1, 0), Enemy::Crawler, 1, 1);
    let t = sim.tower(id).unwrap();
    let (a, b) = (t.wall.unwrap().0, t.second_wall.unwrap().0);
    assert!(a.distance(b) > 0.9);
    let (sim, _, id) = against(Tower::Flamer, ending(1, 1), Enemy::Crawler, 1, 1);
    assert!(sim.tower(id).unwrap().second_wall.is_none());
}

#[test]
fn hellfire_and_eruptions_leave_the_ground_burning() {
    for (kind, form) in [(Tower::Rockets, ending(2, 0)), (Tower::Mortar, ending(2, 0))] {
        let (mut sim, ..) = against(kind, form, Enemy::Shellback, 6, 0);
        let burning = (0..60).any(|_| {
            run(&mut sim, 1);
            !sim.zones.is_empty()
        });
        assert!(burning, "{kind:?}");
    }
}

#[test]
fn hornets_choose_many_and_a_barrage_one() {
    let goals = |form| {
        let (mut sim, ..) = against(Tower::Rockets, form, Enemy::Shellback, 10, 0);
        let mut most = 0;
        for _ in 0..900 {
            sim.step();
            let mut goals: Vec<Hex> = sim.shots.iter().map(|s| Hex::at(s.goal)).collect();
            goals.sort_by_key(|h| (h.col, h.row));
            goals.dedup();
            most = most.max(goals.len());
        }
        most
    };
    assert!(goals(ending(0, 0)) > goals(ending(0, 1)));
}

#[test]
fn a_headhunter_goes_for_the_alpha_first() {
    let alpha = Group { enemy: Enemy::Crawler, count: 1, gap: 1.0, start: 3.0, entrance: 0, alpha: 8.0, breed: Breed::Leader };
    let mut wave = group(Enemy::Crawler, 6);
    wave.0.push(alpha);
    let mut sim = field(0, vec![wave]);
    sim.setup.strength = 100.0;
    let id = put(&mut sim, Tower::Rockets, Hex::new(4, 6), LAST, ending(1, 1));
    assert_eq!(sim.tower(id).unwrap().stats.ending, Some(Ending::Headhunter));
    sim.call_wave();
    let mut hit = false;
    for _ in 0..1800 {
        sim.step();
        let lead = sim.creatures.iter().find(|c| c.alpha > 1.0).map(|c| c.at);
        hit |= lead.is_some_and(|at| sim.shots.iter().any(|s| s.goal.distance(at) < 0.4));
    }
    assert!(hit);
}

/// One alpha of a kind, as strong as a hundred of it, and nobody else.
fn leader(enemy: Enemy, breed: Breed) -> Sim {
    let wave = Wave(vec![Group { enemy, count: 1, gap: 1.0, start: 0.0, entrance: 0, alpha: 10.0, breed }]);
    let mut sim = field(0, vec![wave]);
    sim.setup.strength = 10.0;
    sim.call_wave();
    let events = run(&mut sim, 2);
    assert!(events.contains(&Event::Boss(enemy, Some(breed))));
    sim
}

#[test]
fn alphas_differ_in_pace_and_armour() {
    let pace = |enemy, breed| leader(enemy, breed).creatures[0].pace;
    let plain = pace(Enemy::Crawler, Breed::Leader);
    for breed in [Breed::Plated, Breed::Brooding, Breed::Mending] {
        assert!(pace(Enemy::Crawler, breed) < plain, "{breed:?}");
    }
    assert!(pace(Enemy::Spore, Breed::Drifter) < 0.5);
    let armour = |breed| leader(Enemy::Shellback, breed).creatures[0].armour;
    assert!(armour(Breed::Plated) > armour(Breed::Leader) + 9.0);
}

#[test]
fn a_mending_alpha_heals_unless_it_burns() {
    let mut sim = leader(Enemy::Crawler, Breed::Mending);
    sim.creatures[0].health *= 0.5;
    let was = sim.creatures[0].health;
    run(&mut sim, 2);
    let then = sim.creatures[0].health;
    assert!(then > was * 1.05);
    sim.creatures[0].burn_time = 5.0;
    run(&mut sim, 2);
    assert!(sim.creatures[0].health <= then);
}

#[test]
fn a_brooding_alpha_lets_go_of_its_young_three_times() {
    let mut sim = leader(Enemy::Crawler, Breed::Brooding);
    let mut shed = 0;
    for part in [0.9, 0.7, 0.45, 0.2, 0.1] {
        sim.creatures[0].health = sim.creatures[0].most * part;
        shed += run(&mut sim, 1).iter().filter(|e| matches!(e, Event::Shed { .. })).count();
    }
    assert_eq!((shed, count(&sim, Enemy::Swarmling)), (3, 15));
    // they are no tougher than others of their wave
    let young = sim.creatures.iter().find(|c| c.kind == Enemy::Swarmling).unwrap();
    assert!(young.most < Enemy::Swarmling.spec().health * 11.0);
}

#[test]
fn bosses_have_a_strength_of_their_own() {
    let health = |bosses: f32, enemy, alpha| {
        let mut sim = Sim::new(Setup { bosses, waves: vec![Wave(vec![Group { alpha, ..group(enemy, 1).0[0].clone() }])], ..plain() });
        sim.call_wave();
        run(&mut sim, 1);
        sim.creatures[0].most
    };
    assert_eq!(health(0.5, Enemy::Titan, 1.0), 0.5 * health(1.0, Enemy::Titan, 1.0));
    assert_eq!(health(0.5, Enemy::Crawler, 8.0), 0.5 * health(1.0, Enemy::Crawler, 8.0));
    assert_eq!(health(0.5, Enemy::Crawler, 1.0), health(1.0, Enemy::Crawler, 1.0));
}

#[test]
fn every_sort_of_alpha_comes_early_and_no_level_has_only_one() {
    let sorts = |n: usize| {
        let waves = LEVELS[n].waves(n);
        let all = waves.iter().flat_map(|w| &w.0).filter(|g| g.alpha > 1.0).map(|g| (g.enemy, g.breed)).collect::<Vec<_>>();
        assert!(all.iter().all(|a| LEVELS[n].breeds().contains(&a.1)), "level {}", n + 1);
        for (enemy, breed) in &all {
            assert_eq!(*breed == Breed::Drifter, enemy.spec().flies, "{enemy:?} {breed:?} in level {}", n + 1);
        }
        all.into_iter().map(|a| a.1).collect::<Vec<_>>()
    };
    let early: Vec<Breed> = (0..10).flat_map(sorts).collect();
    assert!(BREEDS.iter().all(|b| early.contains(b)));
    for n in 7..LEVELS.len() {
        let mut found = sorts(n);
        let all = found.len();
        found.dedup();
        assert_eq!(found.len(), all, "twice the same in level {}", n + 1);
    }
    for b in BREEDS {
        assert!(!b.told().0.is_empty() && !b.told().1.is_empty());
    }
}

/// Of what everybody died, and whose it was.
fn deaths(events: &[Event]) -> Vec<(Harm, Option<Weapon>)> {
    events.iter().filter_map(|e| if let Event::Died { harm, by, .. } = e { Some((*harm, *by)) } else { None }).collect()
}

#[test]
fn the_dead_tell_which_tower_killed_them() {
    for kind in TOWERS.into_iter().filter(|t| *t != Tower::Relay) {
        let ends = endings(kind).into_iter().map(|f| (LAST, f));
        for (level, form) in [(1, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)].into_iter().chain(ends) {
            let enemy = if kind == Tower::Flak { Enemy::Spore } else { Enemy::Crawler };
            let mut sim = field(0, vec![group(enemy, 10)]);
            let id = put(&mut sim, kind, Hex::new(4, 6), level, form);
            sim.call_wave();
            let dead = deaths(&run(&mut sim, 60));
            let by = Weapon::of(sim.tower(id).unwrap());
            assert_eq!((by.path(), by.ending()), ((level >= TOP).then_some(path(form)), kind.ending(level, form)));
            assert!(dead.iter().all(|d| d.1 == Some(by)), "{kind:?} {level} {form}: {dead:?}");
            // (most of the cold only holds them)
            assert!(!dead.is_empty() || kind == Tower::Cryo, "{kind:?} {level} {form}");
            assert!(
                dead.iter().any(|d| d.0 == kind.spec().harm) || dead.is_empty() || kind.spec().harm == Harm::Shot,
                "{kind:?}: {dead:?}"
            );
        }
    }
}

/// A tower does its work until that has begun which goes on without it; then it is sold, and everybody is near death.
fn afterwards(kind: Tower, form: u8, level: u8, begun: impl Fn(&Sim) -> bool) -> (Vec<(Harm, Option<Weapon>)>, Weapon) {
    let mut sim = field(0, vec![group(Enemy::Crawler, 12)]);
    sim.setup.strength = 1e5;
    let id = put(&mut sim, kind, Hex::new(4, 6), level, form);
    let by = Weapon::of(sim.tower(id).unwrap());
    sim.call_wave();
    while !begun(&sim) {
        assert!(sim.ticks < 3000, "{kind:?} {form} never began");
        sim.step();
    }
    sim.sell(id);
    sim.events.clear();
    sim.creatures.iter_mut().for_each(|c| c.health = 0.5);
    (deaths(&run(&mut sim, 8)), by)
}

#[test]
fn what_works_on_after_a_tower_is_gone_is_still_its_own() {
    let burns = |sim: &Sim| sim.creatures.iter().any(|c| c.burn_time > 0.0);
    let lies = |sim: &Sim| sim.zones.iter().any(|z| sim.creatures.iter().any(|c| c.at.distance(z.at) < z.radius));
    let ill = |sim: &Sim| sim.creatures.iter().any(|c| c.poison_time > 0.0);
    let flies = |sim: &Sim| sim.shots.iter().any(|s| s.flown > 0.5);
    let on = |f: fn(&Creature) -> bool, n: usize| move |sim: &Sim| sim.creatures.iter().filter(|c| f(c)).count() >= n;
    type Works<'a> = &'a dyn Fn(&Sim) -> bool;
    let cases: [(&str, Tower, u8, u8, Harm, Works); 9] = [
        ("embers", Tower::Pulse, 1, TOP, Harm::Fire, &burns),
        ("the fire of a flamethrower", Tower::Flamer, 0, 1, Harm::Fire, &burns),
        ("a wildfire", Tower::Flamer, ending(0, 1), LAST, Harm::Fire, &on(|c| c.burn_time > 0.0, 4)),
        ("a lake of fire", Tower::Mortar, ending(2, 0), LAST, Harm::Fire, &lies),
        ("ground that burns", Tower::Rockets, ending(2, 0), LAST, Harm::Fire, &lies),
        ("a cloud", Tower::Toxin, 0, 1, Harm::Toxin, &lies),
        ("the plague", Tower::Toxin, 1, TOP, Harm::Toxin, &ill),
        ("a bomb in the air", Tower::Mortar, 0, 1, Harm::Blast, &flies),
        ("a rocket in the air", Tower::Rockets, 0, 1, Harm::Blast, &flies),
    ];
    for (what, kind, form, level, harm, begun) in cases {
        let (dead, by) = afterwards(kind, form, level, begun);
        assert!(!dead.is_empty(), "nobody died of {what}");
        assert!(dead.iter().all(|d| d.1 == Some(by)) && dead.iter().any(|d| d.0 == harm), "{what}: {dead:?}");
    }
}

#[test]
fn a_powder_keg_is_told_from_the_shots_and_the_fire_before_it() {
    let mut sim = field(0, vec![group(Enemy::Crawler, 20)]);
    // (so strong that its shots don't kill them before the fire spreads)
    sim.setup.strength = 10.0;
    put(&mut sim, Tower::Pulse, Hex::new(4, 6), LAST, ending(1, 1));
    sim.call_wave();
    let dead = deaths(&run(&mut sim, 60));
    let ends = |d: &(Harm, Option<Weapon>)| d.1.and_then(|w| w.ending()) == Some(Ending::PowderKeg);
    assert!(dead.iter().all(ends));
    assert!(dead.iter().any(|d| d.0 == Harm::Blast), "nobody was blown up: {dead:?}");
}

#[test]
fn the_burst_of_a_powder_keg_is_known_whoever_dealt_the_last_blow() {
    let keg = |e: &Event| matches!(e, Event::Burst { by: Some(Ending::PowderKeg), .. });
    let mut sim = field(0, vec![group(Enemy::Shellback, 6)]);
    put(&mut sim, Tower::Pulse, Hex::new(4, 6), LAST, ending(1, 1));
    sim.call_wave();
    while !sim.creatures.iter().any(|c| c.burn_time > 0.0) {
        assert!(sim.ticks < 3000 && !sim.events.iter().any(keg));
        sim.step();
    }
    sim.events.clear();
    let laser = Weapon { id: 99, kind: Tower::Laser, level: 1, form: 0 };
    let c = sim.creatures.iter_mut().find(|c| c.burn_time > 0.0).unwrap();
    (c.health, c.last, c.by) = (0.0, Harm::Energy, Some(laser));
    sim.step();
    assert!(deaths(&sim.events).iter().any(|d| d.1 == Some(laser)), "{:?}", sim.events);
    assert_eq!(sim.events.iter().filter(|e| keg(e)).count(), 1);
}

#[test]
fn mines_are_whose_they_were() {
    // those of the minelayer, and the bombs of a mortar that stayed where they fell
    for (kind, form, level) in [(Tower::Minelayer, 0, 1), (Tower::Mortar, ending(1, 1), LAST)] {
        let mut sim = field(0, vec![group(Enemy::Shellback, 10)]);
        sim.setup.strength = if kind == Tower::Mortar { 300.0 } else { 0.01 };
        let id = put(&mut sim, kind, Hex::new(4, 6), level, form);
        let by = Weapon::of(sim.tower(id).unwrap());
        sim.call_wave();
        while sim.mines.iter().all(|m| m.arming > 0.0) {
            assert!(sim.ticks < 3000, "{kind:?} laid none");
            sim.step();
        }
        // from here on it only lies there
        sim.shots.clear();
        sim.setup.perks = Perks::default();
        sim.events.clear();
        let mut dead = vec![];
        for _ in 0..3000 {
            sim.towers[0].out = 1.0;
            let goes_off = sim.mines.len();
            sim.creatures.iter_mut().for_each(|c| c.health = c.health.min(0.5));
            sim.step();
            let now = deaths(&std::mem::take(&mut sim.events));
            assert!(now.is_empty() || sim.mines.len() < goes_off);
            dead.extend(now);
        }
        assert!(!dead.is_empty() && dead.iter().all(|d| *d == (Harm::Blast, Some(by))), "{kind:?}: {dead:?}");
    }
}

#[test]
fn the_lance_has_no_tower() {
    let perks = Perks { powers: [3; 4], ..Perks::default() };
    let mut sim = Sim::new(Setup { waves: vec![group(Enemy::Crawler, 6)], perks, ..plain() });
    sim.call_wave();
    run(&mut sim, 4);
    sim.charge = [0.0; 4];
    let at = sim.creatures[2].at;
    assert!(sim.power(Power::Lance, at));
    let dead = deaths(&run(&mut sim, 3));
    assert!(!dead.is_empty() && dead.iter().all(|d| *d == (Harm::Blast, None)), "{dead:?}");
}

/// On the range every tower does what it does in all its forms, over and over, and nobody dies of it.
#[test]
fn every_tower_works_on_the_range() {
    let far = Hex::new(240, 0);
    for t in TOWERS {
        let mut sim = Sim::range(setup(0, Perks::default()), t, far);
        let forms = (1..TOP).map(|l| (l, 0)).chain((0..3).map(|p| (TOP, p)));
        let ends = (0..3u8).flat_map(|p| (0..t.spec().ends[p as usize].len() as u8).map(move |e| (LAST, ending(p, e))));
        for (level, form) in forms.chain(ends) {
            sim.becomes(level, form);
            // (the slowest takes six seconds for each of its rockets)
            for part in 0..3 {
                let mut works = false;
                for _ in 0..(8.5 / DT) as u32 {
                    sim.events.clear();
                    sim.step();
                    works |= !sim.towers[0].on.is_empty() || sim.drones.iter().any(|d| d.shot);
                    works |= sim.events.iter().any(|e| matches!(e, Event::Fired { .. } | Event::Ray { .. } | Event::Arc { .. }));
                    assert!(!sim.events.iter().any(|e| matches!(e, Event::Died { .. } | Event::Won | Event::Lost)));
                }
                assert!(works || t == Tower::Relay, "{t:?} {level} {form} does nothing in part {part}");
            }
            assert!(sim.creatures.len() == 3 && sim.creatures.iter().all(|c| c.health > 0.0), "{t:?} {level} {form}");
        }
    }
}
