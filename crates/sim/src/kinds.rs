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

/// The body of a creature as the game shows it, in hexes. `size` in its spec is for hits; this is for
/// getting past each other, and past walls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// How large its model is shown, compared with how it was made.
    pub scale: f32,
    /// From its middle to the tips of its legs, sideways: walls must stay clear of these.
    pub legs: f32,
    /// From its middle to its flank, and to its head: bodies must stay clear of each other, but legs may cross.
    pub flank: f32,
    pub head: f32,
    pub tall: f32,
}

impl Body {
    /// The same, so many times as large.
    pub fn times(self, k: f32) -> Self {
        Self { scale: self.scale * k, legs: self.legs * k, flank: self.flank * k, head: self.head * k, tall: self.tall * k }
    }
}

impl Enemy {
    /// Measured on the models, over a whole step of their walk (`tools/models/measure.py`).
    pub fn body(self) -> Body {
        let (scale, legs, flank, head, tall) = match self {
            Self::Crawler => (0.80, 0.33, 0.125, 0.385, 0.37),
            Self::Skitterer => (0.75, 0.36, 0.065, 0.30, 0.38),
            Self::Swarmling => (1.0, 0.125, 0.065, 0.17, 0.19),
            Self::Shellback => (0.72, 0.445, 0.37, 0.53, 0.52),
            Self::Spore => (0.90, 0.265, 0.21, 0.21, 0.9),
            Self::Manta => (0.90, 0.525, 0.25, 0.30, 0.36),
            Self::Mender => (0.90, 0.21, 0.165, 0.27, 0.40),
            Self::Brood => (0.80, 0.405, 0.26, 0.48, 0.52),
            Self::Wraith => (0.80, 0.305, 0.20, 0.40, 0.58),
            Self::Magmite => (0.75, 0.425, 0.25, 0.45, 0.54),
            Self::Burrower => (0.65, 0.555, 0.25, 0.85, 0.56),
            Self::Queen => (0.90, 1.05, 0.28, 0.80, 1.4),
            Self::Titan => (0.60, 0.81, 0.26, 1.10, 1.66),
            Self::Husk => (0.80, 0.33, 0.125, 0.385, 0.58),
            Self::Shard => (1.0, 0.14, 0.06, 0.17, 0.23),
            Self::Geode => (0.85, 0.33, 0.21, 0.36, 0.61),
            Self::Warden => (0.90, 0.205, 0.13, 0.20, 0.87),
            Self::Siphon => (0.90, 0.49, 0.15, 0.30, 0.86),
            Self::Hulk => (0.60, 0.81, 0.26, 1.10, 1.98),
            Self::Hollow => (0.55, 0.915, 0.20, 0.35, 1.90),
        };
        Body { scale: 1.0, legs, flank, head, tall }.times(scale)
    }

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
                health: 19.0,
                speed: 1.45,
                ember: 1,
                worth: 1.2,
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
                ember: 15,
                bite: 2,
                worth: 18.0,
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
                ember: 7,
                worth: 7.5,
                gap: 1.0,
                ..PLAIN
            },
            EnemySpec {
                id: "manta",
                name: "Manta",
                about: "A fast flyer with armoured wings.",
                health: 88.0,
                speed: 1.35,
                armour: 4.0,
                flies: true,
                ember: 15,
                bite: 2,
                worth: 18.0,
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
                ember: 11,
                worth: 12.0,
                gap: 2.2,
                ..PLAIN
            },
            EnemySpec {
                id: "brood",
                name: "Brood Mother",
                about: "Bursts into six swarmlings when it dies.",
                health: 200.0,
                speed: 0.7,
                ember: 11,
                bite: 2,
                worth: 22.0,
                gap: 2.4,
                size: 0.4,
                ..PLAIN
            },
            EnemySpec {
                id: "wraith",
                name: "Wraith",
                about: "Energy passes right through it, and nothing slows it down.",
                health: 110.0,
                speed: 1.15,
                takes: [0.85, 1.0, 0.0, 1.0, 1.0],
                slowed: 0.0,
                ember: 13,
                worth: 17.0,
                gap: 1.3,
                size: 0.3,
                ..PLAIN
            },
            EnemySpec {
                id: "magmite",
                name: "Magmite",
                about: "Living lava. Fire does nothing to it, poison very little.",
                health: 250.0,
                speed: 0.75,
                armour: 4.0,
                takes: [1.0, 1.0, 0.85, 0.0, 0.25],
                ember: 17,
                bite: 2,
                worth: 22.0,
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
                bite: 6,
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
                bite: 8,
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
                bite: 12,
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
                about: "Hard as rock, and poison finds little in it. Breaks into five shards.",
                health: 190.0,
                speed: 0.6,
                armour: 10.0,
                takes: [1.0, 1.0, 1.0, 0.8, 0.4],
                ember: 14,
                bite: 2,
                worth: 28.0,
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
                ember: 14,
                bite: 2,
                worth: 17.0,
                gap: 2.4,
                size: 0.3,
                ..PLAIN
            },
            EnemySpec {
                id: "siphon",
                name: "Siphon",
                about: "Flies, and drinks the current of the towers it passes until they stop.",
                health: 64.0,
                speed: 0.95,
                flies: true,
                ember: 15,
                bite: 1,
                worth: 18.0,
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
                bite: 12,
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

/// The level at which a tower takes one of its paths.
pub const TOP: u8 = 4;
/// The last step, which splits each path once more.
pub const LAST: u8 = 5;

/// A tower's form is its path, and once it has an ending, three for each more.
pub fn path(form: u8) -> u8 {
    form % 3
}

/// Which ending of its path it has.
pub fn end(form: u8) -> Option<u8> {
    (form / 3).checked_sub(1)
}

/// The form for an ending of a path.
pub fn ending(path: u8, end: u8) -> u8 {
    path + 3 * (end + 1)
}

/// What to choose on the step to a level, on the way to a form.
pub fn choice(level: u8, form: u8) -> u8 {
    if level == LAST { end(form).unwrap_or(0) } else { path(form) }
}

/// What a tower becomes with its last step: first the one that makes its path stronger, then the one
/// that adds a trick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ending {
    BulletStorm,
    Ricochet,
    WhiteHeat,
    PowderKeg,
    Hydra,
    Earthshaker,
    BunkerBuster,
    Carpet,
    Sleepers,
    Eruption,
    Furnace,
    Wildfire,
    TwinWalls,
    BlueFlame,
    Dragon,
    Hornets,
    Barrage,
    Cataclysm,
    Headhunter,
    Hellfire,
}
use Ending::*;

impl Ending {
    /// Its name, and what is special about it.
    pub fn told(self) -> (&'static str, &'static str) {
        match self {
            BulletStorm => ("Bullet Storm", "Fires ever faster the longer it shoots"),
            Ricochet => ("Ricochet", "Every shot jumps on to two more"),
            WhiteHeat => ("White Heat", "Its fire melts armour away"),
            PowderKeg => ("Powder Keg", "Whoever dies burning blows up among the others"),
            Hydra => ("Hydra", "Shoots at five targets at once"),
            Earthshaker => ("Earthshaker", "The impact stuns everyone near it"),
            BunkerBuster => ("Bunker Buster", "Three times the harm to armour, alphas and bosses"),
            Carpet => ("Carpet", "A carpet of ten bombs along their way"),
            Sleepers => ("Sleepers", "Some of the bombs stay where they fall, as mines"),
            Eruption => ("Eruption", "A great lake of fire that burns for long"),
            Furnace => ("Furnace", "Burns hotter the more of them are in it"),
            Wildfire => ("Wildfire", "Its fire jumps from one to the next"),
            TwinWalls => ("Twin Walls", "Keeps a second wall of flames burning"),
            BlueFlame => ("Blue Flame", "A blue flame that melts armour away"),
            Dragon => ("Dragon", "One huge flame that reaches far"),
            Hornets => ("Hornets", "Twelve rockets, each with a target of its own"),
            Barrage => ("Barrage", "Never stops hammering the one it aims at"),
            Cataclysm => ("Cataclysm", "Rare, but nothing near it is left standing"),
            Headhunter => ("Headhunter", "Hunts alphas and bosses first, for four times the harm"),
            Hellfire => ("Hellfire", "Sets the ground ablaze wherever a rocket falls"),
        }
    }

    /// What its path can do, and what it adds to that.
    fn of(self, s: Stats) -> Stats {
        let s = Stats { ending: Some(self), ..s };
        match self {
            BulletStorm => Stats { damage: 54.0, range: 3.0, ..s },
            Ricochet => Stats { damage: 55.0, rate: 6.0, range: 3.1, ..s },
            WhiteHeat => Stats { damage: 132.0, lasting: 130.0, lasting_time: 4.0, range: 3.3, ..s },
            PowderKeg => Stats { damage: 100.0, lasting: 76.0, lasting_time: 4.0, range: 3.2, ..s },
            Hydra => Stats { damage: 47.0, rate: 3.6, range: 3.1, count: 5, ..s },
            Earthshaker => Stats { damage: 430.0, radius: 1.7, stun: 1.1, range: 5.2, ..s },
            BunkerBuster => Stats { damage: 560.0, radius: 1.25, pierce: 100.0, brute: 3.0, range: 5.4, ..s },
            Carpet => Stats { damage: 105.0, radius: 0.9, count: 10, range: 5.2, ..s },
            Sleepers => Stats { damage: 120.0, radius: 0.95, count: 6, range: 5.2, ..s },
            Eruption => Stats { damage: 145.0, radius: 1.6, lasting: 48.0, range: 5.2, ..s },
            Furnace => Stats { damage: 125.0, lasting: 55.0, range: 2.05, ..s },
            Wildfire => Stats { damage: 135.0, lasting: 75.0, lasting_time: 4.0, range: 2.05, ..s },
            TwinWalls => Stats { damage: 530.0, lasting: 165.0, range: 2.5, ..s },
            BlueFlame => Stats { damage: 950.0, lasting: 225.0, range: 2.3, ..s },
            Dragon => Stats { damage: 215.0, lasting: 70.0, range: 3.4, ..s },
            Hornets => Stats { damage: 80.0, count: 12, range: 4.7, ..s },
            Barrage => Stats { damage: 105.0, radius: 0.95, rate: 2.6, count: 2, range: 4.6, ..s },
            Cataclysm => Stats { damage: 2400.0, radius: 2.3, rate: 0.17, stun: 1.2, range: 5.2, ..s },
            Headhunter => Stats { damage: 430.0, brute: 4.0, rate: 0.7, range: 5.6, ..s },
            Hellfire => Stats { damage: 98.0, radius: 1.05, count: 4, lasting: 28.0, lasting_time: 4.0, range: 4.6, ..s },
        }
    }
}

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
    /// How many times the harm it does to armour, alphas and bosses; 0 is as to all others.
    pub brute: f32,
    pub ending: Option<Ending>,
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
    brute: 0.0,
    ending: None,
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
    /// What each of them can end in; the third has a single ending.
    pub ends: [&'static [Ending]; 3],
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
                ends: [&[BulletStorm, Ricochet], &[WhiteHeat, PowderKeg], &[Hydra]],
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
                ends: [&[Earthshaker, BunkerBuster], &[Carpet, Sleepers], &[Eruption]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[Furnace, Wildfire], &[TwinWalls, BlueFlame], &[Dragon]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[Hornets, Barrage], &[Cataclysm, Headhunter], &[Hellfire]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[], &[], &[]],
            },
            TowerSpec {
                id: "relay",
                name: "Relay",
                about: "Doesn't fight. Makes the towers on the six hexes around it better. A second one beside the same tower adds only half.",
                cost: 100,
                harm: Harm::Energy,
                reach: Reach::Both,
                forms: [
                    ("Overcharge", "Far more damage and speed"),
                    ("Far Sight", "Far more range, and some damage"),
                    ("Condenser", "Gathers 35 ember with every wave"),
                ],
                ends: [&[], &[], &[]],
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
                ends: [&[], &[], &[]],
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
                ends: [&[], &[], &[]],
            },
        ];
        &SPECS[self as usize]
    }

    pub fn from_id(id: &str) -> Option<Self> {
        TOWERS.into_iter().find(|t| t.spec().id == id)
    }

    /// What the step up to a level costs. Level 1 is building it.
    pub fn price(self, level: u8) -> u32 {
        // (the last step makes most of a pulse gun, and the dear ones must be within reach at all)
        let last = match self {
            Self::Pulse => 6.5,
            Self::Flamer => 4.6,
            Self::Mortar => 4.3,
            _ => 4.1,
        };
        let times = [1.0, 0.8, 1.4, 2.6, last][level as usize - 1];
        // to the next 5
        ((self.spec().cost as f32 * times / 5.0).round() * 5.0) as u32
    }

    /// Whom it can shoot at.
    pub fn reach(self, level: u8, form: u8) -> Reach {
        if self == Self::Flak && level >= TOP && path(form) == 2 { Reach::Both } else { self.spec().reach }
    }

    /// The highest level it can have.
    pub fn last(self) -> u8 {
        if self.spec().ends[0].is_empty() { TOP } else { LAST }
    }

    pub fn ending(self, level: u8, form: u8) -> Option<Ending> {
        let end = end(form).filter(|_| level >= LAST)?;
        self.spec().ends[path(form) as usize].get(end as usize).copied()
    }

    /// `form` counts only from the level on at which there are paths.
    pub fn stats(self, level: u8, form: u8) -> Stats {
        let s = self.until_then(level, form);
        self.ending(level, form).map_or(s, |e| e.of(s))
    }

    /// The same without the last step.
    fn until_then(self, level: u8, form: u8) -> Stats {
        let l = level as usize - 1;
        let by = |values: [f32; 3]| values[l.min(2)];
        let top = (level >= TOP).then_some(path(form));
        match self {
            Self::Pulse => {
                let s = Stats { damage: by([8.0, 14.5, 26.0]), rate: 2.5, range: by([2.4, 2.55, 2.7]), ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 39.0, rate: 5.6, range: 2.8, ..s },
                    Some(1) => Stats { damage: 54.0, pierce: 14.0, range: 3.0, lasting: 38.0, lasting_time: 3.0, ..s },
                    Some(_) => Stats { damage: 29.0, rate: 3.2, range: 2.9, count: 3, ..s },
                }
            }
            Self::Mortar => {
                let s = Stats {
                    damage: by([33.0, 55.0, 93.0]),
                    rate: 0.5,
                    range: by([4.2, 4.5, 4.8]),
                    least: 1.4,
                    radius: by([0.85, 0.9, 1.0]),
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 255.0, radius: 1.45, rate: 0.45, ..s },
                    Some(1) => Stats { damage: 88.0, radius: 0.85, count: 5, ..s },
                    Some(_) => Stats { damage: 93.0, radius: 1.1, lasting: 48.0, lasting_time: 2.0, ..s },
                }
            }
            Self::Cryo => {
                let s = Stats { slow: by([0.32, 0.40, 0.48]), slow_time: 0.4, range: by([1.7, 1.9, 2.1]), rate: 5.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { slow: 0.6, stun: 1.2, range: 2.2, ..s },
                    Some(1) => Stats { slow: 0.48, range: EVERYWHERE, ..s },
                    Some(_) => Stats { slow: 0.5, damage: 40.0, range: 2.3, ..s },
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
                    Some(0) => Stats { damage: 90.0, range: 1.9, radius: 5.0, lasting: 30.0, count: 3, ..s },
                    Some(1) => Stats { damage: 380.0, range: 2.1, radius: WALL, lasting: 110.0, lasting_time: 4.0, count: 2, ..s },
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
                    Some(_) => Stats { damage: 275.0, brittle: 0.35, range: 5.4, ..s },
                }
            }
            Self::Tesla => {
                let s = Stats {
                    damage: by([21.0, 35.0, 60.0]),
                    rate: 0.95,
                    range: by([2.2, 2.3, 2.45]),
                    count: [3, 4, 5][l.min(2)],
                    stun: by([0.2, 0.25, 0.3]),
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 132.0, count: 11, range: 2.7, ..s },
                    Some(1) => Stats { damage: 122.0, stun: 0.95, count: 6, range: 2.6, ..s },
                    Some(_) => Stats { damage: 130.0, count: 7, range: 2.6, ..s },
                }
            }
            Self::Rockets => {
                let s = Stats { damage: by([24.0, 40.0, 67.0]), rate: 0.7, count: 2, range: by([3.4, 3.6, 3.8]), radius: 0.6, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 58.0, count: 6, range: 4.1, ..s },
                    Some(1) => Stats { damage: 265.0, count: 1, radius: 1.1, stun: 0.5, range: 4.3, rate: 0.6, ..s },
                    Some(_) => Stats { damage: 86.0, count: 3, radius: 0.85, lasting: 50.0, lasting_time: 3.0, range: 4.1, ..s },
                }
            }
            Self::Minelayer => {
                let s = Stats {
                    damage: by([84.0, 140.0, 234.0]),
                    rate: 0.34,
                    range: by([2.0, 2.2, 2.4]),
                    radius: 0.8,
                    count: [4, 5, 6][l.min(2)],
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 590.0, radius: 1.25, ..s },
                    Some(1) => Stats { damage: 245.0, rate: 0.6, stun: 0.8, radius: 1.0, count: 8, ..s },
                    Some(_) => Stats { damage: 155.0, rate: 0.5, slow: 0.5, slow_time: 2.5, radius: 1.15, count: 7, ..s },
                }
            }
            Self::Laser => {
                let s = Stats { damage: by([22.0, 37.0, 62.0]), range: by([2.7, 2.85, 3.0]), rate: 10.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 62.0, count: 3, range: 3.2, ..s },
                    Some(1) => Stats { damage: 165.0, range: 3.4, ..s },
                    Some(_) => Stats { damage: 112.0, range: 3.3, ..s },
                }
            }
            Self::Relay => {
                let s = Stats { range: 1.05, boost: [by([0.15, 0.20, 0.25]), by([0.05, 0.07, 0.09]), by([0.03, 0.04, 0.06])], ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { boost: [0.33, 0.09, 0.12], ..s },
                    Some(1) => Stats { boost: [0.26, 0.30, 0.06], ..s },
                    Some(_) => Stats { boost: [0.25, 0.09, 0.06], ..s },
                }
            }
            Self::Toxin => {
                let s = Stats {
                    damage: by([14.0, 24.0, 40.0]),
                    rate: 0.4,
                    range: by([2.6, 2.8, 3.0]),
                    radius: by([0.8, 0.85, 0.95]),
                    lasting: by([5.0, 8.0, 14.0]),
                    lasting_time: 3.0,
                    ..NONE
                };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 82.0, radius: 1.15, range: 3.3, brittle: 0.2, ..s },
                    Some(1) => Stats { damage: 74.0, radius: 1.1, range: 3.3, lasting: 65.0, lasting_time: 7.0, ..s },
                    Some(_) => Stats { damage: 33.0, radius: 1.15, range: 3.3, lasting: 14.0, slow: 0.42, slow_time: 0.5, ..s },
                }
            }
            Self::Dronepad => {
                let s = Stats { damage: by([13.5, 23.0, 38.0]), rate: 2.2, count: 2, range: by([4.0, 4.4, 4.8]), pierce: 2.0, ..NONE };
                match top {
                    None => s,
                    Some(0) => Stats { damage: 38.0, count: 5, rate: 2.6, pierce: 12.0, range: 5.2, ..s },
                    Some(1) => Stats { damage: 165.0, count: 2, rate: 1.4, pierce: 40.0, range: 5.6, ..s },
                    Some(_) => Stats { damage: 76.0, count: 3, rate: 1.1, pierce: 6.0, radius: 0.75, range: 5.2, ..s },
                }
            }
        }
    }
}
