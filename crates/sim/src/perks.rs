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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Perks(pub [u8; 10]);

impl Perks {
    pub fn spent(&self) -> u32 {
        self.0.iter().map(|r| (1..=u32::from(*r)).sum::<u32>()).sum()
    }
    /// The price of the next rank, unless it is at its highest.
    pub fn price(&self, which: usize) -> Option<u32> {
        (self.0[which] < RANKS).then(|| u32::from(self.0[which]) + 1)
    }
    fn times(&self, which: usize, each: f32) -> f32 {
        1.0 + f32::from(self.0[which]) * each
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
        u32::from(self.0[6]) * 15
    }
    pub fn integrity(&self) -> u32 {
        u32::from(self.0[7])
    }
    pub fn ember(&self) -> f32 {
        self.times(8, 0.02)
    }
    pub fn price_of(&self, price: u32) -> u32 {
        (price as f32 * self.times(9, -0.02)).round() as u32
    }
}
