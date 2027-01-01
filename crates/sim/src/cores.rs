//! Cores: a few creatures have one in them, and research into their kind is bought with it. Who has one is
//! settled before a mission begins, outside of the rules: they only get to know it (`Setup::carriers`).

use serde::{Deserialize, Serialize};

use crate::kinds::Enemy;
use crate::levels::Luck;
use crate::perks::{Perks, RANKS, RESEARCH};
use crate::sim::Wave;

/// Whose cores each subject of research takes, in the order of `RESEARCH`.
pub const SUBJECTS: [Enemy; RESEARCH.len()] = [
    Enemy::Crawler,
    Enemy::Shellback,
    Enemy::Mender,
    Enemy::Spore,
    Enemy::Manta,
    Enemy::Skitterer,
    Enemy::Swarmling,
    Enemy::Magmite,
    Enemy::Brood,
    Enemy::Burrower,
];

/// All the cores one subject takes to its end.
pub const ALL: u32 = (RANKS as u32) * (RANKS as u32 + 1) / 2;

/// A shiny has so many times the health of its kind.
pub const TOUGH: f32 = 2.0;

/// After any core so many waves have to be held before there is another one: so starting over and over
/// brings nothing.
const REST: u32 = 5;
/// Who has given none for so many waves has its turn as soon as it comes.
const LONG: u32 = 200;
/// A burrower has to grow for so many waves.
const GROWS: u32 = 70;
/// How often a level brings none at all, and how often a second one.
const NONE: f32 = 0.08;
const SECOND: f32 = 0.25;
/// Beyond its own waves an endless mission counts as another level every so many.
const STRETCH: usize = 15;

/// The subject a creature belongs to, if it has one.
pub fn subject(enemy: Enemy) -> Option<usize> {
    SUBJECTS.iter().position(|s| *s == enemy)
}

/// The cores a player has found, for each subject.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cores {
    /// How many in all, also those that were spent.
    pub found: [u32; SUBJECTS.len()],
    /// How many waves were held since the last one.
    pub dry: [u32; SUBJECTS.len()],
}

impl Cores {
    pub fn find(&mut self, enemy: Enemy) {
        if let Some(i) = subject(enemy) {
            self.found[i] += 1;
            self.dry[i] = 0;
        }
    }
    /// So many waves were held in a mission that is over.
    pub fn held(&mut self, waves: u32) {
        self.dry.iter_mut().for_each(|d| *d += waves);
    }
    /// What is left to spend.
    pub fn free(&self, which: usize, perks: &Perks) -> u32 {
        self.found[which].saturating_sub(perks.spent(which))
    }
    /// The same number as long as nothing has changed: a mission begun again is the same again.
    pub fn chance(&self, level: usize) -> u32 {
        self.found.iter().chain(&self.dry).fold(level as u32 + 1, |n, x| (n ^ x).wrapping_mul(0x0100_0193).rotate_left(9))
    }
}

/// Who has a core in a mission: in which wave (from 0), and of which kind. `own` waves belong to the level, all
/// after them to an endless mission. In a level there are two at most, and mostly one; who has given none for
/// long comes first. A burrower counts as well, but isn't a shiny.
pub fn carriers(waves: &[Wave], own: usize, cores: &Cores, chance: u32) -> Vec<(usize, Enemy)> {
    let mut luck = Luck(chance);
    // (the first numbers of two that are close are close as well)
    for _ in 0..3 {
        luck.next();
    }
    let comes = |wave: usize, e: Enemy| waves[wave].0.iter().any(|g| g.enemy == e && g.alpha == 1.0 && g.count > 0);
    let burrower = SUBJECTS.len() - 1;
    let mut dry = cores.dry;
    let mut all = vec![];
    let (mut from, mut until) = (0, own.min(waves.len()));
    while from < until {
        let mut here: Vec<(usize, Enemy)> = vec![];
        let long = (until - from) as u32;
        if dry[burrower] + if from > 0 { long } else { 0 } >= GROWS
            && let Some(w) = (from..until).find(|w| comes(*w, Enemy::Burrower))
        {
            here.push((w, Enemy::Burrower));
            dry[burrower] = 0;
        }
        let rested = dry.iter().min().is_some_and(|d| *d >= REST) || from > 0 || !here.is_empty();
        let lucky = luck.next();
        let most = if lucky > 1.0 - SECOND { 2 } else { 1 };
        while rested && here.len() < most {
            // (nobody has got to know the first wave yet)
            let kinds: Vec<(usize, Vec<usize>)> = (0..burrower)
                .filter(|i| !here.iter().any(|h| h.1 == SUBJECTS[*i]))
                .map(|i| (i, (from.max(1)..until).filter(|w| comes(*w, SUBJECTS[i])).collect()))
                .filter(|k: &(usize, Vec<usize>)| !k.1.is_empty())
                .collect();
            // (those that nobody needs any more come only where there are no others)
            let weight = |i: usize| if cores.found[i] < ALL { (dry[i] as f32 + 1.0).powi(2) } else { 0.001 };
            let turn = kinds.iter().filter(|k| cores.found[k.0] < ALL && dry[k.0] >= LONG).max_by_key(|k| dry[k.0]);
            if turn.is_none() && lucky < NONE {
                break;
            }
            let mut at = luck.next() * kinds.iter().map(|k| weight(k.0)).sum::<f32>();
            let drawn = kinds.iter().find(|k| {
                at -= weight(k.0);
                at < 0.0
            });
            let Some((i, when)) = turn.or(drawn).or(kinds.last()) else { break };
            here.push((when[(luck.next() * when.len() as f32) as usize], SUBJECTS[*i]));
            dry[*i] = 0;
        }
        dry.iter_mut().for_each(|d| *d += long);
        all.extend(here);
        (from, until) = (until, (until + STRETCH).min(waves.len()));
    }
    all
}
