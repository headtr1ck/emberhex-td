//! What there is to earn: cinders, stars and cores of players who win every level once, beside what everything costs.
//! `cargo run --release -p game3-sim --example income [players]`. They get every core there is; with `half` of them
//! every other shiny gets past the reactor.

use game3_sim::cores::{ALL, Cores, SUBJECTS, carriers};
use game3_sim::levels::{self, LEVELS};
use game3_sim::perks::MASTERY_PRICE;
use game3_sim::powers::{POWER_RANKS, POWERS, Power};
use game3_sim::sim::Wave;

/// The cores of one player after all levels, how many came in each level, and how many got away.
fn play(player: u32, waves: &[Vec<Wave>], misses: bool) -> (Cores, Vec<usize>, u32) {
    let (mut cores, mut each, mut away) = (Cores::default(), vec![], 0);
    for (n, waves) in waves.iter().enumerate() {
        let here = carriers(waves, waves.len(), &cores, cores.chance(n) ^ player.wrapping_mul(0x9E37_79B9));
        each.push(here.len());
        for (i, (_, kind)) in here.into_iter().enumerate() {
            if misses && (n + i + player as usize).is_multiple_of(2) { away += 1 } else { cores.find(kind) }
        }
        cores.held(waves.len() as u32);
    }
    (cores, each, away)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let players: u32 = args.iter().find_map(|a| a.parse().ok()).unwrap_or(1000);
    let waves: Vec<Vec<Wave>> = LEVELS.iter().enumerate().map(|(n, l)| l.waves(n)).collect();
    let all: Vec<_> = (0..players).map(|p| play(p, &waves, args.iter().any(|a| a == "half"))).collect();

    let cinders: u32 = LEVELS.iter().enumerate().map(|(n, l)| levels::cinders(n, l.waves, true, true)).sum();
    let mastery = MASTERY_PRICE.iter().sum::<u32>() * 13;
    println!(
        "cinders: {cinders} for winning each level once, {mastery} for the mastery of all towers ({:.2})",
        cinders as f32 / mastery as f32
    );
    let powers: u32 = (1..POWER_RANKS).filter_map(Power::price).sum::<u32>() * POWERS.len() as u32;
    println!("stars:   {} at most, {powers} for all powers", LEVELS.len() * 3);

    let mut sums: Vec<u32> = all.iter().map(|p| p.0.found.iter().sum()).collect();
    sums.sort_unstable();
    let at = |part: f32| sums[((sums.len() - 1) as f32 * part) as usize];
    println!(
        "cores:   {} for one player in the middle, {} to {} for nine of ten, {} are to be spent",
        at(0.5),
        at(0.05),
        at(0.95),
        ALL * 10
    );
    for (i, who) in SUBJECTS.iter().enumerate() {
        let mut own: Vec<u32> = all.iter().map(|p| p.0.found[i]).collect();
        own.sort_unstable();
        let mean = own.iter().sum::<u32>() as f32 / players as f32;
        println!("  {:13} {mean:4.1}, from {} to {}", who.spec().name, own[own.len() / 20], own[own.len() * 19 / 20]);
    }
    let levels = (all.len() * LEVELS.len()) as f32;
    let share = |n: usize| all.iter().flat_map(|p| &p.1).filter(|e| **e == n).count() as f32 / levels * 100.0;
    println!(
        "levels with none {:.0}%, one {:.0}%, two {:.0}%, more {:.0}%",
        share(0),
        share(1),
        share(2),
        100.0 - share(0) - share(1) - share(2)
    );
    println!("got away: {:.1}", all.iter().map(|p| p.2).sum::<u32>() as f32 / players as f32);
}
