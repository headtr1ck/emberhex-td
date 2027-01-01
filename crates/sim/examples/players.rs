//! Who gets through what: each level is played by people with random teams of six towers, other ones than those it was
//! tuned with, in good places and in bad ones, and by some who build anything anywhere. `players 40 [from to]` takes
//! forty of each. They have the upgrades people usually have by then. Printed are parts of a hundred: who loses
//! nothing, and who wins at all.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use game3_sim::bot::play_carelessly;
use game3_sim::levels::{LEVELS, setup};
use game3_sim::maps;
use game3_sim::trial::{Player, STRICT, some, usual};

/// The first of the numbers that weren't used for tuning.
const OTHERS: u32 = 1000;

fn main() {
    let number = |n: usize, or: usize| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (many, from, to) = (number(1, 20) as u32, number(2, 1), number(3, LEVELS.len()));
    let jobs: Vec<(usize, u32)> = (from - 1..to).rev().flat_map(|l| (OTHERS..OTHERS + many).map(move |n| (l, n))).collect();
    // of each level: who was clean and who won, placed well, placed badly, and without any thought
    let (next, sums) = (AtomicUsize::new(0), Mutex::new(vec![[0u32; 6]; LEVELS.len()]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1)) {
            s.spawn(|| {
                while let Some((level, n)) = jobs.get(next.fetch_add(1, Relaxed)).copied() {
                    let six = some(level, n);
                    let of = |p: Player| [true, false].map(|clean| u32::from(p.wins(&p.setup(level), clean)));
                    let (good, bad) = (of(Player::good(level, six.clone())), of(Player::bad(level, six.clone(), n)));
                    let stars = play_carelessly(setup(level, usual(level, &six)), &six, n).stars();
                    let all = [good[0], good[1], bad[0], bad[1], u32::from(stars > 1), u32::from(stars > 0)];
                    sums.lock().unwrap()[level].iter_mut().zip(all).for_each(|(s, a)| *s += a);
                }
            });
        }
    });
    let sums = sums.into_inner().unwrap();
    println!("lose nothing / win               well placed   badly placed   thoughtless");
    let line = |s: [u32; 6], n: u32| [0, 2, 4].map(|i| format!("{:>6}/{:>4}   ", s[i] * 100 / n, s[i + 1] * 100 / n)).concat();
    let open = |l: usize| maps::load(LEVELS[l].map).is_open();
    for l in from - 1..to {
        println!("{:2} {:22} {} {}", l + 1, LEVELS[l].name, if open(l) { "open" } else { "    " }, line(sums[l], many));
    }
    for (name, is) in [("canyons", false), ("open ground", true)] {
        let all: Vec<usize> = (from - 1..to).filter(|l| *l >= STRICT && open(*l) == is).collect();
        let sum = all.iter().fold([0; 6], |mut s, l| {
            s.iter_mut().zip(sums[*l]).for_each(|(s, a)| *s += a);
            s
        });
        println!("   from 6 on, {name:17} {}", line(sum, many * all.len().max(1) as u32));
    }
}
