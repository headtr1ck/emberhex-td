//! Who wins what: each level is played by people of every kind, with good and with random towers, by those who place
//! them well and by those who don't. `players 40` plays with forty random combinations a level.
//!
//! From level 6 on nobody should get through without a loss with just any towers, or with good ones in bad places.
//! What is printed are parts of a hundred: who loses nothing, and who wins at all. At the end, over all those levels,
//! how much each tower helps: how many lose nothing with it in their six, and how many without it.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use game3_sim::bot::{Bot, play_carelessly, play_with};
use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::levels::{LEVELS, setup, unlocked};
use game3_sim::perks::Perks;
use game3_sim::sim::{Phase, Sim};
use game3_sim::strengths::ADVISED;

/// Those who place badly think of one hex in so many of a hundred.
const OVERLOOKS: u32 = 15;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Who {
    /// Good towers, good places.
    Expert,
    /// Random towers, good places.
    Random,
    /// Good towers, bad places.
    Astray,
    /// Random towers, bad places.
    Lost,
    /// Anything anywhere.
    Careless,
}
use Who::*;
const ALL: [Who; 5] = [Expert, Random, Astray, Lost, Careless];

fn dice(seed: &mut u32, n: usize) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 4) as usize % n
}

fn some(level: usize, seed: u32) -> Vec<Tower> {
    let mut all: Vec<Tower> = TOWERS.into_iter().filter(|t| unlocked(*t, level)).collect();
    let mut seed = (seed + 1).wrapping_mul(2_654_435_761) ^ (level as u32 * 7919 + 1);
    (0..8).for_each(|_| _ = dice(&mut seed, 2));
    while all.len() > 6 {
        all.remove(dice(&mut seed, all.len()));
    }
    all
}

/// The best of a few habits: 2 lost nothing, 1 won, 0 lost; and how much was left.
fn best(level: usize, six: &[Tower], sees: (u32, u32)) -> u8 {
    let mut best = 0;
    for few in [5, 10, usize::MAX] {
        let (sim, _) = play_with(setup(level, Perks::default()), Bot { few, sees, ..Bot::new(six) });
        best = best.max(how(&sim));
        if best == 2 {
            break;
        }
    }
    best
}

fn how(sim: &Sim) -> u8 {
    if sim.phase != Phase::Won { 0 } else { 1 + u8::from(sim.lost() == 0) }
}

fn main() {
    let many: u32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(20);
    let jobs: Vec<(usize, Who, u32)> = (0..LEVELS.len())
        .flat_map(|l| ALL.iter().flat_map(move |w| (0..if *w == Expert { 1 } else { many }).map(move |n| (l, *w, n))))
        .collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1)) {
            s.spawn(|| {
                while let Some((level, who, n)) = jobs.get(next.fetch_add(1, Relaxed)).copied() {
                    let good = || ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect::<Vec<_>>();
                    let (six, sees) = match who {
                        Expert => (good(), (100, 0)),
                        Random => (some(level, n), (100, 0)),
                        Astray => (good(), (OVERLOOKS, n + 1)),
                        Lost => (some(level, n), (OVERLOOKS, n + 1)),
                        Careless => (some(level, n), (100, 0)),
                    };
                    let result = match who {
                        Careless => how(&play_carelessly(setup(level, Perks::default()), &six, n + 1)),
                        _ => best(level, &six, sees),
                    };
                    done.lock().unwrap().push((level, who, six, result));
                }
            });
        }
    });
    let done = done.into_inner().unwrap();
    let part = |level: Option<usize>, who: Who, open: Option<bool>, least: u8| {
        let of: Vec<u8> = done
            .iter()
            .filter(|d| d.1 == who && level.map_or(d.0 >= 5, |l| d.0 == l))
            .filter(|d| open.is_none_or(|o| is_open(d.0) == o))
            .map(|d| d.3)
            .collect();
        of.iter().filter(|r| **r >= least).count() * 100 / of.len().max(1)
    };
    println!("{:28} {}", "loses nothing / wins", ALL.map(|w| format!("{:>9}", format!("{w:?}"))).join(" "));
    let line = |level, open| ALL.map(|w| format!("{:>4}/{:>4}", part(level, w, open, 2), part(level, w, open, 1))).join(" ");
    for (l, level) in LEVELS.iter().enumerate() {
        println!("{:2} {:20} {} {}", l + 1, level.name, if is_open(l) { "open" } else { "    " }, line(Some(l), None));
    }
    println!("{:28} {}", "from 6 on, canyons", line(None, Some(false)));
    println!("{:28} {}", "from 6 on, open ground", line(None, Some(true)));

    // what each tower is worth to those who place well
    let mut worth: BTreeMap<String, [[u32; 2]; 2]> = BTreeMap::new();
    for (level, _, six, result) in done.iter().filter(|d| d.1 == Random && d.0 >= 5) {
        for t in TOWERS.into_iter().filter(|t| unlocked(*t, *level)) {
            let w = &mut worth.entry(t.spec().id.into()).or_default()[usize::from(six.contains(&t))];
            w[0] += 1;
            w[1] += u32::from(*result == 2);
        }
    }
    let rate = |w: [u32; 2]| 100.0 * w[1] as f32 / w[0].max(1) as f32;
    let mut worth: Vec<_> = worth.into_iter().filter(|(_, w)| w[0][0] > 0 && w[1][0] > 0).collect();
    worth.sort_by(|a, b| (rate(b.1[1]) - rate(b.1[0])).total_cmp(&(rate(a.1[1]) - rate(a.1[0]))));
    println!("\nlose nothing with it, without it (of a hundred)");
    for (id, w) in worth {
        println!("{id:12} {:5.1} {:5.1}  {:+5.1}", rate(w[1]), rate(w[0]), rate(w[1]) - rate(w[0]));
    }
}

fn is_open(level: usize) -> bool {
    game3_sim::maps::load(LEVELS[level].map).is_open()
}
