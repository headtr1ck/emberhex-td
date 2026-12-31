//! What the alphas wear, so that one sees which of the five sorts it is: see tools/models/alphas.py.
//! Each piece hangs on a bone of the creature that wears it, and so goes wherever that goes.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::world_serialization::WorldInstanceReady;
use game3_sim::hex::Pos;
use game3_sim::kinds::Enemy;
use game3_sim::sim::{ALPHA_SIZE, Breed, Creature, Phase, Sim};

use crate::battle::Battle;
use crate::canvas::{Canvas, Look};
use crate::effects::*;
use crate::models::Models;

/// How it is called in the model and in the name of its portrait.
pub fn word(breed: Breed) -> &'static str {
    match breed {
        Breed::Leader => "leader",
        Breed::Plated => "plated",
        Breed::Drifter => "drifter",
        Breed::Brooding => "brooding",
        Breed::Mending => "mending",
    }
}

/// The portrait of an alpha of that sort, or of an ordinary one.
pub fn portrait(kind: Enemy, breed: Option<Breed>) -> String {
    let id = kind.spec().id;
    match breed {
        Some(b) if (b == Breed::Drifter) == kind.spec().flies => format!("{id}_{}", word(b)),
        _ => id.into(),
    }
}

/// What a piece does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Still,
    /// The three of a row burst together.
    Sac(u8),
    Young(u8),
    Torn(u8),
    /// There are five; each one opens when more of its health is gone.
    Wound(u8),
    Bladder,
    /// On which side.
    Sail(f32),
}

impl Part {
    fn of(name: &str) -> Self {
        let mut words = name.split('_');
        let (what, n) = (words.next(), words.next().and_then(|n| n.parse().ok()).unwrap_or(0));
        match what {
            Some("sac") => Self::Sac(n),
            Some("young") => Self::Young(n),
            Some("torn") => Self::Torn(n),
            Some("wound") => Self::Wound(n),
            Some("bladder") => Self::Bladder,
            Some("sail") => Self::Sail(if n == 0 { 1.0 } else { -1.0 }),
            _ => Self::Still,
        }
    }
}

struct Piece {
    bone: String,
    part: Part,
    place: Transform,
    /// Each with the name of what it is made of.
    meshes: Vec<(Handle<Mesh>, String)>,
}

/// All dresses there are, taken apart.
#[derive(Resource, Default)]
pub struct Wardrobe {
    /// By `kind/breed`.
    dresses: HashMap<String, Vec<Piece>>,
    stuffs: HashMap<String, Handle<StandardMaterial>>,
    ready: bool,
}

/// On the entity of a creature that is an alpha.
#[derive(Component)]
pub struct Dressed {
    id: u32,
    kind: Enemy,
    breed: Breed,
    /// Every piece, and where it is at rest.
    pub parts: Vec<(Part, Entity, Transform)>,
    veins: Option<Handle<StandardMaterial>>,
    growth: Option<Handle<StandardMaterial>>,
    /// How many of its rows of sacs have burst.
    pub burst: u8,
    /// How much light is in its veins, from 0 to 1, and how far it has run.
    pub light: f32,
    run: f32,
}

impl Dressed {
    pub fn new(c: &Creature) -> Self {
        let (id, kind, breed) = (c.id, c.kind, c.breed);
        Self { id, kind, breed, parts: vec![], veins: None, growth: None, burst: 0, light: 0.4, run: 0.0 }
    }
}

/// How large it is shown: an alpha is no larger than fits between the walls.
pub fn bulk(c: &Creature) -> f32 {
    c.spec().size * c.body().scale
}

/// Whether its wounds are closing just now.
pub fn mends(c: &Creature) -> bool {
    is(c, Breed::Mending) && c.health < c.most && c.burn_time <= 0.0 && c.poison_time <= 0.0
}

/// Whether it is an alpha of that sort.
pub fn is(c: &Creature, breed: Breed) -> bool {
    c.alpha > 1.0 && c.breed == breed
}

/// The plated alpha that is hit there, if one is.
pub fn plates_at(sim: &Sim, at: Pos, radius: f32) -> Option<Vec3> {
    let c = sim.creatures.iter().find(|c| is(c, Breed::Plated) && c.at.distance(at) < radius)?;
    Some(crate::board::world(c.at, 0.2 + bulk(c) * 0.4))
}

/// A drifting one hangs heavily: how much higher it is than it would be, and how it leans. `high` is how
/// high flyers fly.
pub fn sway(c: &Creature, high: f32, now: f32) -> (f32, Quat) {
    if !is(c, Breed::Drifter) {
        return (0.0, Quat::IDENTITY);
    }
    let t = now * 1.1 + c.id as f32;
    // (its model is larger, and with it the height that is built into it)
    let up = 0.08 - high * (ALPHA_SIZE - 1.0) + 0.09 * t.sin();
    (up, Quat::from_rotation_z(0.10 * (t * 0.6).sin()) * Quat::from_rotation_x(0.07 * (t + 1.2).cos()))
}

/// What a piece is made of. Its colours are in its corners.
fn stuff(name: &str) -> StandardMaterial {
    let glows = |by: f32| StandardMaterial { base_color: LinearRgba::rgb(by, by, by).into(), unlit: true, ..default() };
    let plain = |rough: f32| StandardMaterial { perceptual_roughness: rough, ..default() };
    match name {
        "iron" => StandardMaterial { metallic: 0.35, ..plain(0.36) },
        "mane" => glows(2.2),
        "lit" => glows(2.0),
        "skin" => StandardMaterial { base_color: Color::WHITE.with_alpha(0.28), alpha_mode: AlphaMode::Blend, ..plain(0.18) },
        "gas" => StandardMaterial { emissive: rgb(0.10, 0.065, 0.13), ..plain(0.32) },
        "sail" => StandardMaterial {
            base_color: Color::WHITE.with_alpha(0.86),
            alpha_mode: AlphaMode::Blend,
            emissive: rgb(0.05, 0.03, 0.07),
            cull_mode: None,
            double_sided: true,
            ..plain(0.5)
        },
        "growth" => StandardMaterial { emissive: rgb(0.012, 0.030, 0.014), ..plain(0.6) },
        _ => plain(0.45),
    }
}

/// Light with a bright head and a long tail, that comes again and again.
fn pulse() -> Image {
    let wide = 64;
    let light = |i: u32| {
        let t = i as f32 / wide as f32;
        let tail = t.powi(3) * (1.0 - ((t - 0.92) / 0.08).max(0.0));
        ((0.16 + 0.84 * tail) * 255.0) as u8
    };
    let data = (0..wide).flat_map(|i| [light(i), light(i), light(i), 255]).collect();
    let size = Extent3d { width: wide, height: 1, depth_or_array_layers: 1 };
    let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, RenderAssetUsages::RENDER_WORLD);
    let again = ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::linear() };
    image.sampler = ImageSampler::Descriptor(again);
    image
}

fn unpack(
    mut wardrobe: ResMut<Wardrobe>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<GltfMesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if wardrobe.ready || !models.done {
        return;
    }
    wardrobe.ready = true;
    let Some(gltf) = models.file("alphas").and_then(|h| gltfs.get(h)) else { return };
    for name in gltf.named_materials.keys() {
        wardrobe.stuffs.insert(name.to_string(), materials.add(stuff(name)));
    }
    let light = images.add(pulse());
    let veins = StandardMaterial {
        base_color: Color::linear_rgb(0.016, 0.040, 0.020),
        emissive_texture: Some(light),
        perceptual_roughness: 0.4,
        ..default()
    };
    wardrobe.stuffs.insert("vein".into(), materials.add(veins));
    for (name, node) in &gltf.named_nodes {
        let words: Vec<&str> = name.split('/').collect();
        let (&[kind, breed, bone, part], Some(node)) = (&words[..], nodes.get(node)) else { continue };
        let Some(mesh) = node.mesh.as_ref().and_then(|m| meshes.get(m)) else { continue };
        let named = |m: &Option<_>| gltf.named_materials.iter().find(|n| Some(n.1) == m.as_ref()).map(|n| n.0.to_string());
        let meshes = mesh.primitives.iter().map(|p| (p.mesh.clone(), named(&p.material).unwrap_or_default())).collect();
        let piece = Piece { bone: bone.into(), part: Part::of(part), place: node.transform, meshes };
        wardrobe.dresses.entry(format!("{kind}/{breed}")).or_default().push(piece);
    }
}

/// Puts it on when its body is there.
pub fn put_on(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut dressed: Query<&mut Dressed>,
    children: Query<&Children>,
    skins: Query<&SkinnedMesh>,
    names: Query<&Name>,
    binds: Res<Assets<SkinnedMeshInverseBindposes>>,
    wardrobe: Res<Wardrobe>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(mut d) = dressed.get_mut(ready.entity) else { return };
    let Some(dress) = wardrobe.dresses.get(&format!("{}/{}", d.kind.spec().id, word(d.breed))) else { return };
    let Some(skin) = children.iter_descendants(ready.entity).find_map(|e| skins.get(e).ok()) else { return };
    let Some(binds) = binds.get(&skin.inverse_bindposes) else { return };
    let mut own = |name: &str| {
        let copy = materials.get(wardrobe.stuffs.get(name)?).cloned()?;
        Some(materials.add(copy))
    };
    if d.breed == Breed::Mending {
        // (these change with how it is)
        (d.veins, d.growth) = (own("vein"), own("growth"));
    }
    for piece in dress {
        let named = |e: &Entity| names.get(*e).is_ok_and(|n| n.as_str() == piece.bone);
        let Some(i) = skin.joints.iter().position(named) else { continue };
        // it was made where it sits on the standing body: seen from the bone that is here
        let place = Transform::from_matrix(binds[i] * piece.place.to_matrix());
        let hidden = matches!(piece.part, Part::Torn(_) | Part::Wound(_));
        let seen = if hidden { Visibility::Hidden } else { Visibility::Inherited };
        let e = commands.spawn((ChildOf(skin.joints[i]), place, seen)).id();
        for (mesh, name) in &piece.meshes {
            let special = match name.as_str() {
                "vein" => d.veins.clone(),
                "growth" => d.growth.clone(),
                _ => None,
            };
            let Some(material) = special.or_else(|| wardrobe.stuffs.get(name).cloned()) else { continue };
            commands.spawn((ChildOf(e), Mesh3d(mesh.clone()), MeshMaterial3d(material)));
        }
        d.parts.push((piece.part, e, place));
    }
}

/// How open a wound is, from 0 to 1, when so much of its health is left.
fn open(n: u8, left: f32) -> f32 {
    ((1.0 - left) * 6.0 - f32::from(n)).clamp(0.0, 1.0)
}

/// The colour of what they wear.
fn splinters(breed: Breed) -> LinearRgba {
    match breed {
        Breed::Leader => LinearRgba::new(0.30, 0.22, 0.14, 0.95),
        Breed::Plated => LinearRgba::new(0.16, 0.17, 0.20, 0.95),
        Breed::Drifter => LinearRgba::new(0.30, 0.10, 0.22, 0.9),
        Breed::Brooding => LinearRgba::new(0.42, 0.16, 0.07, 0.95),
        Breed::Mending => LinearRgba::new(0.20, 0.42, 0.18, 0.95),
    }
}

/// What moves, bursts, glows and heals on them.
pub fn wear(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut dressed: Query<&mut Dressed>,
    mut nodes: Query<(&mut Transform, &mut Visibility, &GlobalTransform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let going = !b.paused && b.sim.phase == Phase::Fighting;
    let (now, dt) = (time.elapsed_secs(), if going { time.delta_secs() * f32::from(b.speed) } else { 0.0 });
    for mut d in &mut dressed {
        let Some(c) = b.sim.creatures.iter().find(|c| c.id == d.id) else {
            // nothing of it stays on the dead: it flies off in pieces
            for (_, e, _) in std::mem::take(&mut d.parts) {
                if let Ok((_, seen, at)) = nodes.get(e)
                    && *seen != Visibility::Hidden
                {
                    fx.shards(at.translation(), 4, 2.6, 0.13, splinters(d.breed));
                }
                commands.entity(e).try_despawn();
            }
            continue;
        };
        let left = (c.health / c.most).clamp(0.0, 1.0);
        let broken = c.broken();
        let bursts = d.burst < broken;
        for (n, (part, e, rest)) in d.parts.iter().enumerate() {
            let Ok((mut place, mut seen, at)) = nodes.get_mut(*e) else { continue };
            let t = now + n as f32 * 1.7;
            let mut show = |there: bool| {
                let want = if there { Visibility::Inherited } else { Visibility::Hidden };
                if *seen != want {
                    *seen = want;
                }
            };
            match *part {
                Part::Still => {}
                Part::Sac(row) => {
                    if row >= d.burst && row < broken {
                        pop(&mut fx, at.translation(), bulk(c));
                    }
                    show(row >= broken);
                    // the nearer to bursting, the tighter it is
                    let tight = if row == broken { (1.0 - (left - 0.75 + 0.25 * f32::from(row)) * 4.0).clamp(0.0, 1.0) } else { 0.0 };
                    place.scale = rest.scale * (1.0 + 0.045 * (t * (2.0 + 3.0 * tight)).sin() + 0.12 * tight);
                }
                Part::Young(row) => {
                    show(row >= broken);
                    let wriggle = 0.8 * (t * 1.3).sin() + 0.35 * (t * 5.7).sin() * (t * 0.9).sin();
                    let lean = Quat::from_rotation_x(0.22 * (t * 2.3).sin()) * Quat::from_rotation_z(0.22 * (t * 1.9).cos());
                    place.rotation = rest.rotation * lean * Quat::from_rotation_y(wriggle);
                }
                Part::Torn(row) => show(row < broken),
                Part::Wound(n) => {
                    let wide = open(n, left);
                    show(wide > 0.02);
                    place.scale = rest.scale * Vec3::new(wide, 1.0, 0.45 + 0.55 * wide);
                }
                Part::Bladder => place.scale = rest.scale * (1.0 + 0.05 * (t * 0.9).sin()),
                Part::Sail(side) => {
                    place.rotation = rest.rotation * Quat::from_rotation_z(side * (0.10 + 0.24 * (now * 1.2 + d.id as f32).sin()));
                }
            }
        }
        if bursts {
            d.burst = broken;
        }
        if d.breed != Breed::Mending {
            continue;
        }
        let (heals, hurt) = (mends(c), c.burn_time > 0.0 || c.poison_time > 0.0);
        let goal = if hurt {
            0.0
        } else if heals {
            1.0
        } else {
            0.4
        };
        d.light += (goal - d.light) * (dt * 6.0).min(1.0);
        d.run += if heals { dt * 1.5 } else { 0.0 };
        if let Some(mut m) = d.veins.as_ref().and_then(|h| materials.get_mut(h)) {
            m.emissive = rgb(0.015, 1.0, 0.07) * (d.light * d.light * 8.0);
            m.uv_transform = Affine2::from_scale_angle_translation(Vec2::new(1.6, 1.0), 0.0, Vec2::new(-d.run.fract(), 0.0));
        }
        if let Some(mut m) = d.growth.as_ref().and_then(|h| materials.get_mut(h)) {
            // new skin withers in fire
            let fresh = (d.light * 2.5).min(1.0);
            m.base_color = rgb(0.20, 0.13, 0.10).mix(&LinearRgba::WHITE, fresh).into();
            m.emissive = rgb(0.012, 0.030, 0.014) * fresh;
        }
        if heals && going {
            // small crosses that rise from it
            let foot = crate::board::world(b.at(c.id, c.at), 0.25 + bulk(c) * 0.5);
            for k in 0..3 {
                let t = now * 0.55 + k as f32 / 3.0 + d.id as f32 * 0.3;
                let (round, part) = (t.floor(), t.fract());
                let a = (round * 0.618 + k as f32 * 0.38).fract() * TAU;
                let at = foot + Vec3::new(a.cos() * 0.75, 0.25 + 0.9 * part, a.sin() * 0.55) * bulk(c);
                let (light, arm) = (HEAL * (1.5 * (part * PI).sin()), 0.095);
                canvas.line(true, at - Vec3::X * arm, at + Vec3::X * arm, 0.075, light, light);
                let up = Vec3::new(0.0, 0.8, -0.6) * arm;
                canvas.line(true, at - up, at + up, 0.075, light, light);
            }
        }
    }
}

/// A sac bursts: it is wet, and warm.
fn pop(fx: &mut Effects, at: Vec3, size: f32) {
    let amber = rgb(1.0, 0.50, 0.10);
    fx.bit(Bit { at, life: 0.16, size: (size * 0.55, size * 0.2), colour: amber * 1.8, look: Look::Star, ..default() });
    fx.sparks(at, 9, 1.7, amber);
    fx.shards(at, 5, 1.7, 0.09, LinearRgba::new(0.42, 0.16, 0.07, 0.95));
    let off = fx.any() * 0.3;
    fx.mark(Look::Splash, at.with_y(0.0) + off.with_y(0.0), size * 0.55, LinearRgba::new(0.32, 0.13, 0.02, 0.6), 4.0);
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Wardrobe>().add_systems(PreUpdate, unpack);
}
