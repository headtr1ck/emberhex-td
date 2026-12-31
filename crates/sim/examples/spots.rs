//! How good the places to build are: for each map how long its ways are, how much of them the ten best
//! places have in reach, and with two ways how many places serve both, and how many of these before the ways have met. As the field is before the first
//! tower; `-- 24 27` prints only those maps.

use game3_sim::map::Field;
use game3_sim::maps::{BOTH, MAPS, REACH, load, spots};

fn main() {
    let only: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    println!("hexes of the way within {REACH}, and places with at least {BOTH} of both ways");
    for (n, drawn) in MAPS.iter().enumerate().filter(|(n, _)| only.is_empty() || only.contains(n)) {
        let map = load(n);
        let field = Field::new(&map, |_| false);
        let ways: Vec<usize> = map.entrances.iter().map(|e| field.way(*e).len()).collect();
        let mut all = spots(&map);
        all.sort_by_key(|s| std::cmp::Reverse(s.any));
        let best: Vec<usize> = all.iter().take(10).map(|s| s.any).collect();
        let kind = if map.is_open() { "open  " } else { "canyon" };
        print!("{n:2} {:14} {kind} ways {ways:?} best {best:?}", drawn.name);
        if ways.len() == 2 {
            let both = all.iter().filter(|s| s.each.iter().all(|e| *e >= BOTH)).count();
            let between: Vec<_> = all.iter().filter(|s| s.between()).collect();
            let least = between.iter().map(|s| s.apart[0].min(s.apart[1])).max().unwrap_or(0);
            let one = all.iter().flat_map(|s| s.apart.iter()).max().unwrap_or(&0);
            print!(" both {both}, before they meet {} (at most {least} of each, {one} of one)", between.len());
        }
        println!();
    }
}
