//! How much stronger the waves of each level could be until somebody loses something: the measure by which levels are
//! tuned. `margins 30 [from to]` takes thirty random combinations of six towers a level, each placed well and placed
//! badly, and with the upgrades people have by then. Above 1 such a player loses nothing in the level as it is.
//! All of them are written to `target/margins.tsv`, and how much each tower and each pair of them adds is printed.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use game3_sim::kinds::Tower;
use game3_sim::levels::LEVELS;
use game3_sim::maps;
use game3_sim::perks::Perks;
use game3_sim::strengths::ADVISED;
use game3_sim::trial::{Player, some};

struct Row {
    level: usize,
    /// 0 is the advised six, the others are random.
    n: u32,
    six: Vec<Tower>,
    good: f32,
    bad: f32,
    /// How strong they may be for it to win at all.
    wins: f32,
    bare: f32,
}

fn main() {
    let number = |n: usize, or: usize| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (many, from, to) = (number(1, 20) as u32, number(2, 1), number(3, LEVELS.len()));
    let jobs: Vec<(usize, u32)> = (from - 1..to).rev().flat_map(|l| (0..=many).map(move |n| (l, n))).collect();
    let (next, rows) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(1).max(1)) {
            s.spawn(|| {
                while let Some((level, n)) = jobs.get(next.fetch_add(1, Relaxed)).copied() {
                    let six: Vec<Tower> =
                        if n == 0 { ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect() } else { some(level, n) };
                    let clean = |p: Player| p.margin(&p.setup(level), true);
                    let row = Row {
                        level,
                        n,
                        good: clean(Player::good(level, six.clone())),
                        bad: clean(Player::bad(level, six.clone(), n)),
                        wins: {
                            let p = Player::good(level, six.clone());
                            p.margin(&p.setup(level), false)
                        },
                        bare: if n == 0 { clean(Player { perks: Perks::default(), ..Player::good(level, six.clone()) }) } else { 0.0 },
                        six,
                    };
                    rows.lock().unwrap().push(row);
                }
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| (r.level, r.n));
    let mut file = String::from("level\topen\tn\tgood\tbad\twins\tbare\tsix\n");
    for r in &rows {
        let six = r.six.iter().map(|t| t.spec().id).collect::<Vec<_>>().join(" ");
        let open = u8::from(maps::load(LEVELS[r.level].map).is_open());
        file += &format!("{}\t{open}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{six}\n", r.level + 1, r.n, r.good, r.bad, r.wins, r.bare);
    }
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/margins.tsv", file).unwrap();

    println!("                                 advised      |  random, placed well   | placed badly");
    println!("                                 bare  usual  |  worst   half   best   |  half   best");
    for (l, told) in LEVELS.iter().enumerate().take(to).skip(from - 1) {
        let sorted = |f: fn(&Row) -> f32| {
            let mut all: Vec<f32> = rows.iter().filter(|r| r.level == l && r.n > 0).map(f).collect();
            all.sort_by(f32::total_cmp);
            all
        };
        let (good, bad) = (sorted(|r| r.good), sorted(|r| r.bad));
        let first = rows.iter().find(|r| r.level == l && r.n == 0).unwrap();
        println!(
            "{:2} {:20} {} {:6.2} {:6.2}  | {:6.2} {:6.2} {:6.2}   | {:6.2} {:6.2}",
            l + 1,
            told.name,
            if maps::load(told.map).is_open() { "open" } else { "    " },
            first.bare,
            first.good,
            good[0],
            good[good.len() / 2],
            good[good.len() - 1],
            bad[bad.len() / 2],
            bad[bad.len() - 1]
        );
    }
}
