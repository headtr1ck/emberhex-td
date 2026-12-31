//! Shows the mission: towers, creatures and all that flies between them.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use game3_sim::hex::Pos;
use game3_sim::kinds::{EVERYWHERE, Ending, Enemy, Harm, LAST, TOP, Tower, end, path};
use game3_sim::map::Cell;
use game3_sim::powers::Power;
use game3_sim::sim::{Built, DT, Event, Group, Phase, RISING, Shot, ShotKind, Wave};

use crate::battle::{Advance, Battle};
use crate::board::{BIOMES, OnField, deep, den, height, into_ground, middle_of_reactor, world};
use crate::canvas::{Canvas, Look};
use crate::effects::*;
use crate::models::{Models, stride};
use crate::save::Progress;
use crate::sound::Sounds;

/// How high flyers fly; the models have it built in.
const HIGH: f32 = 0.9;

#[derive(Resource, Default)]
struct Shown {
    towers: HashMap<u32, Entity>,
    creatures: HashMap<u32, Entity>,
    others: HashMap<u32, Entity>,
    /// Shots that are a rocket or a bomb from the model of their tower.
    flights: HashMap<u32, Flight>,
    battle: u32,
}

#[derive(Component)]
struct TowerView {
    level: u8,
    yaw: f32,
    kick: f32,
    age: f32,
    muzzle: usize,
    turn: f32,
}

/// The named points found in a tower's model.
#[derive(Component, Default)]
pub(crate) struct Parts {
    head: Option<Entity>,
    barrels: Option<(Entity, Vec3)>,
    spins: Vec<Entity>,
    muzzles: Vec<(Step, u8, Entity)>,
    steps: Vec<(Entity, Step)>,
    /// The flames of the flamethrower.
    fires: Vec<Entity>,
    pub(crate) tubes: Vec<Tube>,
    /// Where a new rocket waits, seen from its tube: so far behind it, and so far below.
    loads: Vec<(Step, f32, f32)>,
    /// How many shots have got a tube since the tower has its level, and which of them is the next to leave.
    given: usize,
    next: usize,
}

/// A rocket or a bomb of a model that is really fired, and the next one that takes its place.
pub(crate) struct Tube {
    step: Step,
    number: u8,
    pub(crate) node: Entity,
    rest: Transform,
    /// From its tail to its tip.
    long: f32,
    pub(crate) wears: (Handle<Mesh>, Handle<StandardMaterial>),
    /// From 0, when it has just been fired, to 1, when there is another one.
    pub(crate) full: f32,
}

/// A shot that has left its tube, or is about to.
struct Flight {
    turn: usize,
    tube: Entity,
    long: f32,
    wears: (Handle<Mesh>, Handle<StandardMaterial>),
    /// Where it hung, once it is gone from there.
    start: Option<Transform>,
}

/// When a part of a tower is there: see `docs/models.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Step {
    Always,
    /// From this level on.
    From(u8),
    /// Until something else takes its place at this level.
    Until(u8),
    /// In this path, with an ending or without.
    Form(u8),
    /// In this path, until it ends in something.
    Path(u8),
    /// Only in this ending of this path.
    End(u8, u8),
    Never,
}

impl Step {
    /// What the name of a part says: `head_level_2`, `until_4`, `barrels_form_1`, `form_1_muzzle_0`,
    /// `head_path_0`, `end_1_0_spin`.
    fn of(name: &str) -> Self {
        let after = |word: &str| name.rsplit_once(word).and_then(|(_, n)| n.split('_').next()?.parse().ok());
        let two = |rest: &str| {
            let mut n = rest.split('_').map(str::parse);
            Some((n.next()?.ok()?, n.next()?.ok()?))
        };
        if let Some((path, end)) = name.rsplit_once("end_").and_then(|(_, rest)| two(rest)) {
            Self::End(path, end)
        } else if let Some(n) = after("path_") {
            Self::Path(n)
        } else if let Some(n) = after("form_") {
            Self::Form(n)
        } else if let Some(n) = after("level_") {
            Self::From(n)
        } else if let Some(n) = after("until_") {
            Self::Until(n)
        } else {
            Self::Always
        }
    }

    fn there(self, level: u8, form: u8) -> bool {
        match self {
            Self::Always => true,
            Self::From(n) => level >= n,
            Self::Until(n) => level < n,
            Self::Form(n) => level >= TOP && path(form) == n,
            Self::Path(n) => level == TOP && path(form) == n,
            Self::End(n, e) => level >= LAST && path(form) == n && end(form) == Some(e),
            Self::Never => false,
        }
    }
}

impl Parts {
    /// Where shots come from now: a form or a level that brings muzzles of its own uses only those.
    fn muzzles(&self, level: u8, form: u8) -> impl Iterator<Item = Entity> {
        let best = self.muzzles.iter().map(|m| m.0).filter(|s| s.there(level, form)).max();
        self.muzzles.iter().filter(move |m| Some(m.0) == best).map(|m| m.2)
    }

    /// The tubes that are fired from now, in their order, and where they get new rockets from. (They are sorted.)
    fn tubes(&mut self, level: u8, form: u8) -> (&mut [Tube], f32, f32) {
        let best = self.tubes.iter().map(|t| t.step).filter(|s| s.there(level, form)).max();
        let load = self.loads.iter().find(|l| Some(l.0) == best).map_or((0.0, 0.0), |l| (l.1, l.2));
        let from = self.tubes.iter().position(|t| Some(t.step) == best).unwrap_or(0);
        let n = self.tubes.iter().filter(|t| Some(t.step) == best).count();
        (&mut self.tubes[from..from + n], load.0, load.1)
    }
}

/// How much of its way a new rocket still has before it, back in its tube and up to there, or nothing
/// while none is seen. If it has to go `both` ways it comes up first and slides in then.
fn loading(full: f32, both: bool) -> Option<(f32, f32)> {
    let part = (full - 0.12) / (CLICKS - 0.12);
    let left = |from: f32, to: f32| 1.0 - smooth((part - from) / (to - from));
    (part > 0.0).then(|| if both { (left(0.45, 1.0), left(0.0, 0.6)) } else { (left(0.0, 1.0), left(0.0, 1.0)) })
}

/// So much of the time that a tube has is over when the new rocket is in its place.
const CLICKS: f32 = 0.86;

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Component)]
pub(crate) struct CreatureView {
    id: u32,
    kind: Enemy,
    yaw: f32,
    /// Where it came from, seen from the entrance, and how much of that way it has done.
    from: Vec3,
    door: Vec3,
    out: f32,
    deep: f32,
    player: Option<Entity>,
    dying: Option<Dying>,
    /// A husk that is down for the first time.
    lies: bool,
    /// Held by the stasis field.
    iced: bool,
}

/// How a creature ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    /// Shot: it falls over.
    Falls,
    /// Blown up: what is left of it is thrown away.
    Thrown,
    /// Shot through with current until it goes up in light.
    Shocked,
    /// Black, and then ash.
    Burnt,
    /// Runs into a puddle.
    Melts,
    /// Frozen through, and to pieces.
    Shatters,
    /// A boss.
    Huge,
}

struct Dying {
    age: f32,
    end: End,
    push: Vec3,
    spin: f32,
    from: Transform,
}

impl End {
    fn of(enemy: Enemy, harm: Harm, cold: bool) -> Self {
        if enemy.spec().boss {
            return End::Huge;
        }
        match harm {
            Harm::Fire => End::Burnt,
            _ if cold => End::Shatters,
            Harm::Shot => End::Falls,
            Harm::Blast => End::Thrown,
            Harm::Energy => End::Shocked,
            Harm::Toxin => End::Melts,
        }
    }
    /// How long the body is seen, in seconds.
    fn time(self) -> f32 {
        match self {
            End::Falls => 1.5,
            End::Thrown => 0.75,
            End::Shocked => 0.5,
            End::Burnt => 1.3,
            End::Melts => 1.1,
            End::Shatters => FROZEN,
            End::Huge => BOSS_DIES,
        }
    }
}

/// So long it stands there as ice before it breaks.
const FROZEN: f32 = 0.28;

/// So long a boss takes to die.
const BOSS_DIES: f32 = 2.2;

/// Its spinning parts turn by themselves, this fast.
#[derive(Component)]
struct Turning(f32);

fn yaw(way: Pos) -> f32 {
    f32::atan2(-way.x, -way.y)
}

fn turn(from: f32, to: f32, most: f32) -> f32 {
    let d = (to - from + PI).rem_euclid(TAU) - PI;
    from + d.clamp(-most, most)
}

fn find_parts(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    names: Query<(&Name, &Transform)>,
    worn: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut views: Query<&mut Parts>,
) {
    let Ok(mut parts) = views.get_mut(ready.entity) else { return };
    let mut muzzles = vec![];
    let mut tips = HashMap::new();
    for e in children.iter_descendants(ready.entity) {
        let Ok((name, at)) = names.get(e) else { continue };
        let name = name.as_str();
        if name.ends_with("_mesh") {
            continue;
        }
        let step = Step::of(name);
        // (what hangs on a part comes and goes with it)
        let number = |s: &str| s.parse::<u8>().is_ok();
        let last = name.rsplit_once('_').is_some_and(|(before, n)| {
            let whole = ["level", "until", "form", "path"].iter().any(|w| before.ends_with(w));
            let end = before.rsplit_once('_').is_some_and(|(before, path)| number(path) && before.ends_with("end"));
            number(n) && (whole || end)
        });
        if step != Step::Always && last {
            parts.steps.push((e, step));
        } else if name == "head" {
            parts.head = Some(e);
        } else if name == "barrels" {
            parts.barrels = Some((e, at.translation));
        } else if let Some((_, n)) = name.rsplit_once("muzzle_") {
            let n = n.parse::<u8>().unwrap_or(0);
            muzzles.push((step, n, e));
            tips.insert((step, n), at.translation);
        } else if let Some((_, n)) = name.rsplit_once("tube_") {
            let wears = children.iter_descendants(e).find_map(|c| worn.get(c).ok());
            if let (Ok(number), Some((mesh, material))) = (n.parse(), wears) {
                let wears = (mesh.0.clone(), material.0.clone());
                parts.tubes.push(Tube { step, number, node: e, rest: *at, long: 0.0, wears, full: 1.0 });
            }
        } else if name == "load" || name.ends_with("_load") {
            parts.loads.push((step, at.translation.z, -at.translation.y));
        } else if name.starts_with("drone_") {
            // the real ones fly
            parts.steps.push((e, Step::Never));
        }
        // (spin_level_2 and so on hang on spin, but form_1_spin is one)
        let own = if last { name } else { name.trim_end_matches(|c: char| c == '_' || c.is_ascii_digit()) };
        if own == "spin" || own.ends_with("_spin") {
            parts.spins.push(e);
        }
        if own == "fire" || own.ends_with("_fire") {
            parts.fires.push(e);
        }
    }
    muzzles.sort();
    parts.muzzles = muzzles;
    parts.tubes.sort_by_key(|t| (t.step, t.number));
    for t in &mut parts.tubes {
        t.long = tips.get(&(t.step, t.number)).map_or(0.0, |tip| tip.distance(t.rest.translation));
    }
}

fn find_player(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    mut views: Query<&mut CreatureView>,
    mut players: Query<&mut AnimationPlayer>,
    models: Res<Models>,
) {
    let Ok(mut view) = views.get_mut(ready.entity) else { return };
    let Some(moves) = model_of(&models, view.kind).and_then(|m| m.moves.as_ref()) else { return };
    for e in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(e) {
            let part = (view.id as f32 * 0.618).fract();
            if view.dying.is_some() {
                player.play(moves.death);
            } else {
                player.play(moves.walk).repeat().seek_to(part * moves.walk_time);
            }
            commands.entity(e).insert(AnimationGraphHandle(moves.graph.clone()));
            view.player = Some(e);
        }
    }
}

fn model_of(models: &Models, kind: Enemy) -> Option<&crate::models::Model> {
    let other = if kind.spec().flies { "spore" } else { "crawler" };
    models.get(kind.spec().id).or_else(|| models.get(other))
}

/// The reactor, the nests, and forgetting the last field.
fn furnish(mut commands: Commands, battle: Option<Res<Battle>>, mut shown: ResMut<Shown>, models: Res<Models>) {
    let Some(b) = battle else { return };
    if b.number != shown.battle {
        *shown = Shown { battle: b.number, ..default() };
        let map = &b.sim.setup.map;
        if let Some(m) = models.get("reactor") {
            commands
                .spawn((
                    OnField,
                    Turning(0.7),
                    Parts::default(),
                    WorldAssetRoot(m.scene.clone()),
                    Transform::from_translation(world(map.reactor.centre(), 0.0)),
                ))
                .observe(find_parts);
        }
        if let Some(m) = models.get(den(b.sector())) {
            for e in &map.entrances {
                let way = into_ground(map, *e);
                // the mound stands on its three hexes, a shaft begins where the field ends
                let mound = den(b.sector()) == "nest";
                let (at, size) = if mound { (deep(map, *e), 1.75) } else { (e.centre() + way * 0.5, 1.0) };
                let at = world(at, if mound { 0.0 } else { height(Some(Cell::Entrance)) });
                let way = Pos::new(-way.x, -way.y);
                commands.spawn((
                    OnField,
                    WorldAssetRoot(m.scene.clone()),
                    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw(way))).with_scale(Vec3::splat(size)),
                ));
            }
        }
    }
}

fn towers(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut shown: ResMut<Shown>,
    models: Res<Models>,
    mut views: Query<(&mut TowerView, &mut Parts, &mut Transform), Without<Turning>>,
    mut nodes: Query<(&mut Transform, &mut Visibility), (Without<TowerView>, Without<Turning>)>,
    spots: Query<&GlobalTransform>,
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let dt = time.delta_secs();
    let map = &b.sim.setup.map;
    for t in &b.sim.towers {
        let at = world(t.at, height(map.cell(t.hex)));
        let Some(e) = shown.towers.get(&t.id) else {
            let Some(m) = models.get(t.kind.spec().id) else { continue };
            let view = TowerView { level: 0, yaw: yaw(t.way), kick: 0.0, age: 0.0, muzzle: 0, turn: 0.0 };
            let e = commands
                .spawn((
                    OnField,
                    view,
                    Parts::default(),
                    WorldAssetRoot(m.scene.clone()),
                    Transform::from_translation(at).with_scale(Vec3::splat(0.01)),
                ))
                .observe(find_parts)
                .id();
            shown.towers.insert(t.id, e);
            continue;
        };
        let Ok((mut view, mut parts, mut place)) = views.get_mut(*e) else { continue };
        view.age += dt;
        // it springs up out of the ground
        let s = (view.age / 0.32).min(1.0);
        let spring = 1.0 + 2.2 * (s - 1.0).powi(3) + 1.2 * (s - 1.0).powi(2);
        place.scale = Vec3::splat(spring.max(0.01));
        if view.level != t.level && !parts.steps.is_empty() {
            for (e, step) in &parts.steps {
                if let Ok((_, mut v)) = nodes.get_mut(*e) {
                    *v = if step.there(t.level, t.form) { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
            if view.level > 0 {
                fx.wave(at, 0.2, 0.9, CYAN * 3.0, 0.5);
                fx.sparks(at + Vec3::Y * 0.4, 14, 1.6, CYAN);
            }
            view.level = t.level;
            // a new launcher comes with all its rockets
            (parts.given, parts.next) = (0, 0);
            for tube in &mut parts.tubes {
                tube.full = 1.0;
                if let Ok((mut at, mut v)) = nodes.get_mut(tube.node) {
                    (*at, *v) = (tube.rest, Visibility::Inherited);
                }
            }
        }
        let idle = b.paused || t.out > 0.0;
        if !idle {
            view.yaw = turn(view.yaw, yaw(t.way), dt * 9.0 * f32::from(b.speed));
        }
        view.kick = (view.kick - dt * 5.0).max(0.0);
        if let Some(e) = parts.head
            && let Ok((mut head, _)) = nodes.get_mut(e)
        {
            head.rotation = Quat::from_rotation_y(view.yaw);
        }
        if let Some((e, rest)) = parts.barrels
            && let Ok((mut barrels, _)) = nodes.get_mut(e)
        {
            barrels.translation = rest + barrels.rotation * Vec3::Z * view.kick * if t.kind == Tower::Minelayer { 0.18 } else { 0.09 };
        }
        let quick = match t.kind {
            Tower::Pulse if t.stats.ending == Some(Ending::BulletStorm) => 0.6 + 9.0 * view.kick + 22.0 * t.heat,
            Tower::Flamer if !t.on.is_empty() => 7.0,
            Tower::Pulse | Tower::Flak => 0.6 + 14.0 * view.kick,
            Tower::Relay => 0.9,
            Tower::Cryo | Tower::Tesla => 1.6,
            _ => 1.2,
        };
        let run = if idle { 0.0 } else { b.passes(dt) };
        let more = if b.sim.surge > 0.0 { Power::Surge.strength(b.sim.setup.perks.power(Power::Surge)) } else { 0.0 };
        reload(&mut parts, t, run * (1.0 + more), &mut nodes, &spots);
        if !idle {
            if t.stats.ending == Some(Ending::Barrage) {
                // the next one comes up to the top
                let goal = -TAU / 6.0 * (parts.next % 6) as f32;
                let far = (goal - view.turn + PI).rem_euclid(TAU) - PI;
                view.turn += far * (1.0 - (-14.0 * run).exp());
            } else {
                view.turn += dt * quick;
            }
            for e in &parts.spins {
                if let Ok((mut spin, mut v)) = nodes.get_mut(*e) {
                    if t.kind == Tower::Tesla {
                        // that is its lightning: it jumps, and is gone again
                        let seen = view.kick > 0.3 || fx.chance() < 0.22;
                        *v = if seen { Visibility::Inherited } else { Visibility::Hidden };
                        spin.rotation = Quat::from_rotation_y(fx.chance() * TAU);
                    } else {
                        spin.rotation = Quat::from_rotation_y(view.turn);
                    }
                }
            }
            for e in &parts.fires {
                if let Ok((mut fire, mut v)) = nodes.get_mut(*e) {
                    *v = if t.on.is_empty() { Visibility::Hidden } else { Visibility::Inherited };
                    fire.scale = Vec3::splat(0.85 + 0.3 * fx.chance());
                }
            }
        }
        if t.out > 0.0 && fx.chance() < dt * 9.0 {
            let at = at + Vec3::Y * 0.5 + fx.any() * 0.25;
            fx.sparks(at, 3, 1.0, VIOLET);
        }
    }
    shown.towers.retain(|id, e| {
        let there = b.sim.towers.iter().any(|t| t.id == *id);
        if !there {
            if let Ok((_, _, at)) = views.get(*e) {
                fx.sparks(at.translation + Vec3::Y * 0.3, 18, 1.8, EMBER);
                fx.wave(at.translation, 0.6, 0.1, EMBER * 2.0, 0.3);
            }
            commands.entity(*e).try_despawn();
        }
        there
    });
}

/// New rockets slide into the tubes that were fired, each just in time for its next turn.
fn reload(
    parts: &mut Parts,
    t: &Built,
    run: f32,
    nodes: &mut Query<(&mut Transform, &mut Visibility), (Without<TowerView>, Without<Turning>)>,
    spots: &Query<&GlobalTransform>,
) {
    let (tubes, back, down) = parts.tubes(t.level, t.form);
    // who fires fast has more tubes, and more time for each
    let share = (tubes.len() / t.stats.count.max(1) as usize).max(1) as f32;
    let shots = (0.9 * t.stats.rate).ceil().clamp(1.0, share);
    for tube in tubes.iter_mut().filter(|t| t.full < 1.0) {
        tube.full = (tube.full + run * t.stats.rate / shots).min(1.0);
        let (Ok((mut at, mut seen)), Ok(spot)) = (nodes.get_mut(tube.node), spots.get(tube.node)) else { continue };
        let Some((behind, below)) = loading(tube.full, back > 0.0 && down > 0.0) else {
            *seen = Visibility::Hidden;
            continue;
        };
        *seen = Visibility::Inherited;
        // it goes a little too far, and settles
        let click = 0.022 * ((tube.full - CLICKS).max(0.0) / (1.0 - CLICKS) * PI).sin();
        let up = tube.rest.rotation * spot.rotation().inverse() * Vec3::Y;
        at.translation = tube.rest.translation + tube.rest.rotation * Vec3::Z * (back * behind - click) - up * down * below;
    }
}

fn turning(mut nodes: Query<&mut Transform>, all: Query<(&Parts, &Turning)>, time: Res<Time>) {
    for (p, turning) in &all {
        for e in &p.spins {
            if let Ok(mut t) = nodes.get_mut(*e) {
                t.rotate_local_y(time.delta_secs() * turning.0);
            }
        }
    }
}

/// Where the slope out of a cave ends, as a part of the way from the entrance to its depth.
const SLOPE: f32 = 0.3;

fn creatures(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut shown: ResMut<Shown>,
    models: Res<Models>,
    mut views: Query<(Entity, &mut CreatureView, &mut Transform)>,
    mut players: Query<&mut AnimationPlayer>,
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let dt = time.delta_secs();
    let playing = !b.paused && b.sim.phase == Phase::Fighting;
    let speed = if playing { f32::from(b.speed) } else { 0.0 };
    for c in &b.sim.creatures {
        let at = b.at(c.id, c.at);
        let way = b.way(c.id, c.way);
        let low = if c.spec().flies { 0.0 } else { height(b.sim.setup.map.cell(c.here)).max(-0.14) };
        let Some(e) = shown.creatures.get(&c.id) else {
            let Some(m) = model_of(&models, c.kind) else { continue };
            // the new ones come up out of the ground, or down from their mound
            let map = &b.sim.setup.map;
            let new = b.demo.is_none() && map.entrances.contains(&c.here);
            let from = if new { into_ground(map, c.here) * 1.45 } else { Pos::default() };
            let from = Vec3::new(from.x, if den(b.sector()) == "nest" { 0.65 } else { -1.5 }, from.y);
            let out = if new { 0.0 } else { 1.0 };
            let view = CreatureView {
                id: c.id,
                kind: c.kind,
                yaw: if new { yaw(Pos::new(-from.x, -from.z)) } else { yaw(way) },
                deep: low,
                from,
                door: world(c.here.centre(), 0.0),
                out,
                player: None,
                dying: None,
                lies: false,
                iced: false,
            };
            let place = Transform::from_translation(world(at, low) + from * (1.0 - out))
                .with_rotation(Quat::from_rotation_y(view.yaw))
                .with_scale(Vec3::splat(c.size() / c.spec().size));
            let e = commands.spawn((OnField, view, WorldAssetRoot(m.scene.clone()), place)).observe(find_player).id();
            shown.creatures.insert(c.id, e);
            continue;
        };
        let Ok((_, mut view, mut place)) = views.get_mut(*e) else { continue };
        if view.out < 0.8 {
            view.yaw = turn(view.yaw, yaw(Pos::new(-view.from.x, -view.from.z)), dt * 7.0 * speed.max(0.01));
        } else {
            view.yaw = turn(view.yaw, yaw(way), dt * 7.0 * speed.max(0.01));
        }
        view.out = (view.out + dt * speed * c.pace.max(0.4) / 1.6).min(1.0);
        let goal = if c.under { -1.3 } else { low };
        view.deep += (goal - view.deep) * (dt * 6.0 * speed).min(1.0);
        place.translation = world(at, view.deep) + view.from.with_y(0.0) * (1.0 - view.out);
        if view.out < 1.0 {
            // it is as deep as the slope where it is: at the entrance it is out, however far it still lags behind
            let way = view.from.with_y(0.0);
            let behind = (place.translation - view.door).dot(way) / way.length_squared();
            place.translation.y += view.from.y * ((behind - SLOPE) / (1.0 - SLOPE)).clamp(0.0, 1.0);
        }
        view.iced = c.stun > 0.0 && c.slow >= 0.6;
        // stunned, it shivers
        if c.stun > 0.0 && playing && !view.iced {
            place.translation.x += (time.elapsed_secs() * 70.0 + c.id as f32).sin() * 0.012;
        }
        place.rotation = Quat::from_rotation_y(view.yaw);
        if c.under && fx.chance() < dt * 30.0 {
            let way = fx.any();
            let at = world(at, 0.0) + Vec3::new(way.x, 0.0, way.z) * 0.35;
            fx.bit(Bit {
                at,
                speed: Vec3::Y * 1.4 + way * 0.5,
                fall: 5.0,
                life: 0.6,
                size: (0.13, 0.05),
                colour: LinearRgba::new(0.05, 0.035, 0.05, 0.9),
                light: false,
                ..default()
            });
        }
        let moves = model_of(&models, c.kind).and_then(|m| m.moves.as_ref());
        // a husk dies, lies there, and does it all again backwards
        if (c.rising > 0.0 || view.lies)
            && let (Some(p), Some(moves)) = (view.player, moves)
            && let Ok(mut player) = players.get_mut(p)
        {
            if c.rising <= 0.0 {
                view.lies = false;
                player.stop_all();
                player.play(moves.walk).repeat();
            } else {
                if !view.lies {
                    view.lies = true;
                    player.stop_all();
                    player.play(moves.death).set_speed(0.0);
                }
                let t = 1.0 - c.rising / RISING;
                let down = (t / 0.4).min(1.0).min((1.0 - t) / 0.35);
                if let Some(death) = player.animation_mut(moves.death) {
                    death.seek_to(down.clamp(0.0, 0.99) * moves.death_time);
                }
                if t > 0.5 && fx.chance() < dt * 26.0 {
                    let way = fx.any();
                    let at = world(at, low + 0.05) + Vec3::new(way.x, 0.0, way.z) * 0.45;
                    fx.bit(Bit {
                        at,
                        speed: Vec3::new(-way.x, 0.4, -way.z),
                        life: 0.4,
                        size: (0.09, 0.02),
                        colour: ROSE * 1.8,
                        ..default()
                    });
                }
            }
        }
        if let (Some(p), Some(moves)) = (view.player, moves)
            && let Ok(mut player) = players.get_mut(p)
            && let Some(walk) = player.animation_mut(moves.walk)
        {
            let pace = if c.stun > 0.0 { 0.0 } else { c.pace / stride(c.kind) * c.spec().size / c.size() * moves.walk_time };
            walk.set_speed(pace.min(5.0) * speed);
        }
    }
    // the dead have an end of their own; what got through is simply gone
    for event in &b.events {
        if let Event::Died { id, enemy, at, ember, harm, cold, way } = event {
            let end = End::of(*enemy, *harm, *cold);
            let body = world(*at, if enemy.spec().flies { HIGH } else { 0.15 });
            start_of_end(&mut fx, *enemy, end, body);
            if b.demo.is_none() {
                fx.ember(body, (*ember / 4).clamp(1, 6));
            }
            let Some(e) = shown.creatures.remove(id) else { continue };
            if let Ok((_, mut view, place)) = views.get_mut(e) {
                let side = fx.any();
                let push = match end {
                    // thrown back the way it came, more or less
                    End::Thrown => Vec3::new(side.x * 1.4 - way.x, 2.6 + 1.2 * side.y.abs(), side.z * 1.4 - way.y),
                    _ => Vec3::ZERO,
                };
                view.dying = Some(Dying { age: 0.0, end, push, spin: (side.x + side.z) * 7.0, from: *place });
                if let (Some(p), Some(moves)) = (view.player, model_of(&models, *enemy).and_then(|m| m.moves.as_ref()))
                    && let Ok(mut player) = players.get_mut(p)
                {
                    player.stop_all();
                    let pace = match end {
                        End::Huge => 0.6,
                        End::Thrown => 2.6,
                        End::Shocked => 0.35,
                        End::Shatters => 0.0,
                        _ => 1.2,
                    };
                    player.play(moves.death).set_speed(pace);
                }
            }
        }
    }
    shown.creatures.retain(|id, e| {
        let there = b.sim.creatures.iter().any(|c| c.id == *id);
        if !there {
            commands.entity(*e).try_despawn();
        }
        there
    });
    for (e, mut view, mut place) in &mut views {
        let (id, spec) = (view.id, view.kind.spec());
        let Some(d) = &mut view.dying else { continue };
        let step = if b.paused { 0.0 } else { dt * speed.max(1.0) };
        d.age += step;
        let (t, size) = (d.age / d.end.time(), spec.size);
        if t >= 1.0 {
            if d.end == End::Shatters {
                shatter(&mut fx, spec.size, place.translation + Vec3::Y * if spec.flies { HIGH } else { 0.15 });
            }
            commands.entity(e).try_despawn();
            continue;
        }
        let body = place.translation + Vec3::Y * if spec.flies { HIGH } else { 0.12 };
        let often = |n: f32| n * step;
        match d.end {
            End::Falls => {
                // flyers come down
                if spec.flies {
                    let down = (d.age * 2.4).min(1.0);
                    place.translation.y = d.from.translation.y - (HIGH - 0.1) * down * down;
                }
                if t > 0.65 {
                    let sink = (t - 0.65) / 0.35;
                    place.translation.y -= step * 0.7;
                    place.scale = d.from.scale * (1.0 - 0.8 * sink * sink);
                }
            }
            End::Thrown => {
                d.push.y -= 9.0 * step;
                place.translation += d.push * step;
                place.translation.y = place.translation.y.max(-0.05);
                place.rotate_local_x(d.spin * step);
                place.rotate_local_z(d.spin * 0.6 * step);
                place.scale = d.from.scale * (1.0 - t * t * t);
                if fx.chance() < often(34.0) {
                    fx.bit(Bit { at: body, life: 0.35, size: (0.13, 0.03), colour: ichor(view.kind) * 1.4, look: Look::Fire, ..default() });
                }
            }
            End::Shocked => {
                let now = time.elapsed_secs() * 90.0 + id as f32;
                place.translation = d.from.translation + Vec3::new(now.sin(), 0.0, (now * 1.3).cos()) * 0.03;
                place.translation.y += 0.22 * t;
                // it is all there until it goes up
                place.scale = d.from.scale * (1.0 + 0.10 * (now * 0.7).sin()) * if t > 0.9 { (1.0 - t) * 10.0 } else { 1.0 };
                if fx.chance() < often(30.0) {
                    let (from, to) = (fx.any() * size * 0.8, fx.any() * size * 1.1);
                    fx.bolt(body + from, body + to, 0.035, VIOLET * 3.5, 0.12);
                }
                if d.age + dt >= d.end.time() || t > 0.92 && fx.chance() < 0.5 {
                    fx.bit(Bit { at: body, life: 0.16, size: (size * 1.6, 0.1), colour: VIOLET * 2.6, look: Look::Star, ..default() });
                    fx.sparks(body, 5, 2.0, VIOLET);
                }
            }
            End::Burnt => {
                if spec.flies {
                    let down = (d.age * 2.0).min(1.0);
                    place.translation.y = d.from.translation.y - (HIGH - 0.1) * down * down;
                }
                // it crumbles from the top
                let gone = ((t - 0.35) / 0.65).clamp(0.0, 1.0);
                place.scale = d.from.scale * Vec3::new(1.0 - 0.25 * gone, 1.0 - 0.92 * gone, 1.0 - 0.25 * gone);
                if fx.chance() < often(24.0 * (1.0 - t)) {
                    let (at, turn) = (body + fx.any() * size * 0.55, fx.chance() * TAU);
                    let speed = Vec3::Y * 1.7;
                    let colour = rgb(1.0, 0.30, 0.03) * 2.2;
                    fx.bit(Bit {
                        at,
                        speed,
                        life: 0.42,
                        size: (0.20, 0.06),
                        colour,
                        to: Some(rgb(0.7, 0.06, 0.01)),
                        look: Look::Fire,
                        turn,
                        spin: 2.0,
                        ..default()
                    });
                }
                if fx.chance() < often(26.0) {
                    // ash
                    let at = body + fx.any() * size * 0.6;
                    let speed = Vec3::Y * 0.7 + fx.any() * 0.4;
                    let colour = LinearRgba::new(0.02, 0.018, 0.02, 1.0);
                    fx.bit(Bit {
                        at,
                        speed,
                        life: 0.9,
                        size: (0.045, 0.02),
                        colour,
                        light: false,
                        look: Look::Shard,
                        spin: 9.0,
                        ..default()
                    });
                }
            }
            End::Melts => {
                if spec.flies {
                    let down = (d.age * 2.4).min(1.0);
                    place.translation.y = d.from.translation.y - (HIGH - 0.05) * down * down;
                }
                let flat = (t * 1.25).min(1.0);
                let wide = 1.0 + 0.45 * flat;
                place.scale =
                    d.from.scale * Vec3::new(wide, 1.0 - 0.95 * flat * flat, wide) * if t > 0.85 { (1.0 - t) / 0.15 } else { 1.0 };
                if fx.chance() < often(24.0) {
                    let way = fx.any();
                    let at = body.with_y(0.08) + Vec3::new(way.x, 0.0, way.z) * size * 0.7;
                    fx.bit(Bit { at, speed: Vec3::Y * 0.5, life: 0.45, size: (0.03, 0.10), colour: POISON * 0.8, ..default() });
                }
            }
            End::Huge => {
                // it rears, shakes and glows, until it can't hold together
                let shake = (time.elapsed_secs() * 60.0).sin() * 0.03 * (1.0 + 2.0 * t);
                place.translation = d.from.translation + Vec3::new(shake, 0.0, -shake);
                place.scale = d.from.scale * (1.0 + 0.10 * t * t);
                if fx.chance() < often(10.0 + 30.0 * t) {
                    // light breaks out of it
                    let to = fx.any() * Vec3::new(1.6, 1.0, 1.6) + Vec3::Y * 0.5;
                    fx.ray(body, body + to, 0.16 + 0.26 * t, ichor(view.kind) * 1.5, 0.22);
                }
            }
            End::Shatters => {}
        }
    }
}

/// What runs in its veins.
fn ichor(enemy: Enemy) -> LinearRgba {
    match enemy {
        Enemy::Wraith => VIOLET,
        Enemy::Mender => HEAL,
        Enemy::Magmite => FIRE,
        e if e.hollow() => ROSE,
        _ => EMBER,
    }
}

/// What is seen at the moment of death.
fn start_of_end(fx: &mut Effects, enemy: Enemy, end: End, at: Vec3) {
    let (size, colour) = (enemy.spec().size, ichor(enemy));
    let ground = at.with_y(0.0);
    let n = 4.0 + size * 18.0;
    let shell = shell_of(enemy);
    if enemy.hollow() && end != End::Huge {
        // glass and chalk: it always breaks a little
        fx.shards(at, 4 + (size * 20.0) as u32, 2.0, 0.07 + size * 0.14, LinearRgba::new(0.75, 0.28, 0.50, 0.95));
        fx.bit(Bit { at, life: 0.16, size: (size * 1.9, size * 0.7), colour: ROSE * 2.0, look: Look::Star, ..default() });
        if enemy == Enemy::Geode {
            fx.shards(at, 22, 3.2, 0.19, shell);
            fx.wave(ground, 0.1, 1.5, ROSE * 2.8, 0.45);
            fx.flash(ground, 2.0, ROSE * 1.1, 0.5);
        }
    }
    // blood that glows, and goes out
    let blood = LinearRgba::new(colour.red * 0.30, colour.green * 0.22, colour.blue * 0.30, 0.75);
    match end {
        End::Falls => {
            fx.sparks(at, n as u32, 1.0 + size * 3.0, colour);
            fx.bit(Bit { at, life: 0.25, size: (size * 1.3, size * 0.4), colour: colour * 1.4, ..default() });
            fx.shards(at, 3 + (size * 5.0) as u32, 1.6, 0.06 + size * 0.10, shell);
            fx.mark(Look::Splash, ground, size * 0.75, blood, 4.0);
        }
        End::Thrown => {
            fx.sparks(at, n as u32, 2.0 + size * 3.0, colour);
            let turn = fx.chance() * TAU;
            fx.bit(Bit {
                at,
                life: 0.14,
                size: (size * 2.4, size * 1.2),
                colour: rgb(1.0, 0.6, 0.25) * 2.4,
                look: Look::Star,
                turn,
                ..default()
            });
            fx.wave(ground, 0.1, size * 2.2, FIRE * 1.6, 0.25);
            fx.shards(at, 7 + (size * 16.0) as u32, 2.6, 0.08 + size * 0.14, shell);
            fx.mark(Look::Splash, ground, size * 1.15, blood, 5.0);
        }
        End::Shocked => {
            fx.bit(Bit { at, life: 0.18, size: (size * 1.8, size), colour: VIOLET * 2.0, look: Look::Star, ..default() });
            fx.flash(ground, size * 2.6, VIOLET * 0.9, 0.35);
        }
        End::Burnt => {
            fx.flames(at, 3 + (size * 6.0) as u32, size * 0.8, FIRE);
            fx.smoke(at, 1 + (size * 3.0) as u32, size * 0.8, LinearRgba::new(0.03, 0.027, 0.03, 0.6));
            fx.mark(Look::Soot, ground, size * 0.9, LinearRgba::new(0.006, 0.005, 0.006, 0.85), 6.0);
        }
        End::Melts => {
            fx.mark(Look::Splash, ground, size * 1.25, LinearRgba::new(0.07, 0.30, 0.02, 0.85), 5.0);
            fx.smoke(at, 2, size * 0.7, LinearRgba::new(0.10, 0.32, 0.05, 0.4));
        }
        // it breaks a moment later
        End::Shatters => {
            fx.bit(Bit { at, life: 0.3, size: (size * 0.9, size * 1.3), colour: FROST * 0.8, ..default() });
            fx.flash(ground, size * 2.0, FROST * 0.5, 0.35);
        }
        End::Huge => {
            fx.sparks(at, 60, 4.0, colour);
            fx.wave(ground, 0.3, 3.0, colour * 2.0, 0.6);
            fx.shake = 0.6;
            fx.finale(at, colour, BOSS_DIES);
        }
    }
}

/// What its splinters look like.
fn shell_of(enemy: Enemy) -> LinearRgba {
    if enemy.hollow() { LinearRgba::new(0.48, 0.44, 0.50, 1.0) } else { LinearRgba::new(0.13, 0.075, 0.09, 1.0) }
}

fn shatter(fx: &mut Effects, size: f32, at: Vec3) {
    let ground = at.with_y(0.0);
    let shell = LinearRgba::new(0.13, 0.075, 0.09, 1.0);
    fx.shards(at, 9 + (size * 24.0) as u32, 2.2, 0.09 + size * 0.17, LinearRgba::new(0.42, 0.75, 0.95, 0.95));
    fx.shards(at, 3 + (size * 6.0) as u32, 1.6, 0.08 + size * 0.15, shell);
    fx.bit(Bit { at, life: 0.2, size: (size * 1.5, size * 0.8), colour: FROST * 1.8, look: Look::Star, ..default() });
    fx.smoke(at, 2, size * 0.9, LinearRgba::new(0.55, 0.75, 0.9, 0.3));
    fx.mark(Look::Splash, ground, size, LinearRgba::new(0.30, 0.55, 0.70, 0.45), 3.0);
}

/// The dead look different: burnt black, glowing green, or simply gone out. They get a copy of
/// their material, made once for each way.
fn dim(
    views: Query<(Entity, &CreatureView)>,
    children: Query<&Children>,
    mut worn: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut made: Local<Made>,
    mut wears: Local<HashMap<Entity, Worn>>,
    // what each part of a model wore at first
    mut own: Local<HashMap<Entity, Handle<StandardMaterial>>>,
) {
    if wears.keys().any(|e| !views.contains(*e)) {
        wears.retain(|e, _| views.contains(*e));
        own.retain(|part, _| worn.contains(*part));
    }
    for (e, view) in &views {
        let Some(d) = &view.dying else {
            // held by the stasis field it is ice for as long as that lasts
            if view.iced != wears.contains_key(&e) {
                for part in children.iter_descendants(e) {
                    let Ok(mut m) = worn.get_mut(part) else { continue };
                    if view.iced {
                        let plain = own.entry(part).or_insert_with(|| m.0.clone()).clone();
                        if let Some(ice) = tinted(&plain, Worn::Ice, &mut made, &mut materials) {
                            m.0 = ice;
                        }
                    } else if let Some(plain) = own.get(&part) {
                        m.0 = plain.clone();
                    }
                }
                if view.iced {
                    wears.insert(e, Worn::Ice);
                } else {
                    wears.remove(&e);
                }
            }
            continue;
        };
        let (after, how) = match d.end {
            End::Burnt => (0.05, Worn::Black),
            End::Melts => (0.0, Worn::Green),
            End::Shocked => (0.0, Worn::Lit),
            End::Shatters => (0.0, Worn::Ice),
            End::Huge => (BOSS_DIES * 0.6, Worn::Hot),
            _ => (0.3, Worn::Out),
        };
        if d.age < after || wears.get(&e) == Some(&how) {
            continue;
        }
        wears.insert(e, how);
        for part in children.iter_descendants(e) {
            let Ok(mut m) = worn.get_mut(part) else { continue };
            let plain = own.entry(part).or_insert_with(|| m.0.clone()).clone();
            if let Some(copy) = tinted(&plain, how, &mut made, &mut materials) {
                m.0 = copy;
            }
        }
    }
}

type Made = HashMap<(AssetId<StandardMaterial>, Worn), Handle<StandardMaterial>>;

/// A copy of a material as the dead or the frozen wear it, made once.
fn tinted(
    plain: &Handle<StandardMaterial>,
    how: Worn,
    made: &mut Made,
    materials: &mut Assets<StandardMaterial>,
) -> Option<Handle<StandardMaterial>> {
    if let Some(there) = made.get(&(plain.id(), how)) {
        return Some(there.clone());
    }
    let mut copy = materials.get(plain).cloned()?;
    match how {
        Worn::Out => copy.emissive *= 0.12,
        Worn::Black => {
            copy.base_color = Color::linear_rgb(0.015, 0.013, 0.014);
            copy.base_color_texture = None;
            copy.emissive *= 0.25;
            copy.perceptual_roughness = 1.0;
        }
        Worn::Green => {
            copy.base_color = Color::linear_rgb(0.30, 0.62, 0.16);
            copy.emissive = LinearRgba::rgb(0.012, 0.07, 0.003);
            copy.emissive_texture = None;
            copy.perceptual_roughness = 0.2;
        }
        Worn::Lit => {
            copy.emissive = LinearRgba::rgb(0.42, 0.20, 1.0) * 0.9;
            copy.emissive_texture = None;
        }
        Worn::Ice => {
            copy.base_color = Color::linear_rgb(0.50, 0.85, 1.0);
            copy.base_color_texture = None;
            copy.emissive = LinearRgba::rgb(0.05, 0.16, 0.24);
            copy.emissive_texture = None;
            copy.perceptual_roughness = 0.12;
        }
        Worn::Hot => copy.emissive *= 5.0,
    }
    let handle = materials.add(copy);
    made.insert((plain.id(), how), handle.clone());
    Some(handle)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Worn {
    Out,
    Black,
    Green,
    Lit,
    Ice,
    Hot,
}

/// Where a shot is so many seconds after its last step. `start` is where it hung in its tower, and which way
/// it pointed there.
fn on_its_way(s: &Shot, start: Option<(Vec3, Vec3)>, ahead: f32) -> Vec3 {
    let whole = s.from.distance(s.goal);
    let (way, age, speed, turned) = if s.kind == ShotKind::Rocket {
        let flown = (s.flown + 2.0 * ahead).min(1.0);
        let high = if s.high { HIGH } else { 0.15 };
        let up = 0.6 + (high - 0.6) * flown + 0.5 * (flown * PI).sin();
        // (its first step is already behind it)
        let age = (s.flown / 2.0 - DT + ahead).max(0.0);
        (world(s.at + (s.goal - s.at).unit() * (5.5 * ahead), up), age, 5.5, 5.5 * age / (0.75 * whole).clamp(0.5, 2.0))
    } else {
        let flown = (s.flown + ahead / s.time).min(1.0);
        let up = 0.6 * (1.0 - flown) + (flown * PI).sin() * (0.7 + whole * 0.32);
        (world(s.from.lerp(s.goal, flown), up), (s.flown * s.time - DT + ahead).max(0.0), 4.0, flown / 0.45)
    };
    // out of the tube the way it points, and from there to where it is going
    let Some((from, out)) = start else { return way };
    let straight = from + out * speed * age * (age / 0.12).min(1.0);
    straight.lerp(way, smooth(turned))
}

/// Rockets and bombs are the ones that hung in their tower; mines and drones have models of their own.
fn others(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut shown: ResMut<Shown>,
    models: Res<Models>,
    mut places: Query<&mut Transform, (Without<TowerView>, Without<CreatureView>)>,
    mut towers: Query<(&mut TowerView, &mut Parts)>,
    mut hung: Query<&mut Visibility>,
    spots: Query<&GlobalTransform>,
    mut fx: ResMut<Effects>,
    mut sounds: ResMut<Sounds>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let dt = time.delta_secs();
    let sim = &b.sim;
    let ahead = b.part * DT;
    let mut seen: Vec<(u32, &str, Transform)> = vec![];
    for s in sim.shots.iter().filter(|_| sim.phase == Phase::Fighting) {
        // the next tube is its own, as soon as there is one
        let tower = sim.tower(s.tower).zip(shown.towers.get(&s.tower).copied());
        let mut tower = tower.and_then(|(t, e)| Some((t, towers.get_mut(e).ok()?)));
        if !shown.flights.contains_key(&s.id)
            && let Some((t, (_, parts))) = &mut tower
        {
            let given = parts.given;
            let (tubes, ..) = parts.tubes(t.level, t.form);
            if !tubes.is_empty() {
                let tube = &tubes[given % tubes.len()];
                shown
                    .flights
                    .insert(s.id, Flight { turn: given, tube: tube.node, long: tube.long, wears: tube.wears.clone(), start: None });
                parts.given += 1;
            }
        }
        if s.flown <= 0.0 {
            continue;
        }
        let rocket = s.kind == ShotKind::Rocket;
        let mut flight = shown.flights.get_mut(&s.id);
        let big = match (s.ending(), &flight) {
            (Some(Ending::Hornets), _) => 0.8,
            (Some(Ending::Cataclysm), _) => 3.0,
            (Some(Ending::Headhunter), _) => 1.2,
            (None, Some(f)) if f.long > 0.9 => 1.8,
            _ => 1.0,
        };
        if let Some(f) = &mut flight
            && f.start.is_none()
        {
            // now it goes
            let spot = spots.get(f.tube).map_or(Transform::from_translation(world(s.from, 0.6)), |g| g.compute_transform());
            f.start = Some(spot.with_scale(Vec3::ONE));
            if let Ok(mut v) = hung.get_mut(f.tube) {
                *v = Visibility::Hidden;
            }
            if let Some((t, (view, parts))) = &mut tower {
                view.kick = view.kick.max(0.6);
                // (a tower that became better meanwhile has other tubes)
                if let Some(tube) = parts.tubes(t.level, t.form).0.iter_mut().find(|t| t.node == f.tube) {
                    tube.full = 0.0;
                    parts.next = f.turn + 1;
                }
            }
            let tip = spot.translation + spot.forward() * f.long;
            fx.bit(Bit { at: tip, life: 0.15, size: (0.24 * big, 0.1), colour: FIRE * 2.5, ..default() });
            if !rocket {
                puff(&mut fx, tip);
            }
        }
        let flight = flight.and_then(|f| Some((f.start?, f.long / 2.0)));
        let start = flight.map(|(hung, half)| (hung.translation + hung.forward() * half, *hung.forward()));
        let at = on_its_way(s, start, ahead);
        // it looks where it goes, but takes a moment to turn there
        let mut tail = at;
        if let Some((hung, half)) = flight {
            let old = shown.others.get(&s.id).and_then(|e| places.get(*e).ok()).copied();
            let from = old.map_or(hung.rotation, |t| t.rotation);
            let to = (on_its_way(s, start, ahead + 0.02) - at).normalize_or_zero();
            let look = if to == Vec3::ZERO { from } else { Quat::from_rotation_arc(from * Vec3::NEG_Z, to) * from };
            let look = from.rotate_towards(look, 11.0 * b.passes(dt));
            tail = at + look * Vec3::Z * half;
            seen.push((s.id, "", Transform::from_translation(tail).with_rotation(look)));
        }
        if !b.paused && rocket {
            // (a fast one leaves a trail, not dots)
            let last = shown.others.get(&s.id).and_then(|e| places.get(*e).ok()).map_or(tail, |t| t.translation);
            let n = (last.distance(tail) / 0.1).ceil().clamp(1.0, 2.0);
            for k in 0..n as u32 {
                let at = tail.lerp(last, k as f32 / n) + fx.any() * 0.02;
                fx.bit(Bit { at, life: 0.22, size: (0.09 * big, 0.03), colour: FIRE * 2.2, ..default() });
            }
            if fx.chance() < 0.5 {
                let at = tail + fx.any() * 0.02;
                fx.bit(Bit {
                    at,
                    life: 0.6,
                    size: (0.05 * big, 0.15 * big),
                    colour: LinearRgba::new(0.35, 0.33, 0.38, 0.35),
                    light: false,
                    ..default()
                });
            }
        }
    }
    shown.flights.retain(|id, _| sim.shots.iter().any(|s| s.id == *id));
    for m in &sim.mines {
        let t = 1.0 - (m.arming / 0.6).clamp(0.0, 1.0);
        let low = height(sim.setup.map.cell(game3_sim::hex::Hex::at(m.at)));
        let at = world(m.from.lerp(m.at, t), low + (t * PI).sin() * 0.8 + 0.5 * (1.0 - t));
        seen.push((m.id, "mine", Transform::from_translation(at).with_rotation(Quat::from_rotation_y(m.id as f32 + (1.0 - t) * 6.0))));
    }
    for d in &sim.drones {
        let at = b.at(d.id, d.at);
        let up = if d.target.is_some() { 1.1 } else { 0.75 } + (time.elapsed_secs() * 3.0 + d.id as f32).sin() * 0.03;
        let old = shown.others.get(&d.id).and_then(|e| places.get(*e).ok()).map_or(up, |t| t.translation.y);
        let up = old + (up - old) * (dt * 4.0).min(1.0);
        let look = Quat::from_rotation_y(yaw(b.way(d.id, d.way))) * Quat::from_rotation_x(-0.18);
        seen.push((d.id, "drone", Transform::from_translation(world(at, up)).with_rotation(look)));
        if d.shot
            && !b.paused
            && let Some(c) = d.target.and_then(|id| sim.creatures.iter().find(|c| c.id == id))
        {
            let to = world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.15 });
            fx.beam(vec![world(at, up), to], 0.035, CYAN * 3.0, 0.07);
            sounds.play("drone");
        }
    }
    for (id, name, place) in &seen {
        match shown.others.get(id) {
            Some(e) => {
                if let Ok(mut t) = places.get_mut(*e) {
                    *t = *place;
                }
            }
            None => {
                let mut e = commands.spawn((OnField, *place));
                if let Some(f) = shown.flights.get(id) {
                    e.insert((Mesh3d(f.wears.0.clone()), MeshMaterial3d(f.wears.1.clone())));
                } else if let Some(m) = models.get(name) {
                    e.insert(WorldAssetRoot(m.scene.clone()));
                }
                if *name == "drone" {
                    e.insert((Turning(38.0), Parts::default())).observe(find_parts);
                }
                let e = e.id();
                shown.others.insert(*id, e);
            }
        }
    }
    shown.others.retain(|id, e| {
        let there = seen.iter().any(|s| s.0 == *id);
        if !there {
            commands.entity(*e).try_despawn();
        }
        there
    });
}

/// What is heard when a wave begins: the horn for the first and the last of a level, and nothing where a
/// leader is about to roar. In an endless mission no wave is the last.
pub(crate) fn call(waves: &[Wave], wave: usize, endless: bool) -> Option<&'static str> {
    let leader = |g: &&Group| g.enemy.spec().boss || g.alpha > 1.0;
    let roar = waves.get(wave)?.0.iter().filter(leader).map(|g| g.start).min_by(f32::total_cmp);
    if wave == 0 || (wave + 1 == waves.len() && !endless) {
        roar.is_none_or(|start| start > HORN).then_some("horn")
    } else {
        roar.is_none().then_some("wave")
    }
}

/// So long the horn sounds, in seconds.
const HORN: f32 = 3.0;

/// The smoke at a mouth from which a bomb was thrown.
fn puff(fx: &mut Effects, at: Vec3) {
    for _ in 0..5 {
        let way = fx.any() * 0.4;
        fx.bit(Bit {
            at,
            speed: way + Vec3::Y * 1.2,
            life: 0.6,
            size: (0.08, 0.24),
            colour: LinearRgba::new(0.2, 0.19, 0.22, 0.45),
            light: false,
            ..default()
        });
    }
}

/// What happened, as light and sound.
fn events(
    battle: Option<ResMut<Battle>>,
    shown: Res<Shown>,
    mut views: Query<(&mut TowerView, &Parts)>,
    spots: Query<&GlobalTransform>,
    mut fx: ResMut<Effects>,
    mut sounds: ResMut<Sounds>,
) {
    let Some(mut b) = battle else { return };
    let quiet = b.demo.is_some();
    let mut play = |name| {
        if !quiet {
            sounds.play(name);
        }
    };
    for event in b.events.clone() {
        let mut muzzle = |tower: u32| {
            let t = b.sim.tower(tower)?;
            let from = shown.towers.get(&tower).and_then(|e| views.get_mut(*e).ok()).and_then(|(mut v, p)| {
                v.kick = 1.0;
                v.muzzle += 1;
                let n = p.muzzles(t.level, t.form).count().max(1);
                let m = p.muzzles(t.level, t.form).nth(v.muzzle % n)?;
                spots.get(m).ok().map(|g| g.translation())
            });
            Some((t, from.unwrap_or(world(t.at, 0.6))))
        };
        // where a hit lands: flyers are up there
        let aim = |at: Pos| {
            let up = b.sim.creatures.iter().find(|c| c.at.distance(at) < 0.12).is_some_and(|c| c.spec().flies);
            world(at, if up { HIGH } else { 0.12 })
        };
        match event {
            Event::Fired { tower, at } => {
                let Some((t, from)) = muzzle(tower) else { continue };
                match t.kind {
                    Tower::Pulse => {
                        let (colour, wide) = match t.stats.ending {
                            // it glows the more the faster it fires
                            Some(Ending::BulletStorm) => (CYAN.mix(&rgb(1.0, 0.75, 0.35), t.heat), 0.05 + 0.03 * t.heat),
                            Some(Ending::Ricochet) => (rgb(0.45, 1.0, 0.95), 0.06),
                            Some(Ending::WhiteHeat) => (rgb(1.0, 0.85, 0.60), 0.10),
                            Some(Ending::PowderKeg) => (FIRE, 0.09),
                            _ if t.level >= TOP && path(t.form) == 1 => (FIRE, 0.05),
                            _ => (CYAN, 0.05),
                        };
                        let to = aim(at);
                        fx.beam(vec![from, to], wide, colour * 3.0, 0.08);
                        fx.bit(Bit { at: from, life: 0.07, size: (0.16, 0.05), colour: colour * 3.0, ..default() });
                        fx.sparks(to, 2, 1.0, colour);
                        play("pulse");
                    }
                    Tower::Flak => {
                        let to = world(at, HIGH);
                        fx.beam(vec![from, to], 0.04, FIRE * 2.0, 0.07);
                        fx.bit(Bit { at: from, life: 0.07, size: (0.15, 0.05), colour: FIRE * 3.0, ..default() });
                        play("flak");
                    }
                    Tower::Mortar => {
                        // (a bomb that hung there makes its own)
                        if !b.sim.shots.iter().any(|s| s.tower == tower && shown.flights.contains_key(&s.id)) {
                            fx.bit(Bit { at: from, life: 0.12, size: (0.34, 0.1), colour: FIRE * 3.0, ..default() });
                            puff(&mut fx, from);
                        }
                        play("mortar");
                    }
                    // (what is seen of it is where each rocket leaves its tube)
                    Tower::Rockets => play("rocket"),
                    Tower::Toxin => {
                        fx.sparks(from, 6, 0.9, POISON);
                        play("glob");
                    }
                    Tower::Minelayer => play("lay"),
                    _ => {}
                }
            }
            Event::Bounced { from, at } => {
                let (from, to) = (aim(from), aim(at));
                fx.beam(vec![from, to], 0.05, rgb(0.45, 1.0, 0.95) * 3.0, 0.14);
                fx.bit(Bit { at: from, life: 0.16, size: (0.30, 0.05), colour: rgb(0.6, 1.0, 0.95) * 2.6, look: Look::Star, ..default() });
                fx.sparks(to, 2, 1.2, CYAN);
            }
            Event::Ray { tower, to } => {
                let Some((_, from)) = muzzle(tower) else { continue };
                let to = world(to, 0.3);
                fx.beam(vec![from, to], 0.12, CYAN * 3.5, 0.32);
                fx.bit(Bit { at: from, life: 0.15, size: (0.45, 0.1), colour: CYAN * 3.0, ..default() });
                let length = from.distance(to);
                for n in 0..(length * 3.0) as u32 {
                    let at = from.lerp(to, n as f32 / (length * 3.0));
                    let speed = fx.any() * 0.3;
                    let life = 0.3 + 0.3 * fx.chance();
                    fx.bit(Bit { at, speed, life, size: (0.05, 0.0), colour: CYAN * 2.0, ..default() });
                }
                fx.shake = fx.shake.max(0.12);
                play("rail");
            }
            Event::Arc { tower, points } => {
                let Some((_, from)) = muzzle(tower) else { continue };
                let mut last = from;
                for p in &points[1..] {
                    let to = aim(*p);
                    fx.bolt(last, to, 0.06, VIOLET * 3.5, 0.16);
                    fx.sparks(to, 3, 1.2, VIOLET);
                    last = to;
                }
                play("tesla");
            }
            Event::Burst { at, high, radius, harm, by } => {
                let at = world(at, if high { HIGH } else { 0.05 });
                match by {
                    Some(Ending::Earthshaker) => {
                        // the ground itself jumps, in rings
                        for (from, time) in [(0.2, 0.45), (0.6, 0.7), (1.0, 0.95)] {
                            fx.wave(at, from, radius * 1.25, EMBER * 2.4, time);
                        }
                        fx.shards(at, 22, 2.8, 0.16, LinearRgba::new(0.30, 0.24, 0.22, 0.95));
                        fx.shake = fx.shake.max(0.45);
                    }
                    Some(Ending::BunkerBuster) => {
                        fx.beam(vec![at + Vec3::Y * 2.6, at], 0.22, rgb(1.0, 0.85, 0.5) * 2.4, 0.22);
                        fx.shards(at, 14, 3.6, 0.12, LinearRgba::new(0.55, 0.45, 0.25, 0.95));
                    }
                    Some(Ending::Cataclysm) => {
                        // a pillar with a cap on it, and light over half the field
                        fx.beam(vec![at, at + Vec3::Y * 2.8], 0.8, FIRE * 1.6, 0.7);
                        fx.explosion(at + Vec3::Y * 2.2, radius * 0.6, EMBER);
                        fx.flames(at, 14, radius * 0.9, FIRE);
                        fx.wave(at, 0.3, radius * 2.2, VIOLET * 2.4, 0.8);
                        fx.flash(at, radius * 4.0, FIRE * 0.9, 0.5);
                        fx.shake = fx.shake.max(0.9);
                    }
                    Some(Ending::Headhunter) => {
                        fx.wave(at, radius * 1.8, 0.1, ROSE * 2.6, 0.3);
                    }
                    _ => {}
                }
                fx.explosion(at, radius.max(0.35), if harm == Harm::Toxin { POISON } else { FIRE });
                if radius > 1.05 {
                    fx.shake = fx.shake.max(0.25);
                    play("burst_big");
                } else if !high {
                    play("burst");
                }
            }
            Event::Frozen { at, radius } => {
                fx.wave(world(at, 0.05), 0.2, radius, FROST * 3.0, 0.5);
                for _ in 0..26 {
                    let way = fx.any();
                    let at = world(at, 0.2) + Vec3::new(way.x, 0.0, way.z) * radius * 0.7;
                    fx.bit(Bit { at, speed: Vec3::Y * 0.5, life: 0.8, size: (0.09, 0.0), colour: FROST * 1.6, ..default() });
                }
                play("freeze");
            }
            Event::Healed { at } => {
                fx.wave(world(at, 0.1), 0.1, 1.2, HEAL * 1.2, 0.6);
            }
            Event::Shielded { at, radius } => {
                for from in [0.1, 0.5] {
                    fx.wave(world(at, 0.1), from, radius, ROSE * 3.0, 0.7);
                }
                fx.flash(world(at, 0.1), radius * 1.6, ROSE * 1.1, 0.7);
                play("shield");
            }
            Event::Drained { tower, from } => {
                if let Some(t) = b.sim.tower(tower) {
                    let (low, high) = (world(t.at, 0.55), world(from, HIGH));
                    fx.bolt(low, high, 0.07, ROSE * 2.6, 0.35);
                    fx.beam(vec![low, high], 0.16, ROSE * 1.2, 0.9);
                    fx.wave(world(t.at, 0.08), 0.9, 0.1, ROSE * 2.4, 0.6);
                    for _ in 0..10 {
                        let at = low + fx.any() * 0.25;
                        fx.bit(Bit { at, speed: (high - at) * 2.0, life: 0.5, size: (0.09, 0.03), colour: CYAN * 1.8, ..default() });
                    }
                }
                play("drain");
            }
            Event::Rose { at } => {
                // splinters fly up, and a light comes on under it
                let foot = world(at, 0.06);
                fx.shards(foot + Vec3::Y * 0.1, 10, 1.8, 0.10, LinearRgba::new(0.75, 0.28, 0.50, 0.95));
                fx.wave(foot, 0.75, 0.05, ROSE * 2.4, 0.9);
                fx.flash(foot, 1.3, ROSE * 0.9, 1.4);
                fx.beam(vec![foot, foot + Vec3::Y * 1.1], 0.16, ROSE * 1.3, 1.0);
                play("rise");
            }
            Event::Shed { at } => {
                let at = world(at, 0.8);
                fx.shards(at, 34, 3.4, 0.24, LinearRgba::new(0.75, 0.28, 0.50, 0.95));
                fx.explosion(at, 0.9, ROSE);
                fx.wave(at.with_y(0.05), 0.3, 2.6, ROSE * 2.4, 0.5);
                fx.shake = fx.shake.max(0.7);
                play("shed");
            }
            Event::Closed { at, closed } => {
                let (from, to) = if closed { (3.2, 0.7) } else { (0.7, 3.2) };
                fx.wave(world(at, 0.1), from, to, ROSE * 2.6, 0.6);
                fx.flash(world(at, 0.1), 3.0, ROSE * 0.8, 0.5);
                fx.shake = fx.shake.max(0.4);
                play(if closed { "close" } else { "shed" });
            }
            Event::Died { enemy, .. } => {
                play(if enemy.spec().boss {
                    "die_big"
                } else if enemy.hollow() {
                    "die_glass"
                } else {
                    "die"
                });
                play("gather");
            }
            Event::Leaked { bite, .. } => {
                let at = world(b.sim.setup.map.reactor.centre(), 0.4);
                fx.explosion(at, 0.7, LinearRgba::rgb(1.0, 0.08, 0.05));
                fx.shake = fx.shake.max(0.3 + 0.04 * bite as f32);
                b.hurt = 0.6;
                play("leak");
            }
            Event::Stamp { at, radius } => {
                fx.wave(world(at, 0.05), 0.2, radius, EMBER * 3.0, 0.5);
                fx.shake = 0.7;
                play("stamp");
            }
            Event::Power { power, at, radius } => {
                let ground = world(at, 0.05);
                let heart = world(b.sim.setup.map.reactor.centre(), 0.1);
                match power {
                    Power::Lance => {
                        // it is seen coming: a thin line down from the sky, and a ring that closes
                        fx.beam(vec![ground + Vec3::Y * 16.0, ground], 0.06, CYAN * 2.0, 0.6);
                        fx.wave(ground, radius * 2.4, radius * 0.6, CYAN * 2.4, 0.55);
                        fx.flash(ground, radius * 1.2, CYAN * 0.7, 0.6);
                        play("lance_call");
                    }
                    Power::Stasis => {
                        fx.wave(ground, 0.2, radius, FROST * 3.0, 0.45);
                        fx.wave(ground, radius * 1.06, radius, FROST * 2.6, power.time(1) + 1.2);
                        fx.flash(ground, radius * 1.5, FROST * 0.9, 1.6);
                        fx.mark(Look::Splash, ground, radius * 1.25, LinearRgba::new(0.30, 0.55, 0.70, 0.5), 5.0);
                        for _ in 0..46 {
                            let way = fx.any();
                            let at = ground + Vec3::new(way.x, 0.15, way.z) * radius * 0.8;
                            let life = fx.between(0.7, 1.8);
                            fx.bit(Bit {
                                at,
                                speed: Vec3::Y * 0.35,
                                life,
                                size: (0.10, 0.0),
                                colour: FROST * 1.6,
                                look: Look::Star,
                                ..default()
                            });
                        }
                        play("stasis");
                    }
                    Power::Surge => {
                        // one bolt from the reactor to each tower, so that it is plain what gets the power
                        fx.wave(heart, 0.2, 3.0, SURGE * 2.4, 0.6);
                        fx.flash(heart, 4.0, SURGE * 0.9, 0.7);
                        for t in &b.sim.towers {
                            let to = world(t.at, 0.45);
                            fx.bolt(heart + Vec3::Y * 0.6, to, 0.09, SURGE * 2.6, 0.5);
                            fx.wave(world(t.at, 0.08), 0.1, 0.8, SURGE * 2.4, 0.5);
                            fx.sparks(to, 8, 1.4, SURGE);
                        }
                        fx.shake = fx.shake.max(0.3);
                        play("surge");
                    }
                    Power::Aegis => {
                        fx.wave(heart, 0.2, 2.2, VIOLET * 3.0, 0.6);
                        fx.flash(heart, 3.0, VIOLET * 1.2, 0.7);
                        play("aegis");
                    }
                }
            }
            Event::Struck { at, radius } => {
                let ground = world(at, 0.05);
                let sky = ground + Vec3::Y * 18.0;
                fx.beam(vec![sky, ground], radius * 1.5, CYAN * 1.3, 0.55);
                fx.beam(vec![sky, ground], radius * 0.6, rgb(0.7, 0.95, 1.0) * 2.4, 0.4);
                fx.explosion(ground + Vec3::Y * 0.15, radius * 1.25, CYAN);
                fx.flames(ground, 8, radius * 0.9, FIRE);
                fx.wave(ground, 0.2, radius * 2.6, CYAN * 2.6, 0.5);
                fx.flash(ground, radius * 4.5, CYAN * 1.0, 0.5);
                fx.shake = 0.9;
                play("lance");
            }
            Event::Warded => {
                let heart = world(b.sim.setup.map.reactor.centre(), 0.4);
                fx.explosion(heart + Vec3::Y * 0.3, 0.6, VIOLET);
                play("ward");
            }
            Event::Gathered { tower, .. } => {
                if let Some(t) = b.sim.tower(tower) {
                    fx.ember(world(t.at, 0.5), 7);
                }
            }
            Event::WaveStarted(wave) => {
                if let Some(name) = call(&b.sim.setup.waves, wave, b.record.is_some()) {
                    play(name);
                }
            }
            Event::Boss(kind, alpha) => {
                b.boss = Some((kind, alpha, 3.2));
                play("boss");
            }
            Event::WaveCleared { .. } | Event::Won => {}
            Event::Lost => {
                let at = world(b.sim.setup.map.reactor.centre(), 0.3);
                fx.explosion(at, 2.2, CYAN);
                fx.wave(at, 0.3, 7.0, CYAN * 3.0, 1.2);
                fx.shake = 1.3;
                play("burst_big");
            }
        }
    }
}

/// What goes on all the time: beams, flames, clouds, health.
fn draw(
    battle: Option<Res<Battle>>,
    shown: Res<Shown>,
    views: Query<&Parts, With<TowerView>>,
    spots: Query<&GlobalTransform>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    mut sounds: ResMut<Sounds>,
    progress: Res<Progress>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let (sim, now, dt) = (&b.sim, time.elapsed_secs(), time.delta_secs());
    let going = !b.paused && sim.phase == Phase::Fighting;
    let map = &sim.setup.map;
    let shadow = |size: f32| (size, LinearRgba::new(0.0, 0.0, 0.0, if progress.settings.shadows { 0.25 } else { 0.5 }));

    // the reactor's light, and the entrances'
    let heart = world(map.reactor.centre(), 0.03);
    fx.home = heart;
    let hurt = b.hurt / 0.6;
    let beat = 0.75 + 0.25 * (now * 2.0).sin();
    let mix = CYAN * (0.35 * beat * (1.0 - hurt)) + LinearRgba::rgb(1.0, 0.05, 0.03) * hurt;
    canvas.pool(true, heart, 1.5, mix.with_alpha(1.0));
    if sim.aegis > 0.0 {
        // a dome, drawn as rings that get smaller towards its top
        let left = (sim.aegis * 1.5).min(1.0) * if sim.aegis < 2.0 { 0.6 + 0.4 * (now * 14.0).sin() } else { 1.0 };
        for k in 0..7 {
            let up = (k as f32 / 7.0 + now * 0.10).fract() * PI / 2.0;
            let light = VIOLET * (0.9 * left * (1.0 - up / PI * 1.6));
            canvas.ring(true, heart + Vec3::Y * (0.1 + up.sin() * 1.15), 1.25 * up.cos(), 0.07, light);
        }
        canvas.ring(true, heart + Vec3::Y * 0.12, 1.3, 0.16, VIOLET * 1.8 * left);
        canvas.pool(true, heart + Vec3::Y * 0.1, 1.9, VIOLET * 0.5 * left);
    }
    canvas.pool(false, world(middle_of_reactor(map), 0.012), 1.75, LinearRgba::new(0.0, 0.0, 0.0, 0.6));
    let theirs = if b.sector() >= game3_sim::levels::DEEP { ROSE } else { EMBER };
    for e in &map.entrances {
        canvas.pool(false, world(deep(map, *e), 0.012), 2.0, LinearRgba::new(0.0, 0.0, 0.0, 0.7));
        let t = (now * 0.5).fract();
        canvas.ring(true, world(e.centre(), -0.1), 0.5 * t + 0.1, 0.08, theirs * (1.0 - t));
        canvas.pool(true, world(e.centre(), -0.1), 0.8, theirs * 0.35);
    }
    let crystal = BIOMES[b.sector()].crystal;
    for (i, cell) in map.cells.iter().enumerate() {
        if *cell == Cell::Crystal {
            canvas.pool(true, world(game3_sim::map::hex_of(i).centre(), 0.18), 1.0, crystal * (0.28 + 0.06 * (now * 1.3 + i as f32).sin()));
        }
    }

    for t in &sim.towers {
        let at = world(t.at, height(map.cell(t.hex)) + 0.01);
        let (size, dark) = shadow(0.62);
        canvas.pool(false, at, size, dark);
        let muzzle = shown
            .towers
            .get(&t.id)
            .and_then(|e| views.get(*e).ok())
            .and_then(|p| p.muzzles(t.level, t.form).next())
            .and_then(|m| spots.get(m).ok())
            .map_or(at + Vec3::Y * 0.6, |g| g.translation());
        // its level, as marks at its foot
        let lamp = match t.level {
            LAST.. => rgb(1.4, 0.22, 0.42),
            TOP => rgb(1.0, 0.62, 0.12),
            _ => rgb(0.2, 0.9, 1.0),
        };
        for n in 0..t.level {
            let off = (f32::from(n) - f32::from(t.level - 1) / 2.0) * 0.17;
            let mark = at + Vec3::new(off, 0.05, 0.47);
            canvas.bar(mark, 0.13, 0.085, 0.0, 1.0, LinearRgba::new(0.01, 0.01, 0.02, 0.8));
            canvas.bar(mark, 0.095, 0.05, 0.0, 1.0, lamp);
        }
        if sim.surge > 0.0 {
            let beat = 0.7 + 0.3 * (now * 16.0 + t.id as f32).sin();
            let left = sim.surge.min(1.0);
            canvas.pool(true, at + Vec3::Y * 0.03, 1.5, SURGE * 0.55 * beat * left);
            let run = (now * 1.8 + t.id as f32 * 0.3).fract();
            canvas.hex(true, at + Vec3::Y * (0.05 + run * 0.7), 0.54 - 0.12 * run, 0.06, SURGE * 2.0 * (1.0 - run) * left);
            if going && fx.chance() < dt * 7.0 {
                let off = fx.any() * 0.3;
                fx.bit(Bit {
                    at: at + off.with_y(0.3),
                    speed: Vec3::Y * 1.3,
                    life: 0.5,
                    size: (0.07, 0.0),
                    colour: SURGE * 2.0,
                    ..default()
                });
            }
        }
        if t.out > 0.0 {
            // its lights are out, and a ring that shrinks says for how long
            canvas.spot(false, at + Vec3::new(0.0, 0.95, 0.55), 0.85, LinearRgba::new(0.0, 0.0, 0.0, 0.8));
            let blink = if (now * 6.0 + t.id as f32).sin() > 0.0 { 1.8 } else { 0.8 };
            canvas.hex(true, at + Vec3::Y * 0.10, 0.44 + 0.12 * t.out.min(2.5), 0.07, theirs * blink);
            continue;
        }
        match t.kind {
            Tower::Laser => {
                for (n, id) in t.on.iter().enumerate() {
                    let Some(c) = sim.creatures.iter().find(|c| c.id == *id) else { continue };
                    let to = world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.14 });
                    // a prism has a face for each beam
                    let own = shown.towers.get(&t.id).and_then(|e| views.get(*e).ok()).and_then(|p| p.muzzles(t.level, t.form).nth(n));
                    let muzzle = own.and_then(|m| spots.get(m).ok()).map_or(muzzle, |g| g.translation());
                    let hot = LinearRgba::rgb(1.0, 0.16, 0.5) * (0.8 + 0.4 * t.heat);
                    let flicker = 0.9 + 0.1 * (now * 40.0).sin();
                    canvas.line(true, muzzle, to, 0.05 + 0.11 * t.heat, hot * 1.4 * flicker, hot * 1.4 * flicker);
                    canvas.line(true, muzzle, to, 0.025 + 0.02 * t.heat, LinearRgba::WHITE * 2.5, LinearRgba::WHITE * 2.5);
                    canvas.spot(true, to, 0.12 + 0.18 * t.heat, hot * 2.0);
                    canvas.spot(true, muzzle, 0.12, hot * 2.0);
                    if going && fx.chance() < dt * 25.0 {
                        fx.sparks(to, 1, 1.1, hot);
                    }
                }
                if !t.on.is_empty() && going && b.demo.is_none() {
                    sounds.play("beam");
                }
            }
            Tower::Flamer if t.wall.is_some() || !t.on.is_empty() => {
                if !going {
                    continue;
                }
                if b.demo.is_none() {
                    sounds.play("flame");
                }
                let blue = t.stats.ending == Some(Ending::BlueFlame);
                let flame = if blue { BLUE } else { FIRE };
                let own = |n| {
                    let e = shown.towers.get(&t.id)?;
                    let m = views.get(*e).ok()?.muzzles(t.level, t.form).nth(n)?;
                    spots.get(m).ok().map(|g| g.translation())
                };
                for (n, (wall, way)) in t.wall.into_iter().chain(t.second_wall).enumerate() {
                    // (the nearer burner feeds the nearer wall)
                    let muzzle = if t.second_wall.is_some() { own(1 - n).unwrap_or(muzzle) } else { muzzle };
                    // a low stream that feeds it, and the wall from one side of the way to the other
                    let foot = world(wall, height(map.cell(game3_sim::hex::Hex::at(wall))) + 0.03);
                    let across = Vec3::new(way.across().x, 0.0, way.across().y);
                    canvas.line(
                        true,
                        muzzle,
                        foot.with_y(foot.y + 0.1),
                        0.05,
                        if blue { rgb(0.7, 1.2, 2.2) } else { rgb(1.6, 1.0, 0.45) },
                        flame * 0.8,
                    );
                    if fx.chance() < dt * 22.0 {
                        fx.breath(muzzle, foot + Vec3::Y * 0.1 - muzzle, 0.12, 1, blue);
                    }
                    for _ in 0..((dt * 42.0 + fx.chance()) as u32).min(6) {
                        let (side, deep) = (fx.chance() - 0.5, (fx.chance() - 0.5) * 0.22);
                        let size = 0.36 + 0.2 * fx.chance() - side.abs() * 0.22;
                        let at = foot + across * side * 1.05 + Vec3::new(way.x, 0.0, way.y) * deep;
                        if blue { fx.blue_lick(at, size * 1.25) } else { fx.lick(at, size) }
                    }
                    let flicker = 0.8 + 0.2 * (now * 17.0 + t.id as f32).sin() * (now * 7.3).cos();
                    canvas.pool(true, foot + Vec3::Y * 0.02, 1.1, flame * 0.55 * flicker);
                    if fx.chance() < dt * 5.0 {
                        let at = foot + across * (fx.chance() - 0.5) + Vec3::Y * 0.3;
                        fx.sparks(at, 1, 0.8, flame);
                    }
                }
                if t.wall.is_some() {
                    continue;
                }
                let n = ((dt * 110.0 + fx.chance()) as u32).min(6);
                let flicker = 0.75 + 0.25 * (now * 31.0 + t.id as f32 * 2.0).sin();
                if t.stats.count == 3 {
                    for _ in 0..n * 2 {
                        let a = fx.chance() * TAU;
                        let way = Vec3::new(a.cos(), -0.12, a.sin());
                        fx.breath(at + Vec3::Y * 0.4 + way * 0.25, way * (t.stats.range - 0.2), 0.10, 1, false);
                    }
                    canvas.pool(true, at + Vec3::Y * 0.03, t.stats.range * 1.2, FIRE * 0.35 * flicker);
                } else {
                    let ahead = Vec3::new(t.way.x, 0.0, t.way.y);
                    let way = ahead * (t.stats.range - 0.3) - Vec3::Y * (muzzle.y - at.y - 0.12);
                    fx.breath(muzzle, way, t.stats.radius * 0.42, n, false);
                    // out of the mouth it is a jet, too hot to have a colour
                    let hot = rgb(2.6, 2.0, 1.1) * flicker;
                    canvas.line(true, muzzle, muzzle + way * 0.30, 0.075, hot, FIRE * 0.5);
                    canvas.spot(true, muzzle, 0.13, rgb(1.6, 1.1, 0.5) * flicker);
                    canvas.pool(true, at + ahead * t.stats.range * 0.65 + Vec3::Y * 0.02, t.stats.range * 0.75, FIRE * 0.4 * flicker);
                }
                // some of it stays on the ground and burns on for a while
                if fx.chance() < dt * 7.0 {
                    let side = if t.stats.count == 3 { TAU * fx.chance() } else { (fx.chance() - 0.5) * t.stats.radius * 1.3 };
                    let way = t.way.unit();
                    let way = Pos::new(way.x * side.cos() - way.y * side.sin(), way.x * side.sin() + way.y * side.cos());
                    let spot = t.at + way * t.stats.range * (0.45 + 0.5 * fx.chance());
                    let hex = game3_sim::hex::Hex::at(spot);
                    if sim.tower_at(hex).is_none() && map.cell(hex).is_some_and(|c| c != Cell::Rock) {
                        fx.kindle(world(spot, height(map.cell(hex)) + 0.02));
                    }
                }
            }
            Tower::Cryo => {
                // a long winter is everywhere: it snows on all of the map
                let winter = t.stats.range >= EVERYWHERE;
                if winter && going {
                    for _ in 0..((dt * 46.0 + fx.chance()) as u32).min(4) {
                        let hex = game3_sim::map::hex_of((fx.chance() * map.cells.len() as f32) as usize);
                        let off = fx.any();
                        let at = world(hex.centre(), 1.5 + off.y * 0.4) + Vec3::new(off.x, 0.0, off.z) * 0.5;
                        let speed = Vec3::new(0.35 + off.z * 0.2, -0.75, 0.12);
                        fx.bit(Bit { at, speed, drag: 0.0, life: 1.9, size: (0.035, 0.03), colour: FROST * 1.2, ..default() });
                    }
                }
                let range = if winter { 2.2 } else { t.stats.range };
                let cold = if t.on.is_empty() { 0.10 } else { 0.24 };
                let t1 = (now * 0.6 + t.id as f32 * 0.3).fract();
                canvas.ring(true, at + Vec3::Y * 0.02, range * t1, 0.12, FROST * cold * 2.5 * (1.0 - t1));
                canvas.pool(true, at + Vec3::Y * 0.02, range * 1.15, FROST * cold * 0.5);
                if !t.on.is_empty() && going && fx.chance() < dt * 14.0 {
                    let way = fx.any();
                    let at = at + Vec3::new(way.x, 0.1, way.z) * range * 0.7;
                    fx.bit(Bit { at, speed: Vec3::Y * 0.3, life: 0.9, size: (0.06, 0.0), colour: FROST * 1.4, ..default() });
                }
            }
            Tower::Relay => {
                // light that runs out along its arms
                for n in t.hex.neighbours() {
                    let out = (world(n.centre(), 0.0) - world(t.hex.centre(), 0.0)).normalize_or_zero();
                    let part = (now * 1.4).fract();
                    let colour = rgb(1.3, 0.85, 0.2) * (part * std::f32::consts::PI).sin();
                    canvas.pool(true, at + out * (0.12 + 0.34 * part) + Vec3::Y * 0.08, 0.10, colour);
                }
                for n in t.hex.neighbours() {
                    if let Some(o) = sim.tower_at(n).filter(|o| o.kind != Tower::Relay) {
                        let to = world(o.at, height(map.cell(o.hex)) + 0.03);
                        let from = at + Vec3::Y * 0.03;
                        let part = (now * 1.2 + t.id as f32 * 0.37).fract();
                        canvas.strip(true, from, to, 0.05, rgb(0.5, 0.33, 0.05), rgb(0.5, 0.33, 0.05));
                        canvas.pool(true, from.lerp(to, part), 0.12, rgb(1.6, 1.0, 0.2));
                        // arrows that rise over whoever is made stronger
                        for k in 0..2 {
                            let part = (now * 0.7 + o.id as f32 * 0.37 + k as f32 * 0.5).fract();
                            let tip = to + Vec3::new(0.0, 0.75 + 0.60 * part, -0.05);
                            let gold = rgb(2.6, 1.6, 0.25) * (part * std::f32::consts::PI).sin();
                            for x in [-0.17, 0.17] {
                                canvas.line(true, tip + Vec3::new(x, -0.24, 0.06), tip, 0.10, gold, gold);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    for z in &sim.zones {
        let at = world(z.at, height(map.cell(game3_sim::hex::Hex::at(z.at))) + 0.03);
        let part = (z.left / z.whole).clamp(0.0, 1.0);
        let strong = (part * 4.0).min(1.0) * ((1.0 - part) * 8.0).min(1.0);
        let fire = z.harm == Harm::Fire;
        let colour = if fire { FIRE } else { POISON };
        canvas.pool(true, at, z.radius * 1.2, colour * 0.35 * strong);
        if going && fx.chance() < dt * 26.0 * z.radius {
            let way = fx.any();
            let at = at + Vec3::new(way.x, 0.0, way.z) * z.radius * 0.75;
            if fire {
                fx.lick(at, 0.30);
            } else {
                fx.bit(Bit {
                    at,
                    speed: Vec3::Y * 0.25 + way * 0.1,
                    life: 1.0,
                    size: (0.18, 0.38),
                    colour: LinearRgba::new(0.12, 0.36, 0.05, 0.34),
                    light: false,
                    ..default()
                });
            }
        }
    }

    // what is still in the air when it is all over is not left hanging there
    for s in sim.shots.iter().filter(|s| s.kind != ShotKind::Rocket && sim.phase == Phase::Fighting) {
        canvas.pool(false, world(s.at, 0.02), 0.13, LinearRgba::new(0.0, 0.0, 0.0, 0.4));
        if shown.flights.contains_key(&s.id) {
            continue;
        }
        let far = s.from.distance(s.goal);
        let up = 0.6 * (1.0 - s.flown) + (s.flown * PI).sin() * (0.7 + far * 0.32);
        let at = world(s.at, up);
        match s.kind {
            ShotKind::Glob => {
                canvas.spot(false, at, 0.15, LinearRgba::new(0.14, 0.5, 0.04, 1.0));
                canvas.spot(true, at, 0.26, POISON * 0.9);
            }
            _ => {
                let size = if s.kind == ShotKind::Shell { 0.13 } else { 0.08 };
                canvas.spot(true, at, size * 2.0, FIRE * 1.3);
                canvas.spot(false, at, size, LinearRgba::new(0.02, 0.02, 0.03, 1.0));
                if going && fx.chance() < dt * 40.0 {
                    fx.bit(Bit { at, life: 0.35, size: (0.07, 0.02), colour: FIRE * 1.2, ..default() });
                }
            }
        }
    }
    for m in sim.mines.iter().filter(|m| m.arming <= 0.0) {
        let blink = ((now * 1.4 + m.id as f32 * 0.3).fract() < 0.25) as u8 as f32;
        canvas.spot(true, world(m.at, 0.06), 0.1, LinearRgba::rgb(1.0, 0.1, 0.05) * (0.3 + 1.4 * blink));
    }

    for c in sim.creatures.iter().filter(|c| !c.under && c.health > 0.0) {
        let spec = c.spec();
        let ground = height(map.cell(c.here));
        let at = b.at(c.id, c.at);
        let (size, dark) = shadow(c.size() * 1.25 + 0.08);
        let low = if spec.flies { 0.14 } else { ground + 0.02 };
        canvas.pool(false, world(at, low), size, dark);
        let body = if spec.flies { HIGH } else { 0.16 };
        if c.boss() {
            // whoever leads them stands in a light of its own
            let beat = 0.75 + 0.25 * (now * 3.0).sin();
            canvas.pool(true, world(at, low + 0.012), c.size() * 1.5 + 0.35, rgb(1.0, 0.07, 0.03) * (0.55 * beat));
            canvas.ring(true, world(at, low + 0.014), c.size() * 0.95 + 0.2, 0.06, rgb(1.0, 0.10, 0.04) * (1.5 * beat));
        }
        if c.brittle_time > 0.0 {
            // cracked: everything hits it harder
            canvas.ring(true, world(at, low + 0.016), c.size() * 0.7 + 0.12, 0.07, rgb(0.9, 0.55, 1.6));
            canvas.decal(true, Look::Star, world(at, low + 0.018), c.size() + 0.3, c.id as f32, rgb(0.9, 0.55, 1.6));
        }
        // what ails it
        if c.slow > 0.02 {
            canvas.pool(true, world(at, low + 0.01), c.size() + 0.22, FROST * 0.5 * c.slow.min(1.0));
        }
        if c.stun > 0.0 && c.slow >= 0.6 {
            // held fast: needles of ice stand round it, and it melts free
            let left = (c.stun * 2.5).min(1.0);
            let foot = world(at, if spec.flies { HIGH - 0.15 } else { low.max(0.0) });
            for k in 0..5 {
                let a = (k as f32 + (c.id as f32 * 0.618).fract()) * TAU / 5.0;
                let way = Vec3::new(a.cos(), 0.0, a.sin());
                let tall = c.size() * (0.55 + 0.3 * ((c.id * 7 + k * 3) % 5) as f32 / 4.0) * left;
                let from = foot + way * c.size() * 0.42;
                canvas.ray(from, from + (way * 0.35 + Vec3::Y) * tall, 0.16 * left, FROST * 1.6);
            }
            canvas.pool(true, foot + Vec3::Y * 0.02, c.size() * 1.5 + 0.2, FROST * 0.55 * left);
        }
        if going {
            if c.burn_time > 0.0 && fx.chance() < dt * 12.0 {
                let at = world(at, body) + fx.any() * c.size() * 0.6;
                fx.bit(Bit { at, speed: Vec3::Y * 0.8, life: 0.35, size: (0.12, 0.02), colour: FIRE * 1.6, ..default() });
            }
            if c.poison_time > 0.0 && fx.chance() < dt * 9.0 {
                let at = world(at, body) + fx.any() * c.size() * 0.6;
                fx.bit(Bit { at, speed: Vec3::Y * 0.5, life: 0.5, size: (0.08, 0.02), colour: POISON * 0.9, ..default() });
            }
            if c.stun > 0.0 && fx.chance() < dt * 10.0 {
                let at = world(at, body + 0.15) + fx.any() * c.size() * 0.7;
                fx.bit(Bit { at, life: 0.15, size: (0.07, 0.02), colour: VIOLET * 3.0, ..default() });
            }
        }
        if c.shield > 0.0 || c.closed {
            // a skin of light: a rim, and bands that run up it
            let size = c.size() * if c.boss() { 1.7 } else { 1.15 } + 0.08;
            let full = if c.closed { 1.0 } else { (c.shield / (c.most * 0.30)).clamp(0.25, 1.0) };
            let foot = world(at, if spec.flies { HIGH - size * 0.5 } else { low.max(0.0) + 0.03 });
            let up = (now * 0.4 + c.id as f32 * 0.37).fract() * PI / 2.0;
            canvas.ring(true, foot + Vec3::Y * up.sin() * size * 1.2, size * up.cos(), 0.04, ROSE * (1.2 * full * (1.0 - up / PI * 1.8)));
            canvas.ring(true, foot, size, 0.07, ROSE * 1.3 * full);
            canvas.pool(true, foot, size * 1.3, ROSE * 0.30 * full);
        }
        if c.kind == Enemy::Warden {
            canvas.pool(true, world(at, low + 0.01), 1.1, ROSE * 0.16);
        }
        if c.kind == Enemy::Mender {
            canvas.pool(true, world(at, low + 0.01), 1.0, HEAL * 0.16);
        }
        if b.demo.is_none() && (c.health < c.most || c.boss()) {
            let part = (c.health / c.most).clamp(0.0, 1.0);
            let wide = if c.boss() { 1.3 } else { 0.3 + c.size() * 0.55 };
            let tall = if c.boss() { 0.13 } else { 0.075 };
            let over = world(at, body + 0.32 + c.size() * if c.boss() { 1.5 } else { 0.7 });
            let colour = if part > 0.5 { rgb(1.0, 0.5, 0.08) } else { rgb(1.0, 0.12, 0.05) };
            canvas.bar(over, wide + 0.05, tall + 0.05, 0.0, 1.0, LinearRgba::new(0.01, 0.01, 0.02, 0.85));
            canvas.bar(over, wide, tall, 0.0, part, colour);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Shown>()
        .add_systems(Update, (furnish, towers, turning, creatures, dim, others, events, draw).chain().after(Advance));
}
