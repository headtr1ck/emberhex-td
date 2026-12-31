//! With how many towers the scripted player bears most: for each level the strength of the waves, as a
//! part of what they are now, that each of its habits can just bear.

use game3_sim::bot::{Bot, HABITS, play_with};
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, setup_with};
use game3_sim::perks::Perks;
use game3_sim::sim::Phase;
use game3_sim::strengths::{ADVISED, STRENGTHS};

fn main() {
    let which: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    for level in which {
        let six: Vec<Tower> = ADVISED[level - 1].iter().filter_map(|id| Tower::from_id(id)).collect();
        let row: Vec<String> = std::thread::scope(|s| {
            let runs = HABITS.map(|few| {
                let six = &six;
                s.spawn(move || {
                    let (mut low, mut high) = (0.2f32, 12.0f32);
                    for _ in 0..8 {
                        let m = (low * high).sqrt();
                        let each = STRENGTHS[level - 1].iter().enumerate().map(|(i, x)| if i < 4 { *x } else { x * m }).collect();
                        let (sim, _) = play_with(setup_with(level - 1, Perks::default(), each), Bot { few, ..Bot::new(six) });
                        if sim.phase == Phase::Won && sim.lost() <= 8 { low = m } else { high = m }
                    }
                    format!("{low:5.2}")
                })
            });
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        println!("{level:2} {:20} {}", LEVELS[level - 1].name, row.join(" "));
    }
}
