//! The campaign: seventy levels in seven sectors.

use crate::kinds::{ENEMIES, Enemy, TOWERS, Tower};
use crate::maps::{self, MAPS};
use crate::perks::Perks;
use crate::sim::{Breed, Group, Setup, Wave};
use crate::strengths::{BOSSES as STRONG, FEW, STRENGTHS};

pub const SECTORS: [(&str, &str); 7] = [
    ("Violet Canyons", "Where the drill came down."),
    ("The Ice Shelf", "Cold, white and wide open."),
    ("The Poison Marsh", "Nothing here dies easily."),
    ("The Ember Fields", "The ore lies open, and so do you."),
    ("The Hive", "This is where they come from."),
    ("The Glass Desert", "What the hive was afraid of."),
    ("The Root", "The oldest place on this moon."),
];

pub const PER_SECTOR: usize = 10;

pub struct Level {
    pub name: &'static str,
    pub briefing: &'static str,
    pub map: usize,
    pub waves: usize,
    pub ember: u32,
    /// Who comes: how often compared with the others, and from which wave (counted from 1).
    pub roster: &'static [(Enemy, u32, usize)],
    /// What comes on top in certain waves: wave (from 1), who, how many.
    pub extra: &'static [(usize, Enemy, u32)],
}

use Enemy::*;

macro_rules! level {
    ($name:literal, $map:literal, $waves:literal, $ember:literal, $briefing:literal, [$(($e:expr, $w:literal, $f:literal)),* $(,)?], [$(($x:literal, $k:expr, $n:literal)),* $(,)?]) => {
        Level { name: $name, briefing: $briefing, map: $map, waves: $waves, ember: $ember, roster: &[$(($e, $w, $f)),*], extra: &[$(($x, $k, $n)),*] }
    };
}

#[rustfmt::skip]
pub const LEVELS: [Level; 70] = [
    // ── 1 to 10: the violet canyons ──
    level!("First Contact", 0, 10, 200, "Something is coming up the canyon. Hold a hex to build beside its way.", [(Crawler, 1, 1)], []),
    level!("Quick Feet", 24, 10, 210, "These run. Build where your guns can see them longest.", [(Crawler, 3, 1), (Skitterer, 2, 3)], []),
    level!("Open Ground", 1, 11, 230, "No canyon here. They take the shortest way, and your towers are walls: make it long.", [(Crawler, 3, 1), (Skitterer, 1, 4)], []),
    level!("The Swarm", 25, 11, 230, "Hundreds of small ones. Single shots won't be enough.", [(Crawler, 2, 1), (Swarmling, 3, 2)], [(11, Swarmling, 40)]),
    level!("Wings", 26, 11, 240, "Spores drift straight over your walls. Keep some guns near the reactor.", [(Crawler, 3, 1), (Spore, 2, 3)], [(11, Spore, 10)]),
    level!("Narrow Bend", 2, 12, 240, "A long way round, twice past the same rock.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Swarmling, 2, 4), (Spore, 1, 6)], []),
    level!("Shells", 24, 12, 250, "Small shots bounce off these. Bring something heavy, or something hot.", [(Crawler, 3, 1), (Shellback, 2, 3)], [(12, Shellback, 5)]),
    level!("Dust Storm", 1, 12, 260, "Everything at once, from one side.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Shellback, 1, 4), (Spore, 1, 5)], [(9, Skitterer, 20)]),
    level!("Rush Hour", 23, 13, 260, "They have learned to hurry, and to come from both sides. The reactor is in the middle.", [(Skitterer, 3, 1), (Swarmling, 2, 2), (Shellback, 1, 6)], [(7, Skitterer, 15), (13, Skitterer, 28)]),
    level!("What Lies Beneath", 26, 13, 280, "The ground shakes. It dives under your guns, so spread them out.", [(Crawler, 3, 1), (Swarmling, 1, 3), (Shellback, 1, 4), (Spore, 1, 5)], [(13, Burrower, 1)]),
    // ── 11 to 20: the ice shelf ──
    level!("Two Doors", 3, 13, 280, "Two ways in, one way on. The meeting point is yours.", [(Crawler, 3, 1), (Skitterer, 2, 2), (Swarmling, 1, 4)], []),
    level!("Field Hospital", 25, 13, 290, "Menders heal the ones around them. Aim at the strongest, or reach over the rest.", [(Crawler, 3, 1), (Shellback, 1, 3), (Mender, 1, 3)], [(13, Mender, 4)]),
    level!("White Out", 4, 13, 290, "A wide plain, corner to corner. There is room for a very long maze.", [(Crawler, 2, 1), (Skitterer, 2, 1), (Spore, 1, 4), (Shellback, 1, 5)], []),
    level!("The Gap", 5, 14, 300, "Block one side of the crevasse and they all take the other.", [(Crawler, 3, 1), (Swarmling, 2, 2), (Mender, 1, 5)], [(9, Swarmling, 45)]),
    level!("Full Bellies", 27, 14, 300, "Kill a brood mother in the wrong place and you have six new problems.", [(Crawler, 2, 1), (Brood, 2, 3), (Skitterer, 1, 4)], [(14, Brood, 6)]),
    level!("Cold Wind", 26, 14, 310, "Little on the ground, much in the air.", [(Spore, 4, 1), (Crawler, 1, 1), (Swarmling, 1, 3)], [(8, Spore, 14), (14, Spore, 22)]),
    level!("Ice Breakers", 3, 14, 310, "Armour in front, healers behind.", [(Shellback, 3, 1), (Mender, 1, 3), (Skitterer, 2, 4)], [(14, Shellback, 9)]),
    level!("Manta Weather", 4, 14, 320, "Fast, armoured, and they don't care for your maze.", [(Crawler, 2, 1), (Skitterer, 1, 2), (Manta, 2, 3), (Brood, 1, 6)], [(14, Manta, 8)]),
    level!("Thin Ice", 28, 14, 320, "They hurry on both sides, and won't wait for each other.", [(Skitterer, 3, 1), (Swarmling, 2, 2), (Spore, 1, 4), (Brood, 1, 6)], [(10, Skitterer, 30)]),
    level!("Twice Below", 5, 14, 350, "One digs in from the front. When it is dead, look again.", [(Crawler, 2, 1), (Shellback, 2, 2), (Mender, 1, 4), (Manta, 1, 5)], [(9, Burrower, 1), (14, Burrower, 2)]),
    // ── 21 to 30: the poison marsh ──
    level!("Pale Shapes", 6, 15, 330, "Energy goes through wraiths as if they weren't there. Use lead, fire or poison.", [(Crawler, 2, 1), (Wraith, 2, 2), (Swarmling, 1, 4)], [(15, Wraith, 9)]),
    level!("Wet Feet", 7, 15, 340, "Two entrances and open mud. One maze has to do for both.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Brood, 1, 4), (Wraith, 1, 5)], []),
    level!("Deep Water", 8, 15, 340, "The two rivers touch in the middle. So should your guns.", [(Crawler, 2, 1), (Shellback, 2, 2), (Swarmling, 2, 3), (Mender, 1, 5)], [(15, Swarmling, 70)]),
    level!("Hot Blood", 29, 15, 350, "Magmites swim in lava. Your flames only warm them.", [(Crawler, 2, 1), (Magmite, 2, 2), (Skitterer, 1, 4)], [(15, Magmite, 7)]),
    level!("Mosquitoes", 22, 15, 350, "The air is full of them.", [(Spore, 3, 1), (Manta, 2, 3), (Swarmling, 2, 2)], [(9, Manta, 8), (15, Manta, 14)]),
    level!("The Procession", 6, 15, 360, "Slow, thick and healed all the way.", [(Shellback, 3, 1), (Magmite, 2, 3), (Mender, 2, 3)], [(15, Shellback, 12)]),
    level!("Haunted Mile", 29, 16, 360, "Nothing slows a wraith. A long way still helps.", [(Wraith, 3, 1), (Skitterer, 2, 2), (Brood, 1, 5)], [(11, Wraith, 12), (16, Wraith, 18)]),
    level!("Mud Bath", 26, 16, 370, "All sorts, and plenty of each.", [(Crawler, 2, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 1, 3), (Spore, 1, 3), (Wraith, 1, 5), (Magmite, 1, 6)], []),
    level!("Nursery", 8, 16, 370, "Every one of them is carrying.", [(Brood, 4, 1), (Swarmling, 2, 2), (Mender, 1, 4)], [(16, Brood, 14)]),
    level!("Her Majesty", 7, 16, 400, "The Queen flies. Walls are nothing to her, and her young fall from her as she comes.", [(Crawler, 2, 1), (Spore, 2, 2), (Manta, 1, 5), (Wraith, 1, 7)], [(16, Queen, 1)]),
    // ── 31 to 40: the ember fields ──
    level!("Bare Rock", 9, 16, 380, "Heaps of slag to build around. Use them.", [(Crawler, 2, 1), (Magmite, 2, 1), (Skitterer, 2, 3), (Spore, 1, 4)], []),
    level!("Round and Round", 10, 16, 380, "The longest way on the moon. They will need it.", [(Shellback, 2, 1), (Skitterer, 2, 1), (Swarmling, 2, 3), (Mender, 1, 4)], [(16, Skitterer, 45)]),
    level!("Dam Burst", 11, 17, 390, "Two streams of them, into one basin.", [(Swarmling, 4, 1), (Crawler, 2, 1), (Brood, 1, 3)], [(8, Swarmling, 80), (17, Swarmling, 130)]),
    level!("Furnace", 9, 17, 390, "Nothing here burns that isn't burning already.", [(Magmite, 4, 1), (Wraith, 1, 3), (Mender, 1, 4)], [(17, Magmite, 13)]),
    level!("Vultures", 10, 17, 400, "They fly the short way while you guard the long one.", [(Manta, 3, 1), (Spore, 2, 1), (Crawler, 2, 2), (Shellback, 1, 5)], [(17, Manta, 18)]),
    level!("Crossfire", 22, 18, 400, "Ghosts on the left, armour on the right.", [(Wraith, 2, 1), (Shellback, 2, 1), (Brood, 1, 4), (Manta, 1, 6)], []),
    level!("Aftershock", 9, 18, 420, "It brought its brothers.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Magmite, 1, 3)], [(7, Burrower, 1), (13, Burrower, 2), (18, Burrower, 3)]),
    level!("No Rest", 10, 18, 410, "They come fast, and they keep coming.", [(Skitterer, 3, 1), (Wraith, 2, 2), (Swarmling, 2, 3), (Magmite, 1, 6)], [(9, Skitterer, 35), (18, Wraith, 24)]),
    level!("Ash Cloud", 11, 18, 420, "You will hear them before you see them.", [(Spore, 2, 1), (Manta, 2, 2), (Magmite, 2, 3), (Mender, 1, 4), (Brood, 1, 5)], [(18, Manta, 16)]),
    level!("King and Queen", 9, 18, 450, "One from below, one from above.", [(Crawler, 2, 1), (Shellback, 1, 2), (Spore, 1, 3), (Magmite, 1, 4), (Wraith, 1, 5)], [(11, Burrower, 1), (18, Queen, 1), (18, Burrower, 2)]),
    // ── 41 to 50: the hive ──
    level!("Into the Throat", 12, 19, 430, "The walls are moving. Don't look at them.", [(Crawler, 2, 1), (Swarmling, 3, 1), (Brood, 1, 3), (Shellback, 1, 4)], [(19, Swarmling, 120)]),
    level!("Brood Chamber", 13, 19, 430, "They were asleep until you came.", [(Brood, 3, 1), (Skitterer, 2, 1), (Mender, 1, 3), (Wraith, 1, 5)], [(19, Brood, 18)]),
    level!("Three Hearts", 14, 19, 450, "Three ways in. You can't be strong everywhere, so choose.", [(Crawler, 2, 1), (Shellback, 2, 2), (Skitterer, 1, 3), (Manta, 1, 4)], []),
    level!("Old Ghosts", 12, 20, 440, "The ones that died here before you.", [(Wraith, 4, 1), (Mender, 1, 3), (Magmite, 1, 4)], [(11, Wraith, 20), (20, Wraith, 34)]),
    level!("Living Walls", 21, 20, 450, "Armour from wall to wall.", [(Shellback, 3, 1), (Magmite, 3, 2), (Mender, 2, 3)], [(20, Shellback, 22)]),
    level!("Black Sky", 14, 20, 460, "Look up.", [(Manta, 3, 1), (Spore, 3, 1), (Swarmling, 2, 2), (Wraith, 1, 4)], [(14, Queen, 1), (20, Manta, 26)]),
    level!("Marrow", 12, 20, 460, "Something very large is awake down here.", [(Crawler, 2, 1), (Brood, 2, 2), (Magmite, 1, 3), (Skitterer, 2, 4)], [(11, Burrower, 2), (20, Titan, 1)]),
    level!("The Whole Family", 13, 20, 480, "Every kind you have met, and all of them angry.", [(Crawler, 1, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 1, 2), (Spore, 1, 3), (Manta, 1, 4), (Mender, 1, 4), (Brood, 1, 5), (Wraith, 1, 6), (Magmite, 1, 7)], [(13, Queen, 1), (20, Burrower, 3)]),
    level!("Royal Guard", 23, 21, 490, "Two queens don't share a hive for long. Today they do.", [(Manta, 1, 1), (Shellback, 2, 1), (Wraith, 2, 2), (Magmite, 1, 3), (Mender, 1, 4)], [(12, Queen, 1), (21, Queen, 2)]),
    level!("The Titan", 13, 21, 550, "It was asleep under all of this. Send it back.", [(Crawler, 1, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 2, 3), (Manta, 1, 4), (Mender, 1, 5), (Brood, 1, 5), (Wraith, 1, 6), (Magmite, 1, 7)], [(8, Burrower, 2), (15, Queen, 1), (21, Titan, 2)]),
    // ── 51 to 60: the glass desert ──
    level!("White Sand", 15, 21, 460, "The titan's fall broke something open. These were crawlers once. Burn them, or kill them twice.", [(Husk, 3, 1), (Crawler, 1, 3)], []),
    level!("Splinters", 15, 22, 460, "It breaks, and the pieces run. Light goes straight through them.", [(Husk, 2, 1), (Shard, 3, 2)], [(22, Shard, 90)]),
    level!("Cracked Open", 16, 22, 470, "What is that rock doing on legs? Don't break it next to the reactor.", [(Husk, 2, 1), (Geode, 2, 3), (Shard, 1, 4)], [(22, Geode, 7)]),
    level!("Crown of Glass", 17, 22, 480, "The tall ones give shields to the rest. Fire and poison don't care.", [(Husk, 3, 1), (Shard, 2, 2), (Warden, 1, 3)], [(22, Warden, 5)]),
    level!("Power Cut", 15, 23, 490, "They drink from your towers as they fly by. Don't leave anything to a single gun.", [(Husk, 2, 1), (Siphon, 2, 3), (Shard, 2, 4)], [(14, Siphon, 9), (23, Siphon, 15)]),
    level!("Both Banks", 16, 23, 480, "The hive runs too now, and not from you.", [(Skitterer, 3, 1), (Swarmling, 2, 2), (Husk, 3, 3), (Shard, 1, 5)], [(23, Skitterer, 50)]),
    level!("Hourglass", 17, 23, 500, "Three basins, two narrow places. Sand runs down, and so do they.", [(Shard, 3, 1), (Geode, 2, 2), (Warden, 1, 4)], [(12, Shard, 80), (23, Geode, 11)]),
    level!("Choir", 16, 24, 500, "They stand in rows and hum. Break the tall ones first.", [(Husk, 3, 1), (Warden, 2, 2), (Geode, 1, 4), (Siphon, 1, 5)], [(24, Warden, 10)]),
    level!("Dead Calm", 15, 24, 510, "No wind, no sound, and the sky full of glass wings.", [(Siphon, 3, 1), (Manta, 2, 2), (Husk, 2, 2), (Warden, 1, 5)], [(24, Siphon, 24)]),
    level!("The Hollowed", 17, 24, 560, "You killed this one. Something else is wearing it.", [(Husk, 3, 1), (Shard, 2, 2), (Geode, 1, 4), (Warden, 1, 5), (Siphon, 1, 6)], [(16, Geode, 8), (24, Hulk, 1)]),
    // ── 61 to 70: the root ──
    level!("Going Down", 18, 25, 500, "The hive has opened the way for you. It has never done that before.", [(Husk, 3, 1), (Shard, 2, 2), (Geode, 1, 4)], []),
    level!("Four Doors", 19, 25, 540, "Four ways into one hall. Let them meet where you want them.", [(Husk, 3, 1), (Shard, 2, 2), (Warden, 1, 4)], [(25, Shard, 120)]),
    level!("Dry Veins", 18, 26, 510, "Ember ran through here once. It has all been drunk.", [(Geode, 3, 1), (Warden, 2, 3), (Husk, 1, 2)], [(26, Geode, 15)]),
    level!("Back to Back", 20, 26, 560, "The reactor stands in the middle of it. They come from both ends.", [(Husk, 3, 1), (Shard, 2, 2), (Siphon, 1, 4)], []),
    level!("Their Own Dead", 19, 26, 550, "Look closely, and you know every one of these shells.", [(Husk, 5, 1), (Warden, 1, 3), (Wraith, 1, 4)], [(15, Husk, 45), (26, Husk, 80)]),
    level!("Thirst", 20, 27, 580, "Twenty throats, and your cables full of current.", [(Siphon, 3, 1), (Shard, 3, 1), (Geode, 1, 4)], [(14, Siphon, 14), (27, Siphon, 26)]),
    level!("Landslide", 18, 27, 530, "The walls get up and walk.", [(Geode, 4, 1), (Shard, 2, 2), (Magmite, 1, 4), (Warden, 1, 5)], [(27, Geode, 20)]),
    level!("Two Coats", 19, 27, 580, "It has found the other titan as well.", [(Husk, 3, 1), (Shard, 2, 2), (Geode, 2, 3), (Siphon, 1, 5)], [(16, Hulk, 1), (27, Hulk, 1)]),
    level!("Before the Door", 20, 28, 600, "Everything it has stands between you and it.", [(Husk, 3, 1), (Shard, 3, 1), (Geode, 2, 2), (Warden, 2, 3), (Siphon, 2, 4)], [(19, Warden, 9), (28, Geode, 22)]),
    level!("The Hollow", 20, 28, 700, "It ate its own sun, and then it found ember. The hive has held this door since before you had fire. Hold it with them.", [(Husk, 3, 1), (Shard, 3, 2), (Geode, 2, 3), (Warden, 1, 4), (Siphon, 2, 5)], [(14, Hulk, 1), (28, Hollow, 1)]),
];

/// The level (from 0) after which each tower is there; 0 for those there from the start.
const UNLOCKS: [usize; 13] = [0, 0, 1, 2, 4, 6, 9, 12, 15, 18, 21, 24, 28];

/// Whether a tower can be used once `won` levels are behind you.
pub fn unlocked(tower: Tower, won: usize) -> bool {
    TOWERS.iter().position(|t| *t == tower).is_some_and(|i| UNLOCKS[i] <= won)
}

/// The tower you get for winning a level (from 0), if any.
pub fn reward(level: usize) -> Option<Tower> {
    UNLOCKS.iter().position(|u| *u == level + 1).map(|i| TOWERS[i])
}

/// As many waves as an endless mission has: nobody gets there, since creatures have ten thousand times
/// their health long before.
pub const ENDLESS: usize = 200;
/// How much tougher creatures get with each wave beyond those of the level: whoever defends has ever
/// more ember, so without this the best would never lose.
const RISE: f32 = 1.1;
/// Beyond the waves of the level, so often comes a boss, and so often a kind the level didn't have.
const BOSS_EVERY: usize = 5;
const NEW_EVERY: usize = 3;
const BOSSES: [Enemy; 3] = [Burrower, Queen, Titan];
/// Those of the last two sectors.
pub const DEEP_BOSSES: [Enemy; 3] = [Hulk, Queen, Hollow];
/// The first sector where the hollow ones are at home; before it nobody has heard of them.
pub const DEEP: usize = 5;

pub(crate) struct Luck(pub(crate) u32);

impl Luck {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) & 0xFFFF) as f32 / 65536.0
    }
}

/// How much a wave (from 0) of any level is worth, in ember more or less.
pub fn budget(wave: usize) -> f32 {
    let big = if (wave + 1).is_multiple_of(5) { 1.15 } else { 1.0 };
    (42.0 + 15.0 * wave as f32) * big
}

/// Seconds from the first squad of a wave to the end of the last, at least; and how many there are.
const LENGTH: f32 = 18.0;
const SQUADS: u32 = 3;

/// So many creatures in squads: a few stay together.
fn squads(count: u32) -> impl Iterator<Item = u32> {
    let n = SQUADS.min(count.div_ceil(2));
    (0..n).map(move |i| count / n + u32::from(i < count % n))
}

/// From this wave on (from 0) nobody comes alone.
pub const ESCORTS: usize = 4;

/// Who comes along with a wave of a level: armour to hide behind, and in every other wave those who
/// help the rest or run ahead of them.
fn escort(which: usize, wave: usize) -> Option<Enemy> {
    if wave < ESCORTS {
        return None;
    }
    let armour = match which {
        0..30 => Shellback,
        30..50 if wave.is_multiple_of(4) => Magmite,
        52.. => Geode,
        _ => Shellback,
    };
    let help = match which {
        0 => armour,
        1..11 => Skitterer,
        53.. => Warden,
        _ => Mender,
    };
    Some(if wave.is_multiple_of(2) { armour } else { help })
}

impl Level {
    pub fn sector(which: usize) -> usize {
        which / PER_SECTOR
    }

    pub fn map_name(&self) -> &'static str {
        MAPS[self.map].name
    }

    pub fn enemies(&self) -> Vec<Enemy> {
        let mut all: Vec<Enemy> = self.roster.iter().map(|r| r.0).collect();
        let which = LEVELS.iter().position(|l| l.name == self.name).unwrap_or(0);
        let escorts = (0..self.waves).filter_map(|w| escort(which, w));
        let bosses = (0..self.waves).filter_map(|w| self.boss(which, w)).map(|b| b.0);
        for e in self.extra.iter().map(|x| x.1).chain(escorts).chain(bosses) {
            if !all.contains(&e) {
                all.push(e);
            }
        }
        all
    }

    /// The sorts of alphas that come in it.
    pub fn breeds(&self) -> Vec<Breed> {
        let which = LEVELS.iter().position(|l| l.name == self.name).unwrap_or(0);
        (0..self.waves).filter_map(|w| self.boss(which, w)).filter(|b| b.1 > 1.0).map(|b| b.2).collect()
    }

    /// The waves, always the same for the same level.
    pub fn waves(&self, which: usize) -> Vec<Wave> {
        self.make(which, self.waves, self.roster, self.extra)
    }

    /// The waves of the level, and then ever more: the kinds it didn't have join in, and bosses.
    pub fn endless(&self, which: usize) -> Vec<Wave> {
        let mut roster = self.roster.to_vec();
        let deep = Self::sector(which) >= DEEP;
        let bosses = if deep { DEEP_BOSSES } else { BOSSES };
        let mut others: Vec<Enemy> = ENEMIES.into_iter().filter(|e| !e.spec().boss && (deep || !e.hollow())).collect();
        others.retain(|e| !self.roster.iter().any(|r| r.0 == *e));
        // where they are at home, the hollow ones come first
        others.sort_by_key(|e| !e.hollow());
        let every = if deep { 2 } else { NEW_EVERY };
        roster.extend(others.into_iter().enumerate().map(|(i, e)| (e, 1, self.waves + 2 + every * i)));
        let mut extra = self.extra.to_vec();
        for (i, w) in (self.waves + BOSS_EVERY..=ENDLESS).step_by(BOSS_EVERY).enumerate() {
            extra.push((w, bosses[i % bosses.len()], 1 + (i / bosses.len()) as u32));
        }
        self.make(which, ENDLESS, &roster, &extra)
    }

    /// Who leads a wave: in the middle of a level the alpha of an ordinary kind, later on another one,
    /// and at its end a third or, from the second sector on in every other level, a real boss. How many
    /// times stronger than its kind it is comes with it, and what sort of alpha.
    fn boss(&self, which: usize, wave: usize) -> Option<(Enemy, f32, Breed)> {
        let last = wave + 1 == self.waves;
        let late = wave == self.waves * 3 / 4 && which >= 6;
        let middle = (wave == self.waves / 2 && which >= 3) || late;
        // (some levels have bosses of their own)
        let own = |x: &&(usize, Enemy, u32)| x.1.spec().boss && ((x.0 == self.waves) == last);
        if !(last || middle) || self.extra.iter().any(|x| own(&x)) {
            return None;
        }
        if last && which >= PER_SECTOR && which.is_multiple_of(2) {
            let known: &[Enemy] = match which {
                0..30 => &[Burrower],
                30..50 => &[Burrower, Queen],
                50..60 => &[Queen],
                _ => &[Queen, Hulk],
            };
            return Some((known[which / 2 % known.len()], 1.0, Breed::Leader));
        }
        let breed = Self::breed(which, if last { 2 } else { usize::from(late) });
        let large = budget(wave) * 0.4;
        let tough = |kind: Enemy| (large / kind.spec().worth).clamp(5.0, 32.0).round();
        if breed == Breed::Drifter {
            let kind = if which < 14 { Spore } else { Manta };
            return Some((kind, tough(kind), breed));
        }
        let fit = |e: &Enemy| !matches!(e, Mender | Warden | Siphon | Spore | Manta | Swarmling | Shard);
        let mut there = self.roster.iter().filter(|r| r.2 <= wave + 1).map(|r| r.0).filter(fit);
        // first the alpha of those one knows best, then that of the heaviest
        let kind = if last { there.max_by(|a, b| a.spec().health.total_cmp(&b.spec().health)) } else { there.next() };
        let kind = kind.unwrap_or(Crawler);
        Some((kind, tough(kind), breed))
    }

    /// Which sort of alpha comes in a level: one after the other at first, and then always two or three
    /// that differ, and others than in the level before.
    fn breed(which: usize, slot: usize) -> Breed {
        use Breed::*;
        match (which, slot) {
            (..=2, _) | (3, 0) | (4, 2) => Leader,
            (3, _) => Plated,
            (4, _) => Drifter,
            (5, 0) => Brooding,
            (5, _) => Leader,
            (6, 0) => Plated,
            (6, _) => Mending,
            _ => [Plated, Brooding, Drifter, Mending, Leader][(which + slot * 2) % 5],
        }
    }

    fn make(&self, which: usize, waves: usize, roster: &[(Enemy, u32, usize)], extra: &[(usize, Enemy, u32)]) -> Vec<Wave> {
        let entrances = maps::load(self.map).entrances.len();
        let mut last = None;
        (0..waves)
            .map(|w| {
                let mut luck = Luck((which * 977 + w * 31 + 7) as u32);
                luck.next();
                let mut groups = vec![];
                let there: Vec<_> = roster.iter().filter(|r| r.2 <= w + 1).collect();
                // whoever is new gets the wave to itself; else drawn by weight, not the same twice
                let new = there.iter().find(|r| r.2 == w + 1 && w > 0);
                let draw = |not: Option<Enemy>, luck: &mut Luck| {
                    let from: Vec<_> = there.iter().filter(|r| there.len() == 1 || Some(r.0) != not).collect();
                    let sum: u32 = from.iter().map(|r| r.1).sum();
                    let mut at = luck.next() * sum as f32;
                    for r in &from {
                        at -= r.1 as f32;
                        if at < 0.0 {
                            return r.0;
                        }
                    }
                    from[0].0
                };
                // (menders alone would have nobody to heal, nor wardens to shield)
                let new = new.filter(|r| r.0 != Mender && r.0 != Warden);
                let main = new.map_or_else(|| draw(last, &mut luck), |r| r.0);
                let main = if main == Mender || main == Warden { roster[0].0 } else { main };
                last = Some(main);
                let mut whole = budget(w);
                // (one has to get to know them first, those that fly most of all)
                whole *= new.map_or(1.0, |r| if r.0.spec().flies { 0.65 } else { 0.8 });
                let extra: Vec<_> = extra.iter().filter(|x| x.0 == w + 1).collect();
                let boss = self.boss(which, w);
                if !extra.is_empty() || boss.is_some() {
                    whole *= 0.6;
                }
                let kinds = if new.is_some() || there.len() == 1 {
                    1
                } else if w < 6 {
                    2
                } else {
                    2 + usize::from(luck.next() > 0.45)
                };
                let mut parts = vec![(main, if kinds == 1 { 1.0 } else { 0.58 })];
                for _ in 1..kinds {
                    let other = draw(Some(main), &mut luck);
                    match parts.iter_mut().find(|p| p.0 == other) {
                        Some(p) => p.1 += 0.42 / (kinds - 1) as f32,
                        None => parts.push((other, 0.42 / (kinds - 1) as f32)),
                    }
                }
                let hurry = 1.0 / (1.0 + 0.035 * w as f32);
                // they come in squads, with a moment to breathe between them
                let every = (LENGTH + 0.5 * w.min(16) as f32) / SQUADS as f32;
                let mut start = 0.0;
                let mut door = (luck.next() * entrances as f32) as usize;
                let mut send = |enemy: Enemy, count: u32, start: f32, door: usize| {
                    let (gap, alpha) = (enemy.spec().gap * hurry, 1.0);
                    // with several entrances, larger groups come through all of them
                    if entrances > 1 && count >= 4 {
                        for d in 0..entrances as u32 {
                            let n = count / entrances as u32 + u32::from(d < count % entrances as u32);
                            groups.push(Group {
                                enemy,
                                count: n,
                                gap: gap * entrances as f32,
                                start: start + gap * d as f32,
                                entrance: d as usize,
                                alpha,
                                breed: Breed::Leader,
                            });
                        }
                    } else {
                        groups.push(Group { enemy, count, gap, start, entrance: door % entrances, alpha, breed: Breed::Leader });
                    }
                    gap * count as f32
                };
                for (enemy, part) in parts {
                    let count = ((whole * part / enemy.spec().worth).round() as u32).max(1);
                    let mut time = 0.0f32;
                    for (n, count) in squads(count).enumerate() {
                        time = time.max(send(enemy, count, start + every * n as f32, door));
                    }
                    start += (time * 0.6 + 1.0).min(every);
                    door += 1;
                }
                if let Some(e) = escort(which, w) {
                    // ever more of them, and healers don't have to be many
                    let part = (0.16 + 0.012 * w as f32).min(0.4) * if e == Mender || e == Warden { 0.6 } else { 1.0 };
                    let count = ((budget(w) * part / e.spec().worth).round() as u32).max(1);
                    for (n, count) in squads(count).enumerate() {
                        send(e, count, 1.5 + every * n as f32, door);
                    }
                    door += 1;
                }
                for x in extra {
                    send(x.1, x.2, start, door);
                    start += 3.0;
                    door += 1;
                }
                if let Some((enemy, alpha, breed)) = boss {
                    groups.push(Group { enemy, count: 1, gap: 1.0, start: every, entrance: door % entrances, alpha, breed });
                }
                Wave(groups)
            })
            .collect()
    }
}

/// The cinders a fight brings: for every wave that was held, more in the later sectors and far on
/// in endless missions, and twice as many when a level is won for the first time.
pub fn cinders(level: usize, held: usize, won: bool, new: bool) -> u32 {
    let each = 1.1 + 0.44 * Level::sector(level) as f32;
    let waves: f32 = (0..held).map(|w| 1.0 + w as f32 * 0.04).sum();
    (waves * each * if won { 1.3 } else { 1.0 } * if new { 2.0 } else { 1.0 }).round() as u32
}

pub fn setup(which: usize, perks: Perks) -> Setup {
    Setup { few: FEW[which], ..setup_with(which, perks, STRENGTHS[which].to_vec()) }
}

/// The same place and the same creatures, but they don't stop coming.
pub fn setup_endless(which: usize, perks: Perks) -> Setup {
    Setup { waves: LEVELS[which].endless(which), bosses: 1.0, rise: (LEVELS[which].waves - 1, RISE), ..setup(which, perks) }
}

pub fn setup_with(which: usize, perks: Perks, each: Vec<f32>) -> Setup {
    let level = &LEVELS[which];
    Setup {
        map: maps::load(level.map),
        waves: level.waves(which),
        strength: 1.0,
        each,
        bosses: STRONG.get(which).copied().unwrap_or(1.0),
        rise: (level.waves - 1, 1.0),
        few: usize::MAX,
        ember: level.ember,
        perks,
        carriers: vec![],
    }
}
