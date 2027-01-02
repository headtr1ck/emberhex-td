//! A mission being played.

use crate::cores::TOUGH;
use crate::hex::{Hex, Pos};
use crate::kinds::{Body, Ending, Enemy, EnemySpec, Harm, LAST, Reach, Stats, TOP, Tower, ending, path};
use crate::map::{Cell, Field, Map, bend};
use crate::perks::Perks;
use crate::powers::{POWERS, Power};

mod range;

pub const TICKS: u32 = 30;
pub const DT: f32 = 1.0 / TICKS as f32;
/// Seconds from the last creature of a wave to the next wave.
pub const PAUSE: f32 = 15.0;
/// The next wave waits until no more than so many are left on the field, and no boss or alpha.
pub const LEFT_OVER: usize = 3;
pub const INTEGRITY: u32 = 20;
/// What selling gives back of what was spent.
pub const REFUND: f32 = 0.7;
/// What a condenser gathers with each wave.
pub const CONDENSED: u32 = 35;
/// How long a husk lies before it gets up.
pub const RISING: f32 = 1.6;
/// How far it is, in hexes, from where creatures begin to the edge of the field where they come out.
pub const TUNNEL: f32 = 0.95;

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub enemy: Enemy,
    pub count: u32,
    pub gap: f32,
    pub start: f32,
    pub entrance: usize,
    /// How many times the health of its kind it has: more than 1 makes it an alpha.
    pub alpha: f32,
    /// What sort of alpha.
    pub breed: Breed,
}

/// What an alpha can do that the others of its kind can't.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Breed {
    /// Large, and that is all.
    #[default]
    Leader,
    /// Slow, under thick armour.
    Plated,
    /// Flies, and takes its time.
    Drifter,
    /// Lets go of its young with every quarter of its life it loses.
    Brooding,
    /// Its wounds close, unless fire or poison keeps them open.
    Mending,
}

pub const BREEDS: [Breed; 5] = [Breed::Leader, Breed::Plated, Breed::Drifter, Breed::Brooding, Breed::Mending];

impl Breed {
    /// Its name, and what to know about it.
    pub fn told(self) -> (&'static str, &'static str) {
        match self {
            Self::Leader => ("Alpha", "Large and tough"),
            Self::Plated => ("Plated Alpha", "Slow, under thick armour"),
            Self::Drifter => ("Drifting Alpha", "It flies, and it takes its time"),
            Self::Brooding => ("Brooding Alpha", "Wound it, and its young come out"),
            Self::Mending => ("Mending Alpha", "Its wounds close. Fire and poison keep them open"),
        }
    }
    /// How much of the speed of its kind it has, and how fast it is at most.
    fn speed(self) -> (f32, f32) {
        match self {
            Self::Leader => (0.8, 1.05),
            Self::Brooding | Self::Mending => (0.7, 0.85),
            Self::Plated => (0.65, 0.6),
            Self::Drifter => (0.4, 0.32),
        }
    }
    /// How much of the health an alpha has it has.
    fn health(self) -> f32 {
        match self {
            Self::Leader | Self::Plated => 1.0,
            Self::Drifter => 0.95,
            Self::Brooding => 0.8,
            Self::Mending => 0.85,
        }
    }
}

/// How much larger an alpha is than its kind.
pub const ALPHA_SIZE: f32 = 1.75;
/// How many times faster a storm of bullets gets, on top of what it is at first.
const STORM: f32 = 1.5;
/// So many bombs of one tower stay on their way at once.
const SLEEPERS: usize = 10;
/// How often a wildfire jumps on, in steps, and how far.
const JUMPS: u32 = 12;
const JUMP: f32 = 0.9;
/// How much thicker the armour of a plated one is, before it grows with its strength.
const PLATES: f32 = 9.0;
/// How much of its health a mending one gets back in a second.
const MENDS: f32 = 0.02;
/// How many young come out of a brooding one each time.
const YOUNG: usize = 5;
/// From the middle of the way to the corners of the walls, or to the foot of a tower.
pub const WALL: f32 = 0.36;
/// The legs of an alpha may reach this far: a little over the edge.
const WIDEST: f32 = 0.42;
/// The middle of a body stays this near to the middle of the way, however small it is: so it is always on it.
const ASIDE: f32 = 0.28;
/// The same where there is open ground beside the way, with nothing built on it.
const OPEN: f32 = 0.42;
/// Seconds ahead they see that they will catch up with somebody.
const FORESIGHT: f32 = 1.2;
/// How much they hurry or wait at most to get out of each other's way, as a part of their speed.
const WAIT: f32 = 0.15;
/// How steeply they step aside at most, sideways for each step ahead.
const STEEP: f32 = 0.55;
/// So many seconds ahead of their target mortars and toxin throwers aim.
pub const SHELL: f32 = 0.95;
pub const GLOB: f32 = 0.9;
/// What it costs when an alpha gets through, at least.
const ALPHA_BITE: u32 = 5;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wave(pub Vec<Group>);

impl Wave {
    pub fn length(&self) -> f32 {
        self.0.iter().map(|g| g.start + g.gap * g.count.saturating_sub(1) as f32).fold(0.0, f32::max)
    }
    pub fn count(&self, enemy: Enemy) -> u32 {
        self.0.iter().filter(|g| g.enemy == enemy).map(|g| g.count).sum()
    }
}

/// How much of their ember the creatures of a wave (from 0) still hold: the later ones have run dry, so
/// that there is something to decide to the end.
pub fn holds(wave: usize) -> f32 {
    0.97f32.powi(wave.saturating_sub(6) as i32).max(0.6)
}

/// How much more health creatures have in a later wave (from 0).
pub fn growth(wave: usize) -> f32 {
    let w = wave as f32;
    (1.0 + 0.12 * w) * 1.05f32.powf(w)
}

/// The same for one kind: bosses grow more slowly, or they would outgrow everything else.
pub fn growth_of(enemy: Enemy, wave: usize) -> f32 {
    growth(wave).powf(if enemy.spec().boss { 0.7 } else { 1.0 })
}

#[derive(Clone, Debug)]
pub struct Setup {
    pub map: Map,
    pub waves: Vec<Wave>,
    /// How much health creatures have, compared with the plain numbers.
    pub strength: f32,
    /// The same for each wave, on top of `growth`. Waves beyond these are like the last of them.
    pub each: Vec<f32>,
    /// The same for alphas and bosses only, on top of all that.
    pub bosses: f32,
    /// From which wave on (from 0) they get stronger still, and how many times with each wave.
    pub rise: (usize, f32),
    /// Whoever never has more towers than this, and loses nothing, gets the third star.
    pub few: usize,
    pub ember: u32,
    pub perks: Perks,
    /// Who has a core: in which wave (from 0), and of which kind. See `cores.rs`.
    pub carriers: Vec<(usize, Enemy)>,
}

impl Setup {
    /// How strong a wave is among the others.
    pub fn of(&self, wave: usize) -> f32 {
        self.each.get(wave).or(self.each.last()).copied().unwrap_or(1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Before the first wave: all the time in the world.
    Before,
    Fighting,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotHere,
    Taken,
    Creature,
    ClosesTheWay,
    TooDear,
    AtTheTop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    #[default]
    First,
    Last,
    Strongest,
    Closest,
}

pub const AIMS: [(Aim, &str); 4] = [(Aim::First, "First"), (Aim::Last, "Last"), (Aim::Strongest, "Strongest"), (Aim::Closest, "Closest")];

/// Things that happened, for whoever shows them.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    WaveStarted(usize),
    WaveCleared {
        bonus: u32,
    },
    Fired {
        tower: u32,
        at: Pos,
    },
    /// A shot jumped on from one to another.
    Bounced {
        from: Pos,
        at: Pos,
    },
    Ray {
        tower: u32,
        to: Pos,
    },
    Arc {
        tower: u32,
        points: Vec<Pos>,
    },
    Burst {
        at: Pos,
        high: bool,
        radius: f32,
        harm: Harm,
        by: Option<Ending>,
    },
    Frozen {
        at: Pos,
        radius: f32,
    },
    Healed {
        at: Pos,
    },
    /// A warden gave shields to those round it.
    Shielded {
        at: Pos,
        radius: f32,
    },
    /// A siphon drank from a tower.
    Drained {
        tower: u32,
        from: Pos,
    },
    /// Something dead got up again.
    Rose {
        at: Pos,
    },
    /// Pieces broke off something large.
    Shed {
        at: Pos,
    },
    /// The last boss closed or opened.
    Closed {
        at: Pos,
        closed: bool,
    },
    /// `harm` is what killed it and `by` whose it was, if not a power of the player; `cold` whether it was
    /// slowed by frost, `way` where it was going.
    Died {
        id: u32,
        enemy: Enemy,
        at: Pos,
        ember: u32,
        harm: Harm,
        by: Option<Weapon>,
        cold: bool,
        way: Pos,
    },
    Leaked {
        enemy: Enemy,
        bite: u32,
        /// Its core is lost with it.
        core: bool,
    },
    Stamp {
        at: Pos,
        radius: f32,
    },
    /// One has come that has a core in it, and is no boss.
    Shines(Enemy),
    /// Somebody died who had a core.
    Core {
        id: u32,
        enemy: Enemy,
        at: Pos,
    },
    /// One arrives; or is it an alpha of an ordinary kind?
    Boss(Enemy, Option<Breed>),
    /// A power was used; for the lance this comes when it is called, and `Struck` when it hits.
    Power {
        power: Power,
        at: Pos,
        radius: f32,
    },
    Struck {
        at: Pos,
        radius: f32,
    },
    /// Something burnt up in the shield round the reactor.
    Warded,
    /// A condenser gave ember.
    Gathered {
        tower: u32,
        ember: u32,
    },
    Won,
    Lost,
}

/// The tower that did something, as it was then: its bombs, mines, fire and poison go on when it has become
/// another one, or is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Weapon {
    pub id: u32,
    pub kind: Tower,
    pub level: u8,
    pub form: u8,
}

impl Weapon {
    pub fn of(t: &Built) -> Self {
        Self { id: t.id, kind: t.kind, level: t.level, form: t.form }
    }
    /// The path it has taken, if it is that far.
    pub fn path(&self) -> Option<u8> {
        (self.level >= TOP).then_some(path(self.form))
    }
    pub fn ending(&self) -> Option<Ending> {
        self.kind.ending(self.level, self.form)
    }
}

#[derive(Clone, Debug)]
pub struct Creature {
    pub id: u32,
    pub kind: Enemy,
    pub health: f32,
    pub most: f32,
    /// How much stronger than its kind it is by its wave, without what it has as a leader.
    more: f32,
    pub armour: f32,
    pub at: Pos,
    pub way: Pos,
    pub from: Hex,
    pub here: Hex,
    to: Hex,
    pub along: f32,
    /// How far beside the middle of the way it walks just now, and where it would if it were alone; how fast
    /// it steps aside, and how it hurries or waits because of others (1 is its own pace).
    lane: f32,
    home: f32,
    aside: f32,
    haste: f32,
    /// How high it climbs over somebody it can't get past.
    pub over: f32,
    /// Hexes still to go, and how many it were at first.
    pub left: f32,
    pub whole: f32,
    /// The wave it belongs to, from 0.
    pub wave: usize,
    /// How many times the health of its kind it has.
    pub alpha: f32,
    pub breed: Breed,
    /// It has a core in it.
    pub core: bool,
    /// How fast it is just now, in hexes a second.
    pub pace: f32,
    pub slow: f32,
    slow_time: f32,
    pub stun: f32,
    stun_rest: f32,
    burn: f32,
    pub burn_time: f32,
    /// Whose fire it is.
    burner: Option<Weapon>,
    /// Its fire jumps on to others; dying in it, it blows up, and which tower that is to be thanked for.
    pub wild: bool,
    keg: Option<Weapon>,
    poison: f32,
    pub poison_time: f32,
    poisoner: Option<Weapon>,
    plague: bool,
    brittle: f32,
    pub brittle_time: f32,
    pub corroded: f32,
    pub under: bool,
    /// How many hexes it still has to go in the tunnel before it steps onto the field. Nothing reaches it there.
    pub inside: f32,
    /// What a warden's shield still holds back.
    pub shield: f32,
    /// Seconds until a husk stands again; it has done so when `risen`.
    pub rising: f32,
    risen: bool,
    /// The last boss, while hardly anything hurts it.
    pub closed: bool,
    /// How often a boss has broken already.
    broken: u8,
    clock: f32,
    gone: bool,
    /// Its ember is worth more.
    rich: bool,
    /// What hurt it last, and whose that was.
    pub last: Harm,
    pub by: Option<Weapon>,
}

impl Shot {
    pub fn ending(&self) -> Option<Ending> {
        self.stats.ending
    }
}

impl Creature {
    /// How much of its way it has gone, from 0 to 1.
    pub fn progress(&self) -> f32 {
        if self.whole > 0.0 { (1.0 - self.left / self.whole).clamp(0.0, 1.0) } else { 0.0 }
    }
    pub fn spec(&self) -> &'static EnemySpec {
        self.kind.spec()
    }
    /// A boss by its kind, or the alpha of an ordinary one.
    pub fn boss(&self) -> bool {
        self.spec().boss || self.alpha > 1.0
    }
    /// It gets a core. If that makes it a shiny, it takes more to bring it down.
    pub fn carry(&mut self) {
        self.core = true;
        if self.shiny() {
            self.most *= TOUGH;
            self.health *= TOUGH;
        }
    }
    /// It has a core and shows it.
    pub fn shiny(&self) -> bool {
        self.core && !self.boss()
    }
    /// How often it has broken, or let go of its young, already.
    pub fn broken(&self) -> u8 {
        self.broken
    }
    pub fn size(&self) -> f32 {
        self.spec().size * if self.alpha > 1.0 { ALPHA_SIZE } else { 1.0 }
    }
    /// How fast it is when nothing holds it back.
    fn speed(&self) -> f32 {
        let own = self.spec().speed;
        let (part, most) = self.breed.speed();
        if self.alpha > 1.0 { (own * part).min(most) } else { own }
    }
    /// How much larger than its kind it is shown: an alpha as large as it should be, or as fits between the walls.
    pub fn grown(&self) -> f32 {
        match self.alpha > 1.0 {
            true if self.spec().flies => ALPHA_SIZE,
            true => ALPHA_SIZE.min(WIDEST / self.kind.body().legs).max(1.0),
            false => 1.0,
        }
    }
    pub fn body(&self) -> Body {
        self.kind.body().times(self.grown())
    }
    fn there(&self) -> bool {
        !self.gone && !self.under && self.inside <= 0.0 && self.rising <= 0.0 && self.health > 0.0
    }
    fn within(&self, of: Pos, range: f32) -> bool {
        self.at.distance(of) <= range + self.size() * 0.5
    }
    /// Who has armour or leads the others.
    fn brute(&self) -> bool {
        self.boss() || self.spec().armour >= 9.0
    }
    /// Sets it on fire, or keeps the fire going.
    fn ignite(&mut self, s: &Stats, by: Weapon) {
        if self.burn_time <= 0.0 || s.lasting >= self.burn {
            self.burner = Some(by);
        }
        self.burn = if self.burn_time > 0.0 { self.burn.max(s.lasting) } else { s.lasting };
        self.burn_time = self.burn_time.max(s.lasting_time);
        match s.ending {
            Some(Ending::WhiteHeat | Ending::BlueFlame) => self.corroded = self.corroded.max(s.lasting_time),
            Some(Ending::PowderKeg) => self.keg = Some(by),
            Some(Ending::Wildfire) => self.wild = true,
            _ => {}
        }
    }
    fn slow_down(&mut self, amount: f32, time: f32) {
        let amount = amount * self.spec().slowed;
        if amount > 0.0 {
            self.slow = if self.slow_time > 0.0 { self.slow.max(amount) } else { amount };
            self.slow_time = self.slow_time.max(time);
        }
    }
    /// A creature that was stunned can't be stunned again for a moment.
    fn hold(&mut self, time: f32) {
        let time = time * self.spec().stunned;
        if time > 0.0 && self.stun_rest <= 0.0 {
            self.stun = time;
            self.stun_rest = time + 1.5;
        }
    }
    fn hurt(&mut self, amount: f32, harm: Harm, pierce: f32, by: Option<Weapon>) -> f32 {
        if !self.there() {
            return 0.0;
        }
        let armour = if self.corroded > 0.0 { 0.0 } else { (self.armour - pierce).max(0.0) };
        let through = match harm {
            Harm::Shot => (amount - armour).max(amount * 0.15),
            Harm::Blast => (amount - armour * 0.5).max(amount * 0.3),
            _ => amount,
        };
        let more = if self.brittle_time > 0.0 { 1.0 + self.brittle } else { 1.0 };
        let mut whole = through * self.kind.takes(harm) * more * if self.closed { 0.12 } else { 1.0 };
        if self.shield > 0.0 && !matches!(harm, Harm::Fire | Harm::Toxin) {
            let kept = whole.min(self.shield);
            self.shield -= kept;
            whole -= kept;
        }
        let done = whole.min(self.health);
        self.health -= done;
        if done > 0.0 {
            (self.last, self.by) = (harm, by);
        }
        done
    }
}

#[derive(Clone, Debug)]
pub struct Built {
    pub id: u32,
    pub kind: Tower,
    pub hex: Hex,
    pub at: Pos,
    pub level: u8,
    pub form: u8,
    pub aim: Aim,
    pub spent: u32,
    /// Built or bettered since the last wave began: selling gives everything back.
    pub fresh: bool,
    /// With what the relays around it and research add.
    pub stats: Stats,
    /// Which way it points.
    pub way: Pos,
    /// Who its beams or flames are on.
    pub on: Vec<u32>,
    /// Where it keeps a wall of fire, and which way they walk through it.
    pub wall: Option<(Pos, Pos)>,
    pub second_wall: Option<(Pos, Pos)>,
    /// From 0 to 1: how hot a laser has become, or how fast a storm of bullets.
    pub heat: f32,
    pub out: f32,
    wait: f32,
    clock: f32,
    pub dealt: f32,
    pub kills: u32,
}

impl Built {
    /// Seconds until it can fire again.
    pub fn waits(&self) -> f32 {
        self.wait
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotKind {
    Shell,
    Bomblet,
    Rocket,
    Glob,
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub id: u32,
    pub kind: ShotKind,
    pub from: Pos,
    pub at: Pos,
    pub goal: Pos,
    /// From 0 to 1, for what flies in an arc.
    pub flown: f32,
    /// How long it still waits in its tube, or for what flies in an arc how long it takes.
    pub time: f32,
    target: Option<u32>,
    pub high: bool,
    pub tower: u32,
    by: Weapon,
    stats: Stats,
    form: Option<u8>,
    /// It stays where it falls, as a mine.
    sleeps: bool,
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub id: u32,
    pub harm: Harm,
    pub at: Pos,
    pub radius: f32,
    pub left: f32,
    pub whole: f32,
    damage: f32,
    lasting: f32,
    lasting_time: f32,
    pub corrode: bool,
    pub plague: bool,
    brittle: f32,
    pub slow: f32,
    slow_time: f32,
    by: Weapon,
}

#[derive(Clone, Debug)]
pub struct Mine {
    pub id: u32,
    pub from: Pos,
    pub at: Pos,
    /// Seconds until it is armed.
    pub arming: f32,
    pub tower: u32,
}

#[derive(Clone, Debug)]
pub struct Drone {
    pub id: u32,
    pub tower: u32,
    pub at: Pos,
    pub way: Pos,
    pub target: Option<u32>,
    /// It fired just now.
    pub shot: bool,
    wait: f32,
    slot: u32,
}

impl Drone {
    /// Seconds until it can fire again.
    pub fn waits(&self) -> f32 {
        self.wait
    }
}

/// Where relays stand and what they add.
pub fn relays(towers: impl Iterator<Item = (Tower, u8, u8, Hex)>, perks: &Perks) -> Vec<(Hex, [f32; 3])> {
    towers.filter(|t| t.0 == Tower::Relay).map(|t| (t.3, boosted(t.0, t.1, t.2, t.3, &[], perks).boost)).collect()
}

/// What a tower does with the relays around it and with research.
pub fn boosted(kind: Tower, level: u8, form: u8, hex: Hex, relays: &[(Hex, [f32; 3])], perks: &Perks) -> Stats {
    let mut s = kind.stats(level, form);
    let known = f32::from(perks.mastered(kind));
    s.range *= 1.0 + 0.01 * known;
    if kind == Tower::Relay {
        s.boost = s.boost.map(|b| b * (1.0 + 0.05 * known));
        return s;
    }
    let around = hex.neighbours();
    let mut boost = [0.0f32; 3];
    for (k, sum) in boost.iter_mut().enumerate() {
        // the strongest counts in full and each further one half as much as the one before, or whoever is ringed by
        // relays would be worth four
        let mut all = [0.0f32; 6];
        for (b, (_, one)) in all.iter_mut().zip(relays.iter().filter(|(h, _)| around.contains(h))) {
            *b = one[k];
        }
        all.sort_by(|a, b| b.total_cmp(a));
        *sum = all.iter().rev().fold(0.0, |sum, b| sum * 0.5 + b);
    }
    let [harm, range, rate] = [boost[0].min(1.3), boost[1].min(0.6), boost[2].min(0.5)];
    let more = perks.damage(kind.spec().harm) * (1.0 + 0.04 * known) * (1.0 + harm);
    s.damage *= more;
    s.lasting *= more;
    s.range *= perks.range() * (1.0 + range);
    if matches!(kind, Tower::Laser | Tower::Flamer | Tower::Cryo) {
        // what works all the time gets its speed as harm
        s.damage *= 1.0 + rate;
    } else {
        s.rate *= 1.0 + rate;
    }
    s.slow = (s.slow * (1.0 + 0.3 * harm.min(1.0)) * (1.0 + 0.02 * known)).min(0.75);
    s.slow_time *= perks.hold();
    s.stun *= perks.hold();
    s
}

/// How far beside the middle of the way one can walk whose legs are so wide.
fn room(legs: f32) -> f32 {
    (WALL - legs).clamp(0.0, ASIDE)
}

/// How far to its left and to its right (which is where `across` points) a walker can go where it is: up to
/// the wall or the tower next to it, or a little way onto open ground.
fn space(c: &Creature, map: &Map, field: &Field) -> [f32; 2] {
    let close = room(c.body().legs);
    let around = c.here.neighbours();
    let find = |h: Hex| around.iter().position(|n| *n == h);
    let (Some(from), Some(to)) = (find(c.from), find(c.to)) else { return [close; 2] };
    let turn = (to + 6 - from) % 6;
    if !(2..=4).contains(&turn) {
        return [close; 2];
    }
    let free = |i: usize| match map.cell(around[(from + i) % 6]) {
        Some(Cell::Ground) if field.steps(around[(from + i) % 6]).is_some() => close.max(OPEN),
        _ => close,
    };
    // on each side one hex where it comes in, one where it goes out, and perhaps some between them
    let side = |enter: usize, leave: usize| {
        let least = (enter.min(leave)..=enter.max(leave)).map(free).fold(f32::MAX, f32::min);
        let t = c.along * 2.0 - 1.0;
        least + if t > 0.0 { (free(leave) - least) * t } else { (least - free(enter)) * t }
    };
    [side(1, turn - 1), side(5, turn + 1)]
}

/// What others see of a creature.
struct Walker {
    id: u32,
    at: Pos,
    way: Pos,
    flies: bool,
    /// Below ground, or gone.
    away: bool,
    /// It can't step aside: it is stunned, or lies there.
    firm: bool,
    body: Body,
    weight: f32,
    /// How far it can go to its left and to its right, from the middle of the way.
    room: [f32; 2],
    lane: f32,
    left: f32,
    /// The hexes it comes from, is on, and goes to next and after that.
    track: [Hex; 4],
    pace: f32,
    /// Its speed when nothing holds it back.
    speed: f32,
}

impl Walker {
    fn of(c: &Creature, map: &Map, field: &Field) -> Self {
        let (spec, body) = (c.spec(), c.body());
        Self {
            id: c.id,
            at: c.at,
            way: c.way,
            flies: spec.flies,
            away: c.under || c.inside > 0.0 || c.gone || c.health <= 0.0,
            firm: c.stun > 0.0 || c.rising > 0.0,
            body,
            weight: body.flank * body.head * if c.boss() { 4.0 } else { 1.0 },
            room: if spec.flies { [9.0; 2] } else { space(c, map, field) },
            lane: c.lane,
            left: c.left,
            track: [c.from, c.here, c.to, field.next(c.to).unwrap_or(c.to)],
            pace: c.pace,
            speed: c.speed(),
        }
    }

    /// Whether another walks behind it, on the same hexes.
    fn leads(&self, o: &Self) -> bool {
        (0..3).any(|n| o.track[n..n + 2] == self.track[..2])
    }

    /// How far another is ahead of it, and how far to the side.
    fn to(&self, o: &Self) -> (f32, f32) {
        if !self.flies && (o.leads(self) || self.leads(o)) {
            // along the way, whatever bends there are in it
            return (self.left - o.left, o.lane - self.lane);
        }
        let (d, way) = (o.at - self.at, (self.way + o.way).unit());
        (d.dot(way), d.dot(way.across()))
    }
}

/// What others make a creature do.
#[derive(Clone, Default)]
struct Wish {
    /// How far it should step aside, and whether there is anybody to mind at all.
    aside: f32,
    minds: bool,
    haste: f32,
    over: f32,
}

/// One creature behind another, `ahead` and `side` from it: what each does about it.
#[allow(clippy::too_many_arguments)]
fn meet(rear: &Walker, front: &Walker, ahead: f32, side: f32, wish: &mut [Wish], r: usize, f: usize) {
    let (wide, long) = (rear.body.flank + front.body.flank, rear.body.head + front.body.head);
    let gap = ahead - long;
    let closing = rear.pace - front.pace;
    let urgent = if gap <= 0.0 {
        1.0
    } else if closing > 0.03 {
        1.0 - gap / closing / FORESIGHT
    } else {
        0.0
    };
    if urgent <= 0.0 {
        return;
    }
    let need = wide + 0.03;
    if side.abs() < need + 0.06 {
        (wish[r].minds, wish[f].minds) = (true, true);
    }
    if side.abs() >= need {
        return;
    }
    // who is lighter does more of it
    let part = match (rear.firm, front.firm) {
        (false, true) => 1.0,
        (true, false) => 0.0,
        _ => front.weight / (rear.weight + front.weight),
    };
    // on the side where it is, unless it would never get past there and could on the other
    let mut way = if side.abs() > 0.02 {
        side
    } else if front.id % 2 != rear.id % 2 {
        // in a row every other one goes left, or each would be held where it is by those before and behind it
        (front.id % 2) as f32 - 0.5
    } else {
        front.id as f32 - rear.id as f32
    }
    .signum();
    if gap > 0.0 {
        // (`way` is where the other one is: it goes there, and this one away from it)
        let far = |of: &Walker, way: f32| if way > 0.0 { of.room[1] } else { of.room[0] };
        let most = |way: f32| far(rear, -way) + if front.firm { front.lane * way } else { far(front, way) };
        if most(way) < need && most(-way) > most(way) + 0.04 {
            way = -way;
        }
    }
    let short = (need - side * way) * urgent;
    wish[r].aside -= way * short * part;
    wish[f].aside += way * short * (1.0 - part);
    // (where they will be in a moment: it is too late to climb once one is there)
    let soon = (ahead - closing.max(0.0) * 0.2).abs();
    let inside = 1.0 - (side / wide).hypot(ahead / long);
    let onto = 1.0 - (side / wide).hypot(soon / long);
    if rear.flies {
        return;
    }
    // No room beside each other. Small ones climb over large ones, and fast ones over slow ones, but nobody
    // over a giant: there is room between its legs. Those of a kind queue.
    let small = if rear.weight < front.weight { rear.weight / front.weight } else { front.weight / rear.weight };
    let fast = rear.speed > front.speed * 1.15 || front.speed > rear.speed * 1.15;
    if small < 0.7 || fast || rear.firm != front.firm {
        let climbs = if small < 0.7 {
            rear.weight < front.weight
        } else if rear.firm != front.firm {
            front.firm
        } else {
            rear.speed > front.speed
        };
        let (who, tall) = if climbs { (r, front.body.tall) } else { (f, rear.body.tall) };
        if tall < 0.7 {
            wish[who].over = wish[who].over.max(tall * 0.9 * (onto / 0.4).clamp(0.0, 1.0));
        }
    } else if inside > 0.0 {
        wish[r].haste -= 2.0 * part * inside;
        wish[f].haste += 2.0 * (1.0 - part) * inside;
    }
}

impl Wish {
    fn follow(self, c: &mut Creature, [left, right]: [f32; 2]) {
        if c.stun > 0.0 || c.rising > 0.0 {
            c.aside = 0.0;
        } else {
            let most = c.pace * STEEP;
            let back = if self.minds || c.spec().flies { 0.0 } else { (c.home - c.lane) * 0.8 };
            let aside = (self.aside * 5.0 + back).clamp(-most, most);
            c.aside += (aside - c.aside) * 0.25;
        }
        if !c.spec().flies {
            // no further than to the wall
            c.aside = c.aside.clamp((-left - c.lane) / DT, (right - c.lane) / DT);
        }
        c.haste += (1.0 + self.haste.clamp(-1.0, 1.0) * WAIT - c.haste) * 0.2;
        c.over += (self.over - c.over) * 0.2;
    }
}

#[derive(Clone)]
struct Coming {
    time: f32,
    enemy: Enemy,
    entrance: usize,
    wave: usize,
    alpha: f32,
    breed: Breed,
    core: bool,
}

#[derive(Clone)]
pub struct Sim {
    pub setup: Setup,
    pub phase: Phase,
    pub ember: u32,
    pub integrity: u32,
    pub most_integrity: u32,
    /// How many waves have begun.
    pub wave: usize,
    /// Seconds until the next wave comes by itself, once hardly anybody is left of the last one.
    pub countdown: Option<f32>,
    pub creatures: Vec<Creature>,
    pub towers: Vec<Built>,
    pub shots: Vec<Shot>,
    pub zones: Vec<Zone>,
    pub mines: Vec<Mine>,
    pub drones: Vec<Drone>,
    pub field: Field,
    pub events: Vec<Event>,
    pub ticks: u32,
    /// The most towers that ever stood at once since the first wave was called.
    pub stood: usize,
    pub killed: u32,
    coming: Vec<Coming>,
    paid: usize,
    ids: u32,
    luck: u32,
    part_ember: f32,
    /// Seconds until each power can be used again.
    pub charge: [f32; 4],
    /// How much longer the towers are faster, and the reactor is shielded.
    pub surge: f32,
    pub aegis: f32,
    /// Lances on their way down.
    lances: Vec<(f32, Pos)>,
    /// Parts of steps the towers have to catch up on.
    behind: f32,
    /// On a shooting range: where its creatures are, which don't walk there.
    marks: Option<range::Marks>,
}

impl Sim {
    pub fn new(setup: Setup) -> Self {
        let field = Field::new(&setup.map, |_| false);
        for e in &setup.map.entrances {
            assert!(field.steps(*e).is_some(), "no way from {e:?}");
        }
        let most = INTEGRITY + setup.perks.integrity();
        Self {
            phase: Phase::Before,
            ember: setup.ember + setup.perks.ember_at_start(),
            integrity: most,
            most_integrity: most,
            wave: 0,
            countdown: None,
            creatures: vec![],
            towers: vec![],
            shots: vec![],
            zones: vec![],
            mines: vec![],
            drones: vec![],
            field,
            events: vec![],
            ticks: 0,
            stood: 0,
            killed: 0,
            coming: vec![],
            paid: 0,
            ids: 0,
            luck: 0x9E37_79B9,
            part_ember: 0.0,
            // at first they are half charged
            charge: POWERS.map(|p| p.spec().charge * 0.4),
            surge: 0.0,
            aegis: 0.0,
            lances: vec![],
            behind: 0.0,
            marks: None,
            setup,
        }
    }

    fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    /// From 0 to 1, and the same every time a mission is played the same.
    fn chance(&mut self) -> f32 {
        self.luck ^= self.luck << 13;
        self.luck ^= self.luck >> 17;
        self.luck ^= self.luck << 5;
        (self.luck >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn stars(&self) -> u8 {
        match self.phase {
            Phase::Won if self.lost() > 0 => 1,
            Phase::Won if self.stood > self.setup.few => 2,
            Phase::Won => 3,
            _ => 0,
        }
    }

    /// What the reactor has lost.
    pub fn lost(&self) -> u32 {
        self.most_integrity - self.integrity
    }

    /// How many waves were withstood: those that are gone, and those after which another one came.
    pub fn held(&self) -> usize {
        self.paid.max(self.wave.saturating_sub(1))
    }

    // ── what the player does ──

    pub fn tower_at(&self, hex: Hex) -> Option<&Built> {
        self.towers.iter().find(|t| t.hex == hex)
    }

    pub fn tower(&self, id: u32) -> Option<&Built> {
        self.towers.iter().find(|t| t.id == id)
    }

    /// Whether there is anyone it could fire at.
    pub fn sees(&self, t: &Built) -> bool {
        !self.targets(t).is_empty()
    }

    pub fn price(&self, kind: Tower, level: u8) -> u32 {
        self.setup.perks.price_of(kind.price(level))
    }

    /// The ways the creatures would take with a tower on a hex.
    pub fn field_with(&self, hex: Hex) -> Field {
        Field::new(&self.setup.map, |h| h == hex || self.tower_at(h).is_some())
    }

    /// Whether a tower can stand on a hex, money aside.
    pub fn room(&self, hex: Hex) -> Result<(), Refusal> {
        let cell = self.setup.map.cell(hex).ok_or(Refusal::NotHere)?;
        if !cell.buildable() {
            return Err(Refusal::NotHere);
        }
        if self.tower_at(hex).is_some() {
            return Err(Refusal::Taken);
        }
        if cell == Cell::Ground {
            let walkers = || self.creatures.iter().filter(|c| !c.spec().flies && !c.gone);
            if walkers().any(|c| c.here == hex || Hex::at(c.at) == hex || (c.to == hex && c.along > 0.6)) {
                return Err(Refusal::Creature);
            }
            let field = self.field_with(hex);
            let open = |h: Hex| field.steps(h).is_some();
            if !self.setup.map.entrances.iter().all(|e| open(*e)) || !walkers().all(|c| open(c.here)) {
                return Err(Refusal::ClosesTheWay);
            }
        }
        Ok(())
    }

    pub fn build(&mut self, kind: Tower, hex: Hex) -> Result<u32, Refusal> {
        self.room(hex)?;
        let price = self.price(kind, 1);
        if self.ember < price {
            return Err(Refusal::TooDear);
        }
        self.ember -= price;
        let id = self.id();
        let at = hex.centre();
        let way =
            self.field.way(self.setup.map.entrances[0]).iter().map(|h| h.centre() - at).min_by(|a, b| a.length().total_cmp(&b.length()));
        self.towers.push(Built {
            id,
            kind,
            hex,
            at,
            level: 1,
            form: 0,
            aim: Aim::First,
            spent: price,
            fresh: true,
            stats: kind.stats(1, 0),
            way: way.unwrap_or(Pos::new(0.0, -1.0)).unit(),
            on: vec![],
            wall: None,
            second_wall: None,
            heat: 0.0,
            out: 0.0,
            wait: 0.0,
            clock: 0.0,
            dealt: 0.0,
            kills: 0,
        });
        self.changed();
        Ok(id)
    }

    /// `which` of the paths to take, or of the endings of its path, and counts only on those two steps.
    pub fn better(&mut self, id: u32, which: u8) -> Result<(), Refusal> {
        let i = self.towers.iter().position(|t| t.id == id).ok_or(Refusal::NotHere)?;
        let (kind, level) = (self.towers[i].kind, self.towers[i].level);
        if level >= kind.last() {
            return Err(Refusal::AtTheTop);
        }
        let price = self.price(kind, level + 1);
        if self.ember < price {
            return Err(Refusal::TooDear);
        }
        self.ember -= price;
        let t = &mut self.towers[i];
        t.level += 1;
        t.spent += price;
        if t.level == TOP {
            t.form = which.min(self.setup.perks.forms(kind) - 1);
        } else if t.level == LAST {
            let ends = kind.spec().ends[path(t.form) as usize].len() as u8;
            t.form = ending(path(t.form), which.min(ends - 1));
        }
        self.changed();
        Ok(())
    }

    pub fn worth(&self, id: u32) -> u32 {
        self.tower(id).map_or(0, |t| if t.fresh { t.spent } else { (t.spent as f32 * REFUND) as u32 })
    }

    pub fn sell(&mut self, id: u32) {
        let worth = self.worth(id);
        if let Some(i) = self.towers.iter().position(|t| t.id == id) {
            self.towers.remove(i);
            self.ember += worth;
            self.mines.retain(|m| m.tower != id);
            self.changed();
        }
    }

    pub fn aim(&mut self, id: u32, aim: Aim) {
        if let Some(t) = self.towers.iter_mut().find(|t| t.id == id) {
            t.aim = aim;
        }
    }

    pub fn can_call(&self) -> bool {
        self.wave < self.setup.waves.len() && (self.phase == Phase::Before || (self.phase == Phase::Fighting && self.coming.is_empty()))
    }

    pub fn call_wave(&mut self) {
        if !self.can_call() {
            return;
        }
        self.phase = Phase::Fighting;
        self.start_wave();
    }

    // ── powers ──

    pub fn power_ready(&self, power: Power) -> bool {
        self.phase == Phase::Fighting && self.setup.perks.power(power) > 0 && self.charge[power as usize] <= 0.0
    }

    /// True if it could be used. `at` counts only for those that are aimed.
    pub fn power(&mut self, power: Power, at: Pos) -> bool {
        if !self.power_ready(power) {
            return false;
        }
        let rank = self.setup.perks.power(power);
        let (radius, time) = (power.radius(rank), power.time(rank));
        self.charge[power as usize] = power.spec().charge;
        match power {
            Power::Lance => self.lances.push((time, at)),
            Power::Stasis => {
                for c in self.creatures.iter_mut().filter(|c| c.there() && c.within(at, radius)) {
                    // it comes from outside: having been stunned before is no help
                    c.stun_rest = 0.0;
                    c.hold(time);
                    c.slow_down(0.6, time + 2.0);
                }
            }
            Power::Surge => self.surge = time,
            Power::Aegis => self.aegis = time,
        }
        self.events.push(Event::Power { power, at, radius });
        true
    }

    fn powers_step(&mut self) {
        if self.phase == Phase::Fighting {
            for c in &mut self.charge {
                *c = (*c - DT).max(0.0);
            }
        }
        self.surge = (self.surge - DT).max(0.0);
        self.aegis = (self.aegis - DT).max(0.0);
        let mut now = vec![];
        self.lances.retain_mut(|(left, at)| {
            *left -= DT;
            if *left <= 0.0 {
                now.push(*at);
            }
            *left > 0.0
        });
        for at in now {
            let rank = self.setup.perks.power(Power::Lance);
            let radius = Power::Lance.radius(rank);
            // it keeps up with the creatures, or it would be nothing in the end
            let wave = self.wave.saturating_sub(1);
            let harm = Power::Lance.strength(rank) * self.more(Enemy::Crawler, wave);
            for c in self.creatures.iter_mut().filter(|c| c.there() && c.within(at, radius)) {
                let far = (c.at.distance(at) / radius).clamp(0.0, 1.0);
                c.hurt(harm * (1.0 - 0.4 * far), Harm::Blast, 1000.0, None);
            }
            self.events.push(Event::Struck { at, radius });
        }
    }

    /// How many times its plain health a creature of a wave has.
    fn more(&self, kind: Enemy, wave: usize) -> f32 {
        let (last, rise) = self.setup.rise;
        self.setup.strength * self.setup.of(wave) * growth_of(kind, wave) * rise.powi(wave.saturating_sub(last) as i32)
    }

    /// The health and the armour of one that comes with this wave, alphas aside.
    pub fn strong(&self, kind: Enemy, wave: usize) -> (f32, f32) {
        let (spec, more) = (kind.spec(), self.more(kind, wave));
        (spec.health * more, spec.armour * more.powf(0.4))
    }

    fn start_wave(&mut self) {
        let wave = self.wave;
        let groups = &self.setup.waves[wave].0;
        // whoever has a core walks in the middle of the largest group of its kind
        let largest = |kind: Enemy| {
            let own = groups.iter().enumerate().filter(|(_, g)| g.enemy == kind && g.alpha == 1.0);
            own.max_by_key(|(_, g)| g.count).map(|(i, g)| (i, g.count / 2))
        };
        let cores: Vec<_> = self.setup.carriers.iter().filter(|c| c.0 == wave).filter_map(|c| largest(c.1)).collect();
        for (i, g) in groups.iter().enumerate() {
            for n in 0..g.count {
                self.coming.push(Coming {
                    time: g.start + g.gap * n as f32,
                    enemy: g.enemy,
                    entrance: g.entrance,
                    wave,
                    alpha: g.alpha,
                    breed: g.breed,
                    core: cores.contains(&(i, n)),
                });
            }
        }
        self.wave += 1;
        self.countdown = None;
        for t in &mut self.towers {
            t.fresh = false;
        }
        self.events.push(Event::WaveStarted(wave));
        for t in self.towers.iter().filter(|t| t.kind == Tower::Relay && t.level >= TOP && path(t.form) == 2) {
            self.ember += CONDENSED;
            self.events.push(Event::Gathered { tower: t.id, ember: CONDENSED });
        }
    }

    /// After a tower came, went or changed: the ways, and who boosts whom.
    fn changed(&mut self) {
        self.field = Field::new(&self.setup.map, |h| self.towers.iter().any(|t| t.hex == h));
        for c in self.creatures.iter_mut().filter(|c| !c.spec().flies) {
            if (self.towers.iter().any(|t| t.hex == c.to) || c.along < 0.4)
                && let Some(n) = self.field.next(c.here)
            {
                c.to = n;
            }
        }
        let relays = relays(self.towers.iter().map(|t| (t.kind, t.level, t.form, t.hex)), &self.setup.perks);
        for t in &mut self.towers {
            t.stats = boosted(t.kind, t.level, t.form, t.hex, &relays, &self.setup.perks);
            (t.wall, t.second_wall) = (None, None);
            if t.kind == Tower::Flamer && t.stats.count == 2 {
                let ways = self.setup.map.entrances.iter().map(|e| self.field.way(*e));
                // where they come by nearest, but not in their own doorway
                let mut spots: Vec<(Pos, Pos)> = ways
                    .flat_map(|w| w.windows(3).map(|w| (w[1].centre(), (w[2].centre() - w[0].centre()).unit())).collect::<Vec<_>>())
                    .filter(|(at, _)| at.distance(t.at) <= t.stats.range)
                    .collect();
                spots.sort_by(|a, b| a.0.distance(t.at).total_cmp(&b.0.distance(t.at)));
                t.wall = spots.first().copied();
                if t.stats.ending == Some(Ending::TwinWalls) {
                    // the second beside the first, with a gap between them
                    let first = t.wall.map_or(t.at, |w| w.0);
                    t.second_wall =
                        spots.iter().find(|s| s.0.distance(first) > 1.5).or(spots.iter().find(|s| s.0.distance(first) > 0.9)).copied();
                }
            }
        }
        // a pad has as many drones as its level says
        let pads: Vec<(u32, Pos, u32)> =
            self.towers.iter().filter(|t| t.kind == Tower::Dronepad).map(|t| (t.id, t.at, t.stats.count)).collect();
        self.drones.retain(|d| pads.iter().any(|(id, _, n)| *id == d.tower && d.slot < *n));
        for (tower, at, n) in pads {
            for slot in 0..n {
                if !self.drones.iter().any(|d| d.tower == tower && d.slot == slot) {
                    let id = self.id();
                    self.drones.push(Drone { id, tower, at, way: Pos::new(0.0, 1.0), target: None, shot: false, wait: 0.0, slot });
                }
            }
        }
    }

    // ── a step ──

    pub fn step(&mut self) {
        if matches!(self.phase, Phase::Won | Phase::Lost) {
            return;
        }
        self.ticks += 1;
        if self.phase == Phase::Fighting {
            self.stood = self.stood.max(self.towers.len());
            self.waves();
        }
        self.powers_step();
        self.creatures_step();
        self.wildfire();
        self.towers_step();
        self.shots_step();
        self.zones_step();
        self.mines_step();
        self.drones_step();
        self.dead();
        if self.phase == Phase::Fighting && self.coming.is_empty() && self.creatures.is_empty() {
            while self.paid < self.wave {
                let bonus = 12 + 3 * self.paid as u32;
                self.ember += bonus;
                self.paid += 1;
                self.events.push(Event::WaveCleared { bonus });
            }
            if self.wave == self.setup.waves.len() {
                self.phase = Phase::Won;
                self.events.push(Event::Won);
            } else if self.countdown.is_none_or(|c| c > 4.0) {
                self.countdown = Some(self.countdown.map_or(PAUSE, |c| c.min(PAUSE)).min(8.0));
            }
        }
    }

    fn waves(&mut self) {
        for c in &mut self.coming {
            c.time -= DT;
        }
        let mut now = vec![];
        self.coming.retain(|c| {
            if c.time <= 0.0 {
                now.push((c.enemy, c.entrance, c.wave, (c.alpha, c.breed), c.core));
            }
            c.time > 0.0
        });
        for (enemy, entrance, wave, alpha, core) in now {
            self.spawn(enemy, entrance, wave, alpha, core);
        }
        // whoever has a hard time with one wave doesn't get the next one on top of it
        let quiet = || self.creatures.len() <= LEFT_OVER && !self.creatures.iter().any(Creature::boss);
        if self.coming.is_empty() && self.wave < self.setup.waves.len() && (self.countdown.is_some() || quiet()) {
            let left = self.countdown.unwrap_or(PAUSE) - DT;
            self.countdown = Some(left);
            if left <= 0.0 {
                self.start_wave();
            }
        }
    }

    fn new_creature(&mut self, kind: Enemy, more: f32) -> Creature {
        let id = self.id();
        let spec = kind.spec();
        // flyers have the whole sky, and those on the ground what is left between the walls
        let home = (self.chance() - 0.5) * 2.0 * if spec.flies { 0.23 } else { room(kind.body().legs) };
        let health = spec.health * more;
        let nowhere = Hex::new(0, 0);
        Creature {
            id,
            kind,
            health,
            most: health,
            more,
            armour: spec.armour * more.powf(0.4),
            at: Pos::default(),
            way: Pos::new(0.0, 1.0),
            from: nowhere,
            here: nowhere,
            to: nowhere,
            along: 0.0,
            lane: home,
            home,
            aside: 0.0,
            haste: 1.0,
            over: 0.0,
            left: 99.0,
            whole: 0.0,
            wave: self.wave.saturating_sub(1),
            alpha: 1.0,
            breed: Breed::Leader,
            core: false,
            pace: spec.speed,
            slow: 0.0,
            slow_time: 0.0,
            stun: 0.0,
            stun_rest: 0.0,
            burn: 0.0,
            burn_time: 0.0,
            burner: None,
            wild: false,
            keg: None,
            poison: 0.0,
            poison_time: 0.0,
            poisoner: None,
            plague: false,
            brittle: 0.0,
            brittle_time: 0.0,
            corroded: 0.0,
            under: false,
            inside: 0.0,
            shield: 0.0,
            rising: 0.0,
            risen: false,
            closed: false,
            broken: 0,
            clock: 0.0,
            gone: false,
            rich: false,
            last: Harm::Shot,
            by: None,
        }
    }

    fn spawn(&mut self, kind: Enemy, entrance: usize, wave: usize, (alpha, breed): (f32, Breed), core: bool) {
        let more = self.more(kind, wave);
        let mut c = self.new_creature(kind, more);
        let hex = self.setup.map.entrances[entrance % self.setup.map.entrances.len()];
        c.wave = wave;
        (c.alpha, c.breed) = (alpha, breed);
        if c.boss() {
            c.most *= alpha * self.setup.bosses * if alpha > 1.0 { breed.health() } else { 1.0 };
            c.health = c.most;
        }
        if core {
            c.carry();
        }
        if c.shiny() {
            self.events.push(Event::Shines(kind));
        }
        if alpha > 1.0 && breed == Breed::Plated {
            c.armour += PLATES * more.powf(0.4);
        }
        if alpha > 1.0 && !kind.spec().flies {
            c.home = c.home.clamp(-room(c.body().legs), room(c.body().legs));
            c.lane = c.home;
        }
        c.here = hex;
        c.to = self.field.next(hex).unwrap_or(hex);
        // it comes in over the edge where its tunnel ends
        c.from = self.setup.map.tunnels[entrance % self.setup.map.tunnels.len()];
        let (at, way) = bend(c.from, c.here, c.to, 0.0);
        (c.at, c.way) = (at + way.across() * c.lane, way);
        c.inside = TUNNEL;
        if c.boss() {
            self.events.push(Event::Boss(kind, (alpha > 1.0).then_some(breed)));
        }
        self.creatures.push(c);
    }

    /// Whoever burns with it sets those beside them on fire.
    fn wildfire(&mut self) {
        if !self.ticks.is_multiple_of(JUMPS as _) {
            return;
        }
        let burning = self.creatures.iter().filter(|c| c.wild && c.there() && c.burn_time > 0.5);
        let burning: Vec<_> = burning.map(|c| (c.at, c.burn, c.burn_time, c.burner)).collect();
        for c in self.creatures.iter_mut().filter(|c| c.there() && c.burn_time <= 0.0) {
            if let Some((_, burn, time, by)) = burning.iter().find(|b| b.0.distance(c.at) < JUMP) {
                // (a little shorter each time, or it would never go out)
                (c.burn, c.burn_time, c.burner, c.wild) = (*burn, time * 0.9, *by, true);
            }
        }
    }

    /// How everybody gets on with those round it: who steps aside, who waits a little, and who climbs over
    /// whom. Nobody is ever stopped by another, so nothing can jam; and whoever waits for another makes that
    /// one hurry as much, so that on the whole they arrive when they would have.
    fn steer(&mut self) {
        let all: Vec<Walker> = self.creatures.iter().map(|c| Walker::of(c, &self.setup.map, &self.field)).collect();
        let mut wish = vec![Wish::default(); all.len()];
        for (i, a) in all.iter().enumerate() {
            for (j, b) in all.iter().enumerate().skip(i + 1) {
                if a.flies != b.flies || a.away || b.away {
                    continue;
                }
                // too far apart to meet soon, which is most of them
                let (far, reach) = (b.at - a.at, a.body.head + b.body.head + (a.pace - b.pace).abs() * FORESIGHT + 0.5);
                if far.dot(far) > reach * reach {
                    continue;
                }
                let (ahead, side) = a.to(b);
                // (from here on the one behind, and the one before it)
                let (rear, front, side) = if ahead >= 0.0 { (i, j, side) } else { (j, i, -side) };
                meet(&all[rear], &all[front], ahead.abs(), side, &mut wish, rear, front);
            }
        }
        for ((c, wish), a) in self.creatures.iter_mut().zip(wish).zip(&all) {
            wish.follow(c, a.room);
        }
    }

    fn creatures_step(&mut self) {
        if self.marks.is_none() {
            self.steer();
        }
        let map = &self.setup.map;
        let mut healers = vec![];
        let mut stamps = vec![];
        let mut drops = vec![];
        let mut healed = vec![];
        let mut shields = vec![];
        let mut drinks = vec![];
        let mut pieces = vec![];
        let mut calls = vec![];
        for c in &mut self.creatures {
            let spec = c.spec();
            for t in [
                &mut c.slow_time,
                &mut c.stun,
                &mut c.stun_rest,
                &mut c.burn_time,
                &mut c.poison_time,
                &mut c.brittle_time,
                &mut c.corroded,
            ] {
                *t = (*t - DT).max(0.0);
            }
            if c.slow_time <= 0.0 {
                c.slow = 0.0;
            }
            if c.burn_time <= 0.0 {
                (c.wild, c.keg) = (false, None);
            } else {
                c.hurt(c.burn * DT, Harm::Fire, 0.0, c.burner);
            }
            if c.poison_time > 0.0 {
                c.hurt(c.poison * DT, Harm::Toxin, 0.0, c.poisoner);
            }
            if c.rising > 0.0 {
                c.rising -= DT;
                c.pace = 0.0;
                continue;
            }
            if c.inside > 0.0 {
                c.pace = c.speed();
                c.inside = (c.inside - c.pace * DT).max(0.0);
                continue;
            }
            if self.marks.is_some() {
                continue;
            }
            c.clock += DT;
            match c.kind {
                Enemy::Mender if c.clock >= 1.0 && c.stun <= 0.0 => {
                    c.clock = 0.0;
                    healers.push((c.id, c.at));
                }
                Enemy::Burrower => {
                    c.under = c.clock % 9.0 > 6.0;
                }
                // (the slower she flies, the longer in between, or there would be more of them in the end)
                Enemy::Queen if c.clock >= 4.3 => {
                    c.clock = 0.0;
                    drops.push((c.at, c.more));
                }
                Enemy::Titan if c.clock >= 7.0 => {
                    c.clock = 0.0;
                    stamps.push(c.at);
                }
                Enemy::Warden if c.clock >= 4.0 && c.stun <= 0.0 => {
                    c.clock = 0.0;
                    shields.push((c.id, c.at));
                }
                Enemy::Siphon if c.clock >= 4.5 && c.stun <= 0.0 => drinks.push((c.id, c.at)),
                Enemy::Hulk if c.health > 0.0 && c.health < c.most * (0.75 - 0.25 * f32::from(c.broken)) => {
                    c.broken += 1;
                    pieces.push((c.clone(), 8));
                }
                Enemy::Hollow => {
                    let closed = c.clock % 13.0 > 9.0;
                    if closed != c.closed {
                        c.closed = closed;
                        self.events.push(Event::Closed { at: c.at, closed });
                        if closed {
                            calls.push(c.clone());
                        }
                    }
                }
                _ => {}
            }
            if c.alpha > 1.0 && c.health > 0.0 {
                match c.breed {
                    Breed::Mending if c.burn_time <= 0.0 && c.poison_time <= 0.0 => {
                        c.health = (c.health + c.most * MENDS * DT).min(c.most);
                    }
                    Breed::Brooding if c.health < c.most * (0.75 - 0.25 * f32::from(c.broken)) => {
                        c.broken += 1;
                        pieces.push((c.clone(), YOUNG));
                    }
                    _ => {}
                }
            }
            let slow = if c.slow_time > 0.0 { c.slow } else { 0.0 };
            c.pace = if c.stun > 0.0 { 0.0 } else { c.speed() * (1.0 - slow) * c.haste * if c.under { 1.5 } else { 1.0 } };
            let step = c.pace * DT;
            if spec.flies {
                let to = map.goal(c.at) - c.at;
                c.left = to.length();
                c.whole = c.whole.max(c.left);
                if c.left < 0.45 {
                    c.gone = true;
                    continue;
                }
                let way = to.unit();
                c.at = c.at + way * step + way.across() * (c.aside * DT);
                c.way = (way * c.pace + way.across() * c.aside).unit();
            } else {
                c.along += step;
                while c.along >= 1.0 {
                    c.along -= 1.0;
                    c.from = c.here;
                    c.here = c.to;
                    match self.field.next(c.here) {
                        Some(n) => c.to = n,
                        None => {
                            c.gone = true;
                            break;
                        }
                    }
                }
                let (at, way) = bend(c.from, c.here, c.to, c.along);
                c.lane += c.aside * DT;
                c.at = at + way.across() * c.lane;
                if c.pace > 0.0 {
                    c.way = (way * c.pace + way.across() * c.aside).unit();
                }
                c.left = f32::from(self.field.steps(c.here).unwrap_or(0)) - c.along;
                c.whole = c.whole.max(c.left);
                if self.setup.map.core.contains(&c.here) {
                    c.gone = true;
                }
            }
        }
        if let Some(marks) = self.marks {
            self.swing(marks);
        }
        for (id, at) in healers {
            for c in self.creatures.iter_mut().filter(|c| c.kind != Enemy::Mender && c.id != id && c.at.distance(at) < 1.7) {
                if c.there() && c.health < c.most {
                    let part = if c.boss() { 0.006 } else { 0.05 };
                    c.health = (c.health + c.most * part).min(c.most);
                    healed.push(c.at);
                }
            }
        }
        self.events.extend(healed.into_iter().map(|at| Event::Healed { at }));
        for (id, at) in shields {
            for c in self.creatures.iter_mut().filter(|c| c.kind != Enemy::Warden && c.id != id && c.at.distance(at) < 1.8) {
                if c.there() {
                    c.shield = c.shield.max(c.most * if c.boss() { 0.02 } else { 0.30 });
                }
            }
            self.events.push(Event::Shielded { at, radius: 1.8 });
        }
        for (id, at) in drinks {
            let near = self.towers.iter_mut().filter(|t| t.out <= 0.0 && t.at.distance(at) < 1.7);
            if let Some(t) = near.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))) {
                t.out = 2.2;
                t.on.clear();
                t.heat = 0.0;
                self.events.push(Event::Drained { tower: t.id, from: at });
                if let Some(c) = self.creatures.iter_mut().find(|c| c.id == id) {
                    c.clock = 0.0;
                }
            }
        }
        for (c, count) in pieces {
            self.events.push(Event::Shed { at: c.at });
            let young = if c.alpha > 1.0 && !c.kind.hollow() { Enemy::Swarmling } else { Enemy::Shard };
            self.burst(&c, young, count);
        }
        for c in calls {
            self.burst(&c, Enemy::Husk, 4);
        }
        for (at, more) in drops {
            let mut c = self.new_creature(Enemy::Spore, more);
            c.at = at + Pos::new(c.lane * 2.0, 0.2);
            self.creatures.push(c);
        }
        for at in stamps {
            for t in self.towers.iter_mut().filter(|t| t.at.distance(at) < 1.8) {
                t.out = 2.5;
                t.on.clear();
                t.heat = 0.0;
            }
            self.events.push(Event::Stamp { at, radius: 1.8 });
        }
    }

    /// Whom a tower would aim at now, best first, and with `more` also who is so much beyond its range.
    /// (Only to be looked at: the towers that are seen turn to them in time.)
    pub fn sights(&self, t: &Built, more: f32) -> Vec<&Creature> {
        self.within(t, t.stats.range + more).into_iter().map(|i| &self.creatures[i]).collect()
    }

    /// The creatures a tower can reach, best first.
    fn targets(&self, t: &Built) -> Vec<usize> {
        self.within(t, t.stats.range)
    }

    fn within(&self, t: &Built, range: f32) -> Vec<usize> {
        let reach = t.kind.reach(t.level, t.form);
        let mut found: Vec<usize> = self
            .creatures
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                let air = c.spec().flies;
                let right = match reach {
                    Reach::Both => true,
                    Reach::Ground => !air,
                    Reach::Air => air,
                };
                right
                    && c.there()
                    && c.within(t.at, range)
                    && c.at.distance(t.at) >= t.stats.least
                    && c.kind.takes(t.kind.spec().harm) > 0.0
            })
            .map(|(i, _)| i)
            .collect();
        let key = |i: usize| {
            let c = &self.creatures[i];
            match t.aim {
                Aim::First => c.left,
                Aim::Last => -c.left,
                Aim::Strongest => -c.health,
                Aim::Closest => c.at.distance(t.at),
            }
        };
        let hunted = |i: usize| t.stats.ending == Some(Ending::Headhunter) && self.creatures[i].boss();
        found.sort_by(|a, b| {
            hunted(*b).cmp(&hunted(*a)).then(key(*a).total_cmp(&key(*b))).then(self.creatures[*a].id.cmp(&self.creatures[*b].id))
        });
        found
    }

    /// Where a creature will be in a while.
    pub fn ahead(&self, c: &Creature, time: f32) -> Pos {
        self.further(c, c.pace * time)
    }

    /// Where it will be so many hexes on.
    fn further(&self, c: &Creature, way: f32) -> Pos {
        if self.marks.is_some() {
            return c.at;
        }
        if c.spec().flies {
            return c.at + c.way * way;
        }
        let (mut from, mut here, mut to, mut along) = (c.from, c.here, c.to, c.along + way);
        while along >= 1.0 {
            along -= 1.0;
            from = here;
            here = to;
            match self.field.next(here) {
                Some(n) => to = n,
                None => return here.centre(),
            }
        }
        let (at, way) = bend(from, here, to, along);
        at + way.across() * c.lane
    }

    fn hit(&mut self, i: usize, amount: f32, harm: Harm, pierce: f32, by: &mut Built) {
        let c = &mut self.creatures[i];
        let alive = c.health > 0.0;
        let amount = if by.stats.brute > 0.0 && c.brute() { amount * by.stats.brute } else { amount };
        by.dealt += c.hurt(amount, harm, pierce, Some(Weapon::of(by)));
        if alive && c.health <= 0.0 {
            by.kills += 1;
            c.rich = by.kind == Tower::Laser && by.level >= TOP && path(by.form) == 2;
        }
    }

    fn blast(&mut self, at: Pos, high: bool, stats: &Stats, harm: Harm, reach: Reach, by: Weapon) -> (f32, u32) {
        let mut dealt = 0.0;
        let mut kills = 0;
        for c in &mut self.creatures {
            let air = c.spec().flies;
            if (air && reach == Reach::Ground) || (!air && reach == Reach::Air) || !c.there() || !c.within(at, stats.radius) {
                continue;
            }
            // full harm in the middle half, less further out
            let far = (c.at.distance(at) / stats.radius.max(0.1)).clamp(0.0, 1.0);
            let part = 1.0 - 0.5 * ((far - 0.5) * 2.0).max(0.0);
            let more = if stats.brute > 0.0 && c.brute() { stats.brute } else { 1.0 };
            dealt += c.hurt(stats.damage * part * more, harm, stats.pierce, Some(by));
            kills += u32::from(c.health <= 0.0);
            if stats.stun > 0.0 {
                c.hold(stats.stun);
            }
            if stats.slow > 0.0 {
                c.slow_down(stats.slow, stats.slow_time);
            }
            if stats.lasting > 0.0 {
                c.ignite(stats, by);
            }
        }
        if let Some(t) = self.towers.iter_mut().find(|t| t.id == by.id) {
            t.dealt += dealt;
            t.kills += kills;
        }
        self.events.push(Event::Burst { at, high, radius: stats.radius, harm, by: stats.ending });
        (dealt, kills)
    }

    fn towers_step(&mut self) {
        self.behind += 1.0;
        if self.surge > 0.0 {
            self.behind += Power::Surge.strength(self.setup.perks.power(Power::Surge));
        }
        while self.behind >= 1.0 {
            self.behind -= 1.0;
            self.towers_once();
        }
    }

    fn towers_once(&mut self) {
        let mut towers = std::mem::take(&mut self.towers);
        for t in &mut towers {
            if t.out > 0.0 {
                t.out -= DT;
                continue;
            }
            t.wait = (t.wait - DT).max(0.0);
            self.tower_step(t);
        }
        self.towers = towers;
    }

    fn tower_step(&mut self, t: &mut Built) {
        let s = t.stats;
        let top = (t.level >= TOP).then_some(path(t.form));
        let always = matches!(t.kind, Tower::Laser | Tower::Flamer);
        if t.wait > 0.0 && !always {
            return;
        }
        match t.kind {
            Tower::Relay | Tower::Dronepad => {}
            Tower::Minelayer => {
                let laid = self.mines.iter().filter(|m| m.tower == t.id).count();
                if self.phase == Phase::Fighting
                    && laid < s.count as usize
                    && let Some(at) = self.place_for_mine(t)
                {
                    {
                        let id = self.id();
                        self.mines.push(Mine { id, from: t.at, at, arming: 0.6, tower: t.id });
                        t.way = (at - t.at).unit();
                        t.wait = 1.0 / s.rate;
                        self.events.push(Event::Fired { tower: t.id, at });
                    }
                }
            }
            Tower::Cryo => {
                t.wait = 1.0 / s.rate;
                t.clock += t.wait;
                let freeze = s.stun > 0.0 && t.clock >= 4.5;
                let mut any = false;
                if s.damage > 0.0 {
                    for i in 0..self.creatures.len() {
                        if self.creatures[i].there() && self.creatures[i].within(t.at, s.range) {
                            self.hit(i, s.damage * t.wait, Harm::Energy, 0.0, t);
                        }
                    }
                }
                for c in self.creatures.iter_mut().filter(|c| c.there() && c.within(t.at, s.range)) {
                    any = true;
                    c.slow_down(s.slow, s.slow_time);
                    if s.brittle > 0.0 {
                        c.brittle = s.brittle.max(if c.brittle_time > 0.0 { c.brittle } else { 0.0 });
                        c.brittle_time = c.brittle_time.max(0.4);
                    }
                    if freeze {
                        c.hold(s.stun);
                    }
                }
                t.on = if any { vec![0] } else { vec![] };
                if freeze && any {
                    t.clock = 0.0;
                    self.events.push(Event::Frozen { at: t.at, radius: s.range });
                }
            }
            Tower::Laser => {
                let found = self.targets(t);
                // it stays on its target while it can: that is what makes it hot
                let mut on: Vec<usize> =
                    t.on.iter().filter_map(|id| found.iter().copied().find(|i| self.creatures[*i].id == *id)).collect();
                let kept = !on.is_empty();
                for i in found {
                    if on.len() >= s.count as usize {
                        break;
                    }
                    if !on.contains(&i) {
                        on.push(i);
                    }
                }
                let (time, most) = if top == Some(1) { (4.5, 7.0) } else { (3.0, 4.0) };
                t.heat = if on.is_empty() {
                    (t.heat - DT).max(0.0)
                } else if kept {
                    (t.heat + DT / time).min(1.0)
                } else {
                    t.heat * 0.35
                };
                for i in &on {
                    let more = 1.0 + (most - 1.0) * t.heat;
                    self.hit(*i, s.damage * more * DT, Harm::Energy, 0.0, t);
                }
                if let Some(i) = on.first() {
                    t.way = (self.creatures[*i].at - t.at).unit();
                }
                t.on = on.iter().map(|i| self.creatures[*i].id).collect();
            }
            Tower::Flamer if s.count == 2 => {
                t.on.clear();
                let Some((at, _)) = t.wall else { return };
                t.way = (at - t.at).unit();
                let second = t.second_wall.map(|w| w.0);
                for i in 0..self.creatures.len() {
                    let c = &self.creatures[i];
                    let inside = c.within(at, s.radius) || second.is_some_and(|at| c.within(at, s.radius));
                    if c.spec().flies || !c.there() || !inside {
                        continue;
                    }
                    t.on.push(c.id);
                    self.hit(i, s.damage * DT, Harm::Fire, 0.0, t);
                    self.creatures[i].ignite(&s, Weapon::of(t));
                }
            }
            Tower::Flamer => {
                let found = self.targets(t);
                t.on.clear();
                let Some(first) = found.first() else { return };
                let way = (self.creatures[*first].at - t.at).unit();
                t.way = way;
                t.on.push(self.creatures[*first].id);
                let narrow = 1.0 - s.radius * 0.42;
                let hotter = match s.ending {
                    Some(Ending::Furnace) => (1.0 + 0.12 * (found.len() as f32 - 1.0)).min(2.8),
                    _ => 1.0,
                };
                for i in found.clone() {
                    let c = &self.creatures[i];
                    let to = c.at - t.at;
                    if s.count == 3 || to.unit().dot(way) >= narrow || to.length() < 0.7 {
                        self.hit(i, s.damage * hotter * DT, Harm::Fire, 0.0, t);
                        self.creatures[i].ignite(&s, Weapon::of(t));
                    }
                }
            }
            _ => {
                let found = self.targets(t);
                let Some(&first) = found.first() else {
                    t.heat = (t.heat - DT / 2.5).max(0.0);
                    return;
                };
                let at = self.creatures[first].at;
                t.way = (at - t.at).unit();
                t.wait = 1.0 / s.rate;
                if s.ending == Some(Ending::BulletStorm) {
                    t.wait /= 1.0 + STORM * t.heat;
                    t.heat = (t.heat + t.wait / 5.0).min(1.0);
                }
                match t.kind {
                    Tower::Pulse => {
                        for i in found.iter().take(s.count as usize).copied() {
                            let at = self.creatures[i].at;
                            self.hit(i, s.damage, Harm::Shot, s.pierce, t);
                            if s.lasting > 0.0 {
                                self.creatures[i].ignite(&s, Weapon::of(t));
                            }
                            self.events.push(Event::Fired { tower: t.id, at });
                            if s.ending == Some(Ending::Ricochet) {
                                self.ricochet(i, t);
                            }
                        }
                    }
                    Tower::Railgun => {
                        let to = t.at + t.way * s.range;
                        for i in 0..self.creatures.len() {
                            let c = &self.creatures[i];
                            let d = c.at - t.at;
                            let on = d.dot(t.way);
                            if on > 0.0 && on <= s.range + 0.3 && d.dot(t.way.across()).abs() <= s.radius + c.spec().size * 0.5 {
                                self.hit(i, s.damage, Harm::Shot, s.pierce, t);
                                if s.brittle > 0.0 {
                                    let c = &mut self.creatures[i];
                                    c.brittle = if c.brittle_time > 0.0 { c.brittle.max(s.brittle) } else { s.brittle };
                                    c.brittle_time = c.brittle_time.max(3.0);
                                }
                            }
                        }
                        self.events.push(Event::Ray { tower: t.id, to });
                    }
                    Tower::Flak => {
                        let high = self.creatures[first].spec().flies;
                        let reach = if high { Reach::Air } else { Reach::Ground };
                        let (dealt, kills) = self.blast(at, high, &s, Harm::Blast, reach, Weapon::of(t));
                        t.dealt += dealt;
                        t.kills += kills;
                        self.events.push(Event::Fired { tower: t.id, at });
                    }
                    Tower::Tesla => {
                        let mut points = vec![t.at];
                        let mut done = vec![];
                        let mut now = first;
                        let mut damage = s.damage;
                        for _ in 0..=s.count {
                            self.hit(now, damage, Harm::Energy, 0.0, t);
                            self.creatures[now].hold(s.stun);
                            if top == Some(2) {
                                self.creatures[now].corroded = 4.0;
                            }
                            done.push(now);
                            let here = self.creatures[now].at;
                            points.push(here);
                            damage *= 0.88;
                            let next = self
                                .creatures
                                .iter()
                                .enumerate()
                                .filter(|(i, c)| c.there() && !done.contains(i) && c.kind.takes(Harm::Energy) > 0.0)
                                .map(|(i, c)| (i, c.at.distance(here)))
                                .filter(|(_, d)| *d < 1.35)
                                .min_by(|a, b| a.1.total_cmp(&b.1));
                            let Some((i, _)) = next else { break };
                            now = i;
                        }
                        self.events.push(Event::Arc { tower: t.id, points });
                    }
                    Tower::Mortar => {
                        let time = SHELL;
                        let goal = self.ahead(&self.creatures[first].clone(), time);
                        if s.count > 1 {
                            for n in 0..s.count {
                                let a = n as f32 / s.count as f32 * std::f32::consts::TAU + self.chance();
                                let off = if n == 0 { 0.0 } else { 0.75 };
                                let goal = if s.ending == Some(Ending::Carpet) {
                                    let c = self.creatures[first].clone();
                                    self.further(&c, (c.pace * time + (n as f32 - 3.0) * 0.36).max(0.0))
                                } else {
                                    goal + Pos::new(a.cos(), a.sin()) * off
                                };
                                self.shoot(ShotKind::Bomblet, t, goal, time + 0.07 * n as f32, None, false);
                            }
                        } else {
                            self.shoot(ShotKind::Shell, t, goal, time, None, false);
                        }
                        self.events.push(Event::Fired { tower: t.id, at: goal });
                    }
                    Tower::Rockets => {
                        for n in 0..s.count as usize {
                            let i = if s.ending == Some(Ending::Barrage) { first } else { found[n % found.len()] };
                            let (goal, id, high) = (self.creatures[i].at, self.creatures[i].id, self.creatures[i].spec().flies);
                            self.shoot(ShotKind::Rocket, t, goal, 0.12 * n as f32, Some(id), high);
                        }
                        self.events.push(Event::Fired { tower: t.id, at });
                    }
                    Tower::Toxin => {
                        let goal = self.ahead(&self.creatures[first].clone(), GLOB);
                        self.shoot(ShotKind::Glob, t, goal, 0.55, None, false);
                        self.events.push(Event::Fired { tower: t.id, at: goal });
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    fn shoot(&mut self, kind: ShotKind, t: &Built, goal: Pos, time: f32, target: Option<u32>, high: bool) {
        let id = self.id();
        let form = (t.level >= TOP).then_some(path(t.form));
        // every third of them
        let sleeps = t.stats.ending == Some(Ending::Sleepers) && id.is_multiple_of(3);
        self.shots.push(Shot {
            id,
            kind,
            from: t.at,
            at: t.at,
            goal,
            flown: 0.0,
            time,
            target,
            high,
            tower: t.id,
            by: Weapon::of(t),
            stats: t.stats,
            form,
            sleeps,
        });
    }

    /// A shot that hit one goes on to two more, a little weaker each time.
    fn ricochet(&mut self, first: usize, t: &mut Built) {
        let mut done = vec![first];
        let mut damage = t.stats.damage;
        for _ in 0..2 {
            let here = self.creatures[done[done.len() - 1]].at;
            let next = self.creatures.iter().enumerate().filter(|(i, c)| c.there() && !done.contains(i));
            let next = next.map(|(i, c)| (i, c.at.distance(here))).filter(|(_, d)| *d < 1.6).min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((i, _)) = next else { break };
            damage *= 0.7;
            let at = self.creatures[i].at;
            self.hit(i, damage, Harm::Shot, t.stats.pierce, t);
            self.events.push(Event::Bounced { from: here, at });
            done.push(i);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn zone(&mut self, harm: Harm, at: Pos, radius: f32, time: f32, s: &Stats, by: Weapon, form: Option<u8>) {
        let id = self.id();
        let (damage, lasting) = if harm == Harm::Fire { (s.lasting, s.lasting * 0.5) } else { (s.damage, s.lasting) };
        self.zones.push(Zone {
            id,
            harm,
            at,
            radius,
            left: time,
            whole: time,
            damage,
            lasting,
            lasting_time: s.lasting_time,
            corrode: form == Some(0),
            plague: form == Some(1),
            brittle: s.brittle,
            slow: s.slow,
            slow_time: s.slow_time,
            by,
        });
    }

    fn place_for_mine(&mut self, t: &Built) -> Option<Pos> {
        if let Some(marks) = self.marks {
            return Some(marks.before(self.chance()));
        }
        let mut spots: Vec<(usize, u16, Hex)> = vec![];
        for e in &self.setup.map.entrances {
            for hex in self.field.way(*e) {
                if hex.centre().distance(t.at) > t.stats.range || matches!(self.setup.map.cell(hex), Some(Cell::Entrance | Cell::Reactor)) {
                    continue;
                }
                let there = self.mines.iter().filter(|m| Hex::at(m.at) == hex).count();
                spots.push((there, self.field.steps(hex).unwrap_or(0), hex));
            }
        }
        spots.sort_by_key(|(n, steps, _)| (*n, *steps));
        let hex = spots.first()?.2;
        let off = Pos::new(self.chance() - 0.5, self.chance() - 0.5) * 0.5;
        Some(hex.centre() + off)
    }

    fn shots_step(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            if s.kind == ShotKind::Rocket {
                if s.time > 0.0 {
                    s.time -= DT; // still in its tube
                    return true;
                }
                match s.target.and_then(|id| self.creatures.iter().find(|c| c.id == id && c.there())) {
                    Some(c) => {
                        s.goal = c.at;
                        s.high = c.spec().flies;
                    }
                    None => {
                        // on to whoever is nearest
                        let near = self.creatures.iter().filter(|c| c.there() && c.at.distance(s.at) < 2.5);
                        s.target = near.min_by(|a, b| a.at.distance(s.at).total_cmp(&b.at.distance(s.at))).map(|c| c.id);
                    }
                }
                let to = s.goal - s.at;
                let step = 5.5 * DT;
                s.flown = (s.flown + DT * 2.0).min(1.0);
                if to.length() <= step + 0.1 {
                    self.blast(s.goal, s.high, &s.stats, Harm::Blast, Reach::Both, s.by);
                    if s.stats.ending == Some(Ending::Hellfire) && !s.high {
                        self.zone(Harm::Fire, s.goal, s.stats.radius * 0.8, 1.8, &s.stats, s.by, None);
                    }
                    return false;
                }
                s.at = s.at + to.unit() * step;
                return true;
            }
            s.flown += DT / s.time;
            s.at = s.from.lerp(s.goal, s.flown.min(1.0));
            if s.flown < 1.0 {
                return true;
            }
            if s.kind == ShotKind::Glob {
                self.zone(Harm::Toxin, s.goal, s.stats.radius, 3.6, &s.stats, s.by, s.form);
            } else if s.sleeps && self.sleeps_at(s) {
                let id = self.id();
                self.mines.push(Mine { id, from: s.goal, at: s.goal, arming: 0.3, tower: s.tower });
            } else {
                self.blast(s.goal, false, &s.stats, Harm::Blast, Reach::Ground, s.by);
                if s.kind == ShotKind::Shell && s.form == Some(2) {
                    let time = if s.stats.ending == Some(Ending::Eruption) { 6.0 } else { 3.4 };
                    self.zone(Harm::Fire, s.goal, s.stats.radius * 0.9, time, &s.stats, s.by, None);
                }
            }
            false
        });
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    /// Whether a bomb can stay where it falls: on their way, and not beyond what one tower may leave there.
    fn sleeps_at(&self, s: &Shot) -> bool {
        let here = Hex::at(s.goal);
        self.mines.iter().filter(|m| m.tower == s.tower).count() < SLEEPERS
            && self.setup.map.entrances.iter().any(|e| self.field.way(*e).contains(&here))
    }

    fn zones_step(&mut self) {
        let mut zones = std::mem::take(&mut self.zones);
        zones.retain_mut(|z| {
            z.left -= DT;
            let mut dealt = 0.0;
            let mut kills = 0;
            for c in self.creatures.iter_mut().filter(|c| c.there() && !c.spec().flies && c.within(z.at, z.radius)) {
                if z.corrode {
                    c.corroded = 1.5;
                    c.brittle = c.brittle.max(z.brittle);
                    c.brittle_time = c.brittle_time.max(1.5);
                }
                if z.slow > 0.0 {
                    c.slow_down(z.slow, z.slow_time);
                }
                dealt += c.hurt(z.damage * DT, z.harm, 0.0, Some(z.by));
                kills += u32::from(c.health <= 0.0);
                if z.harm == Harm::Fire {
                    if c.burn_time <= 0.0 || z.lasting >= c.burn {
                        c.burner = Some(z.by);
                    }
                    c.burn = if c.burn_time > 0.0 { c.burn.max(z.lasting) } else { z.lasting };
                    c.burn_time = c.burn_time.max(1.0);
                } else {
                    if c.poison_time <= 0.0 || z.lasting >= c.poison {
                        c.poisoner = Some(z.by);
                    }
                    c.poison = if c.poison_time > 0.0 { c.poison.max(z.lasting) } else { z.lasting };
                    c.poison_time = z.lasting_time;
                    c.plague |= z.plague;
                }
            }
            if let Some(t) = self.towers.iter_mut().find(|t| t.id == z.by.id) {
                t.dealt += dealt;
                t.kills += kills;
            }
            z.left > 0.0
        });
        self.zones = zones;
    }

    fn mines_step(&mut self) {
        let mut mines = std::mem::take(&mut self.mines);
        mines.retain_mut(|m| {
            if m.arming > 0.0 {
                m.arming -= DT;
                return true;
            }
            if !self.creatures.iter().any(|c| c.there() && !c.spec().flies && c.within(m.at, 0.32)) {
                return true;
            }
            if let Some((mut s, by)) = self.tower(m.tower).map(|t| (t.stats, Weapon::of(t))) {
                if s.ending == Some(Ending::Sleepers) {
                    s.damage *= 2.5;
                }
                self.blast(m.at, false, &s, Harm::Blast, Reach::Ground, by);
            }
            false
        });
        self.mines = mines;
    }

    fn drones_step(&mut self) {
        let mut drones = std::mem::take(&mut self.drones);
        for d in &mut drones {
            let Some(i) = self.towers.iter().position(|t| t.id == d.tower) else { continue };
            let mut t = self.towers[i].clone();
            d.shot = false;
            d.wait = (d.wait - DT).max(0.0);
            let home = {
                let a = d.slot as f32 * 2.4 + self.ticks as f32 * DT * 0.8;
                t.at + Pos::new(a.cos(), a.sin()) * 0.3
            };
            if t.out > 0.0 {
                d.target = None;
            }
            // it keeps its target until that is dead or away
            let still =
                d.target.and_then(|id| self.creatures.iter().position(|c| c.id == id && c.there() && c.within(t.at, t.stats.range + 0.8)));
            let target = still.or_else(|| {
                let found = if t.out > 0.0 { vec![] } else { self.targets(&t) };
                (!found.is_empty()).then(|| found[d.slot as usize % found.len()])
            });
            d.target = target.map(|j| self.creatures[j].id);
            let (goal, near) = match target {
                Some(j) => {
                    let a = d.slot as f32 * 2.1 + self.ticks as f32 * DT * 1.7;
                    (self.creatures[j].at + Pos::new(a.cos(), a.sin()) * 0.55, true)
                }
                None => (home, false),
            };
            let to = goal - d.at;
            d.at = d.at + to.unit() * to.length().min(3.4 * DT);
            if let Some(j) = target {
                d.way = (self.creatures[j].at - d.at).unit();
                if near && d.wait <= 0.0 && self.creatures[j].at.distance(d.at) < 0.95 {
                    d.wait = 1.0 / t.stats.rate;
                    d.shot = true;
                    if t.level >= TOP && path(t.form) == 2 {
                        let (at, high) = (self.creatures[j].at, self.creatures[j].spec().flies);
                        let s = t.stats;
                        // (the pad is among the towers now: what was done is counted there)
                        self.blast(at, high, &s, Harm::Blast, if high { Reach::Air } else { Reach::Ground }, Weapon::of(&t));
                        continue;
                    }
                    self.hit(j, t.stats.damage, Harm::Shot, t.stats.pierce, &mut t);
                    self.towers[i].dealt = t.dealt;
                    self.towers[i].kills = t.kills;
                }
            } else if to.length() > 0.05 {
                d.way = to.unit();
            }
        }
        self.drones = drones;
    }

    fn dead(&mut self) {
        let mut young = vec![];
        let mut kegs = vec![];
        let mut plague = vec![];
        let creatures = std::mem::take(&mut self.creatures);
        let mut left = Vec::with_capacity(creatures.len());
        for mut c in creatures {
            if c.health <= 0.0 && c.kind == Enemy::Husk && !c.risen && !matches!(c.last, Harm::Fire | Harm::Blast) {
                c.risen = true;
                c.rising = RISING;
                c.health = c.most * 0.45;
                (c.burn_time, c.poison_time, c.shield) = (0.0, 0.0, 0.0);
                self.events.push(Event::Rose { at: c.at });
                left.push(c);
            } else if c.health <= 0.0 {
                self.killed += 1;
                let exact = c.spec().ember as f32
                    * holds(c.wave)
                    * (1.0 + (c.alpha - 1.0) * 0.6)
                    * self.setup.perks.ember()
                    * if c.rich { 2.0 } else { 1.0 }
                    + self.part_ember;
                let ember = exact as u32;
                self.part_ember = exact - ember as f32;
                self.ember += ember;
                self.events.push(Event::Died {
                    id: c.id,
                    enemy: c.kind,
                    at: c.at,
                    ember,
                    harm: c.last,
                    by: c.by,
                    cold: c.slow > 0.25 || c.brittle_time > 0.0,
                    way: c.way,
                });
                if c.core {
                    self.events.push(Event::Core { id: c.id, enemy: c.kind, at: c.at });
                }
                if let Some(by) = c.keg.filter(|_| c.burn_time > 0.0) {
                    kegs.push((c.at, c.spec().flies, c.most, by));
                }
                if c.plague && c.poison_time > 0.0 {
                    plague.push((c.at, c.poison, c.poison_time, c.poisoner));
                }
                if matches!(c.kind, Enemy::Brood | Enemy::Geode) {
                    young.push(c);
                }
            } else if c.gone {
                let bite = c.spec().bite.max(if c.alpha > 1.0 { ALPHA_BITE } else { 0 });
                let bite = if self.aegis == 0.0 {
                    bite
                } else {
                    self.events.push(Event::Warded);
                    // half of a real boss still comes through
                    if !c.spec().boss {
                        continue;
                    }
                    bite / 2
                };
                self.integrity = self.integrity.saturating_sub(bite);
                self.events.push(Event::Leaked { enemy: c.kind, bite, core: c.core });
            } else {
                left.push(c);
            }
        }
        self.creatures = left;
        for (at, high, most, by) in kegs {
            let ending = Some(Ending::PowderKeg);
            let blast = Stats { damage: 55.0 + most * 0.12, radius: 1.15, ending, ..Tower::Mortar.stats(1, 0) };
            self.blast(at, high, &blast, Harm::Blast, Reach::Both, by);
        }
        for (at, poison, time, by) in plague {
            for c in self.creatures.iter_mut().filter(|c| !c.spec().flies && c.at.distance(at) < 1.2) {
                if c.poison_time <= 0.0 || poison > c.poison {
                    c.poisoner = by;
                }
                c.poison = c.poison.max(poison);
                c.poison_time = c.poison_time.max(time);
                c.plague = true;
            }
        }
        for mother in young {
            match mother.kind {
                Enemy::Geode => self.burst(&mother, Enemy::Shard, 5),
                _ => self.burst(&mother, Enemy::Swarmling, 6),
            }
        }
        if self.integrity == 0 && self.phase == Phase::Fighting {
            self.phase = Phase::Lost;
            self.events.push(Event::Lost);
        }
    }

    /// Lesser creatures come out of a larger one, along its way.
    fn burst(&mut self, mother: &Creature, kind: Enemy, count: usize) {
        let more = mother.more;
        for n in 0..count {
            let mut c = self.new_creature(kind, more);
            (c.from, c.here, c.to) = (mother.from, mother.here, mother.to);
            let apart = if count > 6 { 0.06 } else { 0.09 };
            c.along = (mother.along + (n as f32 - (count - 1) as f32 / 2.0) * apart).clamp(0.0, 0.99);
            c.at = mother.at;
            // they come out where it was, and spread from there
            c.lane = (mother.lane + c.home * 0.5).clamp(-room(c.body().legs), room(c.body().legs));
            (c.left, c.whole, c.wave) = (mother.left, mother.whole, mother.wave);
            self.creatures.push(c);
        }
    }
}
