//! A scripted player, for finding out how hard a level is.
//!
//! It buys whatever adds most to the harm the coming waves would take, for its price. It plans no
//! further than that, never calls a wave early and never sells: a decent player, not a clever one.

use crate::hex::{Hex, Pos};
use crate::kinds::{Ending, Enemy, Harm, LAST, Reach, Stats, TOP, Tower, ending, path};
use crate::map::{Cell, Field, Map, hex_of};
use crate::sim::{Phase, Setup, Sim, boosted, growth_of, relays};

pub type Plan = (Tower, u8, u8, Hex);

#[derive(Clone)]
pub struct Bot {
    pub allowed: Vec<Tower>,
    /// What it spent on each kind.
    pub spent: std::collections::HashMap<Tower, u32>,
    /// It has no more towers than this.
    pub few: usize,
    /// In which wave and with how many towers it began to save up, and for what price.
    pub saving: Option<(usize, usize, u32)>,
    /// Of so many hexes in a hundred it thinks at all: those who place badly overlook most. And which those are.
    pub sees: (u32, u32),
    /// Where it means to build on open ground so that the way gets long: see `maze`. And in which part of the waves it
    /// wants to be done with that; 0 is before it betters anything.
    pub maze: Vec<Hex>,
    pub built_by: f32,
}

enum Buy {
    Build(Tower, Hex),
    Better(u32, u8),
}

/// A group of one kind that is still to come.
struct Threat {
    enemy: Enemy,
    count: f32,
    /// How long it takes all of them to come out.
    length: f32,
    more: f32,
    weight: f32,
}

/// Points along the ways, half a hex apart.
struct Ways {
    ground: Vec<Vec<Pos>>,
    air: Vec<Vec<Pos>>,
}

const STEP: f32 = 0.5;

fn ways(sim: &Sim, field: &Field) -> Ways {
    let map = &sim.setup.map;
    let goal = map.reactor.centre();
    let mut ways = Ways { ground: vec![], air: vec![] };
    for e in &map.entrances {
        let centres: Vec<Pos> = field.way(*e).iter().map(|h| h.centre()).collect();
        ways.ground.push(centres.windows(2).flat_map(|w| [w[0], w[0].lerp(w[1], 0.5)]).collect());
        let n = (e.centre().distance(goal) / STEP) as usize;
        ways.air.push((0..n).map(|i| e.centre().lerp(goal, i as f32 / n as f32)).collect());
    }
    ways
}

/// Harm a second to one kind of enemy, counting how many of them it reaches at once.
fn harm(kind: Tower, s: &Stats, form: Option<u8>, t: &Threat, crowd: f32) -> f32 {
    let spec = t.enemy.spec();
    let armour = spec.armour * t.more.powf(0.4);
    let takes = t.enemy.takes(kind.spec().harm);
    let blast = |d: f32| (d - armour * 0.5).max(d * 0.3);
    let health = spec.health * t.more;
    // what goes beyond the health of a small creature is wasted
    let useful = |d: f32| d.min(health * 1.05);
    let near = |radius: f32| (1.0 + crowd * 1.5 * radius).min(t.count).min(9.0);
    let fire = t.enemy.takes(Harm::Fire);
    // what an ending adds that its numbers don't say
    let more = match s.ending {
        Some(Ending::BulletStorm) => 2.1,
        Some(Ending::Ricochet) => 1.0 + 0.75 * (near(1.6) - 1.0).min(1.7),
        Some(Ending::PowderKeg) => 1.0 + 0.10 * (near(1.15) - 1.0),
        Some(Ending::Carpet) => 1.5,
        Some(Ending::Sleepers) => 1.35,
        Some(Ending::Furnace) => (1.0 + 0.12 * (near(s.range * 0.7) - 1.0)).min(2.8),
        Some(Ending::Wildfire) => 1.25,
        Some(Ending::TwinWalls) => 1.8,
        Some(Ending::BunkerBuster | Ending::Headhunter) if spec.boss || spec.armour >= 9.0 => s.brute,
        _ => 1.0,
    };
    let armour = if matches!(s.ending, Some(Ending::WhiteHeat | Ending::BlueFlame)) { 0.0 } else { armour };
    let shot = |d: f32| (d - (armour - s.pierce).max(0.0)).max(d * 0.15);
    takes
        * more
        * match kind {
            Tower::Pulse => useful(shot(s.damage)) * s.rate * (s.count as f32).min(t.count) + s.lasting * 0.6 * fire,
            Tower::Mortar => {
                useful(blast(s.damage)) * s.rate * near(s.radius) * if s.count > 1 { 2.6 } else { 0.85 } + s.lasting * near(s.radius) * fire
            }
            Tower::Cryo => s.damage * near(s.range * 0.5),
            Tower::Flamer => {
                if s.count == 2 {
                    // they are in it only for a moment, but it goes on burning on them
                    (s.damage + s.lasting * s.lasting_time * 0.8) * near(s.radius) * 0.34
                } else {
                    (s.damage + s.lasting * 0.8) * near(s.range * if s.count == 3 { 0.7 } else { 0.4 })
                }
            }
            Tower::Flak => useful(blast(s.damage)) * s.rate * near(s.radius),
            Tower::Railgun => useful(shot(s.damage)) * s.rate * near(s.range * 0.28),
            Tower::Tesla => useful(s.damage) * s.rate * near(1.35).min(s.count as f32 + 1.0) * 0.85,
            Tower::Rockets => (useful(blast(s.damage)) * s.rate * s.count as f32 + s.lasting * fire) * near(s.radius),
            Tower::Minelayer => useful(blast(s.damage)) * s.rate * near(s.radius) * 0.9,
            Tower::Laser => {
                let hold = (health / s.damage).min(4.0) / 4.0;
                let most = if form == Some(1) { 6.0 } else { 3.2 };
                s.damage * (1.0 + most * hold * 0.7) * (s.count as f32).min(t.count)
            }
            Tower::Relay => 0.0,
            Tower::Toxin => (s.damage * 1.3 + s.lasting) * near(s.radius),
            Tower::Dronepad if s.radius > 0.0 => useful(blast(s.damage)) * s.rate * s.count as f32 * 0.75 * near(s.radius),
            Tower::Dronepad => useful(shot(s.damage)) * s.rate * s.count as f32 * 0.75,
        }
}

/// What towers really do, compared with what `harm` expects of them, by kind and from level 1 to
/// the final forms. Measured with `examples/fit.rs`.
#[rustfmt::skip]
const FIT: [[f32; 3]; 13] = [
    [0.85, 0.83, 0.77], // pulse
    [0.71, 0.76, 0.91], // mortar
    [1.00, 1.00, 1.00], // cryo
    [0.53, 0.53, 0.75], // flamer
    [0.56, 0.55, 0.76], // flak
    [0.57, 0.54, 0.45], // railgun
    [1.00, 1.20, 1.34], // tesla
    [0.62, 0.63, 0.77], // rockets
    [1.00, 1.01, 1.25], // minelayer
    [0.65, 0.67, 0.71], // laser
    [1.00, 1.00, 1.00], // relay
    [0.62, 0.65, 0.71], // toxin
    [1.16, 1.19, 1.19], // dronepad
];

fn fit(kind: Tower, level: u8) -> f32 {
    FIT[kind as usize][match level {
        1 => 0,
        TOP.. => 2,
        _ => 1,
    }]
}

/// The harm one tower is expected to do to one group of creatures.
pub fn expect(sim: &Sim, plan: Plan, enemy: Enemy, count: u32, length: f32, more: f32) -> f32 {
    let ways = ways(sim, &sim.field);
    let threat = Threat { enemy, count: count as f32, length, more, weight: 1.0 };
    let (part, need) =
        (value(sim, &[plan], &ways, &[threat]), count as f32 * enemy.spec().health * more * if enemy.spec().boss { 1.5 } else { 1.0 });
    -(1.0 - part).max(1e-6).ln() / 0.8 * need
}

fn value(sim: &Sim, towers: &[Plan], ways: &Ways, threats: &[Threat]) -> f32 {
    let boosts = relays(towers.iter().copied(), &sim.setup.perks);
    let ready: Vec<_> = towers
        .iter()
        .map(|(kind, level, form, hex)| {
            let mut s = boosted(*kind, *level, *form, *hex, &boosts, &sim.setup.perks);
            s.boost[0] = fit(*kind, *level);
            (*kind, s, (*level >= TOP).then_some(path(*form)), hex.centre())
        })
        .collect();
    let inside = |at: Pos, s: &Stats, p: &Pos| {
        let d = at.distance(*p);
        d <= s.range && d >= s.least
    };
    // how much slower and how much more easily hurt they are at each point
    let chilled: Vec<Vec<Vec<(f32, f32)>>> = [&ways.ground, &ways.air]
        .into_iter()
        .map(|side| {
            side.iter()
                .map(|way| {
                    way.iter()
                        .map(|p| {
                            ready
                                .iter()
                                .filter(|(k, s, _, at)| *k == Tower::Cryo && inside(*at, s, p))
                                .fold((0.0f32, 0.0f32), |(slow, more), (_, s, _, _)| {
                                    (slow.max(s.slow + s.stun * 0.12), more.max(s.brittle))
                                })
                        })
                        .collect()
                })
                .collect()
        })
        .collect();
    let cover: Vec<[Vec<(f32, f32, f32)>; 2]> = ready
        .iter()
        .map(|(kind, s, _, at)| {
            // a wall of fire is in one place, where they come by nearest
            let nearest = || ways.ground.iter().flatten().min_by(|a, b| a.distance(*at).total_cmp(&b.distance(*at)));
            let wall = (*kind == Tower::Flamer && s.count == 2).then(nearest).flatten();
            let inside = |at: Pos, s: &Stats, p: &Pos| inside(at, s, p) && wall.is_none_or(|w| w.distance(*p) <= s.radius + 0.05);
            [(&ways.ground, &chilled[0]), (&ways.air, &chilled[1])].map(|(side, cold)| {
                side.iter()
                    .zip(cold)
                    .map(|(way, cold)| {
                        let mut all = (0.0, 0.0, 0.0);
                        for (p, c) in way.iter().zip(cold) {
                            if inside(*at, s, p) {
                                all.0 += STEP;
                                all.1 += STEP * c.0;
                                all.2 += STEP * c.1;
                            }
                        }
                        all
                    })
                    .collect()
            })
        })
        .collect();
    let mut sum = 0.0;
    for t in threats {
        let spec = t.enemy.spec();
        let doors = if spec.flies { ways.air.len() } else { ways.ground.len() };
        let need = t.count * spec.health * t.more;
        // bosses and stragglers dive, bring young, heal: count them as more
        let need = need * if spec.boss { 1.5 } else { 1.0 };
        for door in 0..doors {
            let mut can = 0.0;
            for ((kind, s, form, _), cover) in ready.iter().zip(&cover) {
                let right = match kind.reach(if form.is_some() { TOP } else { 1 }, form.unwrap_or(0)) {
                    Reach::Both => true,
                    Reach::Air => spec.flies,
                    Reach::Ground => !spec.flies,
                };
                let (long, slow, brittle) = cover[usize::from(spec.flies)][door];
                if !right || long == 0.0 {
                    continue;
                }
                let slow = (slow / long * spec.slowed).min(0.8);
                let pace = spec.speed * (1.0 - slow);
                let crowd = (t.count / t.length.max(1.0) / pace).min(6.0);
                // it works while anyone is in reach
                let time = t.length + long / pace;
                can += s.boost[0] * harm(*kind, s, *form, t, crowd) * time * (1.0 + brittle / long);
            }
            let part = can / need;
            sum += t.weight / doors as f32 * (1.0 - (-0.8 * part).exp());
        }
    }
    sum
}

impl Bot {
    pub fn new(allowed: &[Tower]) -> Self {
        Self {
            allowed: allowed.to_vec(),
            spent: Default::default(),
            few: usize::MAX,
            saving: None,
            sees: (100, 0),
            maze: vec![],
            built_by: 0.0,
        }
    }

    /// Whether it thinks of this hex at all.
    fn notices(&self, cell: usize) -> bool {
        let mut x = (cell as u32 + 1).wrapping_mul(0x9E37_79B9) ^ self.sees.1.wrapping_mul(0x85EB_CA6B);
        x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
        (x ^ (x >> 12)) % 100 < self.sees.0
    }

    fn threats(sim: &Sim) -> Vec<Threat> {
        let from = sim.wave.saturating_sub(usize::from(!sim.creatures.is_empty()));
        let mut all = vec![];
        for (n, wave) in sim.setup.waves.iter().enumerate().skip(from).take(4) {
            let near = [1.0, 0.8, 0.55, 0.4][n - from];
            let mut kinds: Vec<(Enemy, f32, f32, f32)> = vec![];
            // each of those who lead is a threat of its own, however few they are
            let leaders: Vec<&crate::sim::Group> = wave.0.iter().filter(|g| g.alpha > 1.0).collect();
            for g in wave.0.iter().filter(|g| g.alpha <= 1.0) {
                match kinds.iter_mut().find(|k| k.0 == g.enemy) {
                    Some(k) => {
                        k.1 += g.count as f32;
                        k.2 = k.2.min(g.start);
                        k.3 = k.3.max(g.start + g.gap * g.count as f32);
                    }
                    None => kinds.push((g.enemy, g.count as f32, g.start, g.start + g.gap * g.count as f32)),
                }
            }
            if let Some(b) = kinds.iter().find(|k| k.0 == Enemy::Brood).copied() {
                kinds.push((Enemy::Swarmling, b.1 * 6.0, b.2, b.3));
            }
            for (from, to, count) in
                [(Enemy::Geode, Enemy::Shard, 5.0), (Enemy::Hulk, Enemy::Shard, 24.0), (Enemy::Hollow, Enemy::Husk, 14.0)]
            {
                if let Some(k) = kinds.iter().find(|k| k.0 == from).copied() {
                    kinds.push((to, k.1 * count, k.2, k.3.max(k.2 + 20.0)));
                }
            }
            if let Some(q) = kinds.iter().find(|k| k.0 == Enemy::Queen).copied() {
                kinds.push((Enemy::Spore, q.1 * 9.0, 0.0, 32.0));
            }
            let sum: f32 = kinds.iter().map(|k| k.1 * k.0.spec().bite as f32).sum::<f32>() + 5.0 * leaders.len() as f32;
            for g in leaders {
                all.push(Threat {
                    enemy: g.enemy,
                    count: 1.0,
                    length: 1.0,
                    more: sim.setup.strength * sim.setup.of(n) * sim.setup.bosses * g.alpha * growth_of(g.enemy, n),
                    weight: near * (0.25 + 0.75 * 5.0 / sum),
                });
            }
            for (enemy, count, start, end) in kinds {
                let share = count * enemy.spec().bite as f32 / sum;
                all.push(Threat {
                    enemy,
                    count,
                    length: end - start,
                    more: sim.setup.strength
                        * sim.setup.of(n)
                        * growth_of(enemy, n)
                        * if enemy.spec().boss { sim.setup.bosses } else { 1.0 },
                    weight: near * (0.25 + 0.75 * share),
                });
            }
        }
        all
    }

    /// Buys something, or decides to save up. True if it bought.
    pub fn act(&mut self, sim: &mut Sim) -> bool {
        // nothing new to think about before there is enough
        if self.saving.is_some_and(|(wave, towers, price)| (wave, towers) == (sim.wave, sim.towers.len()) && sim.ember < price) {
            return false;
        }
        let threats = Self::threats(sim);
        if threats.is_empty() {
            return false;
        }
        let now: Vec<Plan> = sim.towers.iter().map(|t| (t.kind, t.level, t.form, t.hex)).collect();
        let here = ways(sim, &sim.field);
        let base = value(sim, &now, &here, &threats);
        let mut best: Option<(f32, u32, Buy)> = None;
        let mut consider = |gain: f32, price: u32, buy: Buy| {
            // (dear things a little less than their price: room is short)
            let score = gain / (price as f32).powf(0.9);
            if gain > 1e-4 && best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, price, buy));
            }
        };
        // (what can't be built now, as somebody stands there, has to wait)
        let part = (sim.wave as f32 + 1.0) / (self.built_by * sim.setup.waves.len() as f32).max(1e-3);
        let due = (self.maze.len() as f32 * part.min(1.0)).ceil() as usize;
        let wall = self.maze.iter().take(due).copied().find(|h| sim.room(*h).is_ok());
        for (i, t) in sim.towers.iter().enumerate().filter(|_| wall.is_none()) {
            if t.level < t.kind.last() {
                let price = sim.price(t.kind, t.level + 1);
                let ways = match t.level + 1 {
                    TOP => sim.setup.perks.forms(t.kind),
                    LAST => t.kind.spec().ends[path(t.form) as usize].len() as u8,
                    _ => 1,
                };
                for which in 0..ways {
                    let mut then = now.clone();
                    then[i].1 += 1;
                    then[i].2 = if t.level + 1 == LAST { ending(path(t.form), which) } else { which };
                    consider(value(sim, &then, &here, &threats) - base, price, Buy::Better(t.id, which));
                }
            }
        }
        let cells = if sim.towers.len() < self.few { sim.setup.map.cells.len() } else { 0 };
        for i in 0..cells {
            let hex = hex_of(i);
            let cell = sim.setup.map.cells[i];
            if !cell.buildable() || sim.tower_at(hex).is_some() || wall.is_some_and(|w| w != hex) || !self.notices(i) {
                continue;
            }
            let near = |p: &Pos| p.distance(hex.centre()) < 3.3;
            if wall.is_none() && !here.ground.iter().chain(&here.air).flatten().any(near) || sim.room(hex).is_err() {
                continue;
            }
            // on open ground a tower may change the way
            let changed = (cell == Cell::Ground && sim.setup.map.entrances.iter().any(|e| sim.field.way(*e).contains(&hex)))
                .then(|| ways(sim, &sim.field_with(hex)));
            for kind in &self.allowed {
                let mut then = now.clone();
                then.push((*kind, 1, 0, hex));
                let gain = value(sim, &then, changed.as_ref().unwrap_or(&here), &threats) - base;
                consider(
                    // (a wall is worth it even if it changes nothing yet)
                    if wall.is_some() { gain.max(0.0) + 0.01 } else { gain },
                    sim.price(*kind, 1),
                    Buy::Build(*kind, hex),
                );
            }
        }
        let Some((_, price, buy)) = best else {
            self.saving = Some((sim.wave, sim.towers.len(), u32::MAX));
            return false;
        };
        if price > sim.ember {
            self.saving = Some((sim.wave, sim.towers.len(), price));
            return false;
        }
        self.saving = None;
        match buy {
            Buy::Build(kind, hex) => {
                if sim.build(kind, hex).is_ok() {
                    *self.spent.entry(kind).or_default() += price;
                    return true;
                }
            }
            Buy::Better(id, form) => {
                let kind = sim.tower(id).unwrap().kind;
                if sim.better(id, form).is_ok() {
                    *self.spent.entry(kind).or_default() += price;
                    return true;
                }
            }
        }
        false
    }
}

/// Where so many towers make the ways longest on open ground, in the order in which they help most. Somebody who
/// plans does that in their head; the scripted player itself never looks further than the next tower.
pub fn maze(map: &Map, towers: usize, seed: u32) -> Vec<Hex> {
    let ground: Vec<Hex> = (0..map.cells.len()).filter(|i| map.cells[*i] == Cell::Ground).map(hex_of).collect();
    if ground.len() <= towers {
        return vec![];
    }
    let length = |walls: &[Hex]| {
        let field = Field::new(map, |h| walls.contains(&h));
        let steps: Option<Vec<u16>> = map.entrances.iter().map(|e| field.steps(*e)).collect();
        // (the shortest counts most: that is where they would get through)
        steps.map(|s| s.iter().map(|x| f32::from(*x)).sum::<f32>() / s.len() as f32 + f32::from(*s.iter().min().unwrap()))
    };
    let mut luck = seed.wrapping_mul(2_654_435_761) | 1;
    let mut roll = |n: usize| {
        luck ^= luck << 13;
        luck ^= luck >> 17;
        luck ^= luck << 5;
        (luck >> 4) as usize % n
    };
    let mut walls: Vec<Hex> = vec![];
    while walls.len() < towers {
        let hex = ground[roll(ground.len())];
        if !walls.contains(&hex) {
            walls.push(hex);
            if length(&walls).is_none() {
                walls.pop();
            }
        }
    }
    let mut now = length(&walls).unwrap_or(0.0);
    let mut best = (now, walls.clone());
    const TRIES: usize = 12_000;
    for n in 0..TRIES {
        let hex = if roll(3) > 0 { walls[roll(towers)].neighbours()[roll(6)] } else { ground[roll(ground.len())] };
        if walls.contains(&hex) || map.cell(hex) != Some(Cell::Ground) {
            continue;
        }
        let which = roll(towers);
        let old = std::mem::replace(&mut walls[which], hex);
        // it takes steps back at first, and hardly any towards the end
        let warm = 1.5 * (1.0 - n as f32 / TRIES as f32).powi(2) + 0.02;
        match length(&walls) {
            Some(then) if then >= now || ((then - now) / warm).exp() * 1000.0 > roll(1000) as f32 => now = then,
            _ => walls[which] = old,
        }
        if now > best.0 {
            best = (now, walls.clone());
        }
    }
    let mut left = best.1;
    let mut order = vec![];
    while !left.is_empty() {
        // what is missed least comes last
        let without =
            |i: usize| length(&left.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, h)| *h).collect::<Vec<_>>()).unwrap_or(0.0);
        let least = (0..left.len()).max_by(|a, b| without(*a).total_cmp(&without(*b))).unwrap();
        order.push(left.remove(least));
    }
    order.reverse();
    order
}

/// How many towers it might make do with: few that are bettered to the end, or many.
pub const HABITS: [usize; 6] = [3, 5, 7, 10, 15, usize::MAX];

/// Plays a level as well as it can: it tries all habits, and what counts is the best of them.
pub fn play_best(setup: &Setup, allowed: &[Tower]) -> (Sim, Bot) {
    let all = HABITS.map(|few| play_with(setup.clone(), Bot { few, ..Bot::new(allowed) }));
    let good = |sim: &Sim| (sim.phase == Phase::Won, sim.stars(), sim.integrity, sim.wave);
    all.into_iter().max_by(|a, b| good(&a.0).cmp(&good(&b.0))).unwrap()
}

/// Plays a level to its end.
pub fn play(setup: Setup, allowed: &[Tower]) -> (Sim, Bot) {
    play_with(setup, Bot::new(allowed))
}

/// The same with a player who may have ideas of their own.
pub fn play_with(setup: Setup, mut bot: Bot) -> (Sim, Bot) {
    let mut sim = Sim::new(setup);
    while bot.act(&mut sim) {}
    sim.call_wave();
    while sim.phase == Phase::Fighting && sim.ticks < 30 * 60 * 40 {
        sim.step();
        sim.events.clear();
        if sim.ticks.is_multiple_of(20) {
            bot.act(&mut sim);
        }
    }
    (sim, bot)
}

/// Plays like someone who doesn't think: anything it can pay for, anywhere near the way, and an
/// upgrade now and then.
pub fn play_carelessly(setup: Setup, allowed: &[Tower], seed: u32) -> Sim {
    let mut sim = Sim::new(setup);
    let mut luck = seed.wrapping_mul(2_654_435_761) | 1;
    let mut roll = |n: usize| {
        luck ^= luck << 13;
        luck ^= luck >> 17;
        luck ^= luck << 5;
        (luck >> 4) as usize % n
    };
    loop {
        for _ in 0..if sim.phase == Phase::Before { 200 } else { 2 } {
            if !sim.towers.is_empty() && roll(3) == 0 {
                let id = sim.towers[roll(sim.towers.len())].id;
                let _ = sim.better(id, roll(2) as u8);
            } else {
                let hex = hex_of(roll(sim.setup.map.cells.len()));
                let near =
                    sim.setup.map.entrances.iter().any(|e| sim.field.way(*e).iter().any(|h| h.centre().distance(hex.centre()) < 2.1));
                if near {
                    let _ = sim.build(allowed[roll(allowed.len())], hex);
                }
            }
        }
        if sim.phase == Phase::Before {
            sim.call_wave();
        }
        for _ in 0..20 {
            sim.step();
        }
        sim.events.clear();
        if sim.phase != Phase::Fighting || sim.ticks > 30 * 60 * 40 {
            return sim;
        }
    }
}
