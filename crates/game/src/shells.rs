//! What lies on the field until the next wave: light, hollow shells of the dead, which fade.
//!
//! A shell is no entity, has no bones and no material of its own. Ten of them share one mesh, whose
//! colours hold all the light that falls on it, so that drawing it is as cheap as can be. It fades by
//! growing like the ground in colour, flat, and full of holes: nothing is ever seen through.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use game3_sim::kinds::{ENEMIES, Enemy};
use std::collections::HashMap;
use std::f32::consts::PI;

use crate::battle::Battle;
use crate::board::Land;
use crate::corpses::{MOST, SPARE, Worn, flake, ichor, tinted};
use crate::effects::{Bit, Effects, rgb};
use crate::models::Models;
use crate::ragdoll::Solid;

/// From the moment one lies still, it takes so long to fade, in seconds.
pub const FADES: f32 = 45.0;
/// When the next wave comes, each waits up to so long, and what is left of it goes in so long.
pub const WAITS: f32 = 1.3;
pub const GOES: f32 = 3.0;
/// So long it takes until a body looks like a shell.
const DRIES: f32 = 1.1;
/// They are torn across the middle of their length.
const TORN: f32 = 0.0;
/// So many share one mesh.
const EACH: usize = 10;
/// A mesh is made anew no more often than this, in seconds.
const OFTEN: f32 = 0.1;
/// How bright the picture of the ground is in the mean, which its colours are multiplied by.
const GROUND: f32 = 0.473;

/// So many lie in one place at most, and how far that reaches, in hexes.
pub const HEAPED: usize = 8;
pub const PLACE: f32 = 0.55;

/// What is left of a boss lies there so much longer, and the next wave doesn't sweep it away.
const LASTS: f32 = 4.0;
/// What flame peels away is gone in so long.
pub const PEELS: f32 = 0.95;

/// The light shell of a kind, made by `tools/models/shells.py`.
pub struct Mould {
    /// Hung on the bones while it falls: with its colours, and without them for what is of one colour.
    pub limp: Handle<Mesh>,
    pub bare: Handle<Mesh>,
    /// A little larger than it, and seen only round its edge.
    pub rim: Handle<Mesh>,
    /// What there is of it when it comes apart, as far as somebody asked for it.
    parts: HashMap<Part, Piece>,
    /// The middle of it, and how far it reaches from there.
    pub heart: Vec3,
    pub reach: Vec3,
    /// So many corners are its own. Those after them are where it was cut.
    own: usize,
    at: Vec<Vec3>,
    normal: Vec<Vec3>,
    colour: Vec<Vec3>,
    bones: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    index: Vec<u32>,
    /// When each corner breaks off, as a part of the time it takes to fade.
    order: Vec<f32>,
}

/// So many ways there are to cut one in two, from straight across its length all the way round.
pub const WAYS: u8 = 8;

/// What is left of a body that comes apart.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    /// One side of a cut that goes one of the `WAYS`. Of a cut across, the first has the head.
    Side(u8, bool),
    /// All that hangs on this bone.
    Limb(u16),
}

impl Part {
    /// Which way it goes from the cut, seen from its model.
    pub fn out(self) -> Vec3 {
        let Part::Side(way, second) = self else { return Vec3::Y };
        let a = f32::from(way) / f32::from(WAYS) * PI;
        Vec3::new(a.sin(), 0.0, a.cos()) * if second { 1.0 } else { -1.0 }
    }

    /// The cut that goes along a line, seen from the model.
    pub fn along(line: Vec3) -> u8 {
        let a = line.z.atan2(-line.x);
        (a / PI * f32::from(WAYS)).round().rem_euclid(f32::from(WAYS)) as u8
    }
}

/// The mesh of a part, with the faces where it was cut closed.
pub struct Piece {
    pub limp: Handle<Mesh>,
    pub bare: Handle<Mesh>,
    pub rim: Handle<Mesh>,
    /// Which corners of the mould it has.
    corners: Vec<u32>,
    index: Vec<u32>,
    /// Which bones it hangs on.
    pub bones: Vec<bool>,
    /// The outline of the cut, each line of it from one corner of the mould to another.
    edge: Vec<[u32; 2]>,
}

/// The first is the one a corner hangs on most.
fn most(bones: [u16; 4], weights: [f32; 4]) -> usize {
    (0..4).max_by(|a, b| weights[*a].total_cmp(&weights[*b])).map_or(0, |k| bones[k] as usize)
}

/// The inside of them, where they are cut: neither red nor wet.
const INSIDE: Vec3 = Vec3::new(0.17, 0.13, 0.20);
/// What is seen against fire is drawn as if it were a whole hex nearer, or the flames would cover it.
pub const BEFORE: f32 = 700_000.0;
/// And what lies there a little, or the soot of the blast would lie over it: that is painted level with the hexes,
/// while the path is lower.
const ABOVE: f32 = 110_000.0;
/// How wide the rim is, in hexes.
const RIM: f32 = 0.013;

/// Corners that lie in one place, with one number for each place.
fn places(at: &[Vec3]) -> Vec<usize> {
    let mut known: HashMap<[i32; 3], usize> = HashMap::new();
    let key = |p: &Vec3| (*p * 2000.0).round().as_ivec3().to_array();
    at.iter()
        .map(|p| {
            let n = known.len();
            *known.entry(key(p)).or_insert(n)
        })
        .collect()
}

#[derive(Resource, Default)]
pub struct Moulds {
    all: HashMap<Enemy, Mould>,
    /// What all of them wear, before it is tinted.
    pub coat: Handle<StandardMaterial>,
    /// The rims there are: cool, for all that is dark, and warm, for what is seen against fire.
    /// And one that is lit, for what falls from the sky.
    pub rims: [Handle<StandardMaterial>; 3],
    done: bool,
}

/// Parts somebody needs, each with the bones it hangs on if it is a limb. They are there in the next frame.
#[derive(Resource, Default)]
pub struct Wanted(pub Vec<(Enemy, Part, Vec<bool>)>);

impl Moulds {
    pub fn get(&self, kind: Enemy) -> Option<&Mould> {
        self.all.get(&kind)
    }

    pub fn piece(&self, kind: Enemy, part: Part) -> Option<&Piece> {
        self.all.get(&kind)?.piece(part)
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
        let reach = at.iter().fold(Vec3::ZERO, |far, p| far.max((p - middle).abs()));
        let mut bare = mesh.clone();
        bare.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        let mut mould = Self {
            limp,
            bare: meshes.add(bare),
            rim: default(),
            parts: HashMap::new(),
            heart: middle,
            reach,
            own: at.len(),
            at,
            normal,
            colour,
            bones,
            weights,
            index,
            order,
        };
        let all: Vec<u32> = (0..mould.own as u32).collect();
        mould.rim = meshes.add(mould.hull(&all, &mould.index));
        // most are torn across, and at once
        mould.cut(0, meshes);
        Some(mould)
    }

    pub fn piece(&self, part: Part) -> Option<&Piece> {
        self.parts.get(&part)
    }

    /// Some of its corners as a mesh.
    fn mesh(&self, corners: &[u32], index: &[u32]) -> Mesh {
        fn some<T: Copy, U>(all: &[T], corners: &[u32], to: impl Fn(T) -> U) -> Vec<U> {
            corners.iter().map(|i| to(all[*i as usize])).collect()
        }
        Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, some(&self.at, corners, |p| p.to_array()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, some(&self.normal, corners, |p| p.to_array()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, some(&self.colour, corners, |c| c.extend(1.0).to_array()))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(some(&self.bones, corners, |b| b)))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, some(&self.weights, corners, |w| w))
            .with_inserted_indices(Indices::U32(index.to_vec()))
    }

    /// The same, but a little larger all round. (Only its far side is drawn, so of it one sees nothing but the rim.)
    fn hull(&self, corners: &[u32], index: &[u32]) -> Mesh {
        let at: Vec<Vec3> = corners.iter().map(|i| self.at[*i as usize]).collect();
        // (corners in one place go the same way, or it would gape there)
        let place = places(&at);
        let mut out = vec![Vec3::ZERO; at.len()];
        for (i, n) in place.iter().zip(corners) {
            out[*i] += self.normal[*n as usize];
        }
        let at: Vec<[f32; 3]> = at.iter().zip(&place).map(|(p, i)| (p + out[*i].normalize_or_zero() * RIM).to_array()).collect();
        let mut mesh = self.mesh(corners, index);
        mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, at);
        mesh
    }

    fn take(&self, faces: &[u32], edge: Vec<[u32; 2]>, meshes: &mut Assets<Mesh>) -> Piece {
        let mut corners = faces.to_vec();
        corners.sort_unstable();
        corners.dedup();
        let index: Vec<u32> = faces.iter().filter_map(|i| corners.binary_search(i).ok()).map(|i| i as u32).collect();
        let mut bones = vec![false; self.bones.iter().flatten().max().map_or(0, |n| *n as usize + 1)];
        corners.iter().for_each(|i| bones[most(self.bones[*i as usize], self.weights[*i as usize])] = true);
        let limp = self.mesh(&corners, &index);
        let mut bare = limp.clone();
        bare.remove_attribute(Mesh::ATTRIBUTE_COLOR);
        let rim = meshes.add(self.hull(&corners, &index));
        Piece { limp: meshes.add(limp), bare: meshes.add(bare), rim, corners, index, bones, edge }
    }

    /// Cuts it in two, and closes both sides.
    fn cut(&mut self, way: u8, meshes: &mut Assets<Mesh>) {
        let out = Part::Side(way, true).out();
        let far: Vec<f32> = self.at[..self.own].iter().map(|p| (p - self.heart.with_z(TORN)).dot(out)).collect();
        // (the head is where z is less than nothing; every cut goes through the middle of that)
        let mut faces: [Vec<u32>; 2] = default();
        let mut edge: Vec<[u32; 2]> = vec![];
        for f in self.index.clone().chunks(3) {
            let side = |i: usize| usize::from(far[f[i] as usize] >= 0.0);
            let sides = [side(0), side(1), side(2)];
            let Some(alone) = (0..3).find(|i| sides[(i + 1) % 3] == sides[(i + 2) % 3] && sides[*i] != sides[(i + 1) % 3]) else {
                faces[sides[0]].extend(f);
                continue;
            };
            let [a, b, c] = [f[alone], f[(alone + 1) % 3], f[(alone + 2) % 3]];
            let (ab, ac) = (self.between(a, b, &far), self.between(a, c, &far));
            faces[sides[alone]].extend([a, ab, ac]);
            faces[1 - sides[alone]].extend([ab, b, c, ab, c, ac]);
            edge.push([ab, ac]);
        }
        // whatever hangs together in the outline is one face, and is filled from its middle
        let ends: Vec<Vec3> = edge.iter().flatten().map(|i| self.at[*i as usize]).collect();
        let place = places(&ends);
        let mut with: Vec<usize> = (0..place.len()).collect();
        fn root(with: &[usize], mut i: usize) -> usize {
            while with[i] != i {
                i = with[i];
            }
            i
        }
        for l in place.chunks(2) {
            let (a, b) = (root(&with, l[0]), root(&with, l[1]));
            with[a] = b;
        }
        let mut loops: HashMap<usize, Vec<[u32; 2]>> = HashMap::new();
        for (l, line) in place.chunks(2).zip(&edge) {
            loops.entry(root(&with, l[0])).or_default().push(*line);
        }
        let mut loops: Vec<_> = loops.into_iter().collect();
        loops.sort_by_key(|l| l.0);
        for (_, lines) in &loops {
            let mean = lines.iter().flatten().map(|i| self.at[*i as usize]).sum::<Vec3>() / (lines.len() * 2) as f32;
            for (side, faces) in faces.iter_mut().enumerate() {
                let normal = out * if side == 0 { 1.0 } else { -1.0 };
                let middle = self.corner(lines[0][0], mean, normal);
                for [a, b] in lines {
                    let (pa, pb) = (self.at[*a as usize], self.at[*b as usize]);
                    let (a, b) = (self.corner(*a, pa, normal), self.corner(*b, pb, normal));
                    let right = (pa - mean).cross(pb - mean).dot(normal) > 0.0;
                    faces.extend(if right { [middle, a, b] } else { [middle, b, a] });
                }
            }
        }
        for (second, faces) in [false, true].into_iter().zip(faces) {
            let piece = self.take(&faces, edge.clone(), meshes);
            self.parts.insert(Part::Side(way, second), piece);
        }
    }

    /// A new corner of a face where it was cut.
    fn corner(&mut self, like: u32, at: Vec3, normal: Vec3) -> u32 {
        let i = like as usize;
        self.at.push(at);
        self.normal.push(normal);
        self.colour.push(INSIDE);
        self.bones.push(self.bones[i]);
        self.weights.push(self.weights[i]);
        self.order.push(self.order[i]);
        self.at.len() as u32 - 1
    }

    /// A new corner where the line between two others is cut.
    fn between(&mut self, a: u32, b: u32, far: &[f32]) -> u32 {
        // (from the same end both times, so that neighbours meet)
        let (a, b) = if far[a as usize] < far[b as usize] { (a as usize, b as usize) } else { (b as usize, a as usize) };
        let t = far[a] / (far[a] - far[b]);
        let near = if t < 0.5 { a } else { b };
        let new = self.corner(near as u32, self.at[a].lerp(self.at[b], t), self.normal[a].lerp(self.normal[b], t).normalize_or(Vec3::Y));
        self.colour[new as usize] = self.colour[a].lerp(self.colour[b], t);
        new
    }

    fn make(&mut self, part: Part, bones: &[bool], meshes: &mut Assets<Mesh>) {
        if self.parts.contains_key(&part) {
            return;
        }
        match part {
            Part::Side(way, _) => self.cut(way, meshes),
            Part::Limb(_) => {
                let on = |i: &u32| bones.get(most(self.bones[*i as usize], self.weights[*i as usize])) == Some(&true);
                let faces: Vec<u32> = self.index.chunks(3).filter(|f| f.iter().filter(|i| on(i)).count() > 1).flatten().copied().collect();
                let piece = self.take(&faces, vec![], meshes);
                self.parts.insert(part, piece);
            }
        }
    }

    /// The box round a part, or round all of it, seen from one of its bones.
    pub fn span(&self, piece: Option<&Piece>, bone: Mat4, stiff: impl Fn(usize) -> bool) -> [Vec3; 2] {
        let whole = || (0..self.own).collect::<Vec<_>>();
        let corners = piece.map_or_else(whole, |p| p.corners.iter().map(|i| *i as usize).collect());
        let mut both = [Vec3::MAX, Vec3::MIN];
        for i in corners.into_iter().filter(|i| stiff(most(self.bones[*i], self.weights[*i]))) {
            let p = bone.transform_point3(self.at[i]);
            both = [both[0].min(p), both[1].max(p)];
        }
        both
    }

    /// The outline of the cut of a part where its bones are now.
    pub fn edge(&self, part: Part, bones: &[Affine3A]) -> Vec<[Vec3; 2]> {
        let at = |i: u32| {
            let i = i as usize;
            let on = |(b, w): (&u16, &f32)| bones.get(*b as usize).map_or(Vec3::ZERO, |m| m.transform_point3(self.at[i]) * *w);
            self.bones[i].iter().zip(&self.weights[i]).map(on).sum::<Vec3>()
        };
        self.parts.get(&part).map_or(vec![], |p| p.edge.iter().map(|[a, b]| [at(*a), at(*b)]).collect())
    }
}

/// Reads the shells once all models are there.
fn mould(
    mut moulds: ResMut<Moulds>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut wanted: ResMut<Wanted>,
) {
    for (kind, part, bones) in wanted.0.drain(..) {
        if let Some(m) = moulds.all.get_mut(&kind) {
            m.make(part, &bones, &mut meshes);
        }
    }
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

/// Something the dead will wear is drawn once before anybody dies, so small that nobody sees it: until the shader of a
/// material is there, what wears it isn't drawn, and that takes a while on a phone.
#[derive(Component)]
pub struct Rehearsal(f32);

/// So long it is drawn, in seconds of a fight.
const REHEARSES: f32 = 5.0;

fn rehearse(
    mut commands: Commands,
    moulds: Res<Moulds>,
    battle: Option<Res<Battle>>,
    mut all: Query<(Entity, &mut Rehearsal)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    time: Res<Time>,
    mut begun: Local<bool>,
) {
    if battle.is_some() {
        for (e, mut r) in &mut all {
            r.0 += time.delta_secs();
            if r.0 > REHEARSES {
                commands.entity(e).try_despawn();
            }
        }
    }
    let Some(m) = moulds.get(Enemy::Crawler).filter(|_| !*begun) else { return };
    *begun = true;
    let Some(coat) = materials.get(&moulds.coat).cloned() else { return };
    let against = materials.add(tinted(coat, Worn::Against));
    let tiny = Transform::from_scale(Vec3::splat(0.0005));
    let bone = commands.spawn((Rehearsal(0.0), tiny)).id();
    let bones = m.bones.iter().flatten().max().map_or(1, |b| *b as usize + 1);
    let skin = SkinnedMesh { inverse_bindposes: binds.add(vec![Mat4::IDENTITY; bones]), joints: vec![bone; bones] };
    let [cool, warm, _] = &moulds.rims;
    for (mesh, material) in [(&m.limp, &moulds.coat), (&m.bare, &moulds.coat), (&m.limp, &against), (&m.rim, cool), (&m.rim, warm)] {
        let looks = (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), skin.clone());
        commands.spawn((Rehearsal(0.0), looks, tiny, NoFrustumCulling, NotShadowCaster));
    }
    let shell = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3])
        .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    let plain = MeshMaterial3d(materials.add(StandardMaterial { unlit: true, depth_bias: ABOVE, ..default() }));
    commands.spawn((Rehearsal(0.0), Mesh3d(meshes.add(shell)), plain, tiny, NoFrustumCulling, NotShadowCaster));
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
    part: Option<Part>,
    size: f32,
    at: Vec3,
    radius: f32,
    /// It is what is left of a boss.
    lasts: bool,
    /// It flakes away before one's eyes, into this colour, driven this way.
    peels: Option<(LinearRgba, Vec3)>,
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
        if self.haste.is_none() && self.peels.is_none() {
            self.haste = Some(wait);
            self.pace = (1.0 - self.gone) / time;
        }
    }

    fn put(&self, at: &mut Vec<[f32; 3]>, colour: &mut Vec<[f32; 4]>) {
        let dry = (self.age / DRIES).min(1.0);
        let dry = dry * dry * (3.0 - 2.0 * dry);
        let tall = 1.0 - 0.6 * self.gone * self.gone;
        if let Some((light, _)) = self.peels {
            // it stays as it is; only where it flakes it glows
            for c in &self.corners {
                let near = (1.0 - (c.breaks - self.gone) / 0.16).clamp(0.0, 1.0);
                let seen = c.body.lerp(c.shell, (self.gone * 1.4).min(1.0)) + light.to_vec3() * near * near;
                at.push(c.at.to_array());
                colour.push([seen.x, seen.y, seen.z, 1.0]);
            }
            return;
        }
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
    pub part: Option<Part>,
    pub peels: bool,
}

#[cfg(test)]
impl Heap {
    pub fn seen(&self) -> impl Iterator<Item = Seen> {
        self.shells.iter().map(|s| {
            let high = || s.corners.iter().map(|c| c.at.y - c.low);
            let (above, tall) = (high().fold(9.0, f32::min), high().fold(-9.0, f32::max));
            let reach = s.corners.iter().map(|c| c.at.distance(s.at)).fold(0.0, f32::max);
            Seen {
                kind: s.kind,
                at: s.at,
                gone: s.gone,
                hurries: s.haste.is_some(),
                above,
                tall,
                reach,
                part: s.part,
                peels: s.peels.is_some(),
            }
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
    /// Only this of it is left.
    pub part: Option<Part>,
    pub size: f32,
    pub at: Vec3,
    pub radius: f32,
    pub worn: Worn,
    /// What takes each corner from the model to where its bones are.
    pub bones: &'a [Affine3A],
    /// The next wave is already there.
    pub late: bool,
    pub lasts: bool,
    pub peels: Option<(LinearRgba, Vec3)>,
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
        for mut h in &mut self.heaps {
            h.shells.iter_mut().filter(|s| !s.lasts).for_each(|s| s.hurry(WAITS * fx.chance(), GOES));
        }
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
            _ if body.kind.hollow() => Vec3::new(0.23, 0.215, 0.245),
            _ => Vec3::new(0.200, 0.200, 0.224),
        };
        let up = lamps.on(Vec3::Y) * GROUND;
        // the rim that it had while it fell
        let rim = if matches!(body.worn, Worn::Shade) { Vec3::ZERO } else { Vec3::new(0.12, 0.15, 0.20) };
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
                body: skin.of.unwrap_or(m.colour[i] * skin.tint) * light + skin.glow + rim * edge + lamps.shine(normal, seen) * skin.shine,
                shell: (dust * light * (0.42 + 1.3 * edge) + rim * edge + lamps.shine(normal, seen) * skin.shine * 0.3) * deep,
                ground: land.colour(at.xz()) * up,
            }
        };
        let mut shell = Shell {
            kind: body.kind,
            part: body.part,
            size: body.size,
            at: body.at,
            radius: body.radius,
            lasts: body.lasts,
            peels: body.peels,
            corners: match body.part.and_then(|p| m.parts.get(&p)) {
                Some(p) => p.corners.iter().map(|i| corner(*i as usize)).collect(),
                None => (0..m.own).map(corner).collect(),
            },
            age: 0.0,
            gone: 0.0,
            pace: 1.0 / if body.lasts { FADES * LASTS } else { FADES },
            haste: None,
        };
        if let Some((_, way)) = body.peels {
            // from the side the flame comes from to the other, in ragged patches
            let far = |c: &Corner| (c.at - body.at).dot(way);
            let (low, high) = shell.corners.iter().map(far).fold((f32::MAX, f32::MIN), |b, f| (b.0.min(f), b.1.max(f)));
            for c in &mut shell.corners {
                c.breaks = 0.06 + 0.72 * (far(c) - low) / (high - low).max(0.01) + 0.22 * c.breaks;
            }
            shell.pace = 1.0 / PEELS;
        }
        if body.late && !body.lasts {
            shell.hurry(0.0, GOES);
        }
        if let Some(mut h) = self.heaps.iter_mut().find(|h| h.shells.len() < EACH) {
            h.shells.push(shell);
            h.news = true;
        }
        self.clear_heap(body.at);
    }

    /// Where too many lie in one place, the older ones go.
    fn clear_heap(&mut self, at: Vec3) {
        let mut all: Vec<(f32, usize, usize)> = vec![];
        for (n, h) in self.heaps.iter().enumerate() {
            let here = |s: &Shell| !s.lasts && s.haste.is_none() && s.peels.is_none() && s.at.xz().distance(at.xz()) < PLACE;
            all.extend(h.shells.iter().enumerate().filter(|s| here(s.1)).map(|(i, s)| (s.age, n, i)));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, n, i) in all.iter().take(all.len().saturating_sub(HEAPED)) {
            if let Some(mut h) = self.heaps.iter_mut().nth(*n) {
                h.shells[*i].hurry(0.0, 1.5);
            }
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
                if let Some((light, way)) = s.peels {
                    peel(fx, s, light, way, step);
                    h.news = true;
                    continue;
                }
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

/// Flakes that glow leave it where it is being eaten, and the flame takes them along.
fn peel(fx: &mut Effects, s: &mut Shell, light: LinearRgba, way: Vec3, step: f32) {
    let was = s.gone;
    s.gone += s.pace * step;
    for c in s.corners.iter().filter(|c| c.breaks > was && c.breaks <= s.gone) {
        if fx.chance() < 0.30 {
            let speed = way * fx.between(0.7, 1.9) + Vec3::Y * fx.between(0.5, 1.3) + fx.any() * 0.3;
            let (life, big, turn) = (fx.between(0.5, 1.0), fx.between(0.045, 0.085), fx.chance() * 6.0);
            let (look, colour) = (crate::canvas::Look::Shard, light * 1.7);
            let to = Some(light * 0.25);
            fx.bit(Bit { at: c.at, speed, life, size: (big, big * 0.4), colour, to, look, turn, spin: 7.0, drag: 0.9, ..default() });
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
                let faces = moulds.get(s.kind).map_or(&[][..], |m| s.part.and_then(|p| m.parts.get(&p)).map_or(&m.index, |p| &p.index));
                let there = |f: &&[u32]| s.peels.is_none() || f.iter().any(|i| s.corners[*i as usize].breaks > s.gone);
                index.extend(faces.chunks(3).filter(there).flatten().map(|i| i + first));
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
    moulds.coat = materials.add(StandardMaterial { perceptual_roughness: 0.95, reflectance: 0.15, depth_bias: ABOVE, ..default() });
    moulds.rims = [rgb(0.21, 0.26, 0.35), rgb(1.0, 0.42, 0.10), rgb(0.50, 0.62, 0.82)].map(|c| {
        let cull_mode = Some(bevy::render::render_resource::Face::Front);
        materials.add(StandardMaterial { base_color: c.into(), unlit: true, cull_mode, depth_bias: ABOVE, ..default() })
    });
    if let Some(mut warm) = materials.get_mut(&moulds.rims[1]) {
        warm.depth_bias = BEFORE;
    }
    let plain = materials.add(StandardMaterial { unlit: true, depth_bias: ABOVE, ..default() });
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
        .init_resource::<Wanted>()
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, mould)
        .add_systems(Update, rehearse)
        .add_systems(PostUpdate, show.before(bevy::asset::AssetEventSystems));
}
