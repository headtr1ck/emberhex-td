//! What there is: the kinds of enemies and towers, and all their numbers.

use serde::{Deserialize, Serialize};

/// What a hit does its harm with. Armour stops solid shot, half of a blast, and nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    Shot,
    Blast,
    Energy,
    Fire,
    Toxin,
}

pub const HARMS: [Harm; 5] = [Harm::Shot, Harm::Blast, Harm::Energy, Harm::Fire, Harm::Toxin];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enemy {
    Crawler,
    Skitterer,
    Swarmling,
    Shellback,
    Spore,
    Manta,
    Mender,
    Brood,
    Wraith,
    Magmite,
    Burrower,
    Queen,
    Titan,
    Husk,
    Shard,
    Geode,
    Warden,
    Siphon,
    Hulk,
    Hollow,
}

pub const ENEMIES: [Enemy; 20] = [
    Enemy::Crawler,
    Enemy::Skitterer,
    Enemy::Swarmling,
    Enemy::Shellback,
    Enemy::Spore,
    Enemy::Manta,
    Enemy::Mender,
    Enemy::Brood,
    Enemy::Wraith,
    Enemy::Magmite,
    Enemy::Burrower,
    Enemy::Queen,
    Enemy::Titan,
    Enemy::Husk,
    Enemy::Shard,
    Enemy::Geode,
    Enemy::Warden,
    Enemy::Siphon,
    Enemy::Hulk,
    Enemy::Hollow,
];

#[derive(Clone, Copy, Debug)]
pub struct EnemySpec {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub health: f32,
    /// Hexes a second.
    pub speed: f32,
    /// Taken off every solid shot, and half of it off a blast.
    pub armour: f32,
    /// How much of each kind of harm gets through, in the order of `HARMS`. 0 is immune.
    pub takes: [f32; 5],
    /// How much of a slowing works on it, and how much of a stun.
    pub slowed: f32,
    pub stunned: f32,
    pub flies: bool,
    pub boss: bool,
    /// Ember in its body.
    pub ember: u32,
    /// What the reactor loses when it gets through.
    pub bite: u32,
    /// How large it is, for hits near it.
    pub size: f32,
    /// How much of a wave's budget one of them takes, and how far apart they come, in seconds.
    pub worth: f32,
    pub gap: f32,
}

const PLAIN: EnemySpec = EnemySpec {
    id: "",
    name: "",
    about: "",
    health: 60.0,
    speed: 1.0,
    armour: 0.0,
    takes: [1.0; 5],
    slowed: 1.0,
    stunned: 1.0,
    flies: false,
    boss: false,
    ember: 5,
    bite: 1,
    size: 0.25,
    worth: 5.0,
    gap: 0.9,
};

impl Enemy {
    pub fn spec(self) -> &'static EnemySpec {
        const SPECS: [EnemySpec; 20] = [
            EnemySpec { id: "crawler", name: "Crawler", about: "The common sort. Nothing special, but there are many.", ..PLAIN },
            EnemySpec {
                id: "skitterer",
                name: "Skitterer",
                about: "Runs twice as fast as the rest. Slow it down, or make its way longer.",
                health: 38.0,
                speed: 2.0,
                ember: 4,
                worth: 4.5,
                gap: 0.7,
                size: 0.2,
                ..PLAIN
            },
            EnemySpec {
                id: "swarmling",
                name: "Swarmling",
                about: "Tiny and never alone. Blasts, fire and lightning clear them in bunches.",
                health: 15.0,
                speed: 1.45,
                ember: 1,
                worth: 1.35,
                gap: 0.22,
                size: 0.13,
                ..PLAIN
            },
            EnemySpec {
                id: "shellback",
                name: "Shellback",
                about: "Small shots bounce off its shell. Use heavy ones, energy, fire or poison.",
                health: 210.0,
                speed: 0.55,
                armour: 9.0,
                ember: 14,
                bite: 2,
                worth: 17.0,
                gap: 2.0,
                size: 0.38,
                ..PLAIN
            },
            EnemySpec {
                id: "spore",
                name: "Spore",
                about: "Drifts over walls and mazes, straight to the reactor.",
                health: 58.0,
                speed: 0.85,
                flies: true,
                ember: 6,
                worth: 6.5,
                gap: 1.0,
                ..PLAIN
            },
            EnemySpec {
                id: "manta",
                name: "Manta",
                about: "A fast flyer with armoured wings.",
                health: 125.0,
                speed: 1.35,
                armour: 4.0,
                flies: true,
                ember: 12,
                bite: 2,
                worth: 14.0,
                gap: 1.4,
                size: 0.4,
                ..PLAIN
            },
            EnemySpec {
                id: "mender",
                name: "Mender",
                about: "Heals everything near it. Kill it first.",
                health: 95.0,
                speed: 0.85,
                ember: 12,
                worth: 14.0,
                gap: 2.2,
                ..PLAIN
            },
            EnemySpec {
                id: "brood",
                name: "Brood Mother",
                about: "Bursts into six swarmlings when it dies.",
                health: 230.0,
                speed: 0.7,
                ember: 10,
                bite: 3,
                worth: 20.0,
                gap: 2.4,
                size: 0.4,
                ..PLAIN
            },
            EnemySpec {
                id: "wraith",
                name: "Wraith",
                about: "Energy passes right through it, and nothing slows it down.",
                health: 120.0,
                speed: 1.15,
                takes: [0.85, 1.0, 0.0, 1.0, 1.0],
                slowed: 0.0,
                ember: 11,
                worth: 14.0,
                gap: 1.3,
                size: 0.3,
                ..PLAIN
            },
            EnemySpec {
                id: "magmite",
                name: "Magmite",
                about: "Living lava. Fire does nothing to it, poison very little.",
                health: 270.0,
                speed: 0.75,
                armour: 4.0,
                takes: [1.0, 1.0, 0.85, 0.0, 0.25],
                ember: 16,
                bite: 2,
                worth: 20.0,
                gap: 2.0,
                size: 0.35,
                ..PLAIN
            },
            EnemySpec {
                id: "burrower",
                name: "The Burrower",
                about: "Dives under your guns. Nothing can touch it while it is underground.",
                health: 2100.0,
                speed: 0.5,
                armour: 5.0,
                slowed: 0.5,
                stunned: 0.25,
                boss: true,
                ember: 140,
                bite: 10,
                worth: 150.0,
                gap: 6.0,
                size: 0.55,
                ..PLAIN
            },
            EnemySpec {
                id: "queen",
                name: "The Queen",
                about: "Flies slowly to the reactor and drops spores all the way.",
                health: 2300.0,
                speed: 0.36,
                armour: 3.0,
                slowed: 0.5,
                stunned: 0.25,
                flies: true,
                boss: true,
                ember: 160,
                bite: 10,
                worth: 170.0,
                gap: 7.0,
                size: 0.6,
                ..PLAIN
            },
            EnemySpec {
                id: "titan",
                name: "The Titan",
                about: "Every stamp of its feet knocks out the towers near it.",
                health: 6000.0,
                speed: 0.34,
                armour: 12.0,
                takes: [1.0, 1.0, 1.0, 0.7, 0.7],
                slowed: 0.4,
                stunned: 0.0,
                boss: true,
                ember: 300,
                bite: 20,
                worth: 420.0,
                gap: 9.0,
                size: 0.7,
                ..PLAIN
            },
            EnemySpec {
                id: "husk",
                name: "Husk",
                about: "Gets up again after its first death, unless fire or a blast killed it.",
                health: 85.0,
                speed: 0.95,
                ember: 8,
                worth: 9.5,
                gap: 1.0,
                ..PLAIN
            },
            EnemySpec {
                id: "shard",
                name: "Shard",
                about: "Splinters that run. Light goes through them, and cold hardly slows them.",
                health: 24.0,
                speed: 1.7,
                takes: [1.0, 1.0, 0.5, 1.0, 1.0],
                slowed: 0.3,
                ember: 2,
                worth: 2.4,
                gap: 0.28,
                size: 0.15,
                ..PLAIN
            },
            EnemySpec {
                id: "geode",
                name: "Geode",
                about: "Hard as rock, and poison finds nothing in it. Breaks into five shards.",
                health: 250.0,
                speed: 0.6,
                armour: 10.0,
                takes: [1.0, 1.0, 1.0, 0.8, 0.2],
                ember: 13,
                bite: 3,
                worth: 26.0,
                gap: 2.2,
                size: 0.38,
                ..PLAIN
            },
            EnemySpec {
                id: "warden",
                name: "Warden",
                about: "Puts shields on everything near it. Fire and poison pass through a shield.",
                health: 150.0,
                speed: 0.8,
                ember: 15,
                bite: 2,
                worth: 19.0,
                gap: 2.4,
                size: 0.3,
                ..PLAIN
            },
            EnemySpec {
                id: "siphon",
                name: "Siphon",
                about: "Flies, and drinks the current of the towers it passes until they stop.",
                health: 100.0,
                speed: 0.95,
                flies: true,
                ember: 11,
                bite: 2,
                worth: 13.0,
                gap: 1.3,
                size: 0.35,
                ..PLAIN
            },
            EnemySpec {
                id: "hulk",
                name: "The Hollowed",
                about: "A dead titan that walks. Shards burst from it with each quarter of its health.",
                health: 4600.0,
                speed: 0.36,
                armour: 9.0,
                takes: [1.0, 1.0, 1.0, 0.8, 0.6],
                slowed: 0.4,
                stunned: 0.0,
                boss: true,
                ember: 320,
                bite: 20,
                worth: 430.0,
                gap: 9.0,
                size: 0.7,
                ..PLAIN
            },
            EnemySpec {
                id: "hollow",
                name: "The Hollow",
                about: "It closes, and hardly anything hurts it. While it is closed, the dead get up around it.",
                health: 5600.0,
                speed: 0.27,
                armour: 6.0,
                slowed: 0.3,
                stunned: 0.0,
                boss: true,
                ember: 500,
                bite: 20,
                worth: 650.0,
                gap: 9.0,
                size: 0.75,
                ..PLAIN
            },
        ];
        &SPECS[self as usize]
    }

    /// The pale ones from below, not the hive.
    pub fn hollow(self) -> bool {
        self as usize >= Enemy::Husk as usize
    }

    pub fn takes(self, harm: Harm) -> f32 {
        self.spec().takes[harm as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tower {
    Pulse,
    Mortar,
    Cryo,
    Flamer,
    Flak,
    Railgun,
    Tesla,
    Rockets,
    Minelayer,
    Laser,
    Relay,
    Toxin,
    Dronepad,
}

/// In the order in which they are unlocked.
pub const TOWERS: [Tower; 13] = [
    Tower::Pulse,
    Tower::Mortar,
    Tower::Flamer,
    Tower::Rockets,
    Tower::Flak,
    Tower::Railgun,
    Tower::Cryo,
    Tower::Tesla,
    Tower::Minelayer,
    Tower::Laser,
    Tower::Relay,
    Tower::Toxin,
    Tower::Dronepad,
];

/// The level at which a tower takes one of its final forms.
pub const TOP: u8 = 4;

/// What a tower of a certain level does. What doesn't apply is 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    /// A hit, or for beams, flames, clouds and pools, a second.
    pub damage: f32,
    /// Shots a second.
    pub rate: f32,
    pub range: f32,
    /// Can't reach closer than this.
    pub least: f32,
    /// How wide a blast or cloud is.
    pub radius: f32,
    /// How much armour a hit ignores.
    pub pierce: f32,
    /// Shells, rockets, beams or drones at once; jumps for lightning; mines in store.
    pub count: u32,
    /// Slows to this much less speed (0.3 is 30% slower), and for how long.
    pub slow: f32,
    pub slow_time: f32,
    pub stun: f32,
    /// Harm each second that goes on after the hit, and for how long.
    pub lasting: f32,
    pub lasting_time: f32,
    /// Everything else hurts the target this much more.
    pub brittle: f32,
    /// For the relay: how much more damage, range and speed its neighbours get.
    pub boost: [f32; 3],
}

const NONE: Stats = Stats {
    damage: 0.0,
    rate: 0.0,
    range: 0.0,
    least: 0.0,
    radius: 0.0,
    pierce: 0.0,
    count: 1,
    slow: 0.0,
    slow_time: 0.0,
    stun: 0.0,
    lasting: 0.0,
    lasting_time: 0.0,
    brittle: 0.0,
    boost: [0.0; 3],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Both,
    Ground,
    Air,
}

#[derive(Clone, Copy, Debug)]
pub struct TowerSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub cost: u32,
    pub harm: Harm,
    pub reach: Reach,
    /// The final forms: name, and what is special about it. The third has to be earned.
    pub forms: [(&'static str, &'static str); 3],
}

/// A range that covers any map.
pub const EVERYWHERE: f32 = 40.0;
/// How deep a wall of fire is: so far from its middle they burn.
pub const WALL: f32 = 0.5;

impl Tower {
    pub fn spec(self) -> &'static TowerSpec {
        const SPECS: [TowerSpec; 13] = [
            TowerSpec {
                id: "pulse",
                name: "Pulse Gun",
                about: "Fast and cheap, hits air and ground. Weak against armour.",
                cost: 60,
                harm: Harm::Shot,
                reach: Reach::Both,
                forms: [
                    ("Gatling", "Fires more than twice as fast"),
                    ("Ember Rounds", "Heavier shots that set targets on fire"),
                    ("Trident", "Shoots at three targets at once"),
                ],
            },
            TowerSpec {
                id: "mortar",
                name: "Mortar",
                about: "Lobs shells far over the field. Ground only, and not close by.",
                cost: 110,
                harm: Harm::Blast,
                reach: Reach::Ground,
                forms: [
                    ("Siege Shell", "One huge blast"),
                    ("Cluster", "Five small bombs over a wide area"),
                    ("Magma Shell", "Leaves a lake of fire where it lands"),
                ],
            },
            TowerSpec {
                id: "cryo",
                name: "Cryo Emitter",
                about: "Slows everything around it.",
                cost: 75,
                harm: Harm::Energy,
                reach: Reach::Both,
                forms: [
                    ("Deep Freeze", "Bitter cold, and now and then everything freezes solid"),
                    ("Long Winter", "Everything is slowed, wherever it is on the map"),
                    ("Blizzard", "The cold itself wounds everything around it"),
                ],
            },
            TowerSpec {
                id: "flamer",
                name: "Flamethrower",
                about: "Burns all in a short cone, through any armour. Ground only.",
                cost: 90,
                harm: Harm::Fire,
                reach: Reach::Ground,
                forms: [
                    ("Ring of Fire", "Burns all around itself at once"),
                    ("Wall of Fire", "Keeps a wall of flames burning across their way"),
                    ("Inferno", "A longer, wider, hotter flame"),
                ],
            },
            TowerSpec {
                id: "flak",
                name: "Flak Battery",
                about: "Bursting shells against flyers. Air only.",
                cost: 80,
                harm: Harm::Blast,
                reach: Reach::Air,
                forms: [
                    ("Shrapnel", "Much larger bursts"),
                    ("Wingbreaker", "Bursts slow flyers to a crawl"),
                    ("Low Fuse", "Shoots at the ground as well"),
                ],
            },
            TowerSpec {
                id: "railgun",
                name: "Railgun",
                about: "One shot goes through everything in a long line, armour and all.",
                cost: 160,
                harm: Harm::Shot,
                reach: Reach::Both,
                forms: [
                    ("Lance", "Reaches across the whole map"),
                    ("Twin Rails", "Fires twice as fast"),
                    ("Breaker", "Whoever is hit takes far more damage for a while"),
                ],
            },
            TowerSpec {
                id: "tesla",
                name: "Tesla Coil",
                about: "Lightning that leaps on to others and stuns them for a moment.",
                cost: 130,
                harm: Harm::Energy,
                reach: Reach::Both,
                forms: [
                    ("Storm", "Leaps to many more"),
                    ("Overload", "Stuns for much longer"),
                    ("Ion Storm", "Lightning that burns armour away"),
                ],
            },
            TowerSpec {
                id: "rockets",
                name: "Rocket Battery",
                about: "Rockets that follow their target, in the air or on the ground.",
                cost: 140,
                harm: Harm::Blast,
                reach: Reach::Both,
                forms: [
                    ("Salvo", "Six rockets at once"),
                    ("Warhead", "One great rocket that stuns"),
                    ("Firestorm", "Rockets that set everything ablaze"),
                ],
            },
            TowerSpec {
                id: "minelayer",
                name: "Minelayer",
                about: "Keeps laying mines on the enemies' way. Ground only.",
                cost: 105,
                harm: Harm::Blast,
                reach: Reach::Ground,
                forms: [
                    ("Heavy Mines", "Far bigger blasts"),
                    ("Shock Mines", "Mines that stun, laid faster"),
                    ("Cryo Mines", "Mines that slow whoever they don't kill to a crawl"),
                ],
            },
            TowerSpec {
                id: "laser",
                name: "Laser",
                about: "Burns hotter the longer it holds a target. Ignores armour.",
                cost: 150,
                harm: Harm::Energy,
                reach: Reach::Both,
                forms: [
                    ("Prism", "Three beams at once"),
                    ("Focus", "Melts the strongest, given time"),
                    ("Reclaimer", "Whatever it kills gives twice the ember"),
                ],
            },
            TowerSpec {
                id: "relay",
                name: "Relay",
                about: "Doesn't fight. Makes the towers on the six hexes around it better.",
                cost: 100,
                harm: Harm::Energy,
                reach: Reach::Both,
                forms: [
                    ("Overcharge", "Far more damage and speed"),
                    ("Far Sight", "Far more range, and some damage"),
                    ("Condenser", "Gathers 35 ember with every wave"),
                ],
            },
            TowerSpec {
                id: "toxin",
                name: "Toxin Sprayer",
                about: "Clouds of poison that ignore armour. Ground only.",
                cost: 100,
                harm: Harm::Toxin,
                reach: Reach::Ground,
                forms: [
                    ("Corrosion", "Eats away armour"),
                    ("Plague", "The poison lasts, and spreads when a victim dies"),
                    ("Nerve Gas", "Clouds in which everything crawls"),
                ],
            },
            TowerSpec {
                id: "dronepad",
                name: "Drone Pad",
                about: "Drones that fly out and hunt over a wide area.",
                cost: 170,
                harm: Harm::Shot,
                reach: Reach::Both,
                forms: [
                    ("Swarm", "Five quick drones"),
                    ("Hunters", "Two heavy drones that pierce armour"),
                    ("Bombers", "Three drones that drop bombs into the crowd"),
                ],
            },
        ];
        &SPECS[self as usize]
    }

    pub fn from_id(id: &str) -> Option<Self> {
        TOWERS.into_iter().find(|t| t.spec().id == id)
    }

    /// What the step up to a level costs. Level 1 is building it.
    pub fn price(self, level: u8) -> u32 {
        let times = [1.0, 0.8, 1.4, 2.6][level as usize - 1];
        // to the next 5
        ((self.spec().cost as f32 * times / 5.0).round() * 5.0) as u32
    }

    /// Whom it can shoot at.
    pub fn reach(self, level: u8, form: u8) -> Reach {
        if self == Self::Flak && level >= TOP && form == 2 { Reach::Both } else { self.spec().reach }
    }

    /// `form` counts only at the top level.
    pub fn stats(self, level: u8, form: u8) -> Stats {
        let l = level as usize - 1;
        let by = |values: [f32; 3]| values[l.min(2)];
        let top = (level >= TOP).then_some(form);
        match self {
            Self::Pulse => {
                let s = Stats { damage: by([8.0, 14.5, 26.0]), rate: 2.5, range: by([2.4, 2.55, 2.7]), ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 28.0, rate: 5.6, range: 2.8, ..s },
                    Some(1) => Stats { damage: 54.0, pierce: 14.0, range: 3.0, lasting: 38.0, lasting_time: 3.0, ..s },
                    Some(_) => Stats { damage: 23.0, rate: 3.2, range: 2.9, count: 3, ..s },
                }
            }
            Self::Mortar => {
                let s = Stats {
                    damage: by([30.0, 50.0, 84.0]),
                    rate: 0.5,
                    range: by([4.2, 4.5, 4.8]),
                    least: 1.4,
                    radius: by([0.85, 0.9, 1.0]),
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 215.0, radius: 1.45, rate: 0.45, ..s },
                    Some(1) => Stats { damage: 72.0, radius: 0.85, count: 5, ..s },
                    Some(_) => Stats { damage: 105.0, radius: 1.1, lasting: 70.0, lasting_time: 2.0, ..s },
                }
            }
            Self::Cryo => {
                let s = Stats { slow: by([0.32, 0.40, 0.48]), slow_time: 0.4, range: by([1.7, 1.9, 2.1]), rate: 5.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { slow: 0.6, stun: 1.2, range: 2.2, ..s },
                    Some(1) => Stats { slow: 0.32, range: EVERYWHERE, ..s },
                    Some(_) => Stats { slow: 0.5, damage: 62.0, range: 2.3, ..s },
                }
            }
            Self::Flamer => {
                let s = Stats {
                    damage: by([21.0, 34.0, 53.0]),
                    range: by([1.65, 1.75, 1.9]),
                    radius: 0.5,
                    lasting: by([7.0, 12.0, 20.0]),
                    lasting_time: 2.5,
                    rate: 10.0,
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 88.0, range: 1.9, radius: 5.0, lasting: 34.0, count: 3, ..s },
                    Some(1) => Stats { damage: 470.0, range: 2.1, radius: WALL, lasting: 140.0, lasting_time: 4.0, count: 2, ..s },
                    Some(_) => Stats { damage: 135.0, range: 2.4, radius: 0.65, lasting: 40.0, ..s },
                }
            }
            Self::Flak => {
                let s =
                    Stats { damage: by([15.0, 26.0, 44.0]), rate: 2.0, range: by([3.3, 3.5, 3.7]), radius: by([0.7, 0.75, 0.8]), ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 105.0, radius: 1.35, range: 4.0, ..s },
                    Some(1) => Stats { damage: 60.0, slow: 0.45, slow_time: 1.2, radius: 0.95, range: 4.0, ..s },
                    Some(_) => Stats { damage: 62.0, radius: 0.95, range: 3.6, ..s },
                }
            }
            Self::Railgun => {
                let s =
                    Stats { damage: by([56.0, 94.0, 158.0]), rate: 0.5, range: by([4.0, 4.3, 4.6]), pierce: 100.0, radius: 0.3, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 315.0, range: 9.0, ..s },
                    Some(1) => Stats { damage: 175.0, rate: 1.05, range: 5.0, ..s },
                    Some(_) => Stats { damage: 225.0, brittle: 0.35, range: 5.4, ..s },
                }
            }
            Self::Tesla => {
                let s = Stats {
                    damage: by([19.0, 32.0, 54.0]),
                    rate: 0.95,
                    range: by([2.2, 2.3, 2.45]),
                    count: [3, 4, 5][l.min(2)],
                    stun: by([0.2, 0.25, 0.3]),
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 92.0, count: 11, range: 2.7, ..s },
                    Some(1) => Stats { damage: 98.0, stun: 0.95, count: 6, range: 2.6, ..s },
                    Some(_) => Stats { damage: 84.0, count: 7, range: 2.6, ..s },
                }
            }
            Self::Rockets => {
                let s = Stats { damage: by([24.0, 40.0, 67.0]), rate: 0.7, count: 2, range: by([3.4, 3.6, 3.8]), radius: 0.6, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 58.0, count: 6, range: 4.1, ..s },
                    Some(1) => Stats { damage: 300.0, count: 1, radius: 1.1, stun: 0.5, range: 4.3, rate: 0.6, ..s },
                    Some(_) => Stats { damage: 88.0, count: 3, radius: 0.85, lasting: 60.0, lasting_time: 3.0, range: 4.1, ..s },
                }
            }
            Self::Minelayer => {
                let s = Stats {
                    damage: by([72.0, 120.0, 200.0]),
                    rate: 0.34,
                    range: by([2.0, 2.2, 2.4]),
                    radius: 0.8,
                    count: [4, 5, 6][l.min(2)],
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 540.0, radius: 1.25, ..s },
                    Some(1) => Stats { damage: 225.0, rate: 0.6, stun: 0.8, radius: 1.0, count: 8, ..s },
                    Some(_) => Stats { damage: 190.0, rate: 0.5, slow: 0.65, slow_time: 3.0, radius: 1.15, count: 7, ..s },
                }
            }
            Self::Laser => {
                let s = Stats { damage: by([18.0, 30.0, 50.0]), range: by([2.7, 2.85, 3.0]), rate: 10.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 62.0, count: 3, range: 3.2, ..s },
                    Some(1) => Stats { damage: 145.0, range: 3.4, ..s },
                    Some(_) => Stats { damage: 92.0, range: 3.3, ..s },
                }
            }
            Self::Relay => {
                let s = Stats { range: 1.05, boost: [by([0.18, 0.27, 0.38]), by([0.06, 0.09, 0.12]), by([0.05, 0.08, 0.12])], ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { boost: [0.65, 0.12, 0.25], ..s },
                    Some(1) => Stats { boost: [0.50, 0.38, 0.12], ..s },
                    Some(_) => Stats { boost: [0.45, 0.12, 0.12], ..s },
                }
            }
            Self::Toxin => {
                let s = Stats {
                    damage: by([13.0, 22.0, 37.0]),
                    rate: 0.4,
                    range: by([2.6, 2.8, 3.0]),
                    radius: by([0.8, 0.85, 0.95]),
                    lasting: by([5.0, 8.0, 14.0]),
                    lasting_time: 3.0,
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 88.0, radius: 1.15, range: 3.3, brittle: 0.2, ..s },
                    Some(1) => Stats { damage: 74.0, radius: 1.1, range: 3.3, lasting: 48.0, lasting_time: 7.0, ..s },
                    Some(_) => Stats { damage: 62.0, radius: 1.15, range: 3.3, lasting: 20.0, slow: 0.55, slow_time: 0.5, ..s },
                }
            }
            Self::Dronepad => {
                let s = Stats { damage: by([12.5, 21.0, 35.0]), rate: 2.2, count: 2, range: by([4.0, 4.4, 4.8]), pierce: 2.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 34.0, count: 5, rate: 2.6, pierce: 12.0, range: 5.2, ..s },
                    Some(1) => Stats { damage: 150.0, count: 2, rate: 1.4, pierce: 40.0, range: 5.6, ..s },
                    Some(_) => Stats { damage: 68.0, count: 3, rate: 1.1, pierce: 6.0, radius: 0.75, range: 5.2, ..s },
                }
            }
        }
    }
}
