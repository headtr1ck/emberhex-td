//! Prints the waves of every level, or of one.

use game3_sim::levels::LEVELS;

fn main() {
    let only: Option<usize> = std::env::args().nth(1).and_then(|n| n.parse().ok());
    for (n, level) in LEVELS.iter().enumerate().filter(|(n, _)| only.is_none_or(|o| o == n + 1)) {
        println!("\n{} {} on {}, {} ember", n + 1, level.name, level.map_name(), level.ember);
        for (w, wave) in level.waves(n).iter().enumerate() {
            let groups: Vec<String> =
                wave.0.iter().map(|g| format!("{}x{} @{:.0}s door {}", g.count, g.enemy.spec().id, g.start, g.entrance)).collect();
            println!("  {:2} ({:3.0}s) {}", w + 1, wave.length(), groups.join(", "));
        }
    }
}
