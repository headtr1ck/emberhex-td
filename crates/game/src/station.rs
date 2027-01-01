//! The rooms of the station and who is in them: what is seen behind the workshop, and behind every talk.
//!
//! Each room is a model of its own (see `docs/models.md`), far above the field. Its light is painted on it;
//! only who stands there, and what lies on the bench, is lit by the few lamps that the room names. The one
//! camera of the game goes there, and the demonstration behind the menus stands still meanwhile.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::time::Duration;

use bevy::animation::transition::AnimationTransitions;
use bevy::asset::{LoadState, RenderAssetUsages};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::{Gltf, GltfExtras, GltfLoaderSettings, GltfMaterialName, GltfMesh};
use bevy::mesh::morph::MorphWeights;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldInstanceReady};
use game3_sim::kinds::{Enemy, LAST, Tower};
use game3_sim::powers::Power;

use crate::battle::Battle;
use crate::canvas::Look;
use crate::device::Shaders;
use crate::effects::{Bit, Effects, rgb};
use crate::hologram::Hologram;
use crate::lying;
use crate::models::Models;
use crate::story::{Voice, Who};
use crate::ui::NIGHT;
use crate::view::Step;

/// Vertical, as the rooms are made for.
pub const FOV: f32 = 45.0;
/// So far above the field, and from one another.
const ABOVE: f32 = 400.0;
const APART: f32 = 120.0;
/// Seconds until a room has come out of the dark, and until the camera has gone nearer.
const RISE: f32 = 0.35;
const GLIDE: f32 = 0.9;
/// So much of the way to `camera_near` it goes: all of it is too near on a phone.
const NEARER: f32 = 0.7;

/// The files, by the name of the room or the person.
const FILES: [&str; 7] = ["room_tech", "room_bio", "room_command", "reyes", "nwosu", "varga", "tally"];

/// What lies on the bench, stands on the table, or floats above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    Tower(Tower, u8, u8),
    Dead(Enemy),
    Power(Power),
}

/// What is to be seen now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Show {
    pub who: Who,
    /// Their face, or the whole room.
    pub near: bool,
    pub thing: Option<Thing>,
}

#[derive(Resource, Default)]
pub struct Station {
    files: HashMap<&'static str, Handle<Gltf>>,
    /// Since when they are on their way.
    asked: Option<f32>,
    /// What is asked for; nothing outside of the rooms.
    pub show: Option<Show>,
    /// Something has worked: they are glad, and sparks fly.
    pub cheer: bool,
    /// How far it has come out of the dark, and how near the camera is.
    light: f32,
    near: f32,
    /// Seconds since it was entered.
    time: f32,
    /// So many frames in a row nothing was missing in it, and so many seconds it has been dark.
    still: u32,
    dark: f32,
    /// So many of the rooms have been tried out.
    tried: usize,
}

/// A room comes out of the dark once nothing was missing in it for so many frames, or after so many seconds anyway.
const STILL: u32 = 6;
const PATIENCE: f32 = 4.0;

impl Station {
    /// Whether somebody has come in and can't see anything yet.
    pub fn waits(&self) -> bool {
        self.show.is_some() && self.light <= 0.0 && self.dark < PATIENCE
    }

    /// Dark again, until all is there.
    fn darken(&mut self) {
        let near = self.show.is_some_and(|s| s.near);
        (self.light, self.near, self.still, self.dark) = (0.0, if near { 1.0 } else { 0.0 }, 0, 0.0);
    }

    /// Whether all that is needed for this is there.
    fn ready(&self, id: &str, gltfs: &Assets<Gltf>) -> bool {
        self.files.get(id).is_some_and(|h| gltfs.contains(h))
    }
}

/// One room with one person in it, as long as anybody is talked to.
#[derive(Component)]
pub struct Set {
    who: Who,
    /// The points it names, and what is shown only at times.
    points: HashMap<String, Entity>,
    thing: Option<(Thing, Entity)>,
    there: bool,
    /// Nobody is to see it: see `rehearse`.
    trial: bool,
}

/// What the person of a set is doing.
#[derive(Component, Default)]
struct Person {
    player: Option<Entity>,
    moves: HashMap<&'static str, (AnimationNodeIndex, f32)>,
    doing: &'static str,
    /// Seconds since it began, and until they close their eyes again.
    since: f32,
    blink: f32,
    /// Their faces, with the place of each expression among the weights.
    faces: Vec<(Entity, HashMap<String, usize>)>,
    mouth: Mouth,
    /// The syllable they are at: how the mouth stands for it, how long it takes, and how much of it is over.
    syllable: (Mouth, f32, f32),
    cheer: f32,
    /// What shines in the colour of whoever speaks through them, and that colour.
    voice: Option<Handle<Hologram>>,
    colour: Option<LinearRgba>,
}

/// A mouth, or what a machine has for one. Everything from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouth {
    pub open: f32,
    pub wide: f32,
    pub round: f32,
}

impl Mouth {
    /// How it stands for a letter.
    pub fn of(letter: char) -> Self {
        let (open, wide, round) = match letter.to_ascii_lowercase() {
            'a' => (0.8, 0.25, 0.0),
            'e' => (0.4, 0.6, 0.0),
            'i' | 'y' => (0.25, 0.85, 0.0),
            'o' => (0.55, 0.0, 0.75),
            'u' | 'w' | 'q' => (0.25, 0.0, 1.0),
            'b' | 'm' | 'p' | '.' | ',' | '?' | '!' | ':' | ';' => (0.0, 0.0, 0.0),
            'f' | 'v' => (0.08, 0.3, 0.0),
            ' ' => (0.12, 0.1, 0.0),
            _ => (0.22, 0.3, 0.05),
        };
        Self { open, wide, round }
    }

    /// So far into the syllable: the lips open for it, and nearly meet before the next.
    fn at(self, part: f32) -> Self {
        let much = 0.2 + 0.8 * (part.clamp(0.0, 1.0) * PI).sin();
        Self { open: self.open * much, wide: self.wide * much, round: self.round * much }
    }

    fn towards(&mut self, to: Self, part: f32) {
        self.open += (to.open - self.open) * part;
        self.wide += (to.wide - self.wide) * part;
        self.round += (to.round - self.round) * part;
    }
}

/// So many seconds a syllable takes, at least and at most: about as fast as people speak, however fast it is typed.
const SYLLABLE: (f32, f32) = (0.19, 0.28);

/// How far the lids are down, so long after they began to close.
fn lids(time: f32) -> f32 {
    if !(0.0..0.2).contains(&time) { 0.0 } else { 1.0 - (time / 0.1 - 1.0).abs() }
}

impl Who {
    /// The room somebody is in, and their own model.
    pub fn at(self) -> (&'static str, &'static str) {
        match self {
            Who::Reyes => ("room_tech", "reyes"),
            Who::Nwosu => ("room_bio", "nwosu"),
            Who::Varga => ("room_command", "varga"),
            // whoever has no body speaks through the station
            Who::Tally | Who::Hive | Who::Hollow => ("room_command", "tally"),
        }
    }

    /// Two who share a room and a body share a set.
    fn seen(self) -> Self {
        if matches!(self, Who::Hive | Who::Hollow) { Who::Tally } else { self }
    }
}

/// They come after everything else, so that nobody waits for them before the menu is there. While somebody plays they
/// go: their pictures would take as much memory as all the rest. As soon as it is won or lost they come again.
fn load(
    models: Res<Models>,
    battle: Option<Res<Battle>>,
    gltfs: Res<Assets<Gltf>>,
    mut station: ResMut<Station>,
    assets: Res<AssetServer>,
    time: Res<Time<Real>>,
) {
    let played = battle.is_some_and(|b| b.demo.is_none() && !b.counted);
    if played && station.show.is_none() {
        if !station.files.is_empty() {
            station.files.clear();
            station.asked = None;
        }
        return;
    }
    // one after the other, as each needs much room while it is unpacked, and first whoever is waited for
    let there = |h: &Handle<Gltf>| gltfs.contains(h) || matches!(assets.load_state(h), LoadState::Failed(_));
    if !models.done || !station.files.values().all(there) {
        return;
    }
    let wanted = station.show.map(|s| s.who.at());
    let first = wanted.into_iter().flat_map(|(room, person)| [room, person]);
    if let Some(id) = first.chain(FILES).find(|id| !station.files.contains_key(id)) {
        let load = assets.load_builder().with_settings(|s: &mut GltfLoaderSettings| s.load_materials = RenderAssetUsages::RENDER_WORLD);
        station.files.insert(id, load.load(format!("models/{id}.glb")));
        station.asked.get_or_insert(time.elapsed_secs());
    } else if let Some(asked) = station.asked.take() {
        info!("the rooms are there after {:.1} s", time.elapsed_secs() - asked);
    }
}

/// Puts up the set that is asked for, and takes all down when nobody is there any more.
fn stage(
    mut commands: Commands,
    mut station: ResMut<Station>,
    gltfs: Res<Assets<Gltf>>,
    mut sets: Query<(Entity, &Set, &mut Visibility)>,
    assets: Res<AssetServer>,
) {
    let Some(show) = station.show else {
        for (e, ..) in sets.iter().filter(|(_, s, _)| !s.trial) {
            commands.entity(e).despawn();
            station.darken();
            station.time = 0.0;
        }
        return;
    };
    let who = show.who.seen();
    for (e, set, mut seen) in &mut sets {
        if set.trial {
            commands.entity(e).try_despawn();
            continue;
        }
        let want = if set.who == who { Visibility::Inherited } else { Visibility::Hidden };
        if *seen != want {
            *seen = want;
            station.darken();
        }
    }
    let (room, person) = who.at();
    let lost = |id| station.files.get(id).is_some_and(|h| matches!(assets.load_state(h), LoadState::Failed(_)));
    // nobody is to come into a room that is already seen
    let there = station.ready(room, &gltfs) && (station.ready(person, &gltfs) || lost(person));
    if lost(room) || !there || sets.iter().any(|(_, s, _)| s.who == who && !s.trial) {
        return;
    }
    let Some(scene) = station.files.get(room).and_then(|h| gltfs.get(h)).and_then(|g| g.default_scene.clone()) else { return };
    station.darken();
    put_up(&mut commands, who, scene, false);
}

fn put_up(commands: &mut Commands, who: Who, scene: Handle<WorldAsset>, trial: bool) {
    let at = Vec3::Y * (ABOVE + APART * who as usize as f32);
    let set = Set { who, points: default(), thing: None, there: false, trial };
    commands.spawn((set, WorldAssetRoot(scene), Transform::from_translation(at), Visibility::Inherited)).observe(furnish);
}

/// Who is in the rooms, each once.
const ALL: [Who; 4] = [Who::Reyes, Who::Nwosu, Who::Varga, Who::Tally];

/// What is drawn for the first time isn't there at once: its shader has to be made, and then a room would appear piece by
/// piece. So behind the menu each room is put up once and drawn, high above and where nobody looks.
fn rehearse(
    mut commands: Commands,
    mut station: ResMut<Station>,
    gltfs: Res<Assets<Gltf>>,
    sets: Query<(Entity, &Set)>,
    people: Query<&Person>,
    children: Query<&Children>,
    drawn: Query<(), (With<Mesh3d>, Without<NoFrustumCulling>)>,
    shaders: Res<Shaders>,
    time: Res<Time<Real>>,
) {
    let Some(&who) = ALL.get(station.tried) else { return };
    // (all of it has to be there, or the next one would be unpacked meanwhile)
    if station.show.is_some() || station.asked.is_some() || !FILES.iter().all(|id| station.ready(id, &gltfs)) {
        sets.iter().filter(|(_, s)| s.trial).for_each(|(e, _)| commands.entity(e).try_despawn());
        return;
    }
    let Some((e, set)) = sets.iter().find(|(_, s)| s.trial) else {
        let scene = station.files.get(who.at().0).and_then(|h| gltfs.get(h)).and_then(|g| g.default_scene.clone());
        (station.still, station.dark) = (0, 0.0);
        if let Some(scene) = scene {
            put_up(&mut commands, who, scene, true);
        }
        return;
    };
    for part in children.iter_descendants(e).filter(|e| drawn.contains(*e)) {
        commands.entity(part).insert(NoFrustumCulling);
    }
    let there = set.there && people.iter().any(|p| p.player.is_some());
    station.still = if there && shaders.waiting() == 0 { station.still + 1 } else { 0 };
    station.dark += time.delta_secs();
    if station.still > STILL || station.dark > PATIENCE {
        commands.entity(e).despawn();
        (station.still, station.dark) = (0, 0.0);
        station.tried += 1;
    }
}

/// When a room has come: its lamps, its movement, and who stands in it.
fn furnish(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut sets: Query<&mut Set>,
    children: Query<&Children>,
    names: Query<(&Name, Option<&GltfExtras>)>,
    mut players: Query<&mut AnimationPlayer>,
    station: Res<Station>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Ok(mut set) = sets.get_mut(ready.entity) else { return };
    let (room, body) = set.who.at();
    let file = |id| station.files.get(id).and_then(|h| gltfs.get(h));
    for e in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(e)
            && let Some(clip) = file(room).and_then(|g| g.named_animations.get("room"))
        {
            let (graph, node) = AnimationGraph::from_clip(clip.clone());
            commands.entity(e).insert(AnimationGraphHandle(graphs.add(graph)));
            player.play(node).repeat();
        }
        let Ok((name, extras)) = names.get(e) else { continue };
        let name = name.as_str();
        if name.starts_with("lamp_") {
            commands.entity(e).insert(lamp(extras.map_or("", |x| &x.value)));
        } else if set.trial {
            // (here all is to be drawn)
        } else if name == "only_station" && set.who == Who::Varga
            || name == "only_ship" && set.who == Who::Tally
            || name.starts_with("holo_")
        {
            commands.entity(e).insert(Visibility::Hidden);
        }
        set.points.insert(name.into(), e);
    }
    set.there = true;
    let place = ["tally", "stand"].into_iter().filter(|p| *p != "tally" || body == "tally").find_map(|p| set.points.get(p));
    let (Some(place), Some(scene)) = (place, file(body).and_then(|g| g.default_scene.clone())) else { return };
    commands.entity(*place).with_children(|c| {
        c.spawn((Person { blink: 2.0, ..default() }, WorldAssetRoot(scene), Transform::default(), Visibility::Inherited)).observe(wake);
    });
}

/// A lamp as the room describes it: its colour, and its strength as of a lamp in Blender.
fn lamp(told: &str) -> PointLight {
    let told: serde_json::Value = serde_json::from_str(told).unwrap_or_default();
    let of = |key: &str, else_: f32| told.get(key).and_then(serde_json::Value::as_f64).map_or(else_, |v| v as f32);
    PointLight {
        color: Color::linear_rgb(of("r", 1.0), of("g", 1.0), of("b", 1.0)),
        intensity: of("power", 40.0) * WATT,
        range: 9.0,
        radius: 0.08,
        shadow_maps_enabled: false,
        ..default()
    }
}
/// What a watt of Blender's lamps is worth here, so that both look the same without tone mapping.
const WATT: f32 = 1700.0;

/// When somebody has come: their movements, and their face.
fn wake(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut people: Query<(&mut Person, &ChildOf)>,
    parents: Query<&ChildOf>,
    sets: Query<&Set>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    faces: Query<&MorphWeights>,
    worn: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    (materials, mut lights): (Res<Assets<StandardMaterial>>, ResMut<Assets<Hologram>>),
    station: Res<Station>,
    gltfs: Res<Assets<Gltf>>,
    meshes: (Res<Assets<GltfMesh>>, Res<Assets<Mesh>>),
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Ok((mut person, on)) = people.get_mut(ready.entity) else { return };
    let set = parents.iter_ancestors(on.parent()).chain([on.parent()]).find_map(|e| sets.get(e).ok());
    let Some(file) = set.and_then(|s| station.files.get(s.who.at().1)).and_then(|h| gltfs.get(h)) else { return };
    // the names of the expressions stand with the mesh
    let known: Vec<HashMap<String, usize>> = file
        .meshes
        .iter()
        .filter_map(|m| {
            meshes.0.get(m)?.primitives.iter().find_map(|p| meshes.1.get(&p.mesh)?.morph_target_names().map(<[String]>::to_vec))
        })
        .map(|names| names.into_iter().enumerate().map(|(i, n)| (n, i)).collect())
        .collect();
    for e in children.iter_descendants(ready.entity) {
        if let Ok(face) = faces.get(e) {
            let named = known.iter().find(|k| k.len() == face.weights().len()).cloned().unwrap_or_default();
            person.faces.push((e, named));
        }
        if let Ok((name, worn)) = worn.get(e)
            && name.0 == "voice"
        {
            // what speaks is made of light, all of it of one
            let tones = materials.get(worn).and_then(|m| m.base_color_texture.clone());
            let light = person.voice.get_or_insert_with(|| lights.add(Hologram { colour: LinearRgba::WHITE, tones })).clone();
            commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(light));
        }
        if players.contains(e) {
            let mut graph = AnimationGraph::new();
            for what in ["idle", "talk", "work", "glad"] {
                if let Some(clip) = file.named_animations.get(what) {
                    let node = graph.add_clip(clip.clone(), 1.0, graph.root);
                    person.moves.insert(what, (node, clips.get(clip).map_or(1.0, AnimationClip::duration)));
                }
            }
            commands.entity(e).insert((AnimationGraphHandle(graphs.add(graph)), AnimationTransitions::new()));
            person.player = Some(e);
        }
    }
}

/// Changes what lies on the bench.
fn serve(
    mut commands: Commands,
    station: Res<Station>,
    mut sets: Query<&mut Set>,
    models: Res<Models>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    gltfs: Res<Assets<Gltf>>,
) {
    let Some(show) = station.show else { return };
    for mut set in &mut sets {
        if set.who != show.who.seen() || !set.there || set.thing.map(|t| t.0) == show.thing {
            continue;
        }
        match set.thing.take() {
            Some((Thing::Power(_), e)) => drop(commands.entity(e).insert(Visibility::Hidden)),
            Some((_, e)) => commands.entity(e).despawn(),
            None => {}
        }
        let (Some(thing), Some(bench)) = (show.thing, set.points.get("bench").copied()) else { continue };
        let new = match thing {
            Thing::Power(p) => {
                let Some(e) = set.points.get(&format!("holo_{}", p.spec().id)).copied() else { continue };
                commands.entity(e).insert(Visibility::Inherited);
                e
            }
            Thing::Tower(t, level, form) => {
                let Some(m) = models.get(t.spec().id) else { continue };
                let new = (Turned, WorldAssetRoot(m.scene.clone()), Transform::default(), Visibility::Inherited, ChildOf(bench));
                let show = move |ready: On<WorldInstanceReady>, mut commands: Commands, children: Query<&Children>, names: Query<&Name>| {
                    for e in children.iter_descendants(ready.entity) {
                        let step = names.get(e).map_or(Step::Always, |n| Step::part(n.as_str()));
                        if !step.there(level, form) {
                            commands.entity(e).insert(Visibility::Hidden);
                        }
                    }
                };
                commands.spawn(new).observe(show).id()
            }
            Thing::Dead(e) => {
                let Some(m) = models.get(e.spec().id) else { continue };
                let clip = models.file(e.spec().id).and_then(|h| gltfs.get(h)).and_then(|g| g.named_animations.get("death")).cloned();
                let graph = clip.map(AnimationGraph::from_clip).map(|(g, node)| (graphs.add(g), node));
                let new = (WorldAssetRoot(m.scene.clone()), lying::lies(e), Visibility::Inherited, ChildOf(bench));
                // the doctor has opened those with a back for it
                if let Some(cut) = set.points.get("cut").copied() {
                    let seen = if lying::cut(e).is_some() { Visibility::Inherited } else { Visibility::Hidden };
                    commands.entity(cut).insert((ChildOf(bench), lying::cut(e).unwrap_or_default(), seen));
                }
                let lie = move |ready: On<WorldInstanceReady>,
                                mut commands: Commands,
                                children: Query<&Children>,
                                mut players: Query<&mut AnimationPlayer>| {
                    let Some((graph, node)) = &graph else { return };
                    for e in children.iter_descendants(ready.entity) {
                        if let Ok(mut player) = players.get_mut(e) {
                            // (it is over at once: they have been dead for a while)
                            player.play(*node).seek_to(60.0);
                            commands.entity(e).insert(AnimationGraphHandle(graph.clone()));
                        }
                    }
                };
                commands.spawn(new).observe(lie).id()
            }
        };
        set.thing = Some((thing, new));
    }
}

/// Turns slowly on the bench, to be seen from all sides.
#[derive(Component)]
struct Turned;

fn turn(mut all: Query<&mut Transform, With<Turned>>, time: Res<Time<Real>>) {
    for mut at in &mut all {
        at.rotation = Quat::from_rotation_y(0.6 + time.elapsed_secs() * 0.28);
    }
}

/// What they do, what their face does, and how glad they are.
fn act(
    mut station: ResMut<Station>,
    voice: Res<Voice>,
    mut people: Query<(&mut Person, &InheritedVisibility)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut faces: Query<&mut MorphWeights>,
    sets: Query<&Set>,
    places: Query<&GlobalTransform>,
    mut fx: ResMut<Effects>,
    mut lights: ResMut<Assets<Hologram>>,
    time: Res<Time<Real>>,
) {
    let dt = time.delta_secs();
    let Some(show) = station.show else { return };
    station.time += dt;
    let cheer = std::mem::take(&mut station.cheer);
    if cheer && let Some(set) = sets.iter().find(|s| s.who == show.who.seen()) {
        let point = |name: &str| places.get(*set.points.get(name)?).ok().map(GlobalTransform::compute_transform);
        let bench = point("bench").unwrap_or_default();
        lift(&mut fx, bench.translation, bench.scale.x, show.who.is().3.to_linear());
        if show.who == Who::Reyes {
            ["fx_0", "fx_1"].iter().filter_map(|p| point(p)).for_each(|at| weld(&mut fx, at.translation, bench.scale.x * 0.5));
        }
    }
    let speaks = voice.speaks();
    for (mut p, seen) in &mut people {
        if !seen.get() {
            continue;
        }
        p.since += dt;
        p.blink -= dt;
        p.cheer = if cheer { 2.2 } else { (p.cheer - dt).max(0.0) };
        // for a while they only stand there, and then go back to what they were at
        let bored = p.doing == "idle" && p.since > 7.0 && !show.near || p.doing == "work" && p.since < 11.0;
        let want = match () {
            () if p.cheer > 0.2 => "glad",
            () if speaks => "talk",
            () if bored => "work",
            () => "idle",
        };
        if want != p.doing
            && let Some(&(node, _)) = p.moves.get(want)
            && let Some((mut player, mut moves)) = p.player.and_then(|e| players.get_mut(e).ok())
        {
            let first = p.doing.is_empty();
            let playing = moves.play(&mut player, node, Duration::from_millis(if first { 0 } else { 450 }));
            if want != "glad" {
                playing.repeat();
            }
            (p.doing, p.since) = (want, 0.0);
        }
        let new = show.who.is().3.to_linear();
        if p.colour != Some(new)
            && let Some(mut m) = p.voice.as_ref().and_then(|v| lights.get_mut(v))
        {
            // over into the colour of the other voice, and it is that when nearly there
            let old = p.colour.map_or(new, |_| m.colour);
            let now = old.mix(&new, (dt * 6.0).min(1.0));
            let there = (now.to_vec3() - new.to_vec3()).length() < 0.02 || p.colour.is_none();
            m.colour = if there { new } else { now };
            p.colour = if there { Some(new) } else { p.colour };
        }
        p.syllable.2 += dt;
        if p.syllable.2 >= p.syllable.1 {
            p.syllable = (voice.vowel().map_or(default(), Mouth::of), fx.between(SYLLABLE.0, SYLLABLE.1), 0.0);
        }
        let to = if speaks { p.syllable.0.at(p.syllable.2 / p.syllable.1) } else { default() };
        p.mouth.towards(to, 1.0 - (-dt * 16.0).exp());
        if p.blink < -0.2 {
            p.blink = fx.between(1.6, 5.2);
        }
        let look = [
            ("open", p.mouth.open),
            ("wide", p.mouth.wide),
            ("round", p.mouth.round),
            ("smile", if p.cheer > 0.0 { (p.cheer * 1.5).min(0.9) } else { 0.12 }),
            ("blink", lids(-p.blink)),
            ("brows", if speaks { 0.25 + 0.25 * (p.since * 1.7).sin() } else { 0.0 }),
        ];
        for (e, named) in &p.faces {
            let Ok(mut face) = faces.get_mut(*e) else { continue };
            for (name, value) in look {
                if let Some(weight) = named.get(name).and_then(|i| face.weights_mut().get_mut(*i)) {
                    *weight = value;
                }
            }
        }
    }
}

/// Something has been made better: a ring of light goes up round it, `wide` as it is.
fn lift(fx: &mut Effects, at: Vec3, wide: f32, colour: LinearRgba) {
    for n in 0..3u8 {
        fx.after(f32::from(n) * 0.22, move |fx| {
            fx.show(1.0, move |canvas, part| {
                let fade = (part * 8.0).min(1.0) * (1.0 - part);
                let radius = wide * (0.62 - 0.12 * part);
                canvas.ring(true, at + Vec3::Y * wide * 1.15 * part, radius, wide * 0.09, colour * (fade * 1.6));
            });
        });
    }
}

/// And in the workshop the arms weld on it, blow by blow.
fn weld(fx: &mut Effects, at: Vec3, size: f32) {
    let hot = rgb(3.4, 1.9, 0.7);
    for n in 0..6u8 {
        fx.after(f32::from(n) * 0.13, move |fx| {
            let turn = fx.between(0.0, TAU);
            fx.bit(Bit { at, life: 0.12, size: (0.5 * size, 0.3 * size), colour: hot * 1.4, look: Look::Star, turn, ..default() });
            fx.bit(Bit { at, life: 0.18, size: (0.9 * size, 0.7 * size), colour: hot * 0.35, ..default() });
            for _ in 0..7 {
                let speed = (fx.any() + Vec3::Y * 0.4) * 1.9 * size;
                let life = fx.between(0.35, 0.8);
                let size = (0.05 * size, 0.015 * size);
                fx.bit(Bit { at, speed, fall: 5.0, life, size, colour: hot, to: Some(rgb(1.6, 0.3, 0.05)), streak: 0.05, ..default() });
            }
        });
    }
}

/// The dark between two rooms.
#[derive(Component)]
struct Dark;

fn dim(
    mut commands: Commands,
    mut station: ResMut<Station>,
    sets: Query<&Set>,
    mut dark: Query<(&mut BackgroundColor, &mut Visibility), With<Dark>>,
    shaders: Res<Shaders>,
    time: Res<Time<Real>>,
) {
    let there = station.show.is_some_and(|s| sets.iter().any(|set| set.there && !set.trial && set.who == s.who.seen()));
    let near = station.show.is_some_and(|s| s.near);
    let dt = time.delta_secs();
    if station.show.is_some() && station.light <= 0.0 {
        station.dark += dt;
        station.still = if there && shaders.waiting() == 0 { station.still + 1 } else { 0 };
    }
    let whole = station.still >= STILL || station.dark > PATIENCE;
    station.light = if there && (whole || station.light > 0.0) { (station.light + dt / RISE).min(1.0) } else { 0.0 };
    station.near = (station.near + if near { dt } else { -dt } / GLIDE).clamp(0.0, 1.0);
    let Ok((mut colour, mut seen)) = dark.single_mut() else {
        let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
        commands.spawn((Dark, whole, BackgroundColor(NIGHT), GlobalZIndex(-1), Visibility::Hidden, Pickable::IGNORE));
        return;
    };
    let want = if station.show.is_some() && station.light < 1.0 { Visibility::Inherited } else { Visibility::Hidden };
    if *seen != want {
        *seen = want;
    }
    if want == Visibility::Inherited {
        colour.0 = NIGHT.with_alpha(1.0 - station.light * station.light);
    }
}

/// Where the camera is in the room that is shown: it breathes a little, so that the room has depth.
pub fn eye(station: &Station, sets: &Query<&Set>, places: &Query<&GlobalTransform, Without<Camera3d>>) -> Option<Transform> {
    let who = station.show?.who.seen();
    let set = sets.iter().find(|s| s.who == who && s.there)?;
    let point = |name: &str| places.get(*set.points.get(name)?).ok().map(|g| g.compute_transform().with_scale(Vec3::ONE));
    let far = point("camera")?;
    let near = point("camera_near").unwrap_or(far);
    let s = NEARER * station.near * station.near * (3.0 - 2.0 * station.near);
    let mut at =
        Transform { translation: far.translation.lerp(near.translation, s), rotation: far.rotation.slerp(near.rotation, s), ..default() };
    let t = station.time * TAU;
    let sway = Vec3::new((t / 13.0).sin() * 0.035, (t / 9.0).sin() * 0.012, 0.0) * (1.0 - 0.5 * s);
    at.translation += at.rotation * sway;
    // (it goes on looking at about the same place)
    at.rotation *= Quat::from_rotation_y(sway.x / 2.4);
    Some(at)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Station>()
        .add_systems(Update, (load, stage, rehearse, serve, turn, act, dim).chain().before(crate::battle::Advance));
}

#[cfg(test)]
pub fn mouth(world: &mut World) -> Mouth {
    world.query::<&Person>().single(world).unwrap().mouth
}

#[cfg(test)]
impl Station {
    pub fn rehearsed(&self) -> bool {
        self.tried == ALL.len()
    }
    pub fn lit(&self) -> bool {
        self.light >= 1.0
    }
}

/// Mastery makes a tower better in every level, and it shows: this is how it stands on the bench.
pub fn mastered(rank: u8) -> (u8, u8) {
    // from the third step on in the form that comes with it
    ((rank + 1).min(LAST), if rank + 1 >= LAST { 5 } else { 2 })
}
