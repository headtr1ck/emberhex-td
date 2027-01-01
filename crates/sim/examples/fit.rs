//! Compares what each tower does with what the scripted player expects of it.

use game3_sim::bot::expect;
use game3_sim::kinds::{Enemy, TOP, TOWERS, Tower};
use game3_sim::map::hex_of;
use game3_sim::maps;
use game3_sim::perks::Perks;
use game3_sim::sim::{Breed, Group, Phase, Setup, Sim, Wave};

fn main() {
    let cases = [
        (Enemy::Crawler, 20),
        (Enemy::Swarmling, 60),
        (Enemy::Skitterer, 20),
        (Enemy::Shellback, 7),
        (Enemy::Magmite, 7),
        (Enemy::Wraith, 10),
        (Enemy::Burrower, 1),
        (Enemy::Spore, 16),
        (Enemy::Manta, 9),
    ];
    for kind in TOWERS {
        let row: Vec<String> = std::thread::scope(|scope| {
            let runs: Vec<_> = [1u8, 3, TOP]
                .into_iter()
                .map(|level| {
                    scope.spawn(move || {
                        let mut logs = vec![];
                        for form in 0..if level == TOP { 2 } else { 1 } {
                            for (enemy, count) in cases {
                                for which in [0, 2, 6] {
                                    let map = maps::load(which);
                                    let gap = enemy.spec().gap * 0.8;
                                    let more = [2.0, 4.0, 8.0, 40.0][level as usize - 1];
                                    let wave =
                                        Wave(vec![Group { enemy, count, gap, start: 0.0, entrance: 0, alpha: 1.0, breed: Breed::Leader }]);
                                    let spots: Vec<_> = (0..map.cells.len()).filter(|i| map.cells[*i].buildable()).step_by(9).collect();
                                    for i in spots {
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
                                            perks: Perks::default(),
                                        });
                                        let hoped = expect(&sim, (kind, level, form, hex_of(i)), enemy, count, gap * count as f32, more);
                                        sim.integrity = 100_000;
                                        let id = sim.build(kind, hex_of(i)).unwrap();
                                        for _ in 1..level {
                                            sim.better(id, form).unwrap();
                                        }
                                        sim.call_wave();
                                        while sim.phase == Phase::Fighting && sim.ticks < 30 * 200 {
                                            sim.step();
                                        }
                                        let dealt = sim.tower(id).unwrap().dealt;
                                        if hoped > 1.0 && dealt > 1.0 {
                                            logs.push((dealt / hoped).ln());
                                        }
                                    }
                                }
                            }
                        }
                        if logs.is_empty() { 1.0 } else { (logs.iter().sum::<f32>() / logs.len() as f32).exp() }
                    })
                })
                .collect();
            runs.into_iter().map(|r| format!("{:.2}", r.join().unwrap())).collect()
        });
        println!("    [{}], // {}", row.join(", "), kind.spec().id);
    }
    let _ = Tower::Pulse;
}
