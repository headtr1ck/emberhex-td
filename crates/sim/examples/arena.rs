//! A laboratory without a picture, to find out how strong towers and creatures are. It has the rules of the
//! real game and nothing else: any tower anywhere, any creatures against it. (To play real levels, and to build
//! while they come, there is `play`.)
//!
//!   arena < moves                 does what the moves say, one a line, and tells what came of it
//!   arena towers [enemy …]        how much each tower holds for what it costs, at every step
//!   arena mixed [tower …]         how much more a mixed defence holds of real waves with each tower
//!   arena enemies                 how dangerous each creature is for what it is worth to a wave
//!
//! The moves:
//!
//!   map 6                         another map (0 to 29), and everything is cleared away
//!   put ricochet 4 2              a tower on column 4, row 2, by the name of what it is: see `names`
//!   best ricochet [3]             one, or so many, at the best free places against what was sent
//!   remove 4 2   |  clear         takes one away   |   all of them, and the creatures
//!   send crawler 20 [plated]      adds creatures to the wave; with a sort of alpha they are such
//!   nobody                        empties the wave
//!   fight [2.5]                   sends the wave, so many times as strong, and tells all about it
//!   hold                          finds out how strong the wave may be before one gets through
//!   show  |  names                the map with what stands on it   |   all towers, prices and creatures
//!
//! Nothing waits for a clock: a fight takes as long as the processor needs for it, a few thousandths of a second.
//! Each fight begins anew with fresh towers, and the same moves always give the same results. `hold` is the
//! number to compare: harm that comes too late, or hits the dead, doesn't count in it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

use game3_sim::bot::expect;
use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, HARMS, LAST, TOP, TOWERS, Tower, choice, end, ending, path};
use game3_sim::levels::LEVELS;
use game3_sim::map::{COLS, Cell, ROWS, hex_of};
use game3_sim::maps;
use game3_sim::perks::{Perks, THIRD};
use game3_sim::sim::{BREEDS, Breed, Event, Group, Phase, Setup, Sim, Wave};

/// A tower as it is when it has all its steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub kind: Tower,
    pub level: u8,
    pub form: u8,
}

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

/// What a sort of alpha is called here.
fn sort(b: Breed) -> String {
    format!("{b:?}").to_lowercase()
}

impl Build {
    /// Every tower at every step.
    pub fn all() -> Vec<Self> {
        let steps = |kind: Tower| {
            let ends = (0..3u8).flat_map(move |p| (0..kind.spec().ends[p as usize].len() as u8).map(move |e| (LAST, ending(p, e))));
            let steps = (1..TOP).map(|level| (level, 0)).chain((0..3).map(|p| (TOP, p))).chain(ends);
            steps.map(move |(level, form)| Self { kind, level, form })
        };
        TOWERS.into_iter().flat_map(steps).collect()
    }

    /// `pulse`, `pulse-3`, `gatling`, `ricochet`.
    pub fn name(self) -> String {
        let spec = self.kind.spec();
        match (self.level, end(self.form)) {
            (1, _) => spec.id.into(),
            (LAST.., Some(e)) => slug(spec.ends[path(self.form) as usize][e as usize].told().0),
            (TOP.., _) => slug(spec.forms[path(self.form) as usize].0),
            (n, _) => format!("{}-{n}", spec.id),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::all().into_iter().find(|b| b.name() == name)
    }

    /// With all steps before it.
    pub fn price(self) -> u32 {
        (1..=self.level).map(|n| self.kind.price(n)).sum()
    }
}

/// So many of a kind, and what sort of alpha if they are such.
pub type Sent = (Enemy, u32, Option<Breed>);

#[derive(Clone)]
pub struct Arena {
    pub map: usize,
    pub towers: Vec<(Build, Hex)>,
    pub sent: Vec<Sent>,
}

/// What came of a kind of creature in a fight.
#[derive(Default)]
pub struct Fate {
    pub came: u32,
    pub killed: u32,
    pub through: u32,
    /// How much of the way the best of them got, from 0 to 1, and all of them together.
    pub best: f32,
    far: f32,
    health: f32,
    pub took: f32,
    seconds: f32,
}

pub struct Outcome {
    /// Nobody got through, and none was left at the end.
    pub held: bool,
    pub sim: Sim,
    pub fates: BTreeMap<String, Fate>,
}

/// So many times their health an alpha has here.
const ALPHA: f32 = 8.0;
/// How many steps of the game were done, for the speed that is told at the end.
static STEPS: AtomicU64 = AtomicU64::new(0);
/// A fight that takes longer than this, in seconds, isn't won.
const LONGEST: u32 = 240;

impl Arena {
    pub fn new(map: usize) -> Self {
        Self { map, towers: vec![], sent: vec![] }
    }

    /// The field with its towers, just before the wave.
    pub fn field(&self, strength: f32) -> Result<Sim, String> {
        let mut start = 0.0;
        let mut groups = vec![];
        for &(enemy, count, alpha) in &self.sent {
            let gap = enemy.spec().gap * if alpha.is_some() { 3.0 } else { 1.0 };
            let breed = alpha.unwrap_or_default();
            groups.push(Group { enemy, count, gap, start, entrance: 0, alpha: if alpha.is_some() { ALPHA } else { 1.0 }, breed });
            // they come one kind after the other, but close enough to be one wave
            start += gap * count as f32 * 0.5;
        }
        let mut sim = Sim::new(Setup {
            map: maps::load(self.map),
            waves: vec![Wave(groups)],
            strength,
            each: vec![],
            bosses: 1.0,
            rise: (0, 1.0),
            few: 99,
            carriers: vec![],
            ember: 1_000_000,
            // (the third paths have to be earned, and here they are)
            perks: Perks { mastery: [THIRD; 13], ..Perks::default() },
        });
        sim.integrity = 1_000_000;
        for (b, hex) in &self.towers {
            let at = format!("{} at {} {}", b.name(), hex.col, hex.row);
            let id = sim.build(b.kind, *hex).map_err(|e| format!("{at}: {e:?}"))?;
            for level in 2..=b.level {
                sim.better(id, choice(level, b.form)).map_err(|e| format!("{at}: {e:?}"))?;
            }
        }
        Ok(sim)
    }

    pub fn fight(&self, strength: f32) -> Result<Outcome, String> {
        let mut sim = self.field(strength)?;
        // of each creature: its kind, how far it got, its health at first and now, and when it came and was last seen
        let mut all: BTreeMap<u32, (String, f32, f32, f32, u32, u32)> = BTreeMap::new();
        let mut through = 0;
        let mut fates: BTreeMap<String, Fate> = BTreeMap::new();
        sim.call_wave();
        while sim.phase == Phase::Fighting && sim.ticks < 30 * LONGEST {
            sim.step();
            for c in &sim.creatures {
                let name = if c.alpha > 1.0 { format!("{} {}", sort(c.breed), c.spec().id) } else { c.spec().id.into() };
                let one = all.entry(c.id).or_insert((name, 0.0, c.most, c.most, sim.ticks, 0));
                (one.1, one.3, one.5) = (if sim.ticks > one.4 { one.1.max(c.progress()) } else { 0.0 }, c.health.max(0.0), sim.ticks);
            }
            for e in std::mem::take(&mut sim.events) {
                match e {
                    Event::Died { id, .. } => {
                        if let Some(one) = all.get_mut(&id) {
                            one.3 = 0.0;
                            fates.entry(one.0.clone()).or_default().killed += 1;
                        }
                    }
                    Event::Leaked { .. } => through += 1,
                    _ => {}
                }
            }
        }
        STEPS.fetch_add(u64::from(sim.ticks), Relaxed);
        for (name, far, most, left, from, to) in all.into_values() {
            let f = fates.entry(name).or_default();
            f.came += 1;
            f.best = f.best.max(far);
            f.far += far;
            f.health += most;
            f.took += most - left;
            f.seconds += (to - from) as f32 / 30.0;
        }
        for f in fates.values_mut() {
            f.through = f.came.saturating_sub(f.killed);
        }
        Ok(Outcome { held: through == 0 && sim.phase == Phase::Won, sim, fates })
    }

    /// How many times as strong the wave may be so that just nobody gets through; 0 if it always does.
    pub fn hold(&self) -> Result<f32, String> {
        self.held(1.0, 7)
    }

    /// The same, looked for from a first guess on, and halved so many times.
    fn held(&self, guess: f32, halved: u32) -> Result<f32, String> {
        let held = |x: f32| self.fight(x).map(|o| o.held);
        let (mut low, mut high) = (guess, guess);
        if held(guess)? {
            while high < 5000.0 && held(high * 2.0)? {
                high *= 2.0;
            }
            (low, high) = (high, high * 2.0);
        } else {
            // (each time a larger step: most that hold nothing at all hold nobody)
            while !held(low / 4.0)? {
                low /= 4.0;
                if low < 0.05 {
                    return Ok(0.0);
                }
            }
            (low, high) = (low / 4.0, low);
        }
        for _ in 0..halved {
            let middle = (low * high).sqrt();
            if held(middle)? { low = middle } else { high = middle }
        }
        Ok((low * high).sqrt())
    }

    /// Puts one at the best free place against the wave: of those that look good it takes the one with which
    /// most is held.
    pub fn best(&mut self, b: Build) -> Result<Hex, String> {
        const TRIED: usize = 6;
        let sim = self.field(1.0)?;
        let free = |i: &usize| sim.setup.map.cells[*i].buildable() && sim.room(hex_of(*i)).is_ok();
        let good = |hex: Hex| -> f32 {
            if matches!(b.kind, Tower::Relay | Tower::Cryo) {
                // of use to others only: in the middle of them, or where most of the way is near
                let near = |far: f32| self.towers.iter().filter(|t| t.1.centre().distance(hex.centre()) < far).count() as f32;
                let way = sim.field.way(sim.setup.map.entrances[0]);
                let reach = b.kind.stats(b.level, b.form).range;
                let cold = way.iter().filter(|w| w.centre().distance(hex.centre()) < reach).count() as f32;
                return if b.kind == Tower::Cryo { near(3.0) + cold } else { near(1.1) };
            }
            let each = |&(enemy, count, alpha): &Sent| {
                let more = if alpha.is_some() { ALPHA } else { 1.0 };
                let all = enemy.spec().health * more * count as f32;
                expect(&sim, (b.kind, b.level, b.form, hex), enemy, count, enemy.spec().gap * count as f32, more * 5.0) / all.max(1.0)
            };
            self.sent.iter().map(each).sum()
        };
        let mut all: Vec<_> = (0..sim.setup.map.cells.len()).filter(free).map(|i| (good(hex_of(i)), hex_of(i))).collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut found: Option<(f32, Hex)> = None;
        for (_, hex) in all.into_iter().take(TRIED) {
            let mut then = self.clone();
            then.towers.push((b, hex));
            let holds = then.held(found.map_or(1.0, |f| f.0).max(0.1), 3).unwrap_or(0.0);
            if found.is_none_or(|f| holds > f.0) {
                found = Some((holds, hex));
            }
        }
        let hex = found.ok_or("there is no room")?.1;
        self.towers.push((b, hex));
        Ok(hex)
    }

    pub fn price(&self) -> u32 {
        self.towers.iter().map(|t| t.0.price()).sum()
    }
}

/// Does all of it on several threads, and gives the results in their order.
fn spread<T: Sync, R: Send>(work: &[T], what: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let hands = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1));
    let mut done: Vec<(usize, R)> = std::thread::scope(|s| {
        let hand = || {
            let mut mine = vec![];
            while let Some((i, w)) = Some(next.fetch_add(1, Relaxed)).and_then(|i| Some((i, work.get(i)?))) {
                mine.push((i, what(w)));
            }
            mine
        };
        let all: Vec<_> = (0..hands).map(|_| s.spawn(hand)).collect();
        all.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// One of each sort of map: a long canyon, open ground, and a canyon with bends.
const FIELDS: [usize; 3] = [0, 2, 6];
/// So much ember is spent on each tower of the table, or on one of it if it costs more.
const PURSE: u32 = 1500;
/// A wave in the tables is worth this.
const WORTH: f32 = 160.0;

fn wave_of(enemy: Enemy) -> Sent {
    (enemy, (WORTH / enemy.spec().worth).round().clamp(1.0, 40.0) as u32, None)
}

fn mean(all: &[f32]) -> f32 {
    if all.contains(&0.0) { 0.0 } else { (all.iter().map(|x| x.ln()).sum::<f32>() / all.len() as f32).exp() }
}

/// What a wave of them may be for each 1000 ember spent on that tower.
pub fn worth(b: Build, enemy: Enemy) -> f32 {
    let each = FIELDS.map(|map| {
        let mut a = Arena::new(map);
        a.sent.push(wave_of(enemy));
        let guns = Build { kind: Tower::Pulse, level: 3, form: 0 };
        let helps = matches!(b.kind, Tower::Relay | Tower::Cryo);
        if helps {
            // what doesn't fight itself is judged by how much more three others hold with it
            (0..3).for_each(|_| drop(a.best(guns)));
        }
        let before = if helps { a.hold().unwrap_or(0.0) } else { 0.0 };
        let n = if helps { 1 } else { (PURSE / b.price()).clamp(1, 8) };
        for _ in 0..n {
            if a.best(b).is_err() {
                break;
            }
        }
        let own = a.towers.iter().filter(|t| t.0 == b).count() as u32 * b.price();
        (a.hold().unwrap_or(0.0) - before).max(0.0) * 1000.0 / own.max(1) as f32
    });
    mean(&each)
}

fn towers(against: &[Enemy]) {
    println!("How many times its usual health a wave may have for each 1000 ember spent on a tower. Higher is stronger.");
    println!("(about {PURSE} ember on up to 8 of the same at the best places, mean of maps {FIELDS:?}; - it can't stop them at all)");
    println!("(relay and cryo: how much MORE three pulse-3 hold with one of them, for each 1000 ember of it)\n");
    let builds = Build::all();
    let work: Vec<(Build, Enemy)> = builds.iter().flat_map(|b| against.iter().map(move |e| (*b, *e))).collect();
    let found = spread(&work, |(b, e)| worth(*b, *e));
    println!("{:16}{:>6}{}", "", "ember", against.iter().map(|e| format!("{:>11}", e.spec().id)).collect::<String>());
    for (b, row) in builds.iter().zip(found.chunks(against.len())) {
        let row: String = row.iter().map(|x| if *x < 0.005 { format!("{:>11}", "-") } else { format!("{x:11.2}") }).collect();
        println!("{:16}{:6}{row}", b.name(), b.price());
    }
}

/// Four ways to spend about the same.
const DEFENCES: [(&str, &[&str]); 4] = [
    ("guns", &["gatling", "gatling", "pulse-3", "pulse-3"]),
    ("blasts", &["siege-shell", "salvo", "mortar-3", "rockets-3"]),
    ("fire+cold", &["wall-of-fire", "deep-freeze", "flamer-3", "pulse-3"]),
    ("mixed", &["gatling", "salvo", "storm", "cryo-3"]),
];

/// How strong a wave of them may be against that defence, all waves being worth the same.
pub fn danger(sent: Sent, defence: &[&str]) -> f32 {
    mean(&FIELDS.map(|map| {
        let mut a = Arena::new(map);
        // (it doesn't know who will come)
        a.sent = vec![wave_of(Enemy::Crawler), wave_of(Enemy::Shellback), wave_of(Enemy::Spore)];
        defence.iter().for_each(|n| drop(a.best(Build::from_name(n).unwrap())));
        a.sent = vec![sent];
        a.hold().unwrap_or(0.0)
    }))
}

fn enemies() {
    println!("How strong a wave of one kind may be before one gets through; all waves are worth {WORTH} to the budget of a wave.");
    println!("LOWER is more dangerous. (mean of maps {FIELDS:?}; - they always get through)\n");
    let who: Vec<Sent> = ENEMIES.into_iter().map(wave_of).chain(BREEDS.map(|b| (leads(b), 2, Some(b)))).collect();
    let work: Vec<(Sent, usize)> = who.iter().flat_map(|w| (0..DEFENCES.len()).map(move |d| (*w, d))).collect();
    let found = spread(&work, |(w, d)| danger(*w, DEFENCES[*d].1));
    println!("{:22}{:>4}{:>8}{}", "", "n", "health", DEFENCES.map(|d| format!("{:>11}", d.0)).concat());
    for ((enemy, n, alpha), row) in who.iter().zip(found.chunks(DEFENCES.len())) {
        let name = alpha.map_or(String::new(), |b| sort(b) + " ") + enemy.spec().id;
        let row: String = row.iter().map(|x| if *x == 0.0 { format!("{:>11}", "-") } else { format!("{x:11.2}") }).collect();
        println!("{name:22}{n:4}{:8.0}{row}", enemy.spec().health * if alpha.is_some() { ALPHA } else { 1.0 });
    }
}

/// Waves as they really come: of these levels (counted from 1) the one after two thirds of them, without its leaders.
const REAL: [usize; 8] = [9, 15, 23, 29, 38, 47, 56, 63];
/// What already stands: all-round, but not strong.
const STANDS: [&[&str]; 3] = [
    &["pulse-3", "pulse-3", "flak-3", "mortar-3"],
    &["rockets-3", "pulse-3", "flamer-3", "flak-3"],
    &["tesla-3", "railgun-3", "minelayer-3", "pulse-3"],
];

fn real(level: usize) -> Vec<Sent> {
    let waves = LEVELS[level - 1].waves(level - 1);
    let mut all: Vec<Sent> = vec![];
    for g in waves[waves.len() * 2 / 3].0.iter().filter(|g| g.alpha <= 1.0 && !g.enemy.spec().boss) {
        match all.iter_mut().find(|s| s.0 == g.enemy) {
            Some(s) => s.1 += g.count,
            None => all.push((g.enemy, g.count, None)),
        }
    }
    all
}

/// What is there before the tower that is asked about: for each wave, defence and field, and how much that holds.
pub fn standing() -> Vec<(Arena, f32)> {
    let work: Vec<(usize, usize, usize)> =
        REAL.iter().flat_map(|l| (0..STANDS.len()).flat_map(move |d| FIELDS.map(move |m| (*l, d, m)))).collect();
    spread(&work, |(level, d, map)| {
        let mut a = Arena::new(*map);
        a.sent = real(*level);
        STANDS[*d].iter().for_each(|n| drop(a.best(Build::from_name(n).unwrap())));
        let holds = a.hold().unwrap_or(0.0).max(0.05);
        (a, holds)
    })
}

/// How many times as much a defence holds with as many of these as `PURSE` pays for, brought to just that price.
pub fn adds(b: Build, to: &(Arena, f32)) -> f32 {
    let (mut a, before) = to.clone();
    for _ in 0..(PURSE as f32 / b.price() as f32).round().clamp(1.0, 8.0) as u32 {
        if a.best(b).is_err() {
            break;
        }
    }
    let own: u32 = a.towers.iter().skip(to.0.towers.len()).map(|t| t.0.price()).sum();
    let more = (a.hold().unwrap_or(0.0) / before).max(1.0) - 1.0;
    1.0 + more * PURSE as f32 / own.max(1) as f32
}

fn mixed(named: &[String]) {
    println!("How many times as much a mixed defence holds of real waves when {PURSE} ember more are spent on this tower.");
    println!("(mean of {} waves, {} defences and maps {FIELDS:?}; then wave by wave, of levels {REAL:?})\n", REAL.len(), STANDS.len());
    let stands = standing();
    let builds: Vec<Build> =
        Build::all().into_iter().filter(|b| named.is_empty() || named.iter().any(|n| *n == b.name() || *n == b.kind.spec().id)).collect();
    let work: Vec<(Build, usize)> = builds.iter().flat_map(|b| (0..stands.len()).map(move |s| (*b, s))).collect();
    let found = spread(&work, |(b, s)| adds(*b, &stands[*s]));
    for (b, row) in builds.iter().zip(found.chunks(stands.len())) {
        let each: String = row.chunks(stands.len() / REAL.len()).map(|w| format!("{:7.2}", mean(w))).collect();
        println!("{:16} {} {:5} {:6.2}  |{each}", b.name(), b.level, b.price(), mean(row));
    }
}

/// Whom that sort of alpha is seen on.
fn leads(b: Breed) -> Enemy {
    if b == Breed::Drifter { Enemy::Spore } else { Enemy::Crawler }
}

fn told(o: &Outcome, strength: f32) -> String {
    let seconds = o.sim.ticks / 30;
    let mut s = format!("  {} at {strength} times their strength, after {seconds} s\n", if o.held { "HELD" } else { "NOT HELD" });
    s += "  creatures               came killed through   health    lost   best   mean  seconds\n";
    for (name, f) in &o.fates {
        let n = f.came.max(1) as f32;
        s += &format!(
            "  {name:22}{:6}{:7}{:8}{:9.0}{:7.0}%{:6.0}%{:6.0}%{:9.1}\n",
            f.came,
            f.killed,
            f.through,
            f.health / n,
            f.took / f.health.max(1.0) * 100.0,
            f.best * 100.0,
            f.far / n * 100.0,
            f.seconds / n
        );
    }
    s += "  towers                  at    ember     harm  of all  per ember  killed\n";
    let all: f32 = o.sim.towers.iter().map(|t| t.dealt).sum::<f32>().max(1.0);
    for t in &o.sim.towers {
        let name = Build { kind: t.kind, level: t.level, form: t.form }.name();
        let (at, part) = (format!("{} {}", t.hex.col, t.hex.row), t.dealt / all * 100.0);
        s += &format!("  {name:20}{at:>6}{:9}{:9.0}{part:7.0}%{:11.2}{:8}\n", t.spent, t.dealt, t.dealt / t.spent as f32, t.kills);
    }
    s
}

fn show(a: &Arena) -> Result<String, String> {
    let sim = a.field(1.0)?;
    let ways: Vec<Hex> = sim.setup.map.entrances.iter().flat_map(|e| sim.field.way(*e)).collect();
    let mut s = format!("     {}\n", (0..COLS).map(|c| format!("{c:^4}")).collect::<String>());
    for row in 0..ROWS {
        s += &format!("{row:3}  {}", if row % 2 == 1 { "  " } else { "" });
        for hex in (0..COLS).map(|col| Hex::new(col, row)) {
            s += &match (sim.tower_at(hex), sim.setup.map.cell(hex)) {
                (Some(t), _) => format!("{:<4}", t.kind.spec().id[..3].to_uppercase()),
                (_, Some(Cell::Entrance)) => "IN  ".into(),
                (_, Some(Cell::Reactor)) => "RE  ".into(),
                (_, Some(Cell::Plateau)) => " .  ".into(),
                (_, Some(Cell::Ground)) => if ways.contains(&hex) { " +  " } else { " _  " }.into(),
                (_, Some(Cell::Path)) => " =  ".into(),
                _ => " #  ".into(),
            };
        }
        s += "\n";
    }
    for (b, hex) in &a.towers {
        s += &format!("  {} at {} {}\n", b.name(), hex.col, hex.row);
    }
    s += &format!("  {} ember in all. . and _ can be built on, + and = is their way (+ can be built on too)\n", a.price());
    Ok(s)
}

fn names() -> String {
    let mut s = String::new();
    for kind in TOWERS {
        let spec = kind.spec();
        s += &format!("{} ({:?} harm, {:?}): {}\n", spec.name, spec.harm, spec.reach, spec.about);
        for b in Build::all().into_iter().filter(|b| b.kind == kind) {
            let about = match (b.level, kind.ending(b.level, b.form)) {
                (_, Some(e)) => e.told().1,
                (TOP, _) => spec.forms[path(b.form) as usize].1,
                _ => "",
            };
            s += &format!("  {:16}{:5} ember  range {:4.1}  {about}\n", b.name(), b.price(), kind.stats(b.level, b.form).range.min(99.0));
        }
    }
    for e in ENEMIES {
        let spec = e.spec();
        let odd = HARMS.iter().filter(|h| e.takes(**h) != 1.0).map(|h| format!(", {:.0}% of {h:?}", e.takes(*h) * 100.0).to_lowercase());
        let what =
            format!("{}{}{}", if spec.flies { ", flies" } else { "" }, if spec.boss { ", boss" } else { "" }, odd.collect::<String>());
        s += &format!("{:12} {:5.0} health, speed {:.2}, armour {:.0}{what}\n", spec.id, spec.health, spec.speed, spec.armour);
    }
    s + &format!("sorts of alphas ({ALPHA} times the health): {}\n", BREEDS.map(sort).join(", "))
}

/// Does one move and tells what came of it.
pub fn act(a: &mut Arena, line: &str) -> Result<String, String> {
    let words: Vec<&str> = line.split('#').next().unwrap_or("").split_whitespace().collect();
    let Some(what) = words.first() else { return Ok(String::new()) };
    let word = |n: usize| words.get(n).copied().ok_or(format!("`{line}` says too little"));
    let number = |n: usize| word(n)?.parse::<f32>().map_err(|_| format!("`{}` is no number", words[n]));
    let build = || Build::from_name(word(1)?).ok_or(format!("there is no tower `{}`, see `names`", words[1]));
    let hex = |n: usize| Ok::<_, String>(Hex::new(number(n)? as i32, number(n + 1)? as i32));
    Ok(match *what {
        "map" => {
            let n = number(1)? as usize;
            if n >= maps::MAPS.len() {
                return Err(format!("there are maps 0 to {}", maps::MAPS.len() - 1));
            }
            *a = Arena::new(n);
            show(a)?
        }
        "put" => {
            let mut then = a.clone();
            then.towers.push((build()?, hex(2)?));
            then.field(1.0)?;
            *a = then;
            format!("  {} stands, {} ember in all\n", words[1], a.price())
        }
        "best" => {
            if a.sent.is_empty() {
                return Err("best against whom? `send` someone first".into());
            }
            let b = build()?;
            let mut s = String::new();
            for _ in 0..if words.len() > 2 { number(2)? as u32 } else { 1 } {
                let hex = a.best(b)?;
                s += &format!("  {} stands at {} {}, {} ember in all\n", b.name(), hex.col, hex.row, a.price());
            }
            s
        }
        "remove" => {
            let (hex, before) = (hex(1)?, a.towers.len());
            a.towers.retain(|t| t.1 != hex);
            format!("  {} removed\n", before - a.towers.len())
        }
        "clear" => {
            *a = Arena::new(a.map);
            "  nothing stands, and nobody comes\n".into()
        }
        "send" => {
            let enemy = ENEMIES.into_iter().find(|e| e.spec().id == words.get(1).copied().unwrap_or(""));
            let enemy = enemy.ok_or(format!("there is no such creature: `{line}`, see `names`"))?;
            let alpha = match words.get(3) {
                Some(w) => Some(BREEDS.into_iter().find(|b| sort(*b) == *w).ok_or(format!("there is no sort of alpha `{w}`"))?),
                None => None,
            };
            let count = if words.len() > 2 { number(2)?.clamp(1.0, 500.0) as u32 } else { 1 };
            a.sent.push((enemy, count, alpha));
            format!("  {} groups will come\n", a.sent.len())
        }
        "nobody" => {
            a.sent.clear();
            "  nobody comes\n".into()
        }
        "fight" | "hold" if a.sent.is_empty() => return Err("nobody comes: `send` someone first".into()),
        "fight" => {
            let strength = if words.len() > 1 { number(1)? } else { 1.0 };
            told(&a.fight(strength)?, strength)
        }
        "hold" => match a.hold()? {
            0.0 => "  they always get through\n".into(),
            x => {
                format!("  holds them up to {x:.2} times their strength: {:.2} for each 1000 ember\n", x * 1000.0 / a.price().max(1) as f32)
            }
        },
        "show" => show(a)?,
        "names" => names(),
        _ => return Err(format!("what is `{line}`?")),
    })
}

#[allow(dead_code)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let begun = std::time::Instant::now();
    match args.first().map(String::as_str) {
        Some("towers") => {
            let named: Vec<Enemy> = args[1..].iter().filter_map(|a| ENEMIES.into_iter().find(|e| e.spec().id == *a)).collect();
            use Enemy::*;
            towers(if named.is_empty() {
                &[Crawler, Swarmling, Skitterer, Shellback, Magmite, Wraith, Hulk, Burrower, Spore, Manta]
            } else {
                &named
            });
        }
        Some("enemies") => enemies(),
        Some("mixed") => mixed(&args[1..]),
        _ => {
            let mut a = Arena::new(0);
            for line in std::io::stdin().lines().map_while(Result::ok) {
                println!("> {line}");
                match act(&mut a, &line) {
                    Ok(said) => print!("{said}"),
                    Err(why) => println!("  NOT DONE: {why}"),
                }
            }
        }
    }
    let (played, took) = (STEPS.load(Relaxed) as f32 / 30.0, begun.elapsed().as_secs_f32());
    println!("--- {:.0} minutes of play in {took:.1} s: {:.0} times as fast as on the phone", played / 60.0, played / took.max(0.001));
}
