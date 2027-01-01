//! Who loses nothing in a level, and who does: the measure by which levels are tuned.
//!
//! The same scripted player (see `bot.rs`) plays with any six towers and builds them in good places or in bad ones, and
//! has the upgrades people have by then. What is measured is how much stronger the waves could be until it loses
//! something. Above 1 it loses nothing in the level as it is.

use crate::bot::{Bot, play_with};
use crate::kinds::{TOWERS, Tower};
use crate::levels::{setup, unlocked};
use crate::perks::{MASTERY_PRICE, Perks, RANKS};
use crate::sim::{Phase, Setup};

/// So many waves are the first ones: they are for building up, and stay as they are.
pub const FIRST: usize = 4;
/// Of so many hexes in a hundred those think who place badly.
pub const OVERLOOKS: u32 = 15;
/// From this level on (the sixth) nobody should get through without a loss by luck.
pub const STRICT: usize = 5;
/// How many towers they try to make do with.
const TRIED: [usize; 3] = [5, 10, usize::MAX];
/// The cinders and cores one playthrough brings for each level (see `examples/income.rs`).
const CINDERS: u32 = 176;
const CORES: f32 = 65.0 / 70.0;

/// What somebody has who has played up to this level: the cinders went into the six towers they use, the cores evenly
/// into all research. (Powers are not counted: the scripted player doesn't use them.)
pub fn usual(level: usize, six: &[Tower]) -> Perks {
    part_of_usual(level, six, 1.0)
}

/// What somebody has who made only half as much of it, or upgraded other towers: with that a level can still be won.
pub fn scarce(level: usize, six: &[Tower]) -> Perks {
    part_of_usual(level, six, 0.5)
}

fn part_of_usual(level: usize, six: &[Tower], part: f32) -> Perks {
    let mut p = Perks::default();
    let (mut cinders, mut cores) = ((CINDERS as f32 * level as f32 * part) as u32, (level as f32 * CORES * part) as u32);
    for price in MASTERY_PRICE {
        for t in six {
            if cinders >= price {
                cinders -= price;
                p.mastery[*t as usize] += 1;
            }
        }
    }
    for rank in 1..=RANKS {
        for r in &mut p.ranks {
            if cores >= u32::from(rank) && *r + 1 == rank {
                cores -= u32::from(rank);
                *r += 1;
            }
        }
    }
    p
}

/// Any six of the towers one has in a level, others for each number.
pub fn some(level: usize, number: u32) -> Vec<Tower> {
    let mut all: Vec<Tower> = TOWERS.into_iter().filter(|t| unlocked(*t, level)).collect();
    let mut luck = (number + 1).wrapping_mul(2_654_435_761) ^ (level as u32 * 7919 + 1);
    let mut roll = |n: usize| {
        luck ^= luck << 13;
        luck ^= luck >> 17;
        luck ^= luck << 5;
        (luck >> 4) as usize % n
    };
    (0..8).for_each(|_| _ = roll(2));
    while all.len() > 6 {
        all.remove(roll(all.len()));
    }
    all
}

/// Somebody who plays: with which towers, whether they see all places (or 15 of a hundred, and which), and what they have.
#[derive(Clone)]
pub struct Player {
    pub six: Vec<Tower>,
    pub sees: (u32, u32),
    pub perks: Perks,
    /// With how many towers it tries to make do; what counts is the best of them.
    pub tries: Vec<usize>,
}

impl Player {
    /// Builds where it helps most.
    pub fn good(level: usize, six: Vec<Tower>) -> Self {
        Self { perks: usual(level, &six), six, sees: (100, 0), tries: TRIED.to_vec() }
    }

    /// Builds in the few places it thinks of, and doesn't try twice.
    pub fn bad(level: usize, six: Vec<Tower>, number: u32) -> Self {
        Self { sees: (OVERLOOKS, number + 1), tries: vec![TRIED[number as usize % 3]], ..Self::good(level, six) }
    }

    /// Somebody who thinks about it more than once: the best place for the next tower isn't always the best for all of
    /// them, so leaving out some finds other ways to do it.
    pub fn best(level: usize, six: &[Tower]) -> Vec<Self> {
        let p = Self::good(level, six.to_vec());
        let again = |sees, number| Self { sees: (sees, number), ..p.clone() };
        std::iter::once(p.clone())
            .chain((1..4).map(|n| again(60, n)))
            .chain((4..9).map(|n| again(30, n)))
            .chain((9..24).map(|n| again(20, n)))
            .collect()
    }

    /// Whether any of its habits brings it through: won at all, or without losing anything.
    pub fn wins(&self, setup: &Setup, clean: bool) -> bool {
        self.tries.iter().any(|few| {
            let (sim, _) = play_with(setup.clone(), Bot { few: *few, sees: self.sees, ..Bot::new(&self.six) });
            sim.phase == Phase::Won && (!clean || sim.lost() == 0)
        })
    }

    /// The strongest waves it gets through like that, as a part of those of the setup, to within three hundredths.
    pub fn margin(&self, setup: &Setup, clean: bool) -> f32 {
        let holds = |m: f32| self.wins(&stronger(setup, m), clean);
        let (mut low, mut high) = (0.15f32, 6.0f32);
        for _ in 0..7 {
            let middle = (low * high).sqrt();
            if holds(middle) { low = middle } else { high = middle }
        }
        low
    }

    pub fn setup(&self, level: usize) -> Setup {
        setup(level, self.perks.clone())
    }
}

/// The same with all waves but the first ones so many times as strong, bosses included.
pub fn stronger(setup: &Setup, times: f32) -> Setup {
    let mut set = setup.clone();
    set.each.iter_mut().skip(FIRST).for_each(|x| *x *= times);
    set
}
