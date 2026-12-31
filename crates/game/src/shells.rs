//! What lies on the field until the next wave: light, hollow shells of the dead, which fade.
//!
//! A shell is no entity, has no bones and no material of its own. Ten of them share one mesh, whose
//! colours hold all the light that falls on it, so that drawing it is as cheap as can be. It fades by
//! growing like the ground in colour, flat, and full of holes: nothing is ever seen through.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy};
use std::collections::HashMap;

use crate::board::Land;
use crate::corpses::{MOST, SPARE, Worn, flake, ichor};
use crate::effects::{Bit, Effects};
use crate::models::Models;
use crate::ragdoll::Solid;

/// From the moment one lies still, it takes so long to fade, in seconds.
pub const FADES: f32 = 45.0;
/// When the next wave comes, each waits up to so long, and what is left of it goes in so long.
pub const WAITS: f32 = 1.3;
pub const GOES: f32 = 3.0;
/// So long it takes until a body looks like a shell.
const DRIES: f32 = 2.5;
/// So many share one mesh.
const EACH: usize = 10;
/// A mesh is made anew no more often than this, in seconds.
const OFTEN: f32 = 0.1;
/// How bright the picture of the ground is in the mean, which its colours are multiplied by.
const GROUND: f32 = 0.473;

/// The light shell of a kind, made by `tools/models/shells.py`.
pub struct Mould {
    /// Hung on the bones while it falls: with its colours, and without them for what is of one colour.
    pub limp: Handle<Mesh>,
    pub bare: Handle<Mesh>,
    /// What is left when it is torn in two: the part with its head, and the other.
    pub halves: [Half; 2],
    /// The middle of it, and how far it reaches from there.
    pub heart: Vec3,
    pub reach: Vec3,
    at: Vec<Vec3>,
    normal: Vec<Vec3>,
    colour: Vec<Vec3>,
    bones: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    index: Vec<u32>,
    /// When each corner breaks off, as a part of the time it takes to fade.
    order: Vec<f32>,
}

/// A half of a shell.
pub struct Half {
    pub limp: Handle<Mesh>,
    /// Which of the corners of the whole it has.
    corners: Vec<u32>,
    index: Vec<u32>,
    /// Which bones it hangs on.
    pub bones: Vec<bool>,
}

/// They are torn across the middle of their length.
pub const TORN: f32 = 0.0;

#[derive(Resource, Default)]
pub struct Moulds {
    all: HashMap<Enemy, Mould>,
    /// What all of them wear, before it is tinted.
    pub coat: Handle<StandardMaterial>,
    done: bool,
}

impl Moulds {
    pub fn get(&self, kind: Enemy) -> Option<&Mould> {
        self.all.get(&kind)
    }
}

/// Always the same for the same number.
fn luck(n: usize) -> f32 {
    let mut h = (n as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1;
    h ^= h >> 15;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65536.0
}

impl Half {
    fn new(whole: &Mesh, meshes: &mut Assets<Mesh>, faces: &[u32]) -> Self {
        let mut corners = faces.to_vec();
        corners.sort_unstable();
        corners.dedup();
        let index = faces.iter().filter_map(|i| corners.binary_search(i).ok()).map(|i| i as u32).collect::<Vec<_>>();
        let mut limp = whole.clone();
        let mut bones = vec![];
        fn some<T: Copy>(all: &mut Vec<T>, corners: &[u32]) {
            *all = corners.iter().map(|i| all[*i as usize]).collect();
        }
        for (_, values) in limp.attributes_mut() {
            match values {
                VertexAttributeValues::Float32x2(v) => some(v, &corners),
                VertexAttributeValues::Float32x3(v) => some(v, &corners),
                VertexAttributeValues::Float32x4(v) => some(v, &corners),
                VertexAttributeValues::Uint16x4(v) => {
                    some(v, &corners);
                    bones = vec![false; v.iter().flatten().max().map_or(0, |n| *n as usize + 1)];
                    // (the first is the one it hangs on most)
                    v.iter().for_each(|b| bones[b[0] as usize] = true);
                }
                _ => {}
            }
        }
        limp.insert_indices(Indices::U32(index.clone()));
        Self { limp: meshes.add(limp), corners, index, bones }
    }
}

impl Mould {
    fn new(limp: Handle<Mesh>, meshes: &mut Assets<Mesh>) -> Option<Self> {
        let mesh = meshes.get(&limp)?;
        let all = |v: &[[f32; 3]]| v.iter().map(|p| Vec3::from_array(*p)).collect::<Vec<_>>();
        let at = all(mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?);
        let normal = all(mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?);
        let VertexAttributeValues::Float32x4(colour) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else { return None };
        let VertexAttributeValues::Uint16x4(bones) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)? else { return None };
        let VertexAttributeValues::Float32x4(weights) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)? else { return None };
        let colour = colour.iter().map(|c| Vec3::new(c[0], c[1], c[2])).collect();
        let index = mesh.indices()?.iter().map(|i| i as u32).collect();
        // it breaks in patches, what is far from the middle first
        let middle = at.iter().sum::<Vec3>() / at.len() as f32;
        let wide = at.iter().map(|p| p.distance(middle)).fold(0.01, f32::max);
        let patches: Vec<(Vec3, f32)> = (0..14)
            .map(|n| {
                let p = at[(luck(n) * at.len() as f32) as usize];
                (p, 0.12 + 0.68 * (0.5 * luck(n + 50) + 0.5 * (1.0 - p.distance(middle) / wide)))
            })
            .collect();
        let when = |(i, p): (usize, &Vec3)| {
            let patch = patches.iter().min_by(|a, b| a.0.distance_squared(*p).total_cmp(&b.0.distance_squared(*p)));
            patch.map_or(0.5, |b| b.1) + 0.12 * luck(i + 100)
        };
        let order = at.iter().enumerate().map(when).collect();
        let (bones, weights) = (bones.clone(), weights.clone());
        let index: Vec<u32> = index;
        let whole = mesh.clone();
        let side = |head: bool| -> Vec<u32> {
            let there = |f: &&[u32]| (f.iter().map(|i| at[*i as usize].z).sum::<f32>() / 3.0 < TORN) == head;
            index.chunks(3).filter(there).flatten().copied().collect()
        };
        let halves = [true, false].map(|head| Half::new(&whole, meshes, &side(head)));
        let reach = at.iter().fold(Vec3::ZERO, |far, p| far.max((p - middle).abs()));
        let mut bare = whole;
        bare.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        let bare = meshes.add(bare);
        Some(Self { limp, bare, halves, heart: middle, reach, at, normal, colour, bones, weights, index, order })
    }
}

/// Reads the shells once all models are there.
fn mould(
    mut moulds: ResMut<Moulds>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if moulds.done || !models.done {
        return;
    }
    moulds.done = true;
    let Some(file) = models.file("shells").and_then(|f| gltfs.get(f)) else { return };
    for kind in ENEMIES {
        let mesh = file.named_meshes.get(kind.spec().id).and_then(|m| parts.get(m)).and_then(|m| m.primitives.first());
        if let Some(mould) = mesh.and_then(|m| Mould::new(m.mesh.clone(), &mut meshes)) {
            moulds.all.insert(kind, mould);
        }
    }
}

/// The light on the field, as it falls on what lies there.
pub struct Lamps {
    /// Where each lamp is and how bright.
    lamps: Vec<(Vec3, Vec3)>,
    everywhere: Vec3,
    /// Where one looks from.
    eye: Vec3,
}

impl Lamps {
    pub fn new<'a>(
        lamps: impl Iterator<Item = (&'a DirectionalLight, &'a GlobalTransform)>,
        ambient: &GlobalAmbientLight,
        eye: Vec3,
    ) -> Self {
        let exposure = bevy::camera::Exposure::default().exposure();
        let lamps =
            lamps.map(|(l, t)| (*t.back(), l.color.to_linear().to_vec3() * l.illuminance * exposure / std::f32::consts::PI)).collect();
        Self { lamps, everywhere: ambient.color.to_linear().to_vec3() * ambient.brightness * exposure, eye }
    }

    /// What a place that is turned this way gets of it.
    fn on(&self, normal: Vec3) -> Vec3 {
        self.everywhere + self.lamps.iter().map(|(way, light)| *light * way.dot(normal).max(0.0)).sum::<Vec3>()
    }

    /// What shines back from something smooth.
    fn shine(&self, normal: Vec3, seen: Vec3) -> Vec3 {
        self.lamps.iter().map(|(way, light)| *light * (*way + seen).normalize_or_zero().dot(normal).max(0.0).powi(24)).sum()
    }
}

/// A corner of a shell where it lies.
struct Corner {
    at: Vec3,
    /// The height of the ground there.
    low: f32,
    breaks: f32,
    /// How it looked as a body, how it looks as a shell, and how the ground looks.
    body: Vec3,
    shell: Vec3,
    ground: Vec3,
}

struct Shell {
    kind: Enemy,
    half: Option<usize>,
    size: f32,
    at: Vec3,
    radius: f32,
    corners: Vec<Corner>,
    age: f32,
    /// How much of it is gone, from 0 to 1.
    gone: f32,
    /// How fast it goes, and how long it waits before it goes faster than usual.
    pace: f32,
    haste: Option<f32>,
}

impl Shell {
    /// All of it goes in so long, if it isn't about to already.
    fn hurry(&mut self, wait: f32, time: f32) {
        if self.haste.is_none() {
            self.haste = Some(wait);
            self.pace = (1.0 - self.gone) / time;
        }
    }

    fn put(&self, at: &mut Vec<[f32; 3]>, colour: &mut Vec<[f32; 4]>) {
        let dry = (self.age / DRIES).min(1.0);
        let dry = dry * dry * (3.0 - 2.0 * dry);
        let tall = 1.0 - 0.6 * self.gone * self.gone;
        for c in &self.corners {
            // broken off, it lies in the ground, and one looks into the dark in there
            let off = ((self.gone - c.breaks) / 0.06).clamp(0.0, 1.0);
            let high = (c.at.y - c.low) * tall;
            at.push([c.at.x, c.low + high * (1.0 - off) - 0.05 * off, c.at.z]);
            let seen = c.body.lerp(c.shell, dry).lerp(c.ground, self.gone) * (1.0 - 0.6 * off * (1.0 - self.gone));
            colour.push([seen.x, seen.y, seen.z, 1.0]);
        }
    }
}

/// Some shells that are drawn as one.
#[derive(Component, Default)]
pub struct Heap {
    shells: Vec<Shell>,
    /// Seconds since its mesh was made.
    old: f32,
    /// One has come or gone.
    news: bool,
}

/// What the tests see of a shell.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub kind: Enemy,
    pub at: Vec3,
    pub gone: f32,
    pub hurries: bool,
    /// How high its lowest corner is above the ground, and its highest.
    pub above: f32,
    pub tall: f32,
    /// How far it stretches from its middle.
    pub reach: f32,
    pub half: Option<usize>,
}

#[cfg(test)]
impl Heap {
    pub fn seen(&self) -> impl Iterator<Item = Seen> {
        self.shells.iter().map(|s| {
            let high = || s.corners.iter().map(|c| c.at.y - c.low);
            let (above, tall) = (high().fold(9.0, f32::min), high().fold(-9.0, f32::max));
            let reach = s.corners.iter().map(|c| c.at.distance(s.at)).fold(0.0, f32::max);
            Seen { kind: s.kind, at: s.at, gone: s.gone, hurries: s.haste.is_some(), above, tall, reach, half: s.half }
        })
    }
    /// A shell lies somewhere else.
    pub fn put(&mut self, at: Vec3) {
        self.shells[0].at = at;
    }
}

/// What a shell is made from: a body that has come to rest.
pub struct Rest<'a> {
    pub kind: Enemy,
    /// Only this half of it is left.
    pub half: Option<usize>,
    pub size: f32,
    pub at: Vec3,
    pub radius: f32,
    pub worn: Worn,
    /// What takes each corner from the model to where its bones are.
    pub bones: &'a [Affine3A],
    /// The next wave is already there.
    pub late: bool,
}

/// All shells on the field.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Shells<'w, 's> {
    heaps: Query<'w, 's, &'static mut Heap>,
    moulds: Res<'w, Moulds>,
}

impl Shells<'_, '_> {
    pub fn count(&self) -> usize {
        self.heaps.iter().map(|h| h.shells.len()).sum()
    }

    /// Where they lie, and how large they are.
    pub fn places(&self) -> impl Iterator<Item = (Vec3, f32)> {
        self.heaps.iter().flat_map(|h| h.shells.iter().map(|s| (s.at, s.radius)))
    }

    pub fn clear(&mut self) {
        for mut h in self.heaps.iter_mut().filter(|h| !h.shells.is_empty()) {
            (h.shells, h.news) = (vec![], true);
        }
    }

    /// The next wave has come.
    pub fn hurry(&mut self, fx: &mut Effects) {
        self.heaps.iter_mut().for_each(|mut h| h.shells.iter_mut().for_each(|s| s.hurry(WAITS * fx.chance(), GOES)));
    }

    /// Those that lie in the way go at once.
    pub fn clear_away(&mut self, in_the_way: impl Fn(Vec3, f32) -> bool) {
        for mut h in &mut self.heaps {
            h.shells.iter_mut().filter(|s| in_the_way(s.at, s.radius)).for_each(|s| s.hurry(0.0, 0.5));
        }
    }

    /// So many are too many: the smallest and most faded go first.
    pub fn thin_out(&mut self, extra: usize) {
        let mut all: Vec<(f32, usize, usize)> = vec![];
        for (n, h) in self.heaps.iter().enumerate() {
            all.extend(h.shells.iter().enumerate().map(|(i, s)| (s.size * 2.0 * (1.0 - s.gone), n, i)));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, n, i) in all.into_iter().take(extra) {
            if let Some(mut h) = self.heaps.iter_mut().nth(n) {
                h.shells[i].hurry(0.0, 1.0);
            }
        }
    }

    /// Leaves the shell of a body where that lies.
    pub fn leave(&mut self, body: &Rest, lamps: &Lamps, land: &Land) {
        let Some(m) = self.moulds.get(body.kind) else { return };
        if !self.heaps.iter().any(|h| h.shells.len() < EACH) {
            // no place is left: what is hardly seen any more makes room
            let gone = |h: &Heap| h.shells.iter().map(|s| s.gone).fold(0.0, f32::max);
            let Some(mut h) = self.heaps.iter_mut().max_by(|a, b| gone(a).total_cmp(&gone(b))) else { return };
            let most = gone(&h);
            h.shells.retain(|s| s.gone < most);
        }
        let skin = body.worn.skin();
        let dust = match body.worn {
            Worn::Ice | Worn::Rime => Vec3::new(0.14, 0.25, 0.32),
            Worn::Green => Vec3::new(0.09, 0.19, 0.05),
            Worn::Slag => Vec3::new(0.15, 0.12, 0.10),
            Worn::Shade => Vec3::splat(0.004),
            _ if body.kind.hollow() => Vec3::new(0.17, 0.15, 0.17),
            _ => Vec3::new(0.095, 0.086, 0.092),
        };
        let up = lamps.on(Vec3::Y) * GROUND;
        let corner = |i: usize| {
            let (mut at, mut normal) = (Vec3::ZERO, Vec3::ZERO);
            for (bone, w) in m.bones[i].iter().zip(m.weights[i]).filter(|b| b.1 > 0.0) {
                let Some(bone) = body.bones.get(*bone as usize) else { continue };
                at += bone.transform_point3(m.at[i]) * w;
                normal += bone.transform_vector3(m.normal[i]) * w;
            }
            let (normal, seen) = (normal.normalize_or(Vec3::Y), (lamps.eye - at).normalize_or(Vec3::Y));
            let light = lamps.on(normal);
            // thin as it is, it is seen best where one looks along it
            let edge = (1.0 - normal.dot(seen).max(0.0)).powi(2);
            // it is dark down in a shaft
            let deep = (1.1 + at.y * 0.6).clamp(0.25, 1.0);
            Corner {
                at,
                low: land.height(at.xz()),
                breaks: m.order[i],
                body: skin.of.unwrap_or(m.colour[i] * skin.tint) * light + skin.glow + lamps.shine(normal, seen) * skin.shine,
                shell: (dust * light * (0.30 + 1.5 * edge) + lamps.shine(normal, seen) * skin.shine * 0.3) * deep,
                ground: land.colour(at.xz()) * up,
            }
        };
        let mut shell = Shell {
            kind: body.kind,
            half: body.half,
            size: body.size,
            at: body.at,
            radius: body.radius,
            corners: body.half.map_or_else(
                || (0..m.at.len()).map(corner).collect(),
                |h| m.halves[h].corners.iter().map(|i| corner(*i as usize)).collect(),
            ),
            age: 0.0,
            gone: 0.0,
            pace: 1.0 / FADES,
            haste: None,
        };
        if body.late {
            shell.hurry(0.0, GOES);
        }
        if let Some(mut h) = self.heaps.iter_mut().find(|h| h.shells.len() < EACH) {
            h.shells.push(shell);
            h.news = true;
        }
    }

    /// Time goes by, and they fade, unless they are to `stay`.
    pub fn fade(&mut self, fx: &mut Effects, step: f32, stay: bool) {
        for mut heap in self.heaps.iter_mut().filter(|h| !h.shells.is_empty()) {
            let h = &mut *heap;
            // (when nothing changes any more, nothing is made anew)
            if !stay || h.shells.iter().any(|s| s.age < DRIES + OFTEN) {
                h.old += step;
            }
            for s in &mut h.shells {
                s.age += step;
                if stay {
                    continue;
                }
                if let Some(wait) = &mut s.haste {
                    *wait -= step;
                    if *wait > 0.0 {
                        continue;
                    }
                    // it falls to ash that glows a last time
                    let around = s.at.with_y(s.at.y - s.radius * 0.3) + fx.any().with_y(0.0) * s.size * 0.7;
                    if fx.chance() < (3.0 + 10.0 * s.size) * (1.0 - s.gone) * step {
                        let speed = Vec3::Y * fx.between(0.3, 0.8);
                        fx.bit(Bit {
                            at: around,
                            speed,
                            life: 0.9,
                            size: (0.05, 0.0),
                            colour: ichor(s.kind) * 1.6,
                            drag: 0.4,
                            ..default()
                        });
                    }
                    if fx.chance() < (4.0 + 16.0 * s.size) * (1.0 - s.gone) * step {
                        flake(fx, s.at, s.size);
                    }
                }
                s.gone += s.pace * step;
            }
            let many = h.shells.len();
            h.shells.retain(|s| s.gone < 1.0);
            h.news |= h.shells.len() < many;
        }
    }
}

/// Makes the meshes of those heaps anew in which something has changed.
fn show(mut heaps: Query<(&mut Heap, &Mesh3d, &mut Visibility)>, moulds: Res<Moulds>, mut meshes: ResMut<Assets<Mesh>>) {
    for (mut heap, mesh, mut seen) in &mut heaps {
        if !heap.news && heap.old < OFTEN {
            continue;
        }
        let h = heap.bypass_change_detection();
        let news = std::mem::take(&mut h.news);
        h.old = 0.0;
        seen.set_if_neq(if h.shells.is_empty() { Visibility::Hidden } else { Visibility::Visible });
        if h.shells.is_empty() {
            continue;
        }
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else { continue };
        let (mut at, mut colour) = (vec![], vec![]);
        h.shells.iter().for_each(|s| s.put(&mut at, &mut colour));
        if news {
            let (mut index, mut first) = (vec![], 0);
            for s in &h.shells {
                let faces = moulds.get(s.kind).map_or(&[][..], |m| s.half.map_or(&m.index, |h| &m.halves[h].index));
                index.extend(faces.iter().map(|i| i + first));
                first += s.corners.len() as u32;
            }
            mesh.insert_indices(Indices::U32(index));
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colour);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut moulds: ResMut<Moulds>,
) {
    moulds.coat = materials.add(StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.15, ..default() });
    let plain = materials.add(StandardMaterial { unlit: true, ..default() });
    for _ in 0..(MOST + SPARE).div_ceil(EACH) {
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3])
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3])
            .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
        commands.spawn((Heap::default(), Mesh3d(meshes.add(mesh)), MeshMaterial3d(plain.clone()), NoFrustumCulling, Visibility::Hidden));
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Moulds>()
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, mould)
        .add_systems(PostUpdate, show.before(bevy::asset::AssetEventSystems));
}
