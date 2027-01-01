//! How creatures get on with each other on their way: when each kind arrives, alone and in company, and
//! how much of the time one body is inside of another.
//!
//! `cargo run --release -p game3-sim --example crowd`

use std::collections::HashMap;

use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, Tower};
use game3_sim::levels::{LEVELS, setup};
use game3_sim::map::Cell;
use game3_sim::maps::{self, MAPS};
use game3_sim::perks::Perks;
use game3_sim::sim::{Breed, Creature, Group, Phase, Setup, Sim, Wave};

/// How deep two bodies are in each other: 0 where they only touch, 1 where they are in one place.
fn depth(a: &Creature, b: &Creature) -> f32 {
    let (p, q) = (a.body(), b.body());
    let was =
        |c: &Creature, k: f32| if std::env::var("WAS").is_ok() { k / c.body().scale * if c.alpha > 1.0 { 1.75 } else { 1.0 } } else { k };
    let d = b.at - a.at;
    let way = (a.way + b.way).unit();
    let (u, v) = (d.dot(way.across()) / (was(a, p.flank) + was(b, q.flank)), d.dot(way) / (was(a, p.head) + was(b, q.head)));
    1.0 - u.hypot(v)
}

/// From this height on it is on somebody's back.
const CLIMBS: f32 = 0.12;

#[derive(Default)]
struct Told {
    arrived: HashMap<Enemy, (u32, u32)>,
    last: u32,
    pairs: [u32; 3],
    seen: u32,
    over: u32,
    off: u32,
}

fn watch(mut sim: Sim) -> Told {
    let mut told = Told::default();
    let mut from: HashMap<u32, (Enemy, u32)> = HashMap::new();
    sim.setup.strength = 1e9;
    (sim.integrity, sim.most_integrity) = (1_000_000, 1_000_000);
    sim.call_wave();
    while sim.phase == Phase::Fighting {
        sim.step();
        sim.events.clear();
        for c in &sim.creatures {
            from.entry(c.id).or_insert((c.kind, sim.ticks));
        }
        from.retain(|id, (kind, since)| {
            let here = sim.creatures.iter().any(|c| c.id == *id);
            if !here {
                let sum = told.arrived.entry(*kind).or_default();
                (sum.0, sum.1) = (sum.0 + 1, sum.1 + sim.ticks - *since);
                told.last = sim.ticks;
            }
            here
        });
        let all: Vec<&Creature> = sim.creatures.iter().filter(|c| !c.under).collect();
        for (i, a) in all.iter().enumerate() {
            told.seen += 1;
            told.over += u32::from(a.over > CLIMBS);
            if !a.spec().flies && (!sim.setup.map.cell(Hex::at(a.at)).is_some_and(Cell::walkable) || sim.tower_at(Hex::at(a.at)).is_some())
            {
                told.off += 1;
            }
            // whoever has only just come is still sorting itself out
            let old = |c: &Creature| c.whole - c.left > 2.0;
            let deepest = all[i + 1..]
                .iter()
                .filter(|b| a.spec().flies == b.spec().flies && a.at.distance(b.at) < 2.5 && old(a) && old(b))
                .filter(|b| a.over.max(b.over) < CLIMBS)
                .map(|b| depth(a, b))
                .fold(0.0, f32::max);
            for (k, least) in [0.1, 0.3, 0.6].into_iter().enumerate() {
                told.pairs[k] += u32::from(deepest > least);
            }
        }
        assert!(sim.ticks < 30 * 600, "somebody is stuck: {:?}", sim.creatures.iter().map(|c| (c.kind, c.at)).collect::<Vec<_>>());
    }
    told
}

fn group(enemy: Enemy, count: u32, gap: f32, start: f32, entrance: usize, alpha: f32) -> Group {
    Group { enemy, count, gap, start, entrance, alpha, breed: Breed::Leader }
}

fn field(map: usize, wave: Vec<Group>) -> Sim {
    Sim::new(Setup {
        map: maps::load(map),
        waves: vec![Wave(wave)],
        few: 12,
        carriers: vec![],
        ember: 100_000,
        each: vec![],
        rise: (0, 1.0),
        strength: 1.0,
        bosses: 1.0,
        perks: Perks::default(),
    })
}

fn say(name: &str, sim: Sim) {
    let t = watch(sim);
    let mut kinds: Vec<_> = t.arrived.iter().map(|(k, (n, sum))| (*k as usize, *n, *sum as f32 / *n as f32 / 30.0)).collect();
    kinds.sort_by_key(|k| k.0);
    let kinds: Vec<String> = kinds.iter().map(|(k, n, s)| format!("{}x{} {:.2}", n, ENEMIES[*k].spec().id, s)).collect();
    let part = |k: usize| 100.0 * t.pairs[k] as f32 / t.seen as f32;
    let over = 100.0 * t.over as f32 / t.seen as f32;
    println!(
        "{name:34} {:5.1} % {:5.1} % {:5.1} % over {over:4.1} % off {} last {:6.2} | {}",
        part(0),
        part(1),
        part(2),
        t.off,
        t.last as f32 / 30.0,
        kinds.join(", ")
    );
}

fn main() {
    use Enemy::*;
    println!("(in: how often a body is a tenth, a third, two thirds inside another; then seconds to arrive)");
    let ways = [(0, "canyon"), (2, "hairpin"), (1, "open"), (3, "fork")];
    for (map, name) in ways {
        let alone = ENEMIES.map(|kind| (kind, watch(field(map, vec![group(kind, 1, 1.0, 0.0, 0, 1.0)]))));
        let alone = alone.map(|(kind, t)| format!("{} {:.2}", kind.spec().id, t.arrived[&kind].1 as f32 / 30.0));
        println!("{name}: alone | {}", alone.join(", "));
        say(&format!("{name}: alpha alone"), field(map, vec![group(Shellback, 1, 1.0, 0.0, 0, 4.0)]));
        say(&format!("{name}: single file"), field(map, vec![group(Crawler, 20, 0.9, 0.0, 0, 1.0)]));
        say(&format!("{name}: tight file"), field(map, vec![group(Crawler, 30, 0.45, 0.0, 0, 1.0)]));
        say(&format!("{name}: 90 swarmlings"), field(map, vec![group(Swarmling, 90, 0.11, 0.0, 0, 1.0)]));
        say(
            &format!("{name}: fast behind slow"),
            field(
                map,
                vec![group(Shellback, 8, 2.0, 0.0, 0, 1.0), group(Skitterer, 20, 0.7, 6.0, 0, 1.0), group(Crawler, 15, 0.9, 5.0, 0, 1.0)],
            ),
        );
        say(
            &format!("{name}: slow kinds"),
            field(map, vec![group(Shellback, 8, 2.0, 0.0, 0, 1.0), group(Magmite, 8, 2.0, 1.0, 0, 1.0), group(Brood, 8, 2.4, 2.0, 0, 1.0)]),
        );
        say(
            &format!("{name}: boss with escorts"),
            field(
                map,
                vec![
                    group(Titan, 1, 1.0, 0.0, 0, 1.0),
                    group(Shellback, 4, 1.5, 0.5, 0, 1.0),
                    group(Mender, 4, 1.5, 1.0, 0, 1.0),
                    group(Skitterer, 14, 0.5, 8.0, 0, 1.0),
                ],
            ),
        );
        say(
            &format!("{name}: alpha with escorts"),
            field(
                map,
                vec![group(Shellback, 1, 1.0, 0.0, 0, 4.0), group(Crawler, 16, 0.6, 1.0, 0, 1.0), group(Swarmling, 40, 0.15, 6.0, 0, 1.0)],
            ),
        );
        say(
            &format!("{name}: flyers"),
            field(map, vec![group(Queen, 1, 1.0, 0.0, 0, 1.0), group(Manta, 14, 0.5, 2.0, 0, 1.0), group(Spore, 20, 0.4, 1.0, 0, 1.0)]),
        );
    }
    for map in [3, 7] {
        let two =
            |e| vec![group(Crawler, 20, 0.6, 0.0, e, 1.0), group(Swarmling, 40, 0.15, 3.0, e, 1.0), group(Shellback, 4, 2.0, 0.0, e, 1.0)];
        say(&format!("{}: two ways meet", MAPS[map].name), field(map, [two(0), two(1)].concat()));
    }
    // a maze of walls with one gap each, at the other end every time
    let mut sim = field(
        1,
        vec![
            group(Crawler, 20, 0.6, 0.0, 0, 1.0),
            group(Swarmling, 60, 0.15, 3.0, 0, 1.0),
            group(Shellback, 5, 2.0, 0.0, 0, 1.0),
            group(Skitterer, 20, 0.5, 8.0, 0, 1.0),
        ],
    );
    for row in [4, 6, 8, 10, 12] {
        for col in 0..8 {
            let _ = sim.build(Tower::Relay, Hex::new(if row % 4 == 0 { col } else { col + 1 }, row));
        }
    }
    say("open: a maze", sim);
    for level in [34, 48, 70] {
        let mut s = setup(level - 1, Perks::default());
        s.waves = s.waves.split_off(s.waves.len() - 1);
        say(&format!("level {level} {}: last wave", LEVELS[level - 1].name), Sim::new(s));
    }
}
