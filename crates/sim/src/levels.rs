//! The campaign: fifty levels in five sectors.

use crate::kinds::{ENEMIES, Enemy, TOWERS, Tower};
use crate::maps::{self, MAPS};
use crate::perks::Perks;
use crate::sim::{Group, Setup, Wave};
use crate::strengths::STRENGTHS;

pub const SECTORS: [(&str, &str); 5] = [
    ("Violet Canyons", "Where the drill came down."),
    ("The Ice Shelf", "Cold, white and wide open."),
    ("The Poison Marsh", "Nothing here dies easily."),
    ("The Ember Fields", "The ore lies open, and so do you."),
    ("The Hive", "This is where they come from."),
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
pub const LEVELS: [Level; 50] = [
    // ── 1 to 10: the violet canyons ──
    level!("First Contact", 0, 6, 200, "Something is coming up the canyon. Hold a hex to build beside its way.", [(Crawler, 1, 1)], []),
    level!("Quick Feet", 0, 8, 210, "These run. Slow them down where your guns can see them longest.", [(Crawler, 3, 1), (Skitterer, 2, 3)], []),
    level!("Open Ground", 1, 8, 230, "No canyon here. They take the shortest way, and your towers are walls: make it long.", [(Crawler, 3, 1), (Skitterer, 1, 4)], []),
    level!("The Swarm", 2, 9, 230, "Hundreds of small ones. Single shots won't be enough.", [(Crawler, 2, 1), (Swarmling, 3, 2)], [(9, Swarmling, 40)]),
    level!("Wings", 1, 9, 240, "Spores drift straight over your walls. Keep some guns near the reactor.", [(Crawler, 3, 1), (Spore, 2, 3)], [(9, Spore, 10)]),
    level!("Narrow Bend", 2, 10, 240, "A long way round, twice past the same rock.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Swarmling, 2, 4), (Spore, 1, 6)], []),
    level!("Shells", 0, 10, 250, "Small shots bounce off these. Bring something heavy, or something hot.", [(Crawler, 3, 1), (Shellback, 2, 3)], [(10, Shellback, 5)]),
    level!("Dust Storm", 1, 11, 260, "Everything at once, from one side.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Shellback, 1, 4), (Spore, 1, 5)], [(8, Skitterer, 20)]),
    level!("Rush Hour", 2, 11, 260, "They have learned to hurry.", [(Skitterer, 3, 1), (Swarmling, 2, 2), (Shellback, 1, 6)], [(6, Skitterer, 15), (11, Skitterer, 28)]),
    level!("What Lies Beneath", 0, 12, 280, "The ground shakes. It dives under your guns, so spread them out.", [(Crawler, 3, 1), (Swarmling, 1, 3), (Shellback, 1, 4), (Spore, 1, 5)], [(12, Burrower, 1)]),
    // ── 11 to 20: the ice shelf ──
    level!("Two Doors", 3, 10, 280, "Two ways in, one way on. The meeting point is yours.", [(Crawler, 3, 1), (Skitterer, 2, 2), (Swarmling, 1, 4)], []),
    level!("Field Hospital", 3, 11, 290, "Menders heal the ones around them. Aim at the strongest, or reach over the rest.", [(Crawler, 3, 1), (Shellback, 1, 3), (Mender, 1, 3)], [(11, Mender, 4)]),
    level!("White Out", 4, 11, 290, "A wide plain, corner to corner. There is room for a very long maze.", [(Crawler, 2, 1), (Skitterer, 2, 1), (Spore, 1, 4), (Shellback, 1, 5)], []),
    level!("The Gap", 5, 12, 300, "Block one side of the crevasse and they all take the other.", [(Crawler, 3, 1), (Swarmling, 2, 2), (Mender, 1, 5)], [(8, Swarmling, 45)]),
    level!("Full Bellies", 3, 12, 300, "Kill a brood mother in the wrong place and you have six new problems.", [(Crawler, 2, 1), (Brood, 2, 3), (Skitterer, 1, 4)], [(12, Brood, 6)]),
    level!("Cold Wind", 4, 12, 310, "Little on the ground, much in the air.", [(Spore, 4, 1), (Crawler, 1, 1), (Swarmling, 1, 3)], [(7, Spore, 14), (12, Spore, 22)]),
    level!("Ice Breakers", 5, 13, 310, "Armour in front, healers behind.", [(Shellback, 3, 1), (Mender, 1, 3), (Skitterer, 2, 4)], [(13, Shellback, 9)]),
    level!("Manta Weather", 4, 13, 320, "Fast, armoured, and they don't care for your maze.", [(Crawler, 2, 1), (Skitterer, 1, 2), (Manta, 2, 3), (Brood, 1, 6)], [(13, Manta, 8)]),
    level!("Thin Ice", 3, 14, 320, "They hurry on both sides, and won't wait for each other.", [(Skitterer, 3, 1), (Swarmling, 2, 2), (Spore, 1, 4), (Brood, 1, 6)], [(10, Skitterer, 30)]),
    level!("Twice Below", 5, 14, 350, "One digs in from the front. When it is dead, look again.", [(Crawler, 2, 1), (Shellback, 2, 2), (Mender, 1, 4), (Manta, 1, 5)], [(9, Burrower, 1), (14, Burrower, 2)]),
    // ── 21 to 30: the poison marsh ──
    level!("Pale Shapes", 6, 12, 330, "Energy goes through wraiths as if they weren't there. Use lead, fire or poison.", [(Crawler, 2, 1), (Wraith, 2, 2), (Swarmling, 1, 4)], [(12, Wraith, 9)]),
    level!("Wet Feet", 7, 12, 340, "Two entrances and open mud. One maze has to do for both.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Brood, 1, 4), (Wraith, 1, 5)], []),
    level!("Deep Water", 8, 13, 340, "The two rivers touch in the middle. So should your guns.", [(Crawler, 2, 1), (Shellback, 2, 2), (Swarmling, 2, 3), (Mender, 1, 5)], [(13, Swarmling, 70)]),
    level!("Hot Blood", 6, 13, 350, "Magmites swim in lava. Your flames only warm them.", [(Crawler, 2, 1), (Magmite, 2, 2), (Skitterer, 1, 4)], [(13, Magmite, 7)]),
    level!("Mosquitoes", 7, 13, 350, "The air is full of them.", [(Spore, 3, 1), (Manta, 2, 3), (Swarmling, 2, 2)], [(8, Manta, 8), (13, Manta, 14)]),
    level!("The Procession", 8, 14, 360, "Slow, thick and healed all the way.", [(Shellback, 3, 1), (Magmite, 2, 3), (Mender, 2, 3)], [(14, Shellback, 12)]),
    level!("Haunted Mile", 6, 14, 360, "Nothing slows a wraith. A long way still helps.", [(Wraith, 3, 1), (Skitterer, 2, 2), (Brood, 1, 5)], [(10, Wraith, 12), (14, Wraith, 18)]),
    level!("Mud Bath", 7, 14, 370, "All sorts, and plenty of each.", [(Crawler, 2, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 1, 3), (Spore, 1, 3), (Wraith, 1, 5), (Magmite, 1, 6)], []),
    level!("Nursery", 8, 15, 370, "Every one of them is carrying.", [(Brood, 4, 1), (Swarmling, 2, 2), (Mender, 1, 4)], [(15, Brood, 14)]),
    level!("Her Majesty", 7, 15, 400, "The Queen flies. Walls are nothing to her, and her young fall from her as she comes.", [(Crawler, 2, 1), (Spore, 2, 2), (Manta, 1, 4), (Wraith, 1, 5)], [(15, Queen, 1)]),
    // ── 31 to 40: the ember fields ──
    level!("Bare Rock", 9, 13, 380, "Heaps of slag to build around. Use them.", [(Crawler, 2, 1), (Magmite, 2, 1), (Skitterer, 2, 3), (Spore, 1, 4)], []),
    level!("Round and Round", 10, 14, 380, "The longest way on the moon. They will need it.", [(Shellback, 2, 1), (Skitterer, 2, 1), (Swarmling, 2, 3), (Mender, 1, 4)], [(14, Skitterer, 45)]),
    level!("Dam Burst", 11, 14, 390, "Two streams of them, into one basin.", [(Swarmling, 4, 1), (Crawler, 2, 1), (Brood, 1, 3)], [(7, Swarmling, 80), (14, Swarmling, 130)]),
    level!("Furnace", 9, 14, 390, "Nothing here burns that isn't burning already.", [(Magmite, 4, 1), (Wraith, 1, 3), (Mender, 1, 4)], [(14, Magmite, 13)]),
    level!("Vultures", 10, 15, 400, "They fly the short way while you guard the long one.", [(Manta, 3, 1), (Spore, 2, 1), (Crawler, 2, 2), (Shellback, 1, 5)], [(15, Manta, 18)]),
    level!("Crossfire", 11, 15, 400, "Ghosts on the left, armour on the right.", [(Wraith, 2, 1), (Shellback, 2, 1), (Brood, 1, 4), (Manta, 1, 6)], []),
    level!("Aftershock", 9, 15, 420, "It brought its brothers.", [(Crawler, 2, 1), (Skitterer, 2, 2), (Magmite, 1, 3)], [(6, Burrower, 1), (11, Burrower, 2), (15, Burrower, 3)]),
    level!("No Rest", 10, 16, 410, "They come fast, and they keep coming.", [(Skitterer, 3, 1), (Wraith, 2, 2), (Swarmling, 2, 3), (Magmite, 1, 6)], [(8, Skitterer, 35), (16, Wraith, 24)]),
    level!("Ash Cloud", 11, 16, 420, "You will hear them before you see them.", [(Spore, 2, 1), (Manta, 2, 2), (Magmite, 2, 3), (Mender, 1, 4), (Brood, 1, 5)], [(16, Manta, 16)]),
    level!("King and Queen", 9, 16, 450, "One from below, one from above.", [(Crawler, 2, 1), (Shellback, 1, 2), (Spore, 1, 3), (Magmite, 1, 4), (Wraith, 1, 5)], [(10, Burrower, 1), (16, Queen, 1), (16, Burrower, 2)]),
    // ── 41 to 50: the hive ──
    level!("Into the Throat", 12, 14, 430, "The walls are moving. Don't look at them.", [(Crawler, 2, 1), (Swarmling, 3, 1), (Brood, 1, 3), (Shellback, 1, 4)], [(14, Swarmling, 120)]),
    level!("Brood Chamber", 13, 15, 430, "They were asleep until you came.", [(Brood, 3, 1), (Skitterer, 2, 1), (Mender, 1, 3), (Wraith, 1, 5)], [(15, Brood, 18)]),
    level!("Three Hearts", 14, 15, 450, "Three ways in. You can't be strong everywhere, so choose.", [(Crawler, 2, 1), (Shellback, 2, 2), (Skitterer, 1, 3), (Manta, 1, 4)], []),
    level!("Old Ghosts", 12, 15, 440, "The ones that died here before you.", [(Wraith, 4, 1), (Mender, 1, 3), (Magmite, 1, 4)], [(8, Wraith, 20), (15, Wraith, 34)]),
    level!("Living Walls", 13, 16, 450, "Armour from wall to wall.", [(Shellback, 3, 1), (Magmite, 3, 2), (Mender, 2, 3)], [(16, Shellback, 22)]),
    level!("Black Sky", 14, 16, 460, "Look up.", [(Manta, 3, 1), (Spore, 3, 1), (Swarmling, 2, 2), (Wraith, 1, 4)], [(11, Queen, 1), (16, Manta, 26)]),
    level!("Marrow", 12, 17, 460, "Something very large is awake down here.", [(Crawler, 2, 1), (Brood, 2, 2), (Magmite, 1, 3), (Skitterer, 2, 4)], [(9, Burrower, 2), (17, Titan, 1)]),
    level!("The Whole Family", 13, 18, 480, "Every kind you have met, and all of them angry.", [(Crawler, 1, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 1, 2), (Spore, 1, 3), (Manta, 1, 4), (Mender, 1, 4), (Brood, 1, 5), (Wraith, 1, 6), (Magmite, 1, 7)], [(12, Queen, 1), (18, Burrower, 3)]),
    level!("Royal Guard", 14, 18, 490, "Two queens don't share a hive for long. Today they do.", [(Manta, 1, 1), (Shellback, 2, 1), (Wraith, 2, 2), (Magmite, 1, 3), (Mender, 1, 4)], [(10, Queen, 1), (18, Queen, 2)]),
    level!("The Titan", 13, 20, 550, "It was asleep under all of this. Send it back.", [(Crawler, 1, 1), (Skitterer, 1, 1), (Swarmling, 2, 2), (Shellback, 2, 3), (Manta, 1, 4), (Mender, 1, 5), (Brood, 1, 5), (Wraith, 1, 6), (Magmite, 1, 7)], [(8, Burrower, 2), (14, Queen, 1), (20, Titan, 2)]),
];

/// The level (from 0) after which each tower is there; 0 for those there from the start.
const UNLOCKS: [usize; 13] = [0, 0, 0, 2, 4, 6, 9, 12, 15, 18, 21, 24, 28];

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

struct Luck(u32);

impl Luck {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) & 0xFFFF) as f32 / 65536.0
    }
}

/// How much a wave (from 0) of any level is worth, in ember more or less.
pub fn budget(wave: usize) -> f32 {
    let big = if (wave + 1).is_multiple_of(5) { 1.35 } else { 1.0 };
    (42.0 + 15.0 * wave as f32) * big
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
        for x in self.extra {
            if !all.contains(&x.1) {
                all.push(x.1);
            }
        }
        all
    }

    /// The waves, always the same for the same level.
    pub fn waves(&self, which: usize) -> Vec<Wave> {
        self.make(which, self.waves, self.roster, self.extra)
    }

    /// The waves of the level, and then ever more: the kinds it didn't have join in, and bosses.
    pub fn endless(&self, which: usize) -> Vec<Wave> {
        let mut roster = self.roster.to_vec();
        let others = ENEMIES.into_iter().filter(|e| !e.spec().boss && !self.roster.iter().any(|r| r.0 == *e));
        roster.extend(others.enumerate().map(|(i, e)| (e, 1, self.waves + 2 + NEW_EVERY * i)));
        let mut extra = self.extra.to_vec();
        for (i, w) in (self.waves + BOSS_EVERY..=ENDLESS).step_by(BOSS_EVERY).enumerate() {
            extra.push((w, BOSSES[i % BOSSES.len()], 1 + (i / BOSSES.len()) as u32));
        }
        self.make(which, ENDLESS, &roster, &extra)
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
                // (menders alone would have nobody to heal)
                let new = new.filter(|r| r.0 != Mender);
                let main = new.map_or_else(|| draw(last, &mut luck), |r| r.0);
                let main = if main == Mender { roster[0].0 } else { main };
                last = Some(main);
                let mut whole = budget(w);
                let extra: Vec<_> = extra.iter().filter(|x| x.0 == w + 1).collect();
                if !extra.is_empty() {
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
                let mut start = 0.0;
                let mut door = (luck.next() * entrances as f32) as usize;
                let mut send = |enemy: Enemy, count: u32, start: f32, door: usize| {
                    let gap = enemy.spec().gap * hurry;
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
                            });
                        }
                    } else {
                        groups.push(Group { enemy, count, gap, start, entrance: door % entrances });
                    }
                    gap * count as f32
                };
                for (enemy, part) in parts {
                    let count = ((whole * part / enemy.spec().worth).round() as u32).max(1);
                    let time = send(enemy, count, start, door);
                    start += time * 0.6 + 1.0;
                    door += 1;
                }
                for x in extra {
                    send(x.1, x.2, start, door);
                    start += 3.0;
                    door += 1;
                }
                Wave(groups)
            })
            .collect()
    }
}

/// The cinders a fight brings: for every wave that was held, more in the later sectors and far on
/// in endless missions, and twice as many when a level is won for the first time.
pub fn cinders(level: usize, held: usize, won: bool, new: bool) -> u32 {
    let each = 2.0 + 0.8 * Level::sector(level) as f32;
    let waves: f32 = (0..held).map(|w| 1.0 + w as f32 * 0.04).sum();
    (waves * each * if won { 1.3 } else { 1.0 } * if new { 2.0 } else { 1.0 }).round() as u32
}

pub fn setup(which: usize, perks: Perks) -> Setup {
    setup_with(which, perks, STRENGTHS[which])
}

/// The same place and the same creatures, but they don't stop coming.
pub fn setup_endless(which: usize, perks: Perks) -> Setup {
    Setup { waves: LEVELS[which].endless(which), rise: (LEVELS[which].waves, RISE), ..setup(which, perks) }
}

pub fn setup_with(which: usize, perks: Perks, strength: f32) -> Setup {
    let level = &LEVELS[which];
    Setup { map: maps::load(level.map), waves: level.waves(which), strength, rise: (0, 1.0), ember: level.ember, perks }
}
