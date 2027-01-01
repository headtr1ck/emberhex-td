//! What is kept between plays: stars, cores, research, the towers last taken along, settings.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::battle::Battle;
use crate::dress::word;
use bevy::prelude::*;
use game3_sim::cores::Cores;
use game3_sim::kinds::{Enemy, TOWERS, Tower};
use game3_sim::levels::{LEVELS, Level, cinders, unlocked};
use game3_sim::perks::Perks;
use game3_sim::powers::{POWERS, Power};
use game3_sim::sim::{Breed, Creature};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub music: u8,
    pub sound: u8,
    pub glow: bool,
    pub shadows: bool,
    pub smooth: bool,
    /// Every pixel of the screen is drawn, and none enlarged.
    pub fine: bool,
    pub shake: bool,
    /// Show how many frames a second the game makes.
    pub fps: bool,
    /// Show how long each part of the game takes.
    pub debug: bool,
    /// Set while a change to the picture is being tried out: if the game dies, it starts plain.
    pub trying: bool,
    /// These settings have run for a while on this device.
    pub proven: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: 6,
            sound: 8,
            glow: true,
            shadows: cfg!(not(target_os = "android")),
            smooth: cfg!(not(target_os = "android")),
            fine: cfg!(not(target_os = "android")),
            shake: true,
            fps: false,
            debug: false,
            trying: false,
            proven: false,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    /// The best stars for each level, as far as they were won.
    pub stars: Vec<u8>,
    /// The most waves held in each endless mission.
    pub endless: Vec<u32>,
    /// Research, mastery, and the ranks of powers beyond the first.
    pub perks: Perks,
    /// What the reactor leaves of the ember: buys mastery.
    pub cinders: u32,
    /// What creatures that shimmer carry: buys research.
    pub cores: Cores,
    /// The talks that were heard, by their place among all.
    pub heard: BTreeSet<usize>,
    /// How many of each creature were killed, by its id.
    pub kills: BTreeMap<String, u32>,
    /// Who came out of a hive in any fight: creatures by their id, and sorts of alphas by their word.
    pub seen: BTreeSet<String>,
    pub loadout: Vec<Tower>,
    pub settings: Settings,
    /// How to build and better towers was shown.
    pub taught: u8,
}

fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GAME3_SAVE") {
        return Some(p.into());
    }
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join("progress.json"))
    }
    #[cfg(not(target_os = "android"))]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
        Some(base.join("game3/progress.json"))
    }
}

impl Progress {
    pub fn load() -> Self {
        let read = path().and_then(|p| std::fs::read_to_string(p).ok());
        let mut found: Self = read.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        found.stars.truncate(LEVELS.len());
        found.settle();
        if found.settings.trying {
            // the last change to the picture made the game fall over
            let s = &mut found.settings;
            (s.glow, s.shadows, s.smooth, s.fine, s.debug, s.trying) = (false, false, false, false, false, false);
            found.save();
        }
        found
    }

    /// What can't have been paid for is taken back: so it was with everything from before there were cores.
    fn settle(&mut self) {
        for i in 0..self.perks.ranks.len() {
            if self.perks.spent(i) > self.cores.found[i] {
                self.perks.ranks[i] = 0;
            }
        }
        if self.spent_stars() > self.all_stars() {
            self.perks.powers = default();
        }
    }

    /// First beside the old file and then in its place, so that a crash can't lose everything.
    pub fn save(&self) {
        let Some(path) = path() else { return };
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let new = path.with_extension("new");
            std::fs::write(&new, serde_json::to_string_pretty(self)?)?;
            std::fs::rename(new, &path)
        };
        if let Err(e) = write() {
            warn!("could not save: {e}");
        }
    }

    /// How many levels are won, one after the other.
    pub fn won(&self) -> usize {
        self.stars.iter().take_while(|s| **s > 0).count()
    }
    pub fn open(&self, level: usize) -> bool {
        level <= self.won() && level < LEVELS.len()
    }
    pub fn stars(&self, level: usize) -> u8 {
        self.stars.get(level).copied().unwrap_or(0)
    }
    pub fn all_stars(&self) -> u32 {
        self.stars.iter().map(|s| u32::from(*s)).sum()
    }
    pub fn free_stars(&self) -> u32 {
        self.all_stars().saturating_sub(self.spent_stars())
    }
    /// The stars that went into the powers.
    pub fn spent_stars(&self) -> u32 {
        self.perks.powers.iter().flat_map(|more| (1..=*more).filter_map(Power::price)).sum()
    }
    pub fn free_cores(&self, subject: usize) -> u32 {
        self.cores.free(subject, &self.perks)
    }
    pub fn towers(&self) -> Vec<Tower> {
        TOWERS.into_iter().filter(|t| unlocked(*t, self.won())).collect()
    }
    /// What goes into a fight: the powers are there once enough levels are won.
    pub fn equipped(&self) -> Perks {
        let mut perks = self.perks.clone();
        for p in POWERS {
            let more = perks.powers[p as usize];
            perks.powers[p as usize] = if self.won() >= p.spec().after { more + 1 } else { 0 };
        }
        perks
    }
    pub fn killed(&mut self, enemy: Enemy) {
        *self.kills.entry(enemy.spec().id.into()).or_default() += 1;
    }
    /// Takes down who is on the field. Says whether anybody is new.
    pub fn meet(&mut self, creatures: &[Creature]) -> bool {
        let leads = |c: &Creature| (c.alpha > 1.0).then(|| word(c.breed));
        let new: Vec<&str> =
            creatures.iter().flat_map(|c| [Some(c.kind.spec().id), leads(c)]).flatten().filter(|id| !self.seen.contains(*id)).collect();
        self.seen.extend(new.iter().map(|id| id.to_string()));
        !new.is_empty()
    }
    /// Whether this creature was met: in a fight, or in a level that was won before this was written down.
    pub fn met(&self, e: Enemy) -> bool {
        self.seen.contains(e.spec().id) || self.kills(e) > 0 || self.behind().any(|l| l.enemies().contains(&e))
    }
    /// The same for a sort of alphas.
    pub fn met_leader(&self, b: Breed) -> bool {
        self.seen.contains(word(b)) || self.behind().any(|l| l.breeds().contains(&b))
    }
    fn behind(&self) -> impl Iterator<Item = &'static Level> {
        LEVELS.iter().take(self.won())
    }
    pub fn kills(&self, enemy: Enemy) -> u32 {
        self.kills.get(enemy.spec().id).copied().unwrap_or(0)
    }
    /// Takes in the cinders of a fight, before it is counted as won.
    pub fn reap(&mut self, b: &Battle) -> u32 {
        let won = b.sim.stars() > 0;
        let new = won && self.stars(b.level) == 0;
        let got = cinders(b.level, b.sim.held(), won, new);
        self.cinders += got;
        got
    }
    /// Endless missions are for places that were held once.
    pub fn held(&self, level: usize) -> u32 {
        self.endless.get(level).copied().unwrap_or(0)
    }
    pub fn hold(&mut self, level: usize, waves: u32) {
        if self.endless.len() <= level {
            self.endless.resize(level + 1, 0);
        }
        self.endless[level] = self.endless[level].max(waves);
    }
    pub fn win(&mut self, level: usize, stars: u8) {
        if self.stars.len() <= level {
            self.stars.resize(level + 1, 0);
        }
        self.stars[level] = self.stars[level].max(stars);
    }
}
