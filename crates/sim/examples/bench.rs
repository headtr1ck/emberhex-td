//! Every tower alone against every kind of wave: harm done for each ember spent on it.
//!
//! Each stands at the best of all places for it, against a wave that is a bit too much for it.

use game3_sim::kinds::{Enemy, LAST, TOP, TOWERS, Tower, choice, ending};
use game3_sim::map::hex_of;
use game3_sim::maps;
use game3_sim::perks::{Perks, THIRD};
use game3_sim::sim::{Breed, Group, Phase, Setup, Sim, Wave};

fn run(kind: Tower, level: u8, form: u8, enemy: Enemy, count: u32, more: f32) -> f32 {
    let map = maps::load(0);
    let gap = enemy.spec().gap * 0.8;
    let wave = Wave(vec![Group { enemy, count, gap, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader }]);
    let mut best = 0.0f32;
    for i in 0..map.cells.len() {
        if !map.cells[i].buildable() {
            continue;
        }
        let mut sim = Sim::new(Setup {
            map: map.clone(),
            waves: vec![wave.clone()],
            strength: more,
            each: vec![],
            bosses: 1.0,
            rise: (0, 1.0),
            few: 12,
            carriers: vec![],
            ember: 100_000,
            // so that the third forms are there
            perks: Perks { mastery: [THIRD; 13], ..Perks::default() },
        });
        sim.integrity = 100_000;
        let id = sim.build(kind, hex_of(i)).unwrap();
        for n in 2..=level {
            sim.better(id, choice(n, form)).unwrap();
        }
        sim.call_wave();
        while sim.phase == Phase::Fighting && sim.ticks < 30 * 200 {
            sim.step();
        }
        let t = sim.tower(id).unwrap();
        best = best.max(t.dealt / t.spent as f32);
    }
    best
}

fn main() {
    let cases = [
        ("crawlers", Enemy::Crawler, 16),
        ("swarm", Enemy::Swarmling, 60),
        ("runners", Enemy::Skitterer, 16),
        ("shells", Enemy::Shellback, 6),
        ("wraiths", Enemy::Wraith, 8),
        ("magma", Enemy::Magmite, 6),
        ("boss", Enemy::Burrower, 1),
        ("spores", Enemy::Spore, 14),
        ("mantas", Enemy::Manta, 8),
    ];
    print!("{:23}", "harm per ember");
    cases.iter().for_each(|c| print!("{:>9}", c.0));
    println!();
    for kind in TOWERS.into_iter().filter(|t| *t != Tower::Relay && *t != Tower::Cryo) {
        let ends = (0..3u8).flat_map(|p| (0..kind.spec().ends[p as usize].len() as u8).map(move |e| (LAST, ending(p, e))));
        for (level, form) in [(1, 0), (3, 0), (TOP, 0), (TOP, 1), (TOP, 2)].into_iter().chain(ends) {
            // creatures as strong as when such a tower is usual
            let more = [1.3, 2.6, 5.0, 24.0, 60.0][level as usize - 1];
            let what = kind.ending(level, form).map(|e| format!("{e:?}"));
            let what = what.unwrap_or_else(|| format!("{level}{}", if level == TOP { ["a", "b", "c"][form as usize] } else { "" }));
            print!("{:9} {:13}", kind.spec().id, what);
            let found: Vec<f32> = std::thread::scope(|s| {
                let runs: Vec<_> = cases.iter().map(|c| s.spawn(move || run(kind, level, form, c.1, c.2, more))).collect();
                runs.into_iter().map(|r| r.join().unwrap()).collect()
            });
            found.iter().for_each(|f| print!("{f:9.1}"));
            println!();
        }
    }
}
