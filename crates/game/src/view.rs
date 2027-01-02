//! Shows the mission: towers, creatures and all that flies between them.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::f32::consts::{PI, TAU};

use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Ending, Enemy, Harm, LAST, TOP, Tower, end, path};
use game3_sim::map::Cell;
use game3_sim::powers::Power;
use game3_sim::sim::{Breed, Built, DT, Event, Group, Phase, RISING, Shot, ShotKind, Wave};

use crate::aim::{self, Arm, FLIES, Mount, Muzzle};
use crate::battle::{Advance, Battle};
use crate::board::{BIOMES, OnField, deep, den, height, into_ground, middle_of_reactor, on_map, world};
use crate::breech::Breeches;
use crate::canvas::{Canvas, Look};
use crate::corpses::{self, Dead, Death, Wardrobe, Worn};
use crate::dress;
use crate::effects::*;
use crate::fire::{self, Landed, Make, minelayer::Laid, smoke::Trail};
use crate::models::{Models, stride};
use crate::pearl;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::strike;

/// How high flyers fly; the models have it built in.
pub const HIGH: f32 = 0.9;

#[derive(Resource, Default)]
pub(crate) struct Shown {
    pub(crate) towers: HashMap<u32, Entity>,
    creatures: HashMap<u32, Entity>,
    pub(crate) others: HashMap<u32, Entity>,
    /// Shots that are a rocket or a bomb from the model of their tower.
    flights: HashMap<u32, Flight>,
    /// What they leave behind them in the air, which is there longer than they are.
    trails: HashMap<u32, Trail>,
    mines: HashMap<u32, Laid>,
    /// Those that are gone since the last step.
    landed: Vec<Landed>,
    /// Where shots and mines left their tower, and which way.
    pub(crate) starts: HashMap<u32, (Vec3, Vec3)>,
    battle: u32,
}

impl Shown {
    /// All that stands, walks and flies there, to be taken away.
    pub(crate) fn all(&self) -> Vec<Entity> {
        [&self.towers, &self.creatures, &self.others].into_iter().flat_map(|m| m.values().copied()).collect()
    }

    /// Which parts of a tower are seen that not all of its kind have.
    #[cfg(test)]
    pub(crate) fn worn(&self, world: &World, tower: u32) -> Vec<Entity> {
        let parts = self.towers.get(&tower).and_then(|e| world.get::<Parts>(*e));
        let steps = parts.into_iter().flat_map(|p| p.steps.iter().map(|s| s.0));
        steps.filter(|e| world.get::<Visibility>(*e) == Some(&Visibility::Inherited)).collect()
    }
}

#[derive(Component)]
pub(crate) struct TowerView {
    level: u8,
    form: u8,
    pub(crate) kick: f32,
    age: f32,
    turn: f32,
}

/// The named points found in a tower's model.
#[derive(Component, Default)]
pub(crate) struct Parts {
    spins: Vec<Entity>,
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
    pub(crate) rest: Transform,
    /// Where it is in the world, in the picture that is drawn now.
    pub(crate) now: Transform,
    /// From its tail to its tip.
    long: f32,
    pub(crate) wears: (Handle<Mesh>, Handle<StandardMaterial>),
    /// What wears it: while it is loaded, only the part of it that is out of its breech.
    pub(crate) body: Entity,
    /// From 0, when it has just been fired, to 1, when there is another one.
    pub(crate) full: f32,
}

/// A shot that has left its tube, or is about to.
struct Flight {
    make: Make,
    turn: usize,
    /// What it hung in, if it was seen before it flew.
    tube: Option<Entity>,
    size: f32,
    long: f32,
    /// How long it has flown, and where to.
    age: f32,
    goal: Pos,
    high: bool,
    way: Vec3,
    wears: (Handle<Mesh>, Handle<StandardMaterial>),
    /// Where it hung, once it is gone from there.
    start: Option<Transform>,
}

/// When a part of a tower is there: see `docs/models.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Step {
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

    /// When a whole part is there, or always, if that isn't for its name to say: what hangs on a part comes and goes with it.
    pub(crate) fn part(name: &str) -> Self {
        let number = |s: &str| s.parse::<u8>().is_ok();
        let whole = !name.ends_with("_mesh")
            && name.rsplit_once('_').is_some_and(|(before, n)| {
                let whole = ["level", "until", "form", "path"].iter().any(|w| before.ends_with(w));
                let end = before.rsplit_once('_').is_some_and(|(before, path)| number(path) && before.ends_with("end"));
                number(n) && (whole || end)
            });
        if whole { Self::of(name) } else { Self::Always }
    }

    pub(crate) fn there(self, level: u8, form: u8) -> bool {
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
    /// The tubes that are fired from now, in their order, and where they get new rockets from. (They are sorted.)
    pub(crate) fn tubes(&mut self, level: u8, form: u8) -> (&mut [Tube], f32, f32) {
        let best = self.tubes.iter().map(|t| t.step).filter(|s| s.there(level, form)).max();
        let load = self.loads.iter().find(|l| Some(l.0) == best).map_or((0.0, 0.0), |l| (l.1, l.2));
        let from = self.tubes.iter().position(|t| Some(t.step) == best).unwrap_or(0);
        let n = self.tubes.iter().filter(|t| Some(t.step) == best).count();
        (&mut self.tubes[from..from + n], load.0, load.1)
    }
}

/// How much of its way a new rocket still has before it, or nothing while none is seen.
fn loading(full: f32) -> Option<f32> {
    let part = (full - 0.12) / (CLICKS - 0.12);
    (part > 0.0).then(|| 1.0 - smooth(part))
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
    /// Which way its tunnel goes, seen from the entrance.
    from: Pos,
    deep: f32,
    /// How far up it is on somebody's back.
    over: f32,
    player: Option<Entity>,
    /// A husk that is down for the first time.
    lies: bool,
    /// Held by the stasis field, and whether it looks like that.
    iced: bool,
    white: bool,
}

impl CreatureView {
    pub fn id(&self) -> u32 {
        self.id
    }
}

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

/// Whether a part is one of those that are called so. (`spin_level_2` and so on hang on `spin`, but `form_1_spin` is one.)
pub(crate) fn is(name: &str, word: &str) -> bool {
    let whole = Step::part(name) != Step::Always;
    let own = if whole { name } else { name.trim_end_matches(|c: char| c == '_' || c.is_ascii_digit()) };
    own.strip_suffix(word).is_some_and(|before| before.is_empty() || before.ends_with('_'))
}

fn find_parts(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    names: Query<(&Name, &Transform)>,
    worn: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    parents: Query<&ChildOf>,
    mut views: Query<(&mut Parts, &mut Mount)>,
) {
    let Ok((mut parts, mut mount)) = views.get_mut(ready.entity) else { return };
    let mut tips = HashMap::new();
    for e in children.iter_descendants(ready.entity) {
        let Ok((name, at)) = names.get(e) else { continue };
        let name = name.as_str();
        if name.ends_with("_mesh") {
            continue;
        }
        let step = Step::of(name);
        let number = |s: &str| s.parse::<u8>().is_ok();
        let last = Step::part(name) != Step::Always;
        if last {
            parts.steps.push((e, step));
        } else if name == "head" {
            mount.head = Some((e, at.translation));
        } else if name == "barrels" {
            mount.barrels = Some((e, *at));
        } else if let Some((_, n)) = name.rsplit_once("muzzle_") {
            let n = n.parse::<u8>().unwrap_or(0);
            mount.muzzles.push(Muzzle { step, number: n, node: e, arm: None, rest: *at, now: *at });
            tips.insert((step, n), at.translation);
        } else if let Some(up) = [("rear", true), ("front", false)].iter().find(|(end, _)| name.ends_with(end)) {
            mount.hinges.push((step, up.1, at.translation));
        } else if name.rsplit_once("arm_").is_some_and(|(_, n)| number(n)) {
            mount.arms.push(Arm { node: e, rest: *at, turned: (0.0, 0.0) });
        } else if let Some((_, n)) = name.rsplit_once("tube_") {
            let wears = children.iter_descendants(e).find_map(|c| worn.get(c).ok().map(|w| (c, w)));
            if let (Ok(number), Some((body, (mesh, material)))) = (n.parse(), wears) {
                let wears = (mesh.0.clone(), material.0.clone());
                parts.tubes.push(Tube { step, number, node: e, rest: *at, now: *at, long: 0.0, wears, body, full: 1.0 });
            }
        } else if name == "load" || name.ends_with("_load") {
            parts.loads.push((step, at.translation.z, -at.translation.y));
        } else if name.starts_with("drone_") {
            // the real ones fly
            parts.steps.push((e, Step::Never));
        }
        if is(name, "spin") {
            parts.spins.push(e);
        }
        if is(name, "fire") {
            parts.fires.push(e);
        }
    }
    // where each muzzle is on what turns it, and each arm on the barrels
    let Mount { head, barrels, arms, muzzles, .. } = &mut *mount;
    let turning = [head.map(|h| h.0), barrels.map(|b| b.0)];
    let rest = |e: Entity, arms: &[Entity]| {
        let mut place = names.get(e).map_or(default(), |n| *n.1);
        let up = parents.iter_ancestors(e).take_while(|p| *p != ready.entity && !turning.contains(&Some(*p)) && !arms.contains(p));
        up.filter_map(|p| names.get(p).ok()).for_each(|(_, on)| place = *on * place);
        place
    };
    for arm in arms.iter_mut() {
        arm.rest = rest(arm.node, &[]);
    }
    let nodes: Vec<Entity> = arms.iter().map(|a| a.node).collect();
    for m in muzzles.iter_mut() {
        m.arm = parents.iter_ancestors(m.node).find_map(|p| nodes.iter().position(|a| *a == p));
        m.rest = rest(m.node, &nodes);
    }
    muzzles.sort_by_key(|m| (m.step, m.number));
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
            player.play(moves.walk).repeat().seek_to(part * moves.walk_time);
            commands.entity(e).insert(AnimationGraphHandle(moves.graph.clone()));
            view.player = Some(e);
        }
    }
}

pub fn model_of(models: &Models, kind: Enemy) -> Option<&crate::models::Model> {
    let other = if kind.spec().flies { "spore" } else { "crawler" };
    models.get(kind.spec().id).or_else(|| models.get(other))
}

/// A model has the parts of all its forms, and most of them are never seen: a field full of towers has thousands.
/// Those it doesn't wear sleep, so that the engine needn't go through them for each picture.
fn wear(world: &mut World, parts: &[(Entity, bool)]) {
    // (who is awake but hangs on one that isn't has to sleep again, so these come last)
    for awake in [true, false] {
        for (e, _) in parts.iter().filter(|p| p.1 == awake) {
            // (no system finds one that sleeps, so nobody else can have done this)
            if let Some(mut seen) = world.get_mut::<Visibility>(*e) {
                *seen = if awake { Visibility::Inherited } else { Visibility::Hidden };
            }
            let mut all = vec![*e];
            while let Some(e) = all.pop() {
                let Ok(mut part) = world.get_entity_mut(e) else { continue };
                all.extend(part.get::<Children>().into_iter().flatten().copied());
                if !awake {
                    part.insert(Disabled);
                } else if part.take::<Disabled>().is_some() {
                    // the engine has to find out anew where it is, and whether it is seen
                    if let Some(mut at) = part.get_mut::<Transform>() {
                        at.set_changed();
                    }
                    if let Some(mut seen) = part.get_mut::<Visibility>() {
                        seen.set_changed();
                    }
                }
            }
        }
    }
}

/// The reactor, the nests, and forgetting the last field.
fn furnish(mut commands: Commands, battle: Option<Res<Battle>>, mut shown: ResMut<Shown>, models: Res<Models>) {
    let Some(b) = battle else { return };
    if b.number != shown.battle {
        *shown = Shown { battle: b.number, ..default() };
        if b.range {
            return;
        }
        let map = &b.sim.setup.map;
        if let Some(m) = models.get("reactor") {
            commands
                .spawn((
                    OnField,
                    Turning(0.7),
                    Parts::default(),
                    Mount::default(),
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
    mut bodies: Query<&mut Mesh3d>,
    (mut breeches, mut meshes): (ResMut<Breeches>, ResMut<Assets<Mesh>>),
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let _part = crate::debug::part("towers");
    let Some(b) = battle else { return };
    let dt = time.delta_secs();
    let map = &b.sim.setup.map;
    for t in &b.sim.towers {
        let at = world(t.at, height(map.cell(t.hex)));
        let Some(e) = shown.towers.get(&t.id) else {
            let Some(m) = models.get(t.kind.spec().id) else { continue };
            let view = TowerView { level: 0, form: 0, kick: 0.0, age: 0.0, turn: 0.0 };
            let e = commands
                .spawn((
                    OnField,
                    view,
                    Parts::default(),
                    Mount { yaw: yaw(t.way), ..default() },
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
        if (view.level, view.form) != (t.level, t.form) && !parts.steps.is_empty() {
            let worn: Vec<(Entity, bool)> = parts.steps.iter().map(|(e, step)| (*e, step.there(t.level, t.form))).collect();
            commands.queue(move |world: &mut World| wear(world, &worn));
            if view.level > 0 {
                fx.wave(at, 0.2, 0.9, CYAN * 3.0, 0.5);
                fx.sparks(at + Vec3::Y * 0.4, 14, 1.6, CYAN);
            }
            (view.level, view.form) = (t.level, t.form);
            // a new launcher comes with all its rockets
            (parts.given, parts.next) = (0, 0);
            for tube in &mut parts.tubes {
                tube.full = 1.0;
                if let Ok((mut at, mut v)) = nodes.get_mut(tube.node) {
                    (*at, *v) = (tube.rest, Visibility::Inherited);
                }
                if let Ok(mut body) = bodies.get_mut(tube.body) {
                    body.0 = tube.wears.0.clone();
                }
            }
        }
        let idle = b.paused || t.out > 0.0;
        view.kick = (view.kick - dt * 5.0).max(0.0);
        let quick = match t.kind {
            Tower::Pulse if t.stats.ending == Some(Ending::BulletStorm) => 0.6 + 9.0 * view.kick + 22.0 * t.heat,
            // (three arms are to be seen as three)
            Tower::Flamer if !t.on.is_empty() && t.stats.ending == Some(Ending::Wildfire) => 3.4,
            Tower::Flamer if !t.on.is_empty() => 7.0,
            Tower::Pulse | Tower::Flak => 0.6 + 14.0 * view.kick,
            Tower::Relay => 0.9,
            Tower::Cryo | Tower::Tesla => 1.6,
            _ => 1.2,
        };
        let run = if idle { 0.0 } else { b.passes(dt) };
        let more = if b.sim.surge > 0.0 { Power::Surge.strength(b.sim.setup.perks.power(Power::Surge)) } else { 0.0 };
        reload(&mut parts, t, run * (1.0 + more), &mut nodes, &spots, |tube, back, behind| {
            let out = breeches.out(&tube.wears.0, back, behind, &mut meshes);
            if let Some(mut body) = bodies.get_mut(tube.body).ok().filter(|b| b.0 != out) {
                body.0 = out;
            }
        });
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
            // (the great flames in the horns of a wildfire are too solid to burn beside real ones)
            let still = t.on.is_empty() || t.stats.ending == Some(Ending::Wildfire);
            for e in &parts.fires {
                if let Ok((mut fire, mut v)) = nodes.get_mut(*e) {
                    *v = if still { Visibility::Hidden } else { Visibility::Inherited };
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

/// New rockets slide into the tubes that were fired, each just in time for its next turn. `shows` is told how far
/// each has to come, and how much of that is still before it.
fn reload(
    parts: &mut Parts,
    t: &Built,
    run: f32,
    nodes: &mut Query<(&mut Transform, &mut Visibility), (Without<TowerView>, Without<Turning>)>,
    spots: &Query<&GlobalTransform>,
    mut shows: impl FnMut(&Tube, f32, f32),
) {
    let (tubes, back, down) = parts.tubes(t.level, t.form);
    // who fires fast has more tubes, and more time for each
    let share = (tubes.len() / t.stats.count.max(1) as usize).max(1) as f32;
    let shots = (0.9 * t.stats.rate).ceil().clamp(1.0, share);
    // (the last tube of a salvo may be the first of the next)
    let shots = shots * (1.0 - aim::fans(t).unwrap_or(0.0));
    for tube in tubes.iter_mut().filter(|t| t.full < 1.0) {
        tube.full = (tube.full + run * t.stats.rate / shots).min(1.0);
        let (Ok((mut at, mut seen)), Ok(spot)) = (nodes.get_mut(tube.node), spots.get(tube.node)) else { continue };
        let Some(behind) = loading(tube.full) else {
            *seen = Visibility::Hidden;
            continue;
        };
        *seen = Visibility::Inherited;
        shows(tube, back, behind);
        // it goes a little too far, and settles
        let click = 0.022 * ((tube.full - CLICKS).max(0.0) / (1.0 - CLICKS) * PI).sin();
        let up = tube.rest.rotation * spot.rotation().inverse() * Vec3::Y;
        at.translation = tube.rest.translation + tube.rest.rotation * Vec3::Z * (back * behind - click) - up * down * behind;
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

/// How high above the ground one is, so many hexes before the edge of the field: down in a shaft, which ends
/// there, or in the mouth of a mound, over whose rim and down whose side it climbs, and which reaches a
/// little onto the first hex.
fn tunnel(nest: bool, before: f32) -> f32 {
    const MOUND: [(f32, f32); 7] = [(-0.20, 0.0), (-0.08, 0.10), (0.05, 0.26), (0.18, 0.46), (0.30, 0.68), (0.42, 0.80), (0.90, 0.25)];
    if !nest {
        return -1.5 * before.max(0.0);
    }
    let after = MOUND.iter().position(|m| m.0 > before).unwrap_or(MOUND.len() - 1);
    let Some(from) = after.checked_sub(1).map(|n| MOUND[n]) else { return 0.0 };
    let to = MOUND[after];
    from.1 + (to.1 - from.1) * ((before - from.0) / (to.0 - from.0)).min(1.0)
}

/// How quickly one follows who climbs over another, each second.
const CLIMB: f32 = 14.0;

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
    let _part = crate::debug::part("creatures");
    let Some(b) = battle else { return };
    let dt = time.delta_secs();
    // (one doesn't see what is fired at on the range)
    if b.range {
        return;
    }
    let playing = !b.paused && b.sim.phase == Phase::Fighting;
    let speed = if playing { f32::from(b.speed) } else { 0.0 };
    let nest = den(b.sector()) == "nest";
    for c in &b.sim.creatures {
        let at = b.at(c.id, c.at);
        let way = b.way(c.id, c.way);
        let low = if c.spec().flies { 0.0 } else { height(b.sim.setup.map.cell(c.here)).max(-0.14) };
        let Some(e) = shown.creatures.get(&c.id) else {
            let Some(m) = model_of(&models, c.kind) else { continue };
            // the new ones come up out of the ground, or down from their mound
            let map = &b.sim.setup.map;
            let from = if c.inside > 0.0 { into_ground(map, c.here) } else { Pos::default() };
            let view = CreatureView {
                id: c.id,
                kind: c.kind,
                yaw: if c.inside > 0.0 { yaw(Pos::new(-from.x, -from.y)) } else { yaw(way) },
                deep: low,
                over: 0.0,
                from,
                player: None,
                lies: false,
                iced: false,
                white: false,
            };
            let place = Transform::from_translation(world(at + from * c.inside, if c.inside > 0.0 { tunnel(nest, c.inside) } else { low }))
                .with_rotation(Quat::from_rotation_y(view.yaw))
                .with_scale(Vec3::splat(c.body().scale));
            let mut e = commands.spawn((OnField, view, WorldAssetRoot(m.scene.clone()), place));
            e.observe(find_player);
            if c.alpha > 1.0 {
                e.insert(dress::Dressed::new(c)).observe(dress::put_on);
            }
            shown.creatures.insert(c.id, e.id());
            continue;
        };
        let Ok((_, mut view, mut place)) = views.get_mut(*e) else { continue };
        // (as far as it was a moment ago, like its place)
        let late = c.pace * DT * (1.0 - b.part);
        let inside = if c.inside > 0.0 { c.inside + late } else { 0.0 };
        let ahead = if inside > 0.0 { Pos::new(-view.from.x, -view.from.y) } else { way };
        view.yaw = turn(view.yaw, yaw(ahead), dt * 7.0 * speed.max(0.01));
        let goal = if c.under { -1.3 } else { low };
        view.deep += (goal - view.deep) * (dt * 6.0 * speed).min(1.0);
        // over somebody's back it goes up and down again, nose first
        let climb = c.over - view.over;
        view.over += climb * (dt * CLIMB * speed).min(1.0);
        let mut slope = (climb * CLIMB / c.pace.max(0.3)).atan().clamp(-0.6, 0.6);
        place.translation = world(at + view.from * inside, view.deep + view.over);
        let map = &b.sim.setup.map;
        if inside > 0.0 || (map.entrances.contains(&c.here) && map.tunnels.contains(&c.from)) {
            // up or down with its whole length, not only where its middle is
            let gone = || if c.spec().flies { at.distance(c.from.centre().lerp(c.here.centre(), 0.5)) } else { c.along - late };
            let before = if inside > 0.0 { inside } else { -gone() };
            let (tail, nose) = (tunnel(nest, before + 0.15), tunnel(nest, before - 0.15));
            place.translation.y += (tail + nose) / 2.0;
            slope = ((nose - tail) / 0.3).atan().clamp(-0.9, 0.9);
        }
        view.iced = c.stun > 0.0 && c.slow >= 0.6;
        // stunned, it shivers
        if c.stun > 0.0 && playing && !view.iced {
            place.translation.x += (time.elapsed_secs() * 70.0 + c.id as f32).sin() * 0.012;
        }
        let (higher, lean) = dress::sway(c, HIGH, time.elapsed_secs());
        place.translation.y += higher;
        place.rotation = Quat::from_rotation_y(view.yaw) * lean * Quat::from_rotation_x(slope);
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
            let pace = if c.stun > 0.0 { 0.0 } else { c.pace / (stride(c.kind) * c.body().scale) * moves.walk_time };
            walk.set_speed(pace.min(5.0) * speed);
        }
    }
    // the dead have an end of their own; what got through is simply gone
    for event in &b.events {
        if let Event::Died { id, enemy, at, ember, harm, by, cold, way } = event {
            if b.demo.is_none() {
                fx.ember(world(*at, if enemy.spec().flies { HIGH } else { 0.15 }), (*ember / 4).clamp(1, 6));
            }
            // from here on it is a corpse
            let e = shown.creatures.remove(id);
            let was = e.and_then(|e| views.get(e).ok());
            let iced = was.as_ref().is_some_and(|w| w.1.iced);
            let death = Death { id: *id, enemy: *enemy, at: *at, way: *way, harm: *harm, by: *by, cold: *cold, iced };
            let corpse = corpses::begin(&mut fx, &b, &death, was.map(|w| *w.2), was.and_then(|w| w.1.player));
            if let (Some(e), Some(corpse)) = (e, corpse) {
                commands.entity(e).try_remove::<CreatureView>().try_insert(corpse);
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
}

/// Held by the stasis field they are ice for as long as that lasts.
fn freeze(
    mut views: Query<(Entity, &mut CreatureView)>,
    children: Query<&Children>,
    mut worn: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
) {
    for (e, mut view) in &mut views {
        if view.iced == view.white {
            continue;
        }
        view.white = view.iced;
        for part in children.iter_descendants(e) {
            if let Ok(mut m) = worn.get_mut(part) {
                wardrobe.dress(part, &mut m, view.iced.then_some(Worn::Ice), &mut materials);
            }
        }
    }
}

/// How much of its way a glob has flown so many seconds after its last step. (The first is already behind it.)
pub(crate) fn glob_flown(s: &Shot, ahead: f32) -> f32 {
    ((s.flown * s.time - DT + ahead) / (s.time - DT)).clamp(0.0, 1.0)
}

/// So long a rocket or a bomb flies straight on, in seconds, until all of it is out of its tube and past its
/// neighbours. (Less if it is hardly longer on its way.)
const CLEARS: f32 = 0.11;

/// How far it has turned from the way of its tube to its own, if that takes so many seconds in all.
fn turned(age: f32, takes: f32) -> f32 {
    let clears = CLEARS.min(0.4 * takes);
    ((age - clears) / (takes - 0.5 * clears)).max(0.0)
}

/// Where a shot is so many seconds after its last step. `start` is where it left its tower, and which way
/// it pointed there.
pub(crate) fn on_its_way(s: &Shot, start: Option<(Vec3, Vec3)>, ahead: f32) -> Vec3 {
    let whole = s.from.distance(s.goal);
    // (its first step is already behind it)
    let first = |flown: f32| (flown - DT + ahead).max(0.0);
    let (way, age, speed, part) = if s.kind == ShotKind::Rocket {
        let age = first(s.flown / 2.0);
        // what it has flown, of all that it has to: so it comes down on whoever it is for, however near that is
        let (done, left) = (s.from.distance(s.at) + 5.5 * ahead, (s.at.distance(s.goal) - 5.5 * ahead).max(0.0));
        let flown = done / (done + left).max(0.01);
        let high = if s.high { HIGH } else { 0.15 };
        let up = 0.6 + (high - 0.6) * flown + (0.2 * (done + left)).min(0.5) * (flown * PI).sin();
        (world(s.at + (s.goal - s.at).unit() * (5.5 * ahead), up), age, 5.5, turned(age, (0.75 * whole).clamp(0.5, 2.0) / 5.5))
    } else {
        let age = first(s.flown * s.time);
        if s.kind == ShotKind::Glob {
            let from = start.map_or(world(s.from, 0.6), |f| f.0);
            return fire::toxin::arc(from, world(s.goal, 0.0), glob_flown(s, ahead));
        }
        let flown = (s.flown + ahead / s.time).min(1.0);
        let up = 0.6 * (1.0 - flown) + (flown * PI).sin() * (0.7 + whole * 0.32);
        (world(s.from.lerp(s.goal, flown), up), age, 4.0, turned(age, 0.45 * s.time))
    };
    // out of the tube the way it points, and from there to where it is going
    let Some((from, out)) = start else { return way };
    let straight = from + out * speed * age * (age / 0.12).min(1.0);
    straight.lerp(way, smooth(part))
}

/// Which goal each tube of a fan takes, so that no two ways cross: both are given by where they point to.
pub fn suits(tubes: &[Vec3], goals: &[Vec3]) -> Vec<usize> {
    let ahead = tubes.iter().sum::<Vec3>();
    let left = |ways: &[Vec3]| ways.iter().map(|w| ahead.cross(*w).y.atan2(ahead.dot(*w))).collect::<Vec<f32>>();
    aim::share(&left(tubes), &left(goals))
}

/// Rockets and bombs are the ones that hung in their tower; mines and drones have models of their own.
fn others(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut shown: ResMut<Shown>,
    models: Res<Models>,
    mut places: Query<&mut Transform, (Without<TowerView>, Without<CreatureView>)>,
    mut towers: Query<(&mut TowerView, &mut Parts, &mut Mount)>,
    mut guns: Query<&mut Mount, Without<TowerView>>,
    mut hung: Query<&mut Visibility>,
    mut fx: ResMut<Effects>,
    mut canvas: ResMut<Canvas>,
    mut sounds: ResMut<Sounds>,
    time: Res<Time>,
    mut step: Local<u32>,
) {
    let _part = crate::debug::part("rockets, mines, drones");
    let Some(b) = battle else { return };
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let sim = &b.sim;
    let ahead = b.part * DT;
    let shown = &mut *shown;
    shown.landed.clear();
    let mut seen: Vec<(u32, &str, Transform)> = vec![];
    let new: Vec<&Shot> = sim.shots.iter().filter(|s| !shown.flights.contains_key(&s.id)).collect();
    for s in sim.shots.iter().filter(|_| sim.phase == Phase::Fighting) {
        // the next tube is its own, as soon as there is one
        let tower = sim.tower(s.tower).zip(shown.towers.get(&s.tower).copied());
        let mut tower = tower.and_then(|(t, e)| Some((t, towers.get_mut(e).ok()?)));
        if !shown.flights.contains_key(&s.id)
            && let Some((t, (_, parts, _))) = &mut tower
            && s.kind != ShotKind::Glob
        {
            let (make, given) = (Make::of(t), parts.given);
            // out of a barrel comes one like those that other mortars show
            let other = parts.tubes.first().map(|t| (t.long, t.wears.clone()));
            let (tubes, ..) = parts.tubes(t.level, t.form);
            let from = if tubes.is_empty() {
                other.map(|(long, wears)| (None, fire::mortar::size(&make), long, wears))
            } else {
                // (of a salvo that empties all of them each takes the one that points to its goal)
                let salvo: Vec<&&Shot> = new.iter().filter(|x| x.tower == s.tower).collect();
                let own = if salvo.len() == tubes.len() && aim::fans(t).is_some() {
                    let ways: Vec<Vec3> = tubes.iter().map(|t| t.now.forward().with_y(0.0)).collect();
                    let goals: Vec<Vec3> = salvo.iter().map(|s| world(s.goal, 0.0) - world(t.at, 0.0)).collect();
                    suits(&ways, &goals).iter().position(|g| salvo[*g].id == s.id).unwrap_or(given)
                } else {
                    given
                };
                let tube = &tubes[own % tubes.len()];
                let from = (Some(tube.node), 1.0, tube.long, tube.wears.clone());
                parts.given += 1;
                Some(from)
            };
            if let Some((tube, size, long, wears)) = from {
                let (goal, high) = (s.goal, s.high);
                let new =
                    Flight { make, turn: given, tube, size, long: long * size, age: 0.0, goal, high, way: Vec3::ZERO, wears, start: None };
                shown.flights.insert(s.id, new);
            }
        }
        if s.flown <= 0.0 {
            continue;
        }
        let rocket = s.kind == ShotKind::Rocket;
        let Some(f) = shown.flights.get_mut(&s.id) else { continue };
        let hung = f.start.unwrap_or_else(|| {
            // now it goes
            // (one that hung nowhere comes out of the muzzle that fires now)
            let spot = tower.as_ref().and_then(|(_, (_, parts, mount))| match f.tube {
                Some(tube) => parts.tubes.iter().find(|t| t.node == tube).map(|t| t.now),
                None => mount.fired.last().map(|f| mount.muzzles[f.muzzle].now),
            });
            let up = Transform::from_translation(world(s.from, 0.6)).looking_to(Vec3::Y, Vec3::Z);
            let spot = spot.unwrap_or(up);
            let tail = spot.translation - if f.tube.is_some() { Vec3::ZERO } else { spot.forward() * f.long };
            if let Some(tube) = f.tube
                && let Ok(mut v) = hung.get_mut(tube)
            {
                *v = Visibility::Hidden;
            }
            if let Some((t, (view, parts, _))) = &mut tower {
                view.kick = view.kick.max(0.6);
                // (a tower that became better meanwhile has other tubes)
                if let Some(tube) = parts.tubes(t.level, t.form).0.iter_mut().find(|t| Some(t.node) == f.tube) {
                    tube.full = 0.0;
                    parts.next = f.turn + 1;
                }
            }
            if rocket {
                fire::rockets::leaves(&mut fx, &f.make, tail, *spot.forward(), f.long);
            } else {
                fire::mortar::leaves(&mut fx, &f.make, tail + spot.forward() * f.long, *spot.forward());
            }
            shown.trails.insert(s.id, Trail::new(f.make.trail(), tail, s.id as f32));
            spot.with_translation(tail).with_scale(Vec3::ONE)
        });
        f.start = Some(hung);
        let half = f.long / 2.0;
        let start = (hung.translation + hung.forward() * half, *hung.forward());
        shown.starts.insert(s.id, start);
        let start = Some(start);
        let at = on_its_way(s, start, ahead);
        // it looks where it goes, but takes a moment to turn there
        let from = shown.others.get(&s.id).and_then(|e| places.get(*e).ok()).map_or(hung.rotation, |t| t.rotation);
        let to = (on_its_way(s, start, ahead + 0.02) - at).normalize_or_zero();
        let look = if to == Vec3::ZERO { from } else { Quat::from_rotation_arc(from * Vec3::NEG_Z, to) * from };
        let look = from.rotate_towards(look, 11.0 * b.passes(dt));
        let (back, before) = (look * Vec3::Z, f.age);
        let tail = at + back * half;
        f.age += b.passes(dt);
        (f.goal, f.high, f.way) = (s.goal, s.high, -back);
        if let Some(trail) = shown.trails.get_mut(&s.id) {
            trail.to(tail);
        }
        let goal = world(s.goal, if s.high { HIGH } else { 0.05 });
        if rocket {
            if before < fire::rockets::COASTS && f.age >= fire::rockets::COASTS {
                fire::rockets::ignites(&mut fx, &f.make, tail, back);
            }
            fire::rockets::burns(&mut canvas, &f.make, (tail, back), f.age, (goal, at.distance(goal)), now);
        } else {
            let flown = (s.flown + ahead / s.time).min(1.0);
            fire::mortar::flies(&mut canvas, &f.make, (at, tail), (goal, flown), now);
        }
        let size = if fire::mortar::drawn(&f.make) { 0.0 } else { f.size };
        seen.push((s.id, "", Transform::from_translation(tail).with_rotation(look).with_scale(Vec3::splat(size))));
    }
    let low = |at: Pos| height(sim.setup.map.cell(game3_sim::hex::Hex::at(at)));
    let Shown { towers: standing, flights, trails, landed, mines, starts, .. } = &mut *shown;
    flights.retain(|id, f| {
        let there = sim.shots.iter().any(|s| s.id == *id);
        if !there && f.start.is_some() {
            landed.push(Landed { make: f.make, at: f.goal, high: f.high, low: low(f.goal), way: f.way, mine: false });
            // (its last step is longer than what is seen of it)
            if let Some(trail) = trails.get_mut(id) {
                trail.to(world(f.goal, if f.high { HIGH } else { 0.05 }));
            }
        }
        there
    });
    // (when it is all over the smoke drifts off nevertheless)
    let gone = if sim.phase == Phase::Fighting { b.passes(dt) } else { dt };
    trails.retain(|_, t| {
        let there = t.passes(gone);
        t.draw(&mut canvas);
        there
    });
    starts.retain(|id, _| sim.shots.iter().any(|s| s.id == *id) || sim.mines.iter().any(|m| m.id == *id));
    for m in &sim.mines {
        let laid = match mines.entry(m.id) {
            Entry::Occupied(e) => e.into_mut(),
            // it is still on its slip, which turns there
            Entry::Vacant(_) if m.from != m.at && m.arming > FLIES => continue,
            Entry::Vacant(e) => {
                let lies = world(m.at, height(sim.setup.map.cell(game3_sim::hex::Hex::at(m.at))));
                let mut tower = standing.get(&m.tower).and_then(|e| towers.get_mut(*e).ok()).zip(sim.tower(m.tower));
                let plain = Make { kind: Tower::Minelayer, level: 1, path: None, ending: None, radius: 0.8 };
                let make = tower.as_ref().map_or(plain, |(_, t)| Make::of(t));
                let thrown = (m.from != m.at).then(|| {
                    let left = tower.as_mut().and_then(|((view, _, mount), t)| {
                        view.kick = 1.0;
                        let from = mount.next(t).map(|m| (m.now.translation, *m.now.forward()));
                        mount.turn += 1;
                        from
                    });
                    left.unwrap_or((world(m.from, 0.5), Vec3::Y))
                });
                if let Some((from, _)) = thrown {
                    fire::minelayer::fires(&mut fx, from, lies, &make);
                }
                // (a bomb that stays where it fell is there at once)
                starts.insert(m.id, thrown.unwrap_or((lies, Vec3::Y)));
                e.insert(Laid::new(make, thrown.map(|t| t.0), lies))
            }
        };
        let arming = m.arming - ahead;
        laid.moves(&mut fx, arming);
        laid.draw(&mut canvas, arming);
        seen.push((m.id, laid.model(), laid.place(arming)));
    }
    mines.retain(|id, l| {
        let there = sim.mines.iter().any(|m| m.id == *id);
        if !there {
            landed.push(Landed { make: l.make, at: on_map(l.at), high: false, low: l.at.y, way: Vec3::NEG_Y, mine: true });
        }
        there
    });
    for d in &sim.drones {
        let at = b.at(d.id, d.at);
        let up = if d.target.is_some() { 1.1 } else { 0.75 } + (time.elapsed_secs() * 3.0 + d.id as f32).sin() * 0.03;
        let old = shown.others.get(&d.id).and_then(|e| places.get(*e).ok()).map_or(up, |t| t.translation.y);
        let up = old + (up - old) * (dt * 4.0).min(1.0);
        let goal = d.target.and_then(|id| sim.creatures.iter().find(|c| c.id == id));
        let goal = goal.map(|c| world(b.at(c.id, c.at), if c.spec().flies { HIGH } else { 0.15 }));
        let mut place = Transform::from_translation(world(at, up));
        let old = shown.others.get(&d.id).copied();
        let mut own = old.and_then(|e| guns.get_mut(e).ok());
        if let Some(own) = &mut own {
            // it keeps off, where one sees it and what it does
            let off = goal.map_or(Vec3::ZERO, |goal| (place.translation - goal).with_y(0.0));
            let wants = off.normalize_or_zero() * (fire::drones::keeps(sim, d) - off.length()).max(0.0);
            let wants = if goal.is_some() { wants } else { Vec3::ZERO };
            own.away = own.away.lerp(wants, 1.0 - (-7.0 * b.passes(dt)).exp());
            place.translation += own.away;
        }
        // it leans to where it looks, and the guns below it do the rest
        let to = (goal.unwrap_or(place.translation) - place.translation).normalize_or(Vec3::ZERO);
        let left = if goal.is_some() { f32::atan2(-to.x, -to.z) } else { yaw(b.way(d.id, d.way)) };
        let look = Quat::from_rotation_y(left) * Quat::from_rotation_x(-0.18 - 0.6 * (-to.y).max(0.0).asin());
        let was = old.and_then(|e| places.get(e).ok()).map_or(look, |t| t.rotation);
        // (it says so until the next step, and that may be some pictures later)
        let fires = d.shot && !b.paused && *step != sim.ticks;
        let soon = 1.0 - (-12.0 * b.passes(dt)).exp();
        place.rotation = if fires { look } else { was.slerp(look, soon) };
        if let Some(own) = &mut own
            && std::mem::take(&mut own.kicked)
            && !fires
        {
            place.rotation *= Quat::from_rotation_x(0.35);
        }
        seen.push((d.id, "drone", place));
        let mut from = place;
        if let Some(mut gun) = own
            && let Some((barrels, hinge)) = gun.barrels
            && let Ok(mut turned) = places.get_mut(barrels)
        {
            let down = goal
                .map_or(0.0, |goal| aim::down(place.compute_affine().inverse().transform_point3(goal) - hinge.translation, &gun.muzzles));
            gun.pitch = if fires { down } else { gun.pitch + (down - gun.pitch) * soon };
            turned.rotation = Quat::from_rotation_x(gun.pitch);
            from = gun.muzzles.first().map_or(from, |m| place * *turned * m.rest);
            gun.ends = from.translation;
            if fires {
                // it is thrown back, from the next picture on
                gun.away += from.back().with_y(0.0) * 0.11;
                gun.kicked = true;
            }
            gun.fired = goal.filter(|_| fires).map(|goal| aim::Fires { muzzle: 0, goal, from: from.translation }).into_iter().collect();
        }
        if fires && let Some(to) = goal {
            fire::drones::fires(&mut fx, sim, d, from, to);
            if b.demo.is_none() {
                sounds.play("drone");
            }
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
                    e.insert((Turning(38.0), Parts::default(), Mount::default())).observe(find_parts);
                }
                let e = e.id();
                shown.others.insert(*id, e);
            }
        }
    }
    *step = sim.ticks;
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

/// What happened, as light and sound.
fn events(
    battle: Option<ResMut<Battle>>,
    shown: Res<Shown>,
    mut views: Query<(&mut TowerView, &Mount)>,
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
    let mut fired: HashMap<u32, usize> = HashMap::new();
    let mut jumps = 0;
    for (n, event) in b.events.clone().into_iter().enumerate() {
        let mut muzzle = |tower: u32| {
            let t = b.sim.tower(tower)?;
            let from = shown.towers.get(&tower).and_then(|e| views.get_mut(*e).ok()).and_then(|(mut v, mount)| {
                // (what a minelayer throws leaves it later)
                v.kick = if t.kind == Tower::Minelayer { v.kick } else { 1.0 };
                let n = fired.entry(tower).or_default();
                *n += 1;
                Some(mount.fired.get(*n - 1)?.from)
            });
            Some((t, from.unwrap_or(world(t.at, 0.6))))
        };
        let aim = |at: Pos| fire::spot(&b, at);
        match event {
            Event::Fired { tower, at } => {
                let Some((t, from)) = muzzle(tower) else { continue };
                jumps = 0;
                let mount = shown.towers.get(&tower).and_then(|e| views.get(*e).ok()).map(|v| v.1);
                let own = |m: &Mount| m.fired.iter().find(|f| f.from == from).map(|f| *m.muzzles[f.muzzle].now.forward());
                let (out, guns) = (mount.and_then(own).unwrap_or(aim(at) - from), mount.map_or(vec![], |m| m.mouths(t)));
                if let Some(heard) = fire::fired(&mut fire::Fired { b: &b, sim: &b.sim, t, from, out, guns, to: at, fx: &mut fx }) {
                    play(heard);
                }
            }
            Event::Bounced { from, at } => {
                fire::pulse::bounces(&mut fx, aim(from), aim(at), jumps);
                jumps += 1;
            }
            Event::Ray { tower, to } => {
                let Some((t, from)) = muzzle(tower) else { continue };
                let mount = shown.towers.get(&tower).and_then(|e| views.get(*e).ok());
                let guns = mount.map_or(vec![], |(_, m)| m.mouths(t));
                fire::railgun::fires(&mut fx, &b, t, from, &guns, world(to, 0.3));
                play("rail");
            }
            Event::Arc { tower, points } => {
                let Some((t, from)) = muzzle(tower) else { continue };
                let points: Vec<_> = points[1..].iter().map(|p| aim(*p)).collect();
                fire::tesla::fires(&mut fx, &b, t, from, &points);
                play("tesla");
            }
            Event::Burst { at, high, radius, harm, by } => {
                if let Some(at) = dress::plates_at(&b.sim, at, radius).filter(|_| harm != Harm::Toxin) {
                    fx.glance(at);
                    fx.glance(at);
                }
                // what flew there, or lay there
                let ours = shown.landed.iter().filter(|l| l.make.ending == by && l.high == high && harm == Harm::Blast);
                let landed = ours.map(|l| (l.at.distance(at), l)).filter(|l| l.0 < 0.4).min_by(|a, b| a.0.total_cmp(&b.0)).map(|l| l.1);
                if landed.is_none() && fire::own_burst(&b, &mut fx, n) {
                    if radius > 1.05 {
                        play("burst_big");
                    } else if !high {
                        play("burst");
                    }
                    continue;
                }
                let at = world(at, if high { HIGH } else { 0.05 });
                if let Some(l) = landed {
                    fire::lands(&mut fx, l, at, radius);
                } else {
                    fx.explosion(at, radius.max(0.35), if harm == Harm::Toxin { POISON } else { FIRE });
                }
                if radius > 1.05 {
                    fx.shake = fx.shake.max(0.25);
                    play("burst_big");
                } else if !high {
                    play("burst");
                }
            }
            Event::Frozen { at, radius } => {
                fire::cryo::freezes(&mut fx, &b, at, radius);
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
            // (what is seen of that is in `dress::wear`)
            Event::Shed { at } if b.sim.creatures.iter().any(|c| dress::is(c, Breed::Brooding) && c.at.distance(at) < 0.2) => play("die"),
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
                let form = strike::next(&mut fx);
                strike::strike(&mut fx, ground, radius, form);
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
            // (cores: see `cores.rs`)
            Event::Shines(_) | Event::Core { .. } | Event::WaveCleared { .. } | Event::Won => {}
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

/// The ground that burns. It lies below all else, so it is drawn first.
fn burning(battle: Option<Res<Battle>>, mut canvas: ResMut<Canvas>, mut fx: ResMut<Effects>, time: Res<Time>) {
    let Some(b) = battle else { return };
    let going = !b.paused && b.sim.phase == Phase::Fighting;
    fire::ground::burns(&mut canvas, &mut fx, &b.sim.setup.map, &b.sim.zones, time.elapsed_secs(), time.delta_secs(), going);
}

/// What goes on all the time: beams, flames, clouds, health.
fn draw(
    battle: Option<Res<Battle>>,
    shown: Res<Shown>,
    views: Query<&Mount>,
    spots: Query<&GlobalTransform>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    mut sounds: ResMut<Sounds>,
    progress: Res<Progress>,
    time: Res<Time>,
    mut beams: Local<fire::laser::Beams>,
) {
    let _part = crate::debug::part("shots and bars");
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
        // its level, as marks at its foot
        let lamp = match t.level {
            LAST.. => rgb(1.4, 0.22, 0.42),
            TOP => rgb(1.0, 0.62, 0.12),
            _ => rgb(0.2, 0.9, 1.0),
        };
        for n in 0..if b.range { 0 } else { t.level } {
            let off = (f32::from(n) - f32::from(t.level - 1) / 2.0) * 0.17;
            let mark = at + Vec3::new(off, 0.05, 0.47);
            canvas.bar(false, mark, 0.13, 0.085, 0.0, 1.0, LinearRgba::new(0.01, 0.01, 0.02, 0.8));
            canvas.bar(false, mark, 0.095, 0.05, 0.0, 1.0, lamp);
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
        let mount = shown.towers.get(&t.id).and_then(|e| views.get(*e).ok());
        let (muzzles, ways, ahead) = mount.map_or((vec![], vec![], Vec3::NEG_Z), |m| (m.mouths(t), m.ways(t), m.ahead(t)));
        let arms = mount.map_or(vec![], |m| m.fired.iter().map(|f| m.muzzles[f.muzzle].number).collect());
        let mut stage =
            fire::Stage { b: &b, t, at, muzzles, ways, arms, ahead, now, dt, going, canvas: &mut canvas, fx: &mut fx, sounds: &mut sounds };
        match t.kind {
            Tower::Laser => fire::laser::burns(&mut stage, &mut beams),
            Tower::Pulse => fire::pulse::charges(&mut stage),
            Tower::Railgun => fire::railgun::charges(&mut stage),
            Tower::Tesla => fire::tesla::charges(&mut stage),
            Tower::Flamer => fire::flamer::burns(&mut stage),
            Tower::Cryo => fire::cryo::breathes(&mut stage),
            Tower::Relay => fire::relay::feeds(&mut stage),
            Tower::Toxin => fire::toxin::drips(&mut stage),
            _ => {}
        }
    }

    for d in sim.drones.iter().filter(|_| going) {
        let place = |e: Entity| spots.get(e).ok().map(GlobalTransform::compute_transform);
        let Some(e) = shown.others.get(&d.id) else { continue };
        let gun = views.get(*e).ok().and_then(|m| place(m.muzzles.first()?.node));
        if let (Some(place), Some(gun)) = (place(*e), gun) {
            fire::drones::readies(&mut canvas, &b, d, &place, &gun);
        }
    }

    for z in sim.zones.iter().filter(|z| z.harm == Harm::Toxin) {
        fire::toxin::lies(&mut canvas, &mut fx, map, z, now, dt, going);
    }

    // what is still in the air when it is all over is not left hanging there
    for s in sim.shots.iter().filter(|s| s.kind != ShotKind::Rocket && sim.phase == Phase::Fighting) {
        let start = match s.kind {
            ShotKind::Glob => fx.kept.get(&s.id).map(|k| (fire::toxin::left(k), Vec3::Y)),
            _ => shown.starts.get(&s.id).copied(),
        };
        let at = on_its_way(s, start, b.part * DT);
        canvas.pool(false, at.with_y(0.02), 0.13, LinearRgba::new(0.0, 0.0, 0.0, 0.4));
        if shown.flights.contains_key(&s.id) {
            continue;
        }
        fire::flies(&mut canvas, &mut fx, s, glob_flown(s, b.part * DT), dt, going);
    }
    for m in sim.mines.iter().filter(|m| m.arming <= 0.0) {
        if let Some(l) = shown.mines.get(&m.id) {
            fire::minelayer::waits(&mut canvas, m, &l.make, now);
        }
    }

    canvas.there.clear();
    canvas.guns.clear();
    for d in &sim.drones {
        if let Some(m) = shown.others.get(&d.id).and_then(|e| views.get(*e).ok()) {
            canvas.guns.insert(d.id, m.ends);
        }
    }
    for c in sim.creatures.iter().filter(|c| !c.under && c.inside <= 0.0 && c.health > 0.0) {
        let spec = c.spec();
        canvas.there.insert(c.id, world(b.at(c.id, c.at), if spec.flies { HIGH } else { 0.12 }));
        if b.range {
            continue;
        }
        let ground = height(map.cell(c.here));
        let at = b.at(c.id, c.at);
        // (sails throw a wide one)
        let wide = if dress::is(c, Breed::Drifter) { 2.3 } else { 1.25 };
        let (size, dark) = shadow(c.size() * wide + 0.08);
        let low = if spec.flies { 0.14 } else { ground + 0.02 };
        canvas.pool(false, world(at, low), size, dark);
        let body = if spec.flies { HIGH } else { 0.16 + c.over };
        if c.boss() {
            // whoever leads them stands in a light of its own
            let beat = 0.75 + 0.25 * (now * 3.0).sin();
            let wide = c.body().legs;
            canvas.pool(true, world(at, low + 0.012), wide * 2.0 + 0.35, rgb(1.0, 0.07, 0.03) * (0.55 * beat));
            canvas.ring(true, world(at, low + 0.014), wide * 1.3 + 0.12, 0.06, rgb(1.0, 0.10, 0.04) * (1.5 * beat));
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
                canvas.ray(from, from + (way * 0.35 + Vec3::Y) * tall, 0.16 * left, FROST * 0.9);
            }
            canvas.pool(true, foot + Vec3::Y * 0.02, c.size() * 1.5 + 0.2, FROST * 0.25 * left);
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
            // (what an alpha wears stands high)
            let high = if c.alpha > 1.0 {
                2.6
            } else if c.boss() {
                1.5
            } else {
                0.7
            };
            let over = world(at, body + 0.32 + if c.alpha > 1.0 { dress::bulk(c) } else { c.size() } * high);
            let colour = if part > 0.5 { rgb(1.0, 0.5, 0.08) } else { rgb(1.0, 0.12, 0.05) };
            canvas.bar(true, over, wide + 0.07, tall + 0.07, 0.0, 1.0, LinearRgba::new(0.006, 0.005, 0.012, 1.0));
            canvas.bar(true, over, wide, tall, 0.0, part, colour);
            if dress::mends(c) {
                // what has just healed
                canvas.bar(true, over, wide, tall, (part - 0.10).max(0.0), part, HEAL * (0.45 + 0.35 * (now * 5.0).sin()));
            }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Shown>().init_resource::<Breeches>().add_systems(
        Update,
        (
            furnish,
            towers,
            aim::turns,
            aim::finds,
            turning,
            creatures.before(Dead),
            pearl::wear.before(Dead),
            dress::wear,
            freeze,
            burning,
            others,
            events,
            draw.after(Dead),
        )
            .chain()
            .after(Advance),
    );
}
