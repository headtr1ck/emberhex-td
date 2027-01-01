//! How long the ways on open ground become when somebody plans a maze, and what that is worth: for each open level the
//! strength of its waves, as a part of what they are, that are held without any loss by a player who builds wherever
//! the next tower helps most, and by one who builds so many towers of a planned maze first.

use game3_sim::bot::{Bot, maze, play_with};
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, setup};
use game3_sim::map::Field;
use game3_sim::perks::Perks;
use game3_sim::sim::Phase;
use game3_sim::strengths::ADVISED;

fn main() {
    println!("level, way as it is → with 10, 16, 24 walls | held without a loss: as it comes, then with so many walls first");
    let open: Vec<usize> = (0..LEVELS.len()).filter(|l| game3_sim::maps::load(LEVELS[*l].map).is_open()).collect();
    let rows: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = open
            .iter()
            .map(|level| {
                s.spawn(move || {
                    let level = *level;
                    let six: Vec<Tower> = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
                    let map = setup(level, Perks::default()).map;
                    let long = |walls: &[_]| {
                        let f = Field::new(&map, |h| walls.contains(&h));
                        map.entrances.iter().map(|e| f.steps(*e).unwrap().to_string()).collect::<Vec<_>>().join("+")
                    };
                    let plans: Vec<_> = [0, 6, 10, 16, 24].iter().map(|n| if *n == 0 { vec![] } else { maze(&map, *n, 1) }).collect();
                    // (walls from the start, or spread over the first half or nearly all of the waves)
                    let whens = [0.0, 0.5, 0.9];
                    let held: Vec<String> = plans
                        .iter()
                        .map(|plan| {
                            let whens = if plan.is_empty() { &whens[..1] } else { &whens[..] };
                            let best = whens.iter().flat_map(|by| [5, 10, usize::MAX].map(|few| (*by, few))).map(|(built_by, few)| {
                                let holds = |m: f32| {
                                    let mut set = setup(level, Perks::default());
                                    set.strength = m;
                                    let few = few.max(plan.len() + 2);
                                    let (sim, _) = play_with(set, Bot { few, maze: plan.clone(), built_by, ..Bot::new(&six) });
                                    sim.phase == Phase::Won && sim.lost() == 0
                                };
                                let (mut low, mut high) = (0.2f32, 8.0f32);
                                for _ in 0..6 {
                                    let m = (low * high).sqrt();
                                    if holds(m) { low = m } else { high = m }
                                }
                                low
                            });
                            format!("{:5.2}", best.fold(0.0, f32::max))
                        })
                        .collect();
                    format!(
                        "{:2} {:18} {:>8} → {:>8} {:>8} {:>8} | {}",
                        level + 1,
                        LEVELS[level].name,
                        long(&[]),
                        long(&plans[2]),
                        long(&plans[3]),
                        long(&plans[4]),
                        held.join(" ")
                    )
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    rows.iter().for_each(|r| println!("{r}"));
}
