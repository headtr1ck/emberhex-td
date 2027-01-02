//! A mission being played: runs the rules at their own pace, whatever the screen does.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::AppLifecycle;
use game3_sim::bot::Bot;
use game3_sim::cores::carriers;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::{self, LEVELS, Level, PER_SECTOR};
use game3_sim::perks::Perks;
use game3_sim::powers::Power;
use game3_sim::sim::{Breed, DT, Event, Group, Phase, Sim, Wave};

use crate::board::{self, OnField};
use crate::effects::Effects;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::station::Station;
use crate::turntable::Turntable;

#[derive(Resource)]
pub struct Battle {
    /// Which one this is since the start: whoever draws it knows by this when all is new.
    pub number: u32,
    pub sim: Sim,
    pub level: usize,
    pub paused: bool,
    pub speed: u8,
    pub loadout: Vec<Tower>,
    /// Plays by itself, behind the menu.
    pub demo: Option<Bot>,
    /// It is the shooting range of the archive: also a fight that plays by itself, but of a single tower (see `turntable.rs`).
    pub range: bool,
    /// How fast time runs: slower while a power is aimed.
    pub pace: f32,
    /// Cinders it brought, once it is over.
    pub cinders: u32,
    /// The cores found so far.
    pub cores: u32,
    /// How much of the next step has gone by.
    pub part: f32,
    /// Where creatures and drones were a step ago.
    pub before: HashMap<u32, (Pos, Pos)>,
    /// What happened since the last picture.
    pub events: Vec<Event>,
    /// Seconds since it was won or lost; less than nothing while the last boss is still dying.
    pub over: f32,
    pub counted: bool,
    /// Who has just come, whether it is an alpha, and how long that is still said.
    pub boss: Option<(Enemy, Option<Breed>, f32)>,
    pub hurt: f32,
    /// In an endless mission: the most waves held here before.
    pub record: Option<u32>,
}

/// Put this in to begin a mission: the old field is cleared and the new one laid.
#[derive(Resource)]
pub struct Begin {
    pub level: usize,
    pub loadout: Vec<Tower>,
    pub demo: bool,
    pub endless: bool,
}

impl Battle {
    pub fn new(number: u32, sim: Sim, level: usize, loadout: Vec<Tower>, demo: Option<Bot>) -> Self {
        Self {
            number,
            sim,
            level,
            paused: false,
            speed: 1,
            loadout,
            demo,
            range: false,
            pace: 1.0,
            cinders: 0,
            cores: 0,
            part: 0.0,
            before: HashMap::new(),
            events: vec![],
            over: 0.0,
            counted: false,
            boss: None,
            hurt: 0.0,
            record: None,
        }
    }
    /// One tower that fires at marks nobody sees.
    pub fn range(number: u32, sim: Sim) -> Self {
        Self { range: true, ..Self::new(number, sim, 0, vec![], Some(Bot::new(&[]))) }
    }
    pub fn sector(&self) -> usize {
        Level::sector(self.level)
    }
    pub fn at(&self, id: u32, now: Pos) -> Pos {
        self.before.get(&id).map_or(now, |b| b.0.lerp(now, self.part))
    }
    pub fn way(&self, id: u32, now: Pos) -> Pos {
        self.before.get(&id).map_or(now, |b| b.1.lerp(now, self.part))
    }
    /// How much time goes by on the field while so much does outside.
    pub fn passes(&self, dt: f32) -> f32 {
        let still = self.paused || matches!(self.sim.phase, Phase::Won | Phase::Lost);
        if still { 0.0 } else { dt.min(0.1) * f32::from(self.speed) * self.pace }
    }
}

fn begin(
    mut commands: Commands,
    begin: Option<Res<Begin>>,
    old: Query<Entity, With<OnField>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut stones): (ResMut<Assets<StandardMaterial>>, ResMut<Assets<board::Ground>>),
    progress: Res<Progress>,
    mut effects: ResMut<Effects>,
    models: Res<crate::models::Models>,
    assets: Res<AssetServer>,
    mut number: Local<u32>,
) {
    let Some(begin) = begin.filter(|_| models.done) else { return };
    commands.remove_resource::<Begin>();
    old.iter().for_each(|e| commands.entity(e).try_despawn());
    effects.clear();
    let perks = if begin.demo { Perks::default() } else { progress.equipped() };
    let mut sim = Sim::new(if begin.endless { levels::setup_endless(begin.level, perks) } else { levels::setup(begin.level, perks) });
    if !begin.demo {
        let cores = &progress.cores;
        sim.setup.carriers = carriers(&sim.setup.waves, LEVELS[begin.level].waves, cores, cores.chance(begin.level));
    }
    let demo = begin.demo.then(|| show(&mut sim, begin.level, &begin.loadout));
    board::lay(&mut commands, &mut meshes, (&mut materials, &mut stones), &assets, &sim.setup.map, Level::sector(begin.level));
    *number += 1;
    let record = begin.endless.then(|| progress.held(begin.level));
    commands.insert_resource(Battle { record, ..Battle::new(*number, sim, begin.level, begin.loadout.clone(), demo) });
}

/// Makes a mission the fight behind the menu, and gives who builds there.
pub(crate) fn show(sim: &mut Sim, level: usize, loadout: &[Tower]) -> Bot {
    let mut bot = Bot::new(loadout);
    sim.ember += 900;
    // nobody wins or loses there
    (sim.integrity, sim.most_integrity) = (1_000_000, 1_000_000);
    sim.setup.perks.powers[Power::Lance as usize] = 1;
    sim.setup.waves = parade(level, sim.setup.map.entrances.len());
    while bot.act(sim) {}
    // in the middle of it, not at the start
    for _ in 0..2100 {
        sim.step();
        entertain(sim, &mut bot);
    }
    sim.events.clear();
    bot
}

/// All kinds of a sector mixed, in a loose stream that has room for each to be seen.
fn parade(level: usize, entrances: usize) -> Vec<Wave> {
    let first = Level::sector(level) * PER_SECTOR;
    let mut kinds: Vec<Enemy> = vec![];
    for e in LEVELS[first..first + PER_SECTOR].iter().flat_map(Level::enemies) {
        if !e.spec().boss && !kinds.contains(&e) {
            kinds.push(e);
        }
    }
    let every = 0.6 * kinds.len() as f32;
    let wave = |w: usize| {
        kinds.rotate_left(1);
        let group = |(i, enemy): (usize, &Enemy)| Group {
            enemy: *enemy,
            // the slow ones would become a queue
            count: if enemy.spec().speed < 0.9 { 1 } else { 3 },
            gap: every,
            start: i as f32 * 0.6,
            entrance: (w + i) % entrances,
            alpha: 1.0,
            breed: Breed::Leader,
        };
        Wave(kinds.iter().enumerate().map(group).collect())
    };
    (0..30).map(wave).collect()
}

/// Keeps the fight behind the menu going: there is always a crowd, and it gets far but not through.
pub(crate) fn entertain(sim: &mut Sim, bot: &mut Bot) {
    if !sim.ticks.is_multiple_of(20) {
        return;
    }
    bot.act(sim);
    if sim.creatures.len() < 26 {
        sim.call_wave();
    }
    let whole = sim.setup.map.entrances.iter().filter_map(|e| sim.field.steps(*e)).max().unwrap_or(1);
    let front = sim.creatures.iter().min_by(|a, b| a.left.total_cmp(&b.left)).map(|c| (c.left / f32::from(whole), c.at));
    // whoever comes next is as strong as it takes
    let next = match front {
        Some((left, _)) if left < 0.25 => 0.85,
        Some((left, _)) if left < 0.45 => 1.0,
        _ => 1.08,
    };
    sim.setup.strength = (sim.setup.strength * next).clamp(0.05, 1000.0);
    // the further one gets the less it takes, so that the towers bring it down in time
    for c in &mut sim.creatures {
        let left = c.left / f32::from(whole);
        c.health = c.health.min(c.most * ((left - 0.3) * 2.0).clamp(0.01, 1.0));
    }
    // and if there is none near there is a last way out, which has to stay something rare
    if let Some((_, at)) = front.filter(|f| f.0 < 0.1) {
        sim.power(Power::Lance, at);
    }
}

fn advance(battle: Option<ResMut<Battle>>, station: Res<Station>, table: Res<Turntable>, time: Res<Time>) {
    let _part = crate::debug::part("rules");
    let Some(mut battle) = battle else { return };
    let b = &mut *battle;
    b.events.clear();
    // nobody looks at the field from inside the station, or from the archive
    if station.show.is_some() || (table.show.is_some() && !b.range) {
        return;
    }
    let dt = time.delta_secs().min(0.1);
    b.hurt = (b.hurt - dt).max(0.0);
    if let Some((_, _, left)) = &mut b.boss {
        *left -= dt;
        if *left <= 0.0 {
            b.boss = None;
        }
    }
    if matches!(b.sim.phase, Phase::Won | Phase::Lost) {
        b.over += dt;
        b.part = 1.0;
        return;
    }
    if b.paused {
        return;
    }
    let steps = b.part + dt / DT * f32::from(b.speed) * b.pace;
    b.part = steps.fract();
    for n in 0..steps as u32 {
        if n + 1 == steps as u32 {
            b.before =
                b.sim.creatures.iter().map(|c| (c.id, (c.at, c.way))).chain(b.sim.drones.iter().map(|d| (d.id, (d.at, d.way)))).collect();
        }
        b.sim.step();
        if let Some(bot) = b.demo.as_mut().filter(|_| !b.range) {
            entertain(&mut b.sim, bot);
        }
    }
    b.events.append(&mut b.sim.events);
    // a boss takes its time to die, and all shall see it
    if b.sim.phase == Phase::Won && b.events.iter().any(|e| matches!(e, Event::Died { enemy, .. } if enemy.spec().boss)) {
        b.over = -crate::deaths::BOSS_DIES;
    }
    // and nobody is to miss the last core
    if b.sim.phase == Phase::Won && b.events.iter().any(|e| matches!(e, Event::Core { .. })) {
        b.over -= crate::cores::WAITS;
    }
    // nobody is announced any more who is dead already
    if let Some((kind, ..)) = b.boss
        && b.events.iter().any(|e| matches!(e, Event::Died { enemy, .. } if *enemy == kind))
        && !b.sim.creatures.iter().any(|c| c.kind == kind && c.boss())
    {
        b.boss = None;
    }
}

/// The next demonstration when one is over; stars when a mission is won.
fn count(mut commands: Commands, battle: Option<ResMut<Battle>>, mut progress: ResMut<Progress>, mut sounds: ResMut<Sounds>) {
    let Some(mut b) = battle else { return };
    if b.demo.is_none() {
        for e in &b.events {
            if let Event::Died { enemy, .. } = e {
                progress.killed(*enemy);
            }
        }
        // (touched only when there is something new, since all that shows it is drawn again then)
        if progress.bypass_change_detection().meet(&b.sim.creatures) {
            progress.set_changed();
            progress.save();
        }
    }
    // these are written down at once, so that they count however the mission ends
    let found: Vec<Enemy> = b.events.iter().filter_map(|e| if let Event::Core { enemy, .. } = e { Some(*enemy) } else { None }).collect();
    if !found.is_empty() {
        found.iter().for_each(|e| progress.cores.find(*e));
        progress.save();
        b.cores += found.len() as u32;
    }
    let held = b.sim.held() as u32;
    if b.record.is_some() && held > progress.held(b.level) {
        progress.hold(b.level, held);
        progress.save();
    }
    if b.over <= 0.0 || b.counted {
        return;
    }
    if b.demo.is_some() {
        if b.over > 3.0 {
            b.counted = true;
            commands.insert_resource(Begin { level: demo_level(b.level + 7), loadout: b.loadout.clone(), demo: true, endless: false });
        }
        return;
    }
    b.counted = true;
    let stars = b.sim.stars();
    b.cinders = progress.reap(&b);
    progress.cores.held(held);
    if stars > 0 {
        progress.win(b.level, stars);
        sounds.play("win");
    } else if b.record.is_some_and(|r| held > r) {
        sounds.play("win");
    } else {
        sounds.play("lose");
    }
    progress.save();
}

pub fn demo_level(n: usize) -> usize {
    n % LEVELS.len()
}

/// Whoever comes back finds the fight as they left it. (One that is over needs no pause: its end is on the screen.)
fn rest(mut life: MessageReader<AppLifecycle>, battle: Option<ResMut<Battle>>) {
    let away = life.read().any(|l| matches!(l, AppLifecycle::WillSuspend | AppLifecycle::Suspended));
    if let Some(mut b) = battle
        && away
        && b.demo.is_none()
        && !matches!(b.sim.phase, Phase::Won | Phase::Lost)
    {
        b.paused = true;
    }
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Advance;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (rest, begin, advance, count).chain().in_set(Advance));
}
