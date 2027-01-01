//! How creatures get past each other and past the walls: nobody leaves the way, nobody is stuck, and
//! those who had time to sort themselves out don't walk inside each other.

use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, Tower};
use game3_sim::map::{Cell, hex_of};
use game3_sim::maps::{self, MAPS};
use game3_sim::perks::Perks;
use game3_sim::sim::{Breed, Creature, DT, Group, Phase, Refusal, Setup, Sim, TUNNEL, WALL, Wave};

use Enemy::*;

fn group(enemy: Enemy, count: u32, gap: f32, start: f32) -> Group {
    Group { enemy, count, gap, start, entrance: 0, alpha: 1.0, breed: Breed::Leader }
}

/// Nobody dies here, and nobody is lost for it.
fn field(map: usize, groups: Vec<Group>) -> Sim {
    let (waves, perks) = (vec![Wave(groups)], Perks::default());
    let mut sim = Sim::new(Setup {
        map: maps::load(map),
        waves,
        strength: 1e9,
        bosses: 1.0,
        each: vec![],
        rise: (0, 1.0),
        few: 12,
        carriers: vec![],
        ember: 100_000,
        perks,
    });
    (sim.integrity, sim.most_integrity) = (1_000_000, 1_000_000);
    sim
}

/// Plays until all are through, and calls `look` after each step.
fn play(sim: &mut Sim, mut look: impl FnMut(&Sim)) -> u32 {
    if sim.phase == Phase::Before {
        sim.call_wave();
    }
    while sim.phase == Phase::Fighting {
        assert!(sim.ticks < 30 * 400, "stuck: {:?}", sim.creatures.iter().map(|c| (c.kind, c.at)).collect::<Vec<_>>());
        sim.step();
        look(sim);
    }
    sim.ticks
}

/// How deep two bodies are in each other: 0 where they touch, 1 where they are in one place.
fn depth(a: &Creature, b: &Creature) -> f32 {
    let (p, q, d, way) = (a.body(), b.body(), b.at - a.at, (a.way + b.way).unit());
    1.0 - (d.dot(way.across()) / (p.flank + q.flank)).hypot(d.dot(way) / (p.head + q.head))
}

/// How much of the time a creature is deeper in another than this. Who has just come still sorts itself out,
/// and who climbs over another is above it.
fn inside(sim: &mut Sim, least: f32) -> f32 {
    let (mut all, mut deep) = (0, 0);
    play(sim, |sim| {
        let there: Vec<_> = sim.creatures.iter().filter(|c| c.whole - c.left > 3.0 && c.over < 0.12).collect();
        all += there.len();
        deep += there.iter().filter(|a| there.iter().any(|b| b.id != a.id && depth(a, b) > least)).count();
    });
    deep as f32 / all as f32
}

/// No wall and no tower has any part of a body in it, but for what may be a little over the edge.
fn on_its_way(sim: &Sim) {
    let map = &sim.setup.map;
    let shut = |h: Hex| !map.cell(h).is_some_and(Cell::walkable) || sim.tower_at(h).is_some();
    // (in the mouth of its cave there are no walls yet)
    let inside = |c: &&Creature| !c.spec().flies && map.cell(c.here) != Some(Cell::Entrance);
    for c in sim.creatures.iter().filter(inside) {
        let at = Hex::at(c.at);
        assert!(!shut(at), "{:?} is in a wall at {:?}", c.kind, c.at);
        let legs = c.body().legs.min(WALL);
        for wall in at.neighbours().into_iter().filter(|h| shut(*h)) {
            let far = wall.centre().distance(c.at);
            assert!(far > 0.866 - WALL + legs - 0.03, "{:?} at {:?} has its legs in {wall:?}: {far}", c.kind, c.at);
        }
    }
}

#[test]
fn nobody_in_a_queue_walks_inside_another() {
    for map in [0, 1, 2] {
        for (groups, least, most) in [
            (vec![group(Crawler, 20, 0.9, 0.0)], 0.05, 0.0),
            (vec![group(Crawler, 30, 0.45, 0.0)], 0.3, 0.0),
            (vec![group(Shellback, 8, 1.6, 0.0)], 0.15, 0.0),
            (vec![group(Swarmling, 90, 0.11, 0.0)], 0.3, 0.03),
            (vec![group(Swarmling, 90, 0.22, 0.0)], 0.2, 0.01),
        ] {
            let who = groups[0].clone();
            let part = inside(&mut field(map, groups), least);
            assert!(part <= most, "map {map}, {who:?}: {:.1} % deeper than {least}", part * 100.0);
        }
    }
}

#[test]
fn fast_ones_get_past_slow_ones_without_delay() {
    for map in [0, 1] {
        let alone = play(&mut field(map, vec![group(Skitterer, 1, 1.0, 0.0)]), |_| {}) as f32;
        let mut sim = field(map, vec![group(Shellback, 6, 2.0, 0.0), group(Skitterer, 8, 0.7, 12.0)]);
        let (mut since, mut last, mut over) = (vec![], 0, false);
        let part = {
            let look = |sim: &Sim| {
                for c in sim.creatures.iter().filter(|c| c.kind == Skitterer) {
                    if !since.contains(&c.id) {
                        since.push(c.id);
                    }
                    last = sim.ticks;
                    over |= c.over > 0.2;
                }
            };
            play(&mut sim, look);
            last as f32 - (12.0 + 0.7 * 7.0) * 30.0
        };
        assert_eq!(since.len(), 8);
        assert!(part < alone * 1.08, "map {map}: {part} instead of {alone}");
        // in a canyon full of shells there is only the way over them
        assert!(over || map == 1);
    }
    assert!(inside(&mut field(0, vec![group(Shellback, 6, 2.0, 0.0), group(Skitterer, 8, 0.7, 12.0)]), 0.3) < 0.02);
}

#[test]
fn everybody_stays_on_the_way_and_arrives_on_every_map() {
    for map in 0..MAPS.len() {
        let mut groups = vec![
            group(Crawler, 12, 0.5, 0.0),
            group(Swarmling, 30, 0.12, 2.0),
            group(Skitterer, 10, 0.4, 5.0),
            group(Shellback, 3, 1.5, 0.0),
            group(Mender, 3, 1.5, 1.0),
            group(Brood, 2, 2.0, 1.0),
            group(Titan, 1, 1.0, 3.0),
            Group { alpha: 4.0, ..group(Magmite, 1, 1.0, 4.0) },
            Group { alpha: 4.0, ..group(Swarmling, 1, 1.0, 4.0) },
        ];
        let doors = maps::load(map).entrances.len();
        groups.extend(groups.clone().into_iter().map(|g| Group { entrance: 1 % doors, ..g }));
        let mut sim = field(map, groups);
        play(&mut sim, on_its_way);
        assert_eq!(sim.killed, 0);
        assert!(sim.creatures.is_empty());
    }
}

#[test]
fn alone_each_takes_as_long_as_its_way_is() {
    for kind in ENEMIES.into_iter().filter(|e| !e.spec().flies && !matches!(e, Burrower | Hollow)) {
        for map in [0, 1] {
            let mut sim = field(map, vec![group(kind, 1, 1.0, 0.0)]);
            let whole = TUNNEL + f32::from(sim.field.steps(sim.setup.map.entrances[0]).unwrap());
            let time = play(&mut sim, on_its_way) as f32 * DT;
            assert!((time / (whole / kind.spec().speed) - 1.0).abs() < 0.03, "{kind:?} on {map}: {time}");
        }
    }
}

#[test]
fn an_alpha_is_larger_than_its_kind_and_fits_into_a_canyon() {
    for kind in ENEMIES.into_iter().filter(|e| !e.spec().boss) {
        let mut sim = field(0, vec![Group { alpha: 4.0, ..group(kind, 1, 1.0, 0.0) }]);
        sim.call_wave();
        sim.step();
        let (alpha, own) = (sim.creatures[0].body(), kind.body());
        assert!(alpha.scale > own.scale * 1.25, "{kind:?} is hardly larger as an alpha");
        assert!(kind.spec().flies || alpha.legs < WALL + 0.07, "{kind:?} is too wide as an alpha");
    }
}

#[test]
fn whoever_is_held_fast_holds_up_nobody() {
    for map in [0, 1] {
        let mut sim = field(map, vec![group(Shellback, 1, 1.0, 0.0), group(Crawler, 10, 0.6, 1.0), group(Magmite, 2, 2.0, 2.0)]);
        sim.call_wave();
        (0..90).for_each(|_| sim.step());
        let held = sim.creatures.iter().position(|c| c.kind == Shellback).unwrap();
        sim.creatures[held].stun = 1e6;
        let (id, at) = (sim.creatures[held].id, sim.creatures[held].at);
        while sim.creatures.len() > 1 || sim.ticks < 600 {
            sim.step();
            on_its_way(&sim);
            assert!(sim.ticks < 30 * 60, "they don't get past it");
        }
        // and it was not pushed along
        assert!(sim.creatures[0].id == id && sim.creatures[0].at.distance(at) < 0.03, "{at:?} {:?}", sim.creatures[0].at);
        sim.creatures[0].stun = 0.0;
        play(&mut sim, on_its_way);
    }
}

#[test]
fn a_maze_built_round_them_squeezes_nobody_into_a_tower() {
    let mut sim = field(1, vec![group(Crawler, 30, 0.3, 0.0), group(Swarmling, 40, 0.15, 1.0), group(Shellback, 5, 1.0, 0.0)]);
    sim.call_wave();
    let mut refused = 0;
    for tick in 0..900 {
        if tick % 3 == 0 {
            // all over the field, one after the other
            let hex = hex_of(tick * 7 % 153);
            refused += u32::from(sim.build(Tower::Relay, hex) == Err(Refusal::Creature));
        }
        sim.step();
        for c in &sim.creatures {
            assert!(sim.tower_at(Hex::at(c.at)).is_none(), "{:?} is in a tower at {:?}", c.kind, c.at);
        }
    }
    assert!(refused > 0 && sim.towers.len() > 20);
    play(&mut sim, |_| {});
}

#[test]
fn flyers_make_room_for_each_other_but_not_for_those_below() {
    let mut sim = field(0, vec![group(Manta, 14, 0.3, 0.0), group(Spore, 14, 0.3, 0.0)]);
    let part = inside(&mut sim, 0.4);
    assert!(part < 0.03, "{part}");
    // one above a crowd flies as straight as one alone
    let path = |groups| {
        let mut all = vec![];
        play(&mut field(0, groups), |sim| all.extend(sim.creatures.iter().find(|c| c.kind == Siphon).map(|c| c.at)));
        all
    };
    let alone = path(vec![group(Siphon, 1, 1.0, 0.0)]);
    assert_eq!(alone, path(vec![group(Siphon, 1, 1.0, 0.0), group(Crawler, 20, 0.2, 0.0)]));
}

#[test]
fn a_crowd_comes_out_the_same_every_time() {
    let once = || {
        let mut sim = field(3, vec![group(Crawler, 30, 0.2, 0.0), group(Swarmling, 60, 0.1, 0.0), group(Brood, 4, 1.0, 0.0)]);
        sim.call_wave();
        (0..500).for_each(|_| sim.step());
        sim.creatures.iter().map(|c| (c.id, c.at.x.to_bits(), c.at.y.to_bits())).collect::<Vec<_>>()
    };
    assert_eq!(once(), once());
}
