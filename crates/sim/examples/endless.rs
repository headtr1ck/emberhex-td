//! How far the scripted player gets in endless missions, with and without all research.
//! `cargo run --release --example endless [level …]`

use game3_sim::bot::play;
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, setup_endless};
use game3_sim::perks::{Perks, RANKS};
use game3_sim::strengths::ADVISED;

fn main() {
    let wanted: Vec<usize> = std::env::args().skip(1).filter_map(|n| n.parse().ok()).collect();
    for (n, level) in LEVELS.iter().enumerate().filter(|(n, _)| wanted.is_empty() || wanted.contains(&(n + 1))) {
        let towers: Vec<Tower> = ADVISED[n].iter().filter_map(|id| Tower::from_id(id)).collect();
        let mut full = Perks::default();
        full.ranks.iter_mut().for_each(|r| *r = RANKS);
        let [none, all] = [Perks::default(), full].map(|perks| {
            let start = std::time::Instant::now();
            let (sim, _) = play(setup_endless(n, perks), &towers);
            (sim.held(), sim.ticks / 1800, sim.towers.len(), start.elapsed().as_secs_f32())
        });
        println!("{:2} {:20} {:2} waves  endless {none:?}  with research {all:?}", n + 1, level.name, level.waves);
    }
}
