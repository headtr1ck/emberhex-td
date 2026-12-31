//! Research: small, lasting improvements bought with stars.

use serde::{Deserialize, Serialize};

pub const RESEARCH: [(&str, &str); 10] = [
    ("Ballistics", "+4% damage of guns, railguns and drones"),
    ("Explosives", "+4% damage of blasts"),
    ("Energy", "+4% damage of lasers and lightning"),
    ("Chemistry", "+5% damage of fire and poison"),
    ("Optics", "+2% range"),
    ("Cryogenics", "+6% longer slowing and stuns"),
    ("Reserves", "+15 ember to start with"),
    ("Plating", "+1 reactor integrity"),
    ("Recovery", "+2% ember from creatures"),
    ("Fabrication", "-2% price of towers and upgrades"),
];

/// Each can be taken this many times. The first costs 1 star, the next 2, and so on.
pub const RANKS: u8 = 5;

/// A tower can be mastered this far.
pub const MASTERY: u8 = 5;
/// From this mastery on a tower has a third final form.
pub const THIRD: u8 = 3;
/// What each step of mastery costs, in cinders.
pub const MASTERY_PRICE: [u32; MASTERY as usize] = [40, 80, 140, 220, 320];

/// All that lasts from one fight to the next.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Saved")]
pub struct Perks {
    /// Ranks of research, bought with stars.
    pub ranks: [u8; 10],
    /// How well each tower is known, bought with cinders.
    pub mastery: [u8; 13],
    /// Ranks of the powers. 0 is not there yet.
    pub powers: [u8; 4],
}

/// The first version kept nothing but research.
#[derive(Deserialize)]
#[serde(untagged)]
enum Saved {
    Ranks([u8; 10]),
    All {
        ranks: [u8; 10],
        #[serde(default)]
        mastery: [u8; 13],
        #[serde(default)]
        powers: [u8; 4],
    },
}

impl From<Saved> for Perks {
    fn from(s: Saved) -> Self {
        match s {
            Saved::Ranks(ranks) => Self { ranks, ..Self::default() },
            Saved::All { ranks, mastery, powers } => Self { ranks, mastery, powers },
        }
    }
}

impl Perks {
    pub fn mastered(&self, tower: crate::kinds::Tower) -> u8 {
        self.mastery[tower as usize]
    }
    /// How many final forms of a tower there are to choose from.
    pub fn forms(&self, tower: crate::kinds::Tower) -> u8 {
        if self.mastered(tower) >= THIRD { 3 } else { 2 }
    }
    pub fn power(&self, power: crate::powers::Power) -> u8 {
        self.powers[power as usize]
    }
    pub fn spent(&self) -> u32 {
        self.ranks.iter().map(|r| (1..=u32::from(*r)).sum::<u32>()).sum()
    }
    /// The price of the next rank, unless it is at its highest.
    pub fn price(&self, which: usize) -> Option<u32> {
        (self.ranks[which] < RANKS).then(|| u32::from(self.ranks[which]) + 1)
    }
    fn times(&self, which: usize, each: f32) -> f32 {
        1.0 + f32::from(self.ranks[which]) * each
    }
    pub fn damage(&self, harm: crate::kinds::Harm) -> f32 {
        use crate::kinds::Harm::*;
        match harm {
            Shot => self.times(0, 0.04),
            Blast => self.times(1, 0.04),
            Energy => self.times(2, 0.04),
            Fire | Toxin => self.times(3, 0.05),
        }
    }
    pub fn range(&self) -> f32 {
        self.times(4, 0.02)
    }
    pub fn hold(&self) -> f32 {
        self.times(5, 0.06)
    }
    pub fn ember_at_start(&self) -> u32 {
        u32::from(self.ranks[6]) * 15
    }
    pub fn integrity(&self) -> u32 {
        u32::from(self.ranks[7])
    }
    pub fn ember(&self) -> f32 {
        self.times(8, 0.02)
    }
    pub fn price_of(&self, price: u32) -> u32 {
        (price as f32 * self.times(9, -0.02)).round() as u32
    }
}
