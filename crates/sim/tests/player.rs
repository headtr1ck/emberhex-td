//! What the player does: building, selling, aiming, calling waves, powers, and what it earns.

use game3_sim::bot::{expect, play_carelessly};
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::{Enemy, Harm, TOP, TOWERS, Tower};
use game3_sim::levels::{LEVELS, cinders, setup, setup_endless};
use game3_sim::map::{COLS, Cell, Map, ROWS, hex_of, index};
use game3_sim::maps;
use game3_sim::perks::{MASTERY, Perks, RANKS, THIRD};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};
use game3_sim::sim::{AIMS, Aim, Breed, CONDENSED, Event, Group, INTEGRITY, Phase, REFUND, Refusal, Setup, Sim, Wave};

fn field(waves: Vec<Wave>) -> Sim {
    Sim::new(Setup {
        map: maps::load(0),
        waves,
        strength: 1.0,
        each: vec![],
        bosses: 1.0,
        rise: (0, 1.0),
        few: 12,
        carriers: vec![],
        ember: 10_000,
        perks: Perks::default(),
    })
}

fn one(enemy: Enemy, start: f32) -> Group {
    Group { enemy, count: 1, gap: 1.0, start, entrance: 0, alpha: 1.0, breed: Breed::Leader }
}

fn group(enemy: Enemy, count: u32) -> Wave {
    Wave(vec![Group { count, gap: 0.5, ..one(enemy, 0.0) }])
}

fn run(sim: &mut Sim, seconds: u32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..seconds * 30 {
        sim.step();
        all.append(&mut sim.events);
    }
    all
}

fn top(sim: &mut Sim, kind: Tower, hex: Hex, form: u8) -> u32 {
    sim.setup.perks.mastery[kind as usize] = THIRD;
    let id = sim.build(kind, hex).unwrap();
    (1..TOP).for_each(|_| sim.better(id, form).unwrap());
    id
}

const BESIDE: Hex = Hex { col: 4, row: 2 };
const LATER: Hex = Hex { col: 4, row: 6 };

#[test]
fn building_is_refused_for_the_right_reason() {
    let mut sim = field(vec![group(Enemy::Crawler, 1)]);
    let of = |cell| (0..sim.setup.map.cells.len()).map(hex_of).find(|h| sim.setup.map.cell(*h) == Some(cell)).unwrap();
    assert_eq!(sim.room(Hex::new(-1, 0)), Err(Refusal::NotHere));
    assert_eq!(sim.room(of(Cell::Reactor)), Err(Refusal::NotHere));
    let id = sim.build(Tower::Pulse, BESIDE).unwrap();
    assert_eq!(sim.build(Tower::Pulse, BESIDE), Err(Refusal::Taken));
    sim.ember = sim.price(Tower::Pulse, 1) - 1;
    assert_eq!(sim.build(Tower::Pulse, LATER), Err(Refusal::TooDear));
    sim.ember = sim.price(Tower::Pulse, 2) - 1;
    assert_eq!(sim.better(id, 0), Err(Refusal::TooDear));
    assert_eq!(sim.better(id + 1000, 0), Err(Refusal::NotHere));
    assert_eq!((sim.towers.len(), sim.tower(id).unwrap().level), (1, 1), "nothing changed");
}

#[test]
fn selling_gives_back_what_is_fair_and_takes_the_mines_along() {
    let mut sim = field(vec![group(Enemy::Spore, 1), group(Enemy::Spore, 1)]);
    let id = sim.build(Tower::Minelayer, BESIDE).unwrap();
    let price = sim.price(Tower::Minelayer, 1);
    assert_eq!(sim.worth(id), price);
    sim.call_wave();
    run(&mut sim, 5);
    assert!(!sim.mines.is_empty());
    assert_eq!(sim.worth(id), (price as f32 * REFUND) as u32);
    let before = sim.ember;
    sim.sell(id);
    assert_eq!((sim.ember, sim.towers.len(), sim.mines.len()), (before + (price as f32 * REFUND) as u32, 0, 0));
    sim.sell(id);
    assert_eq!(sim.ember, before + (price as f32 * REFUND) as u32, "only once");
    assert_eq!(sim.worth(id), 0);
}

#[test]
fn towers_shoot_at_whom_they_are_told() {
    // a weak one ahead, a strong one behind, both in reach
    let first_hurt = |aim: Aim| {
        let mut sim = field(vec![Wave(vec![one(Enemy::Crawler, 0.0), one(Enemy::Shellback, 0.4)])]);
        sim.setup.strength = 100.0;
        let id = sim.build(Tower::Railgun, Hex::new(4, 3)).unwrap();
        sim.aim(id, aim);
        sim.aim(id + 1000, Aim::Closest);
        assert_eq!(sim.tower(id).unwrap().aim, aim);
        sim.towers[0].out = 3.0;
        sim.call_wave();
        for _ in 0..30 * 20 {
            sim.step();
            if let Some(c) = sim.creatures.iter().find(|c| c.health < c.most) {
                return Some(c.kind);
            }
        }
        None
    };
    assert_eq!(first_hurt(Aim::First), Some(Enemy::Crawler));
    assert_eq!(first_hurt(Aim::Last), Some(Enemy::Shellback));
    assert_eq!(first_hurt(Aim::Strongest), Some(Enemy::Shellback));
    assert!(first_hurt(Aim::Closest).is_some());
    assert_eq!(AIMS.map(|a| a.0), [Aim::First, Aim::Last, Aim::Strongest, Aim::Closest]);
}

#[test]
fn a_wave_can_only_be_called_when_the_last_one_is_out() {
    let mut sim = field(vec![group(Enemy::Crawler, 10), group(Enemy::Crawler, 1)]);
    sim.call_wave();
    run(&mut sim, 1);
    assert!(!sim.can_call(), "they are still coming");
    sim.call_wave();
    assert_eq!(sim.wave, 1);
    run(&mut sim, 5);
    sim.call_wave();
    assert_eq!((sim.wave, sim.can_call()), (2, false));
}

#[test]
fn a_wave_knows_its_length_and_its_creatures() {
    let wave = Wave(vec![Group { count: 5, gap: 2.0, ..one(Enemy::Crawler, 1.0) }, one(Enemy::Mender, 4.0), one(Enemy::Crawler, 3.0)]);
    assert_eq!(wave.length(), 9.0);
    assert_eq!((wave.count(Enemy::Crawler), wave.count(Enemy::Mender), wave.count(Enemy::Titan)), (6, 1, 0));
    assert_eq!(Wave::default().length(), 0.0);
}

#[test]
fn stars_ask_for_a_whole_reactor_and_then_for_few_towers() {
    let mut sim = field(vec![group(Enemy::Crawler, 1)]);
    assert_eq!((sim.stars(), sim.held()), (0, 0));
    sim.phase = Phase::Won;
    for (lost, towers, stars) in [(0, 1, 3), (0, 12, 3), (0, 13, 2), (1, 1, 1), (19, 13, 1)] {
        sim.integrity = INTEGRITY - lost;
        sim.stood = towers;
        assert_eq!(sim.stars(), stars, "{lost} lost with {towers} towers");
    }
    sim.phase = Phase::Lost;
    assert_eq!(sim.stars(), 0);
    let ticks = sim.ticks;
    sim.step();
    assert_eq!(sim.ticks, ticks, "it is over");
}

#[test]
fn surge_and_aegis_last_as_long_as_they_say() {
    let mut sim = field(vec![group(Enemy::Titan, 1)]);
    sim.setup.perks.powers = [1; 4];
    assert!(!sim.power_ready(Power::Surge), "not before the first wave");
    sim.call_wave();
    sim.charge = [0.0; 4];
    assert!(sim.power(Power::Surge, Pos::default()) && sim.power(Power::Aegis, Pos::default()));
    assert_eq!((sim.surge, sim.aegis), (Power::Surge.time(1), Power::Aegis.time(1)));
    run(&mut sim, Power::Surge.time(1) as u32 - 1);
    assert!(sim.surge > 0.0 && sim.aegis > 0.0);
    run(&mut sim, 3);
    assert_eq!((sim.surge, sim.aegis), (0.0, 0.0));
}

#[test]
fn powers_grow_with_their_rank_and_have_a_price() {
    for p in POWERS {
        for rank in 1..POWER_RANKS {
            let (a, b) = (rank, rank + 1);
            assert!(p.time(b) >= p.time(a) && p.radius(b) >= p.radius(a) && p.strength(b) >= p.strength(a), "{p:?}");
            assert!(p.time(b) > p.time(a) || p.radius(b) > p.radius(a), "{p:?} {rank} brings nothing");
        }
        assert_eq!(p.radius(1) > 0.0, p.spec().aimed, "{p:?}");
    }
    assert!(Power::Lance.strength(2) > Power::Lance.strength(1) && Power::Surge.strength(2) > Power::Surge.strength(1));
    assert_eq!((Power::Stasis.strength(1), Power::Aegis.strength(1)), (0.0, 0.0));
    let prices: Vec<Option<u32>> = (0..=POWER_RANKS).map(Power::price).collect();
    assert_eq!(prices, [Some(5), Some(5), Some(10), Some(20), None]);
}

#[test]
fn a_condenser_gathers_ember_with_each_wave() {
    let mut sim = field(vec![group(Enemy::Crawler, 1)]);
    let id = top(&mut sim, Tower::Relay, BESIDE, 2);
    let before = sim.ember;
    sim.call_wave();
    assert_eq!(sim.ember, before + CONDENSED);
    assert!(sim.events.contains(&Event::Gathered { tower: id, ember: CONDENSED }));
}

#[test]
fn the_third_cryo_form_hurts_all_round_it() {
    let mut sim = field(vec![group(Enemy::Crawler, 5)]);
    let id = top(&mut sim, Tower::Cryo, BESIDE, 2);
    sim.call_wave();
    run(&mut sim, 30);
    assert!(sim.tower(id).unwrap().dealt > 0.0);
}

#[test]
fn drones_stay_at_home_while_their_pad_is_out() {
    let mut sim = field(vec![group(Enemy::Titan, 1)]);
    sim.setup.strength = 100.0;
    sim.build(Tower::Dronepad, Hex::new(4, 3)).unwrap();
    sim.call_wave();
    let mut busy = false;
    for _ in 0..30 * 30 {
        sim.step();
        busy = sim.drones.iter().any(|d| d.target.is_some());
        if busy {
            break;
        }
    }
    assert!(busy, "they never found the titan");
    sim.towers[0].out = 2.0;
    sim.step();
    assert!(sim.drones.iter().all(|d| d.target.is_none() && !d.shot));
}

#[test]
fn the_strongest_are_worth_the_most_research() {
    let perks = Perks { ranks: [RANKS; 10], ..Perks::default() };
    let plain = Perks::default();
    for harm in [Harm::Shot, Harm::Blast, Harm::Energy, Harm::Fire, Harm::Toxin] {
        assert_eq!(plain.damage(harm), 1.0);
        assert!(perks.damage(harm) > 1.15, "{harm:?}");
    }
    assert!(perks.range() > 1.0 && perks.hold() > 1.0 && perks.ember() > 1.0);
    assert_eq!((perks.ember_at_start(), perks.integrity()), (75, 5));
    assert_eq!((perks.price_of(100), plain.price_of(100)), (90, 100));
    assert_eq!((plain.spent(0), perks.spent(0)), (0, 15));
    assert_eq!((plain.price(0), Perks { ranks: [2; 10], ..plain.clone() }.price(0), perks.price(0)), (Some(1), Some(3), None));
    let sim = Sim::new(setup(0, perks));
    assert_eq!((sim.integrity, sim.ember), (INTEGRITY + 5, LEVELS[0].ember + 75));
}

#[test]
fn mastery_opens_the_third_form() {
    let mut perks = Perks::default();
    for known in 0..=MASTERY {
        perks.mastery[Tower::Laser as usize] = known;
        assert_eq!((perks.mastered(Tower::Laser), perks.forms(Tower::Laser)), (known, if known >= THIRD { 3 } else { 2 }));
    }
    assert_eq!(perks.forms(Tower::Pulse), 2);
}

#[test]
fn cinders_reward_going_on_winning_and_new_levels() {
    assert_eq!(cinders(0, 0, false, false), 0);
    let plain = cinders(0, 10, false, false);
    assert!(plain > 0);
    assert!(cinders(0, 11, false, false) > plain);
    assert!(cinders(60, 10, false, false) > plain);
    assert!(cinders(0, 10, true, false) > plain);
    assert!(cinders(0, 10, true, true).abs_diff(2 * cinders(0, 10, true, false)) <= 1);
}

#[test]
fn levels_and_maps_have_names_and_ways() {
    for l in LEVELS {
        assert!(!l.map_name().is_empty() && !l.name.is_empty());
    }
    let open: Vec<bool> = LEVELS.iter().map(|l| maps::load(l.map).is_open()).collect();
    assert!(open.contains(&true) && open.contains(&false), "both kinds of mission are there");
    assert_eq!((index(Hex::new(COLS, 0)), index(Hex::new(0, ROWS)), index(Hex::new(1, 1))), (None, None, Some(COLS as usize + 1)));
}

const DRAWN: [&str; ROWS as usize] = {
    let mut rows = ["#########"; ROWS as usize];
    rows[0] = "####S####";
    rows[1] = "####R####";
    rows
};

#[test]
fn a_map_is_read_as_it_is_drawn() {
    let map = Map::read(&DRAWN);
    assert_eq!((map.entrances, map.reactor), (vec![Hex::new(4, 0)], Hex::new(4, 1)));
}

#[test]
#[should_panic(expected = "no such cell: ?")]
fn a_map_with_a_strange_sign_is_refused() {
    let mut rows = DRAWN;
    rows[5] = "####?####";
    Map::read(&rows);
}

#[test]
#[should_panic(expected = "no way from")]
fn a_map_without_a_way_is_refused() {
    let mut rows = DRAWN;
    (rows[1], rows[9]) = ("#########", "####R####");
    let map = Map::read(&rows);
    Sim::new(Setup {
        map,
        waves: vec![],
        strength: 1.0,
        each: vec![],
        bosses: 1.0,
        rise: (0, 1.0),
        few: 12,
        carriers: vec![],
        ember: 0,
        perks: Perks::default(),
    });
}

#[test]
fn endless_missions_grow_stronger_with_every_wave_beyond_the_level() {
    let s = setup_endless(3, Perks::default());
    assert_eq!(s.rise.0, LEVELS[3].waves - 1, "the first wave beyond is stronger already");
    assert!(s.rise.1 > 1.0 && s.waves.len() > LEVELS[3].waves);
}

#[test]
fn a_careless_player_does_worse_with_worse_luck_but_always_the_same() {
    let play = |seed| {
        let sim = play_carelessly(setup(0, Perks::default()), &[Tower::Pulse, Tower::Mortar], seed);
        assert_ne!(sim.phase, Phase::Fighting);
        assert!(sim.towers.iter().all(|t| matches!(t.kind, Tower::Pulse | Tower::Mortar)) && !sim.towers.is_empty());
        (sim.ticks, sim.killed, sim.integrity)
    };
    assert_eq!(play(1), play(1));
    // (two may do the same by chance)
    assert!((2..7).any(|seed| play(seed) != play(1)));
}

#[test]
fn the_scripted_player_expects_more_of_better_towers() {
    let sim = field(vec![group(Enemy::Crawler, 10)]);
    for kind in TOWERS {
        let harm = |level| expect(&sim, (kind, level, 0, BESIDE), Enemy::Shellback, 10, 5.0, 1.0);
        if kind.spec().harm != Harm::Energy || !matches!(kind, Tower::Relay | Tower::Cryo) {
            assert!(harm(TOP) >= harm(1), "{kind:?}");
        }
    }
    let boss = expect(&sim, (Tower::Railgun, TOP, 0, BESIDE), Enemy::Titan, 1, 1.0, 1.0);
    assert!(boss > 0.0);
}
