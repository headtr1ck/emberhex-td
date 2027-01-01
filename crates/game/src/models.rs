//! The models, loaded once at the start.

use std::collections::HashMap;

use bevy::asset::LoadState;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::WorldAsset;
use game3_sim::kinds::{ENEMIES, Enemy, TOWERS};

const OTHERS: [&str; 10] = ["drone", "mine", "mine_shock", "mine_cryo", "reactor", "cave", "nest", "rift", "alphas", "cores"];
/// What is left of the creatures: only meshes, see `shells.rs`.
const SHELLS: &str = "shells";

/// The signs of the interface: all in `assets/ui` but what belongs to the field.
pub const SIGNS: [&str; 41] = [
    "aegis",
    "back",
    "book",
    "cinder",
    "core_brood",
    "core_burrower",
    "core_crawler",
    "core_magmite",
    "core_manta",
    "core_mender",
    "core_shellback",
    "core_skitterer",
    "core_spore",
    "core_swarmling",
    "cross",
    "ember",
    "fast",
    "gear",
    "hex",
    "hex_line",
    "lance",
    "lock",
    "map",
    "pause",
    "play",
    "sell",
    "shield",
    "sight",
    "star",
    "stasis",
    "surge",
    "tick",
    "up",
    "wave",
    "who_biologist",
    "who_captain",
    "who_engineer",
    "who_hive",
    "who_hollow",
    "who_tally",
    "wrench",
];

#[derive(Clone)]
pub struct Moves {
    pub graph: Handle<AnimationGraph>,
    pub walk: AnimationNodeIndex,
    pub death: AnimationNodeIndex,
    pub walk_time: f32,
    pub death_time: f32,
}

pub struct Model {
    pub scene: Handle<WorldAsset>,
    pub moves: Option<Moves>,
}

#[derive(Resource, Default)]
pub struct Models {
    loading: HashMap<&'static str, Handle<Gltf>>,
    ready: HashMap<&'static str, Model>,
    pub done: bool,
    /// What the ground is made of, the signs, and the small pictures of all towers and creatures: held, so that they are
    /// there whenever they are needed, and don't appear one after the other.
    pictures: Vec<Handle<Image>>,
    pub part: f32,
}

impl Models {
    pub fn get(&self, id: &str) -> Option<&Model> {
        self.ready.get(id)
    }

    /// All that is in a file.
    pub fn file(&self, id: &str) -> Option<&Handle<Gltf>> {
        self.loading.get(id)
    }
}

/// How far one cycle of its walk carries a creature, in hexes (see docs/models.md).
pub fn stride(enemy: Enemy) -> f32 {
    match enemy {
        Enemy::Crawler => 0.42,
        Enemy::Skitterer => 0.62,
        Enemy::Swarmling => 0.26,
        Enemy::Shellback => 0.24,
        Enemy::Spore => 0.6,
        Enemy::Manta => 1.0,
        Enemy::Mender => 0.22,
        Enemy::Brood => 0.22,
        Enemy::Wraith => 0.6,
        Enemy::Magmite => 0.40,
        Enemy::Burrower => 1.0,
        Enemy::Queen => 0.6,
        Enemy::Titan | Enemy::Hulk => 0.72,
        Enemy::Husk => 0.42,
        Enemy::Shard => 0.30,
        Enemy::Geode => 0.24,
        Enemy::Warden => 0.36,
        Enemy::Siphon => 0.8,
        Enemy::Hollow => 0.60,
    }
}

fn start(mut models: ResMut<Models>, assets: Res<AssetServer>) {
    let ids = TOWERS.iter().map(|t| t.spec().id).chain(ENEMIES.iter().map(|e| e.spec().id)).chain(OTHERS).chain([SHELLS]);
    models.pictures = crate::board::ground(&assets).into();
    models.pictures.extend(SIGNS.map(|name| assets.load(format!("ui/{name}.png"))));
    let small = TOWERS.iter().map(|t| t.spec().id).chain(ENEMIES.iter().map(|e| e.spec().id));
    models.pictures.extend(small.map(|id| assets.load(format!("icons/{id}.png"))));
    models.loading = ids.map(|id| (id, assets.load(format!("models/{id}.glb")))).collect();
}

fn finish(
    mut models: ResMut<Models>,
    assets: Res<AssetServer>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    if models.done {
        return;
    }
    let count = |id: &Handle<Gltf>| assets.is_loaded_with_dependencies(id) || matches!(assets.load_state(id), LoadState::Failed(_));
    let laid = |image: &Handle<Image>| matches!(assets.load_state(image), LoadState::Loaded | LoadState::Failed(_));
    let there = models.loading.values().filter(|h| count(h)).count() + models.pictures.iter().filter(|i| laid(i)).count();
    let all = models.loading.len() + models.pictures.len();
    models.part = there as f32 / all as f32;
    if there < all {
        return;
    }
    let loading = std::mem::take(&mut models.loading);
    for (id, handle) in &loading {
        let Some(gltf) = gltfs.get(handle) else {
            warn!("no model for {id}");
            continue;
        };
        let clip = |name: &str| gltf.named_animations.get(name).cloned();
        let moves = clip("walk").zip(clip("death")).map(|(walk, death)| {
            let walk_time = clips.get(&walk).map_or(1.0, |c| c.duration());
            let death_time = clips.get(&death).map_or(1.0, |c| c.duration());
            let (graph, nodes) = AnimationGraph::from_clips([walk, death]);
            Moves { graph: graphs.add(graph), walk: nodes[0], death: nodes[1], walk_time, death_time }
        });
        let Some(scene) = gltf.default_scene.clone().or_else(|| gltf.scenes.first().cloned()) else { continue };
        models.ready.insert(id, Model { scene, moves });
    }
    // the handles are kept: what isn't held is thrown away
    models.loading = loading;
    models.done = true;
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Models>().add_systems(Startup, start).add_systems(PreUpdate, finish);
}
