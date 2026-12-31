//! Finds out how strong the creatures of each level can be before the scripted player loses, and
//! sets how strong they are from that: `balance` prints it, `balance write` also keeps it.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use game3_sim::bot::{play, play_carelessly};
use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::levels::{LEVELS, setup_with, unlocked};
use game3_sim::perks::Perks;
use game3_sim::sim::Phase;

/// How much of what the scripted player can bear a level asks for.
fn asked(level: usize) -> f32 {
    let far = (level as f32 / 49.0).min(1.0) + (level as f32 - 49.0).max(0.0) / 140.0;
    let boss = if (level + 1).is_multiple_of(10) { 0.04 } else { 0.0 };
    // the first levels are there to learn on
    let gentle = if level < 5 { 0.12 * (5 - level) as f32 / 5.0 } else { 0.0 };
    0.55 + 0.27 * far + boss - gentle
}

struct Found {
    most: f32,
    six: Vec<Tower>,
}

fn find(level: usize) -> Found {
    let mut allowed: Vec<Tower> = TOWERS.into_iter().filter(|t| unlocked(*t, level)).collect();
    let wins = |strength: f32, with: &[Tower]| play(setup_with(level, Perks::default(), strength), with).0.phase == Phase::Won;
    let search = |low: f32, high: f32, steps: u32, with: &[Tower]| {
        let (mut low, mut high) = (low.ln(), high.ln());
        for _ in 0..steps {
            let middle = (low + high) / 2.0;
            if wins(middle.exp(), with) { low = middle } else { high = middle }
        }
        low.exp()
    };
    let rough = search(0.15, 12.0, 6, &allowed);
    if allowed.len() > 6 {
        // like a player, it may take only six along: those it used most
        let (_, bot) = play(setup_with(level, Perks::default(), rough), &allowed);
        let spent: HashMap<Tower, u32> = bot.spent;
        allowed.sort_by_key(|t| std::cmp::Reverse(spent.get(t).copied().unwrap_or(0)));
        allowed.truncate(6);
    }
    Found { most: search(rough * 0.6, rough * 1.7, 7, &allowed), six: allowed }
}

fn main() {
    let next = AtomicUsize::new(0);
    let found: Mutex<Vec<Option<Found>>> = Mutex::new((0..LEVELS.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(4).max(1)) {
            s.spawn(|| {
                loop {
                    let level = next.fetch_add(1, Ordering::Relaxed);
                    if level >= LEVELS.len() {
                        break;
                    }
                    let f = find(level);
                    found.lock().unwrap()[level] = Some(f);
                }
            });
        }
    });
    let found = found.into_inner().unwrap();
    let mut out = String::from(
        "//! How strong the creatures of each level are. Written by `examples/balance.rs`, not by hand.\n\n#[rustfmt::skip]\npub const STRENGTHS: [f32; 70] = [\n",
    );
    let mut advised = String::new();
    for (level, f) in found.iter().enumerate() {
        let f = f.as_ref().unwrap();
        let strength = f.most * asked(level);
        let six: Vec<&str> = f.six.iter().map(|t| t.spec().id).collect();
        let careless: Vec<u8> =
            (0..10).map(|n| play_carelessly(setup_with(level, Perks::default(), strength), &f.six, n + 1).stars()).collect();
        let won = careless.iter().filter(|s| **s > 0).count();
        let (best, _) = play(setup_with(level, Perks::default(), strength), &f.six);
        println!(
            "{:2} {:20} bears {:5.2}, set to {:5.2}, wins with {} stars in {:3.0} s, careless wins {:2} of 10  {}",
            level + 1,
            LEVELS[level].name,
            f.most,
            strength,
            best.stars(),
            best.ticks as f32 / 30.0,
            won,
            six.join(" ")
        );
        advised += &format!("    [{}],\n", (0..6).map(|n| format!("\"{}\"", six.get(n).unwrap_or(&""))).collect::<Vec<_>>().join(", "));
        out += &format!("    {strength:.3}, // {} {}\n", level + 1, LEVELS[level].name);
    }
    out += "];\n\n/// The six towers the scripted player did best with.\n#[rustfmt::skip]\npub const ADVISED: [[&str; 6]; 70] = [\n";
    out += &advised;
    out += "];\n";
    if std::env::args().nth(1).as_deref() == Some("write") {
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/strengths.rs"), out).unwrap();
    }
}
