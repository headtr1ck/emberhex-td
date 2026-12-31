//! What the player does with their own hand in a fight. Each needs time to charge again.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Power {
    Lance,
    Stasis,
    Surge,
    Aegis,
}

pub const POWERS: [Power; 4] = [Power::Lance, Power::Stasis, Power::Surge, Power::Aegis];

/// The most a power can be raised to; the first rank comes with it.
pub const POWER_RANKS: u8 = 4;

pub struct PowerSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// What each further rank adds.
    pub more: &'static str,
    /// It is there once so many levels are won.
    pub after: usize,
    /// Seconds to charge.
    pub charge: f32,
    /// It is aimed at a place on the field.
    pub aimed: bool,
}

impl Power {
    pub fn spec(self) -> &'static PowerSpec {
        const SPECS: [PowerSpec; 4] = [
            PowerSpec {
                id: "lance",
                name: "Orbital Lance",
                about: "The ship above fires one shot through the clouds. Hits air and ground.",
                more: "+50% damage, a little wider",
                after: 3,
                charge: 40.0,
                aimed: true,
            },
            PowerSpec {
                id: "stasis",
                name: "Stasis Field",
                about: "Stops everything in a wide circle dead. Bosses only slow down.",
                more: "+0.7 seconds, a little wider",
                after: 8,
                charge: 45.0,
                aimed: true,
            },
            PowerSpec {
                id: "surge",
                name: "Ember Surge",
                about: "The reactor lets go: all towers work much faster for a while.",
                more: "+15% speed, +1 second",
                after: 14,
                charge: 60.0,
                aimed: false,
            },
            PowerSpec {
                id: "aegis",
                name: "Aegis",
                about: "A shield round the reactor. Whatever reaches it burns up and does no harm, a boss half as much as else.",
                more: "+2 seconds",
                after: 21,
                charge: 80.0,
                aimed: false,
            },
        ];
        &SPECS[self as usize]
    }

    pub fn radius(self, rank: u8) -> f32 {
        let more = f32::from(rank.max(1) - 1);
        match self {
            Power::Lance => 1.15 + 0.12 * more,
            Power::Stasis => 1.9 + 0.15 * more,
            _ => 0.0,
        }
    }

    /// How long it lasts, in seconds.
    pub fn time(self, rank: u8) -> f32 {
        let more = f32::from(rank.max(1) - 1);
        match self {
            // until it strikes
            Power::Lance => 0.55,
            Power::Stasis => 2.6 + 0.7 * more,
            Power::Surge => 7.0 + more,
            Power::Aegis => 8.0 + 2.0 * more,
        }
    }

    /// Lance: harm, for creatures of plain strength. Surge: how much faster.
    pub fn strength(self, rank: u8) -> f32 {
        let more = f32::from(rank.max(1) - 1);
        match self {
            Power::Lance => 190.0 * (1.0 + 0.5 * more),
            Power::Surge => 0.6 + 0.15 * more,
            _ => 0.0,
        }
    }

    /// The price of the next rank in cinders, unless it is at its highest.
    pub fn price(rank: u8) -> Option<u32> {
        [150, 300, 500].get(usize::from(rank.max(1)) - 1).copied()
    }
}
