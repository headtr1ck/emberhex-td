//! How far the creatures of each wave get, in percent of the way, against the scripted player: a good
//! level comes nearer to the reactor with every wave. `pressure [first level] [last level]`.

use game3_sim::bot::Bot;
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, setup};
use game3_sim::maps;
use game3_sim::perks::Perks;
use game3_sim::sim::{Phase, Sim};
use game3_sim::strengths::ADVISED;

fn main() {
    let number = |n: usize, or: usize| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    for level in number(1, 1) - 1..number(2, LEVELS.len()) {
        let mut sim = Sim::new(setup(level, Perks::default()));
        let six: Vec<Tower> = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
        let mut bot = Bot::new(&six);
        while bot.act(&mut sim) {}
        sim.call_wave();
        let mut far = vec![0.0f32; LEVELS[level].waves];
        while sim.phase == Phase::Fighting {
            sim.step();
            sim.events.clear();
            if sim.ticks.is_multiple_of(20) {
                bot.act(&mut sim);
            }
            for c in &sim.creatures {
                far[c.wave] = far[c.wave].max(c.progress());
            }
        }
        let far: Vec<String> = far.iter().map(|f| format!("{:3.0}", f.clamp(0.0, 1.0) * 100.0)).collect();
        let open = if maps::load(LEVELS[level].map).is_open() { "open  " } else { "canyon" };
        println!("{:2} {open} {:4} s, {} stars  {}", level + 1, sim.ticks / 30, sim.stars(), far.join(" "));
    }
}
