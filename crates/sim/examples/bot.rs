//! Lets the scripted player play a level: `bot <level> [strength]`.

use game3_sim::bot::play;
use game3_sim::kinds::TOWERS;
use game3_sim::levels::{self, unlocked};
use game3_sim::perks::Perks;
use game3_sim::strengths::STRENGTHS;

fn main() {
    let mut args = std::env::args().skip(1);
    let level: usize = args.next().and_then(|n| n.parse().ok()).unwrap_or(1) - 1;
    let strength: f32 = args.next().and_then(|n| n.parse().ok()).unwrap_or(STRENGTHS[level]);
    let allowed: Vec<_> = TOWERS.into_iter().filter(|t| unlocked(*t, level)).collect();
    let start = std::time::Instant::now();
    let (sim, bot) = play(levels::setup_with(level, Perks::default(), strength), &allowed);
    println!(
        "{:?} in wave {} of {}, integrity {}, ember {}, {} killed, {:.0} s of play in {:?}",
        sim.phase,
        sim.wave,
        sim.setup.waves.len(),
        sim.integrity,
        sim.ember,
        sim.killed,
        sim.ticks as f32 / 30.0,
        start.elapsed()
    );
    println!("spent {:?}", bot.spent);
    let mut towers: Vec<_> = sim.towers.iter().collect();
    towers.sort_by(|a, b| b.dealt.total_cmp(&a.dealt));
    for t in towers {
        println!(
            "  {:10} level {} form {} at {},{}: {:.0} harm, {:.1} for each ember, {} kills",
            t.kind.spec().id,
            t.level,
            t.form,
            t.hex.col,
            t.hex.row,
            t.dealt,
            t.dealt / t.spent as f32,
            t.kills
        );
    }
}
