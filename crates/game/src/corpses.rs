//! How they die: they are thrown by what killed them, fall limp, and leave a shell where they come to
//! rest (`shells.rs`), and stains on the ground. It is only seen: the rules know nothing of it.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::animation::{AnimatedBy, AnimationTargetId};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::math::Affine3A;
use bevy::mesh::VertexAttributeValues;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Enemy, Harm, Tower};
use game3_sim::sim::{Event, Phase};

use crate::battle::Battle;
use crate::board::{Land, height, world};
use crate::canvas::{Canvas, Look};
use crate::effects::*;
use crate::models::{Models, Moves};
use crate::ragdoll::{Body, Limb, Pillar, Solid};
use crate::shells::{FADES, GOES, Lamps, Moulds, Rest, Shells, WAITS};
use crate::view::{HIGH, model_of};

/// So many fall and lie there at most. Then the smallest and oldest go.
pub const MOST: usize = if cfg!(target_os = "android") { 40 } else { 70 };
/// So many more there may be while some of them go.
pub const SPARE: usize = MOST / 2;
/// So many fall at once at most. Of more of them nothing is left but light and splinters.
pub const FALLING: usize = if cfg!(target_os = "android") { 24 } else { 60 };
/// So many stains there are at most.
const MOST_STAINS: usize = if cfg!(target_os = "android") { 40 } else { 80 };
/// So long it stands there as ice before it breaks or falls.
const FROZEN: f32 = 0.28;
/// So long a boss takes to die.
const BOSS_DIES: f32 = 2.2;
/// So long one that melts takes to run flat.
const MELTS: f32 = 0.9;

/// How a creature ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    /// Shot: it is knocked over and lies there.
    Falls,
    /// Blown up, and thrown away from where that was.
    Thrown,
    /// Shot through with current. Small ones go up in light, of the others something black falls down.
    Shocked,
    /// Black, and ash when the next wave comes.
    Burnt,
    /// Runs into a puddle.
    Melts,
    /// Frozen through. It breaks to pieces, or it topples and lies there as ice.
    Shatters,
    Topples,
    /// A boss.
    Huge,
}

impl End {
    fn of(enemy: Enemy, harm: Harm, cold: bool, luck: f32) -> Self {
        if enemy.spec().boss {
            return End::Huge;
        }
        match harm {
            Harm::Fire => End::Burnt,
            _ if cold && luck < 0.5 => End::Topples,
            _ if cold => End::Shatters,
            Harm::Shot => End::Falls,
            Harm::Blast => End::Thrown,
            Harm::Energy => End::Shocked,
            Harm::Toxin => End::Melts,
        }
    }

    /// How long something still holds it before it falls, in seconds.
    fn held(self) -> f32 {
        match self {
            End::Shocked => 0.5,
            End::Shatters | End::Topples => FROZEN,
            End::Huge => BOSS_DIES,
            End::Falls | End::Thrown | End::Burnt | End::Melts => 0.0,
        }
    }
}

#[derive(Component)]
pub struct Corpse {
    pub kind: Enemy,
    end: End,
    age: f32,
    /// How large it is, in hexes.
    size: f32,
    from: Transform,
    push: Vec3,
    spin: Vec3,
    player: Option<Entity>,
    /// Its limp body, once it has one, and the bones that follow it: each with what turns it back into
    /// the space of the bone before it.
    body: Option<Body>,
    bones: Vec<(Entity, Quat)>,
    worn: Option<Worn>,
    begun: bool,
    /// Nothing moves on it any more.
    rests: bool,
    /// The next wave has come before it lay still.
    late: bool,
}

impl Corpse {
    /// Its model is still the whole one: bosses take their time to break.
    fn whole(&self) -> bool {
        self.end == End::Huge && self.age < BOSS_DIES
    }
}

/// Something that stays on the ground: a stain, a puddle, splinters of ice.
struct Stain {
    look: Look,
    at: Vec3,
    size: f32,
    turn: f32,
    colour: LinearRgba,
    age: f32,
    going: Option<f32>,
}

#[derive(Resource, Default)]
pub struct Stains {
    all: Vec<Stain>,
    /// The fight and the wave they belong to.
    battle: u32,
    wave: usize,
}

impl Stains {
    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.all.len()
    }

    fn drop(&mut self, fx: &mut Effects, land: &Land, look: Look, at: Vec3, size: f32, colour: LinearRgba) {
        if self.all.len() >= MOST_STAINS {
            self.all.remove(0);
        }
        let at = at.with_y(land.height(at.xz()) + 0.012 + 0.012 * fx.chance());
        self.all.push(Stain { look, at, size, turn: fx.chance() * TAU, colour, age: 0.0, going: None });
    }
}

/// What a creature was when it died, for `begin`.
pub struct Death {
    pub enemy: Enemy,
    pub at: Pos,
    pub way: Pos,
    pub harm: Harm,
    pub cold: bool,
}

/// What is seen at the moment of death, and how it goes on from there. `place` is where its model
/// stands, if it has one.
pub fn begin(fx: &mut Effects, b: &Battle, death: &Death, place: Option<Transform>, player: Option<Entity>) -> Option<Corpse> {
    let (enemy, spec) = (death.enemy, death.enemy.spec());
    let end = End::of(enemy, death.harm, death.cold, fx.chance());
    let ground = height(b.sim.setup.map.cell(game3_sim::hex::Hex::at(death.at)));
    let at = world(death.at, if spec.flies { HIGH } else { ground.max(0.0) + 0.15 });
    start_of_end(fx, enemy, end, at);
    let from = place?;
    let size = spec.size * from.scale.x;
    let blow = blow(b, death);
    let light = (0.3 / size).sqrt().clamp(0.4, 1.3);
    let side = fx.any();
    let own = Vec3::new(death.way.x, 0.0, death.way.y) * spec.speed.min(1.2) * 0.5;
    let (push, wild) = match end {
        End::Thrown => (blow + Vec3::Y * (1.6 + 0.35 * blow.length() + side.y.abs()), 6.0),
        End::Falls | End::Burnt => (blow + own + Vec3::Y * (1.0 + side.y.abs() * 0.6), 2.0),
        End::Shocked => (blow * 0.5 + side.with_y(0.0) * 0.5, 1.0),
        End::Topples => (blow * 0.4 + side.with_y(0.0) * 0.3 + Vec3::Y * 0.7, 0.3),
        End::Huge => (side.with_y(0.0) * 0.6 + Vec3::Y * 2.0, 0.4),
        End::Melts | End::Shatters => (Vec3::ZERO, 0.0),
    };
    let push = push * light + side.with_y(0.0) * 0.35;
    // it goes over backwards, and most of them roll onto their back or their side as well
    let over = Vec3::Y.cross(push) * 1.7;
    let roll = side.x.signum()
        * match end {
            End::Huge => 0.0,
            // stiff as it is, it goes over like a statue
            End::Topples => 5.0,
            _ => 2.0 + 4.5 * fx.chance(),
        };
    let spin = (over + from.rotation * Vec3::Z * roll * light + fx.any() * wild).clamp_length_max(14.0);
    Some(Corpse {
        kind: enemy,
        end,
        age: 0.0,
        size,
        from,
        push,
        spin,
        player,
        body: None,
        bones: vec![],
        worn: None,
        begun: false,
        rests: false,
        late: false,
    })
}

/// The way and the strength in which it was hit, found in what happened at the same moment.
fn blow(b: &Battle, death: &Death) -> Vec3 {
    let at = death.at;
    let flat = |way: Pos, strong: f32| Vec3::new(way.x, 0.0, way.y) * strong;
    let tower = |id: u32| b.sim.tower(id);
    let mut best = (f32::MAX, Vec3::ZERO);
    let mut found = |far: f32, blow: Vec3| {
        if far < best.0 {
            best = (far, blow);
        }
    };
    match death.harm {
        Harm::Blast => {
            for e in &b.events {
                let (from, radius, strong) = match e {
                    Event::Burst { at, radius, harm: Harm::Blast, .. } => (*at, *radius, 2.4 + 1.3 * radius.min(2.2)),
                    Event::Struck { at, radius } => (*at, *radius * 1.5, 5.5),
                    _ => continue,
                };
                let far = from.distance(at);
                if far < radius + 0.6 {
                    found(far / radius.max(0.2), flat((at - from).unit(), strong * (1.0 - 0.4 * (far / radius.max(0.2)).min(1.0))));
                }
            }
        }
        Harm::Shot => {
            for e in &b.events {
                match e {
                    Event::Ray { tower: id, to } => {
                        let Some(t) = tower(*id) else { continue };
                        let way = (*to - t.at).unit();
                        found((at - t.at).dot(way.across()).abs(), flat(way, 4.2));
                    }
                    Event::Fired { tower: id, at: hit } if hit.distance(at) < 0.4 => {
                        let Some(t) = tower(*id) else { continue };
                        found(hit.distance(at), flat((at - t.at).unit(), 1.9));
                    }
                    _ => {}
                }
            }
            for d in b.sim.drones.iter().filter(|d| d.shot && d.at.distance(at) < 2.0) {
                found(1.0 + d.at.distance(at), flat((at - d.at).unit(), 1.4));
            }
        }
        Harm::Energy => {
            for e in &b.events {
                let Event::Arc { points, .. } = e else { continue };
                for p in points.windows(2).filter(|p| p[1].distance(at) < 0.4) {
                    found(p[1].distance(at), flat((p[1] - p[0]).unit(), 1.6));
                }
            }
        }
        Harm::Fire => {
            for t in b.sim.towers.iter().filter(|t| t.kind == Tower::Flamer && t.at.distance(at) < t.stats.range + 0.5) {
                found(t.at.distance(at), flat((at - t.at).unit(), 1.3));
            }
        }
        Harm::Toxin => {}
    }
    best.1
}

/// What runs in its veins.
pub fn ichor(enemy: Enemy) -> LinearRgba {
    match enemy {
        Enemy::Wraith => VIOLET,
        Enemy::Mender => HEAL,
        Enemy::Magmite => FIRE,
        e if e.hollow() => ROSE,
        _ => EMBER,
    }
}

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
        End::Shatters | End::Topples => {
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

/// What stays on the ground where it died.
fn stain(fx: &mut Effects, stains: &mut Stains, land: &Land, c: &Corpse, at: Vec3) {
    let (size, colour) = (c.size, ichor(c.kind));
    let black = LinearRgba::new(0.006, 0.005, 0.007, 0.75);
    match c.end {
        End::Falls | End::Thrown => {
            let blood = LinearRgba::new(colour.red * 0.10 + 0.004, colour.green * 0.05 + 0.003, colour.blue * 0.10 + 0.004, 0.65);
            stains.drop(fx, land, Look::Splash, at, size * 0.8, blood);
        }
        End::Melts => stains.drop(fx, land, Look::Splash, at, size * 1.5, LinearRgba::new(0.045, 0.19, 0.012, 0.8)),
        End::Shocked | End::Burnt => stains.drop(fx, land, Look::Soot, at, size * 0.9, black.with_alpha(0.4)),
        End::Huge => stains.drop(fx, land, Look::Soot, at, 2.0, black),
        End::Shatters => {
            for _ in 0..2 + (size * 12.0) as u32 {
                let (off, part) = (fx.any().with_y(0.0) * (0.25 + size * 0.7), fx.between(0.5, 1.0));
                stains.drop(fx, land, Look::Shard, at + off, (0.05 + size * 0.14) * part, LinearRgba::new(0.30, 0.55, 0.72, 0.9));
            }
        }
        End::Topples => stains.drop(fx, land, Look::Splash, at, size, LinearRgba::new(0.22, 0.40, 0.52, 0.35)),
    }
}

/// How the bodies of one kind are made, found once in its model.
struct Form {
    /// Two corners of the stiff part, and two of all of it, seen from its first bone.
    body: [Vec3; 2],
    whole: [Vec3; 2],
    /// How long and how thick each bone is.
    bones: Vec<(f32, f32)>,
}

/// How far a bone bends when it hangs limp. All others are stiff, and part of what they hang on.
fn bends(name: &str) -> Option<f32> {
    Some(match name.split('_').next()? {
        "thigh" => 1.15,
        "shin" | "foot" | "paw" | "hand" | "tip" | "end" => 1.3,
        "arm" | "tendril" | "wing" | "rag" | "frond" => 1.1,
        "tail" | "spine" | "back" => 0.6,
        "sack" if name.len() > 4 => 0.4,
        "head" => 0.6,
        "hips" => 0.4,
        _ => return None,
    })
}

/// The bones of the creatures and what covers them.
#[derive(SystemParam)]
pub struct Bones<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    skins: Query<'w, 's, (&'static SkinnedMesh, &'static Mesh3d)>,
    nodes: Query<'w, 's, (&'static mut Transform, &'static ChildOf, Option<&'static Name>), Without<Corpse>>,
    meshes: Res<'w, Assets<Mesh>>,
    binds: Res<'w, Assets<SkinnedMeshInverseBindposes>>,
    places: Query<'w, 's, &'static GlobalTransform>,
    forms: Local<'s, HashMap<Enemy, Form>>,
}

impl Bones<'_, '_> {
    /// The parts of a model that hang on bones.
    fn skins(&self, model: Entity) -> Vec<Entity> {
        self.children.iter_descendants(model).filter(|e| self.skins.contains(*e)).collect()
    }

    /// What takes the skin of a model to where its bones were in the last picture.
    fn pose(&self, model: Entity) -> Option<Vec<Affine3A>> {
        let (skin, _) = self.skins.get(*self.skins(model).first()?).ok()?;
        let binds = self.binds.get(&skin.inverse_bindposes)?;
        let bone = |(joint, bind): (&Entity, &Mat4)| Some(self.places.get(*joint).ok()?.affine() * Affine3A::from_mat4(*bind));
        skin.joints.iter().zip(binds.iter()).map(bone).collect()
    }

    /// Where a node is, seen from the model it belongs to.
    fn seen_from(&self, model: Entity, mut node: Entity) -> Affine3A {
        let mut all = Affine3A::IDENTITY;
        while node != model
            && let Ok((t, on, _)) = self.nodes.get(node)
        {
            all = t.compute_affine() * all;
            node = on.parent();
        }
        all
    }

    /// The limp body of a creature, in the pose it is in. None as long as its model isn't there.
    fn body(&mut self, model: Entity, kind: Enemy, place: &Transform, stiff: bool) -> Option<(Body, Vec<(Entity, Quat)>)> {
        let skins = self.skins(model);
        let joints = self.skins.get(*skins.first()?).ok()?.0.joints.clone();
        // which bone each hangs on, and those before it first
        let on: Vec<Option<usize>> =
            joints.iter().map(|j| self.nodes.get(*j).ok().and_then(|(_, on, _)| joints.iter().position(|o| *o == on.parent()))).collect();
        let limp: Vec<Option<f32>> = joints.iter().map(|j| bends(self.nodes.get(*j).ok()?.2?.as_str())).collect();
        let limp = |i: usize| limp[i].filter(|_| on[i].is_some() && !stiff);
        let depth = |i: usize| std::iter::successors(on[i], |i| on[*i]).count();
        let mut order: Vec<usize> = (0..joints.len()).collect();
        order.sort_by_key(|i| depth(*i));
        let first = *order.first()?;
        // the limb a bone moves with
        let with = |i: usize| std::iter::successors(Some(i), |i| on[*i]).find(|i| limp(*i).is_some());

        if !self.forms.contains_key(&kind) {
            let form = self.form(&skins, first, &on)?;
            self.forms.insert(kind, form);
        }
        let form = &self.forms[&kind];
        let seen: Vec<Affine3A> = joints.iter().map(|j| self.seen_from(model, *j)).collect();
        let turned = |i: usize| seen[i].to_scale_rotation_translation().1;
        let size = place.scale.x;
        let mut limbs: Vec<Limb> = vec![];
        let mut bones: Vec<(Entity, Quat)> = vec![];
        let mut index: HashMap<usize, usize> = HashMap::new();
        for &i in &order {
            let (Some(bends), Some(parent)) = (limp(i), on[i]) else { continue };
            let base = with(parent);
            let (from, turn) = base.map_or((Vec3::ZERO, Quat::IDENTITY), |b| (Vec3::from(seen[b].translation), turned(b)));
            let joint = turn.inverse() * (Vec3::from(seen[i].translation) - from) * size;
            let (long, thick) = form.bones[i];
            let rest = turn.inverse() * turned(i);
            limbs.push(Limb::new(base.map(|b| index[&b]), joint, rest, long * size, thick * size * 0.6, bends));
            bones.push((joints[i], turned(parent).inverse() * turn));
            index.insert(i, limbs.len() - 1);
        }
        let [low, high] = if stiff { form.whole } else { form.body };
        // (it sinks in a little: things that lie are soft)
        let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0 * 0.82);
        let corners = std::array::from_fn(|n| {
            let side = |k: usize| if n >> k & 1 == 0 { -1.0 } else { 1.0 };
            seen[first].transform_point3(middle + half * Vec3::new(side(0), side(1), side(2))) * size
        });
        Some((Body::new(place.translation, place.rotation, corners, limbs), bones))
    }

    /// Measures the bones of a kind by the skin that hangs on them.
    fn form(&self, skins: &[Entity], first: usize, on: &[Option<usize>]) -> Option<Form> {
        let none = [Vec3::MAX, Vec3::MIN];
        let (mut body, mut whole) = (none, none);
        let mut bones = vec![(0.05f32, 0.0f32, 0u32); on.len()];
        let grow = |b: &mut [Vec3; 2], p: Vec3| *b = [b[0].min(p), b[1].max(p)];
        for (skin, mesh) in skins.iter().filter_map(|s| self.skins.get(*s).ok()) {
            let mesh = self.meshes.get(&mesh.0)?;
            let binds = self.binds.get(&skin.inverse_bindposes)?;
            let names: Vec<bool> =
                skin.joints.iter().map(|j| self.nodes.get(*j).ok().and_then(|n| bends(n.2?.as_str())).is_some()).collect();
            let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
            let VertexAttributeValues::Uint16x4(which) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)? else { return None };
            let VertexAttributeValues::Float32x4(much) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)? else { return None };
            for ((p, which), much) in at.iter().zip(which).zip(much) {
                let most = (0..4).max_by(|a, b| much[*a].total_cmp(&much[*b])).map_or(0, |k| which[k] as usize);
                let p = Vec3::from_array(*p);
                let here = binds[first].transform_point3(p);
                grow(&mut whole, here);
                match std::iter::successors(Some(most), |i| on[*i]).find(|i| names[*i] && on[*i].is_some()) {
                    Some(limb) => {
                        let p = binds[limb].transform_point3(p);
                        let bone = &mut bones[limb];
                        *bone = (bone.0.max(p.y), bone.1 + p.xz().length(), bone.2 + 1);
                    }
                    None => grow(&mut body, here),
                }
            }
        }
        if body == none {
            body = whole;
        }
        Some(Form { body, whole, bones: bones.into_iter().map(|(long, thick, n)| (long, thick / n.max(1) as f32)).collect() })
    }
}

/// Goes on with all who are dead.
fn lie(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    models: Res<Models>,
    mut corpses: Query<(Entity, &mut Corpse, &mut Transform)>,
    mut bones: Bones,
    mut players: Query<&mut AnimationPlayer>,
    mut land: ResMut<Land>,
    mut stains: ResMut<Stains>,
    mut shells: Shells,
    moulds: Res<Moulds>,
    light: (Query<(&DirectionalLight, &GlobalTransform)>, Res<GlobalAmbientLight>, Single<&GlobalTransform, With<Camera3d>>),
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let playing = !b.paused && b.sim.phase == Phase::Fighting;
    let step = if b.paused { 0.0 } else { time.delta_secs().min(0.1) * if playing { f32::from(b.speed) } else { 1.0 } };
    if stains.battle != b.number {
        *stains = Stains { battle: b.number, wave: b.sim.wave, ..default() };
        shells.clear();
    }
    let next = b.sim.wave != stains.wave;
    stains.wave = b.sim.wave;
    if next {
        for s in &mut stains.all {
            s.going.get_or_insert(-WAITS * fx.chance());
        }
        shells.hurry(&mut fx);
    }
    // what lies where a tower is built makes room
    let map = &b.sim.setup.map;
    let built =
        land.build(b.sim.towers.iter().map(|t| Pillar { at: world(t.at, 0.0).xz(), radius: 0.36, top: height(map.cell(t.hex)) + 0.7 }));
    if built {
        shells.clear_away(|at, radius| land.pillars().iter().any(|p| p.at.distance(at.xz()) < p.radius + radius * 0.5));
    }

    // too many at once: the smallest are gone in the flash
    let mut all: Vec<(f32, Entity)> = corpses.iter().map(|(e, c, _)| (c.size, e)).collect();
    if all.len() > FALLING {
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
        all.drain(..all.len() - FALLING).for_each(|(_, e)| commands.entity(e).try_despawn());
    }
    let falling = all.len();
    let falls = |e: Entity| falling < FALLING || all.iter().any(|a| a.1 == e);
    let bodies = corpses.iter().filter_map(|(e, c, _)| c.body.as_ref().map(|b| (Some(e), b.at, b.radius)));
    let near: Vec<(Option<Entity>, Vec3, f32)> = bodies.chain(shells.places().map(|(at, radius)| (None, at, radius))).collect();
    let mut lamps = None;
    for (e, mut corpse, mut place) in &mut corpses {
        if !falls(e) {
            continue;
        }
        let c = &mut *corpse;
        c.late |= next && c.age > 0.0;
        if c.rests {
            // (its bones are where they should be only after the picture in which it came to rest)
            if let Some(pose) = bones.pose(e) {
                let lamps = lamps.get_or_insert_with(|| Lamps::new(light.0.iter(), &light.1, light.2.translation()));
                let (at, radius) = c.body.as_ref().map_or((place.translation, c.size * 0.4), |b| (b.at, b.radius));
                let worn = c.worn.unwrap_or(Worn::Dead);
                shells.leave(&Rest { kind: c.kind, size: c.size, at, radius, worn, bones: &pose, late: c.late }, lamps, &land);
            }
            commands.entity(e).try_despawn();
            continue;
        }
        let (before, whole) = (c.age, c.whole() || !c.begun);
        c.age += step;
        if !c.begun {
            c.begun = true;
            stop(c, &mut players, model_of(&models, c.kind).and_then(|m| m.moves.as_ref()));
            stain(&mut fx, &mut stains, &land, c, place.translation);
        }
        if whole && !c.whole() {
            // from here on it is only as fine as its shell will be
            thin(&mut commands, &bones, &moulds, e, c);
        }
        let held = c.end.held();
        if c.age < held {
            shiver(&mut fx, c, &mut place, step, time.elapsed_secs() + e.index_u32() as f32);
        } else if before < held && !let_go(&mut fx, c, &mut place) {
            commands.entity(e).try_despawn();
            continue;
        }
        burn(&mut fx, c, &place, step);
        if c.end == End::Melts {
            melt(&mut fx, c, &mut place, &land, step);
            c.rests = c.age > MELTS;
        } else {
            let limp = c.body.is_some();
            fall(&mut fx, c, &mut place, e, &mut bones, &near, &land, step);
            if !limp && c.body.is_some() {
                // no animation moves these bones any more
                for part in bones.children.iter_descendants(e) {
                    commands.entity(part).try_remove::<(AnimationTargetId, AnimatedBy, AnimationPlayer)>();
                }
            }
        }
    }
    // when it is over they stay as they are
    shells.fade(&mut fx, step, b.sim.phase != Phase::Fighting);
    shells.thin_out((falling + shells.count()).saturating_sub(MOST));
}

/// Takes the light shell of its kind instead of the skin it had, on the same bones.
fn thin(commands: &mut Commands, bones: &Bones, moulds: &Moulds, e: Entity, c: &mut Corpse) {
    let Some(mould) = moulds.get(c.kind) else { return };
    let plain = matches!(c.end, End::Burnt | End::Shocked | End::Topples | End::Shatters);
    let mesh = if plain { &mould.bare } else { &mould.limp };
    for (n, part) in bones.skins(e).into_iter().enumerate() {
        if n > 0 {
            // (all is in one)
            commands.entity(part).try_despawn();
            continue;
        }
        commands
            .entity(part)
            .try_insert((Mesh3d(mesh.clone()), MeshMaterial3d(moulds.coat.clone()), NoFrustumCulling, Thin))
            .try_remove::<(DynamicSkinnedMeshBounds, Aabb)>();
    }
    c.worn = None;
}

/// A part of a model that is now a shell.
#[derive(Component)]
struct Thin;

/// Its animation ends here, except for those that still play their part.
fn stop(c: &Corpse, players: &mut Query<&mut AnimationPlayer>, moves: Option<&Moves>) {
    let Some(mut player) = c.player.and_then(|p| players.get_mut(p).ok()) else { return };
    player.stop_all();
    if let Some(moves) = moves {
        match c.end {
            End::Huge => _ = player.play(moves.death).set_speed(0.6),
            End::Melts => _ = player.play(moves.death).set_speed(1.2),
            _ => {}
        }
    }
}

/// What moves it before it falls.
fn shiver(fx: &mut Effects, c: &mut Corpse, place: &mut Transform, step: f32, now: f32) {
    let t = c.age / c.end.held();
    let middle = place.translation + Vec3::Y * if c.kind.spec().flies { HIGH } else { 0.15 };
    match c.end {
        End::Shocked => {
            let now = now * 90.0;
            place.translation = c.from.translation + Vec3::new(now.sin(), 0.0, (now * 1.3).cos()) * 0.03 + Vec3::Y * 0.22 * t;
            if let Some(body) = &mut c.body {
                body.jerk(|| fx.any() * 90.0 * step);
            }
            if fx.chance() < 30.0 * step {
                let (from, to) = (fx.any() * c.size * 0.8, fx.any() * c.size * 1.1);
                fx.bolt(middle + from, middle + to, 0.035, VIOLET * 3.5, 0.12);
            }
        }
        End::Huge => {
            // it rears, shakes and glows, until it can't hold together
            let shake = (now * 60.0).sin() * 0.03 * (1.0 + 2.0 * t);
            place.translation = c.from.translation + Vec3::new(shake, 0.0, -shake);
            place.scale = c.from.scale * (1.0 + 0.10 * t * t);
            if fx.chance() < (10.0 + 30.0 * t) * step {
                // light breaks out of it
                let to = fx.any() * Vec3::new(1.6, 1.0, 1.6) + Vec3::Y * 0.5;
                fx.ray(middle, middle + to, 0.16 + 0.26 * t, ichor(c.kind) * 1.5, 0.22);
            }
        }
        _ => {}
    }
}

/// The moment it falls. Says whether there is anything left to fall.
fn let_go(fx: &mut Effects, c: &Corpse, place: &mut Transform) -> bool {
    let middle = place.translation + Vec3::Y * if c.kind.spec().flies { HIGH } else { 0.15 };
    match c.end {
        End::Shocked => {
            fx.bit(Bit { at: middle, life: 0.16, size: (c.size * 1.6, 0.1), colour: VIOLET * 2.6, look: Look::Star, ..default() });
            fx.sparks(middle, 9, 2.0, VIOLET);
            fx.smoke(middle, 2, c.size * 0.8, LinearRgba::new(0.03, 0.027, 0.035, 0.6));
            // of the smallest nothing is left
            c.size > 0.2
        }
        End::Shatters => {
            shatter(fx, c.size, middle);
            false
        }
        End::Topples => {
            fx.shards(middle, 4 + (c.size * 10.0) as u32, 1.4, 0.05 + c.size * 0.1, LinearRgba::new(0.42, 0.75, 0.95, 0.95));
            true
        }
        End::Huge => {
            place.scale = c.from.scale;
            true
        }
        _ => true,
    }
}

/// Fire and smoke on a body that is burnt, and the trail of one that flies.
fn burn(fx: &mut Effects, c: &Corpse, place: &Transform, step: f32) {
    let middle = c.body.as_ref().map_or(place.translation, |b| b.at);
    let mut often = |n: f32| fx.chance() < n * step;
    let (flames, ash, smoke, trail) = match c.end {
        End::Burnt => (often(24.0 * (1.0 - c.age / 1.6)), often(20.0 * (1.0 - c.age / 1.3)), often(2.5), false),
        End::Shocked | End::Huge if c.age > c.end.held() => (false, false, often(3.0 + 3.0 * c.size), false),
        End::Thrown => (false, false, false, c.age < 0.6 && often(34.0)),
        _ => return,
    };
    if flames {
        let (at, turn) = (middle + fx.any() * c.size * 0.55, fx.chance() * TAU);
        fx.bit(Bit {
            at,
            speed: Vec3::Y * 1.7,
            life: 0.42,
            size: (0.20, 0.06),
            colour: rgb(1.0, 0.30, 0.03) * 2.2,
            to: Some(rgb(0.7, 0.06, 0.01)),
            look: Look::Fire,
            turn,
            spin: 2.0,
            ..default()
        });
    }
    if ash {
        flake(fx, middle, c.size);
    }
    if smoke {
        fx.smoke(middle, 1, c.size * 0.45, LinearRgba::new(0.03, 0.027, 0.03, 0.35));
    }
    if trail {
        fx.bit(Bit { at: middle, life: 0.35, size: (0.13, 0.03), colour: ichor(c.kind) * 1.4, look: Look::Fire, ..default() });
    }
}

/// A flake of ash that rises.
pub fn flake(fx: &mut Effects, middle: Vec3, size: f32) {
    let at = middle + fx.any() * size * 0.6;
    let speed = Vec3::Y * 0.7 + fx.any() * 0.4;
    let colour = LinearRgba::new(0.02, 0.018, 0.02, 1.0);
    fx.bit(Bit { at, speed, life: 0.9, size: (0.045, 0.02), colour, light: false, look: Look::Shard, spin: 9.0, ..default() });
}

/// It runs flat, those that fly after they have come down.
fn melt(fx: &mut Effects, c: &Corpse, place: &mut Transform, land: &Land, step: f32) {
    let flat = (c.age / MELTS).min(1.0);
    let tall = 1.0 - 0.90 * flat * flat;
    let wide = 1.0 + 0.35 * flat;
    place.scale = c.from.scale * Vec3::new(wide, tall, wide);
    let down = (c.age * 2.4).min(1.0);
    let ground = c.from.translation.y.lerp(land.height(place.translation.xz()), down);
    // (the models of flyers have their height built in)
    let high = if c.kind.spec().flies { HIGH * ((1.0 - down * down) - tall) + 0.03 } else { 0.0 };
    place.translation.y = ground + high * c.from.scale.x;
    if fx.chance() < 24.0 * step {
        let way = fx.any().with_y(0.0);
        let at = place.translation.with_y(ground + 0.08) + way * c.size * 0.7;
        fx.bit(Bit { at, speed: Vec3::Y * 0.5, life: 0.45, size: (0.03, 0.10), colour: POISON * 0.8, ..default() });
    }
}

/// Its body falls, and the bones follow.
fn fall(
    fx: &mut Effects,
    c: &mut Corpse,
    place: &mut Transform,
    e: Entity,
    bones: &mut Bones,
    near: &[(Option<Entity>, Vec3, f32)],
    land: &Land,
    step: f32,
) {
    let held = c.age < c.end.held();
    if held && c.end != End::Shocked {
        return;
    }
    if c.body.is_none() {
        // (its model may still be on its way)
        let Some((mut body, limp)) = bones.body(e, c.kind, place, c.end == End::Topples) else { return };
        if !held {
            body.push(c.push, c.spin);
        }
        (c.body, c.bones) = (Some(body), limp);
    } else if !held
        && c.age - step < c.end.held()
        && let Some(body) = &mut c.body
    {
        body.push(c.push, c.spin);
    }
    let Some(body) = &mut c.body else { return };
    if !held {
        for (_, at, radius) in near.iter().filter(|o| o.0 != Some(e)) {
            body.yield_to(*at, *radius, step);
        }
    }
    let fast = body.falls();
    body.go(step, held, land);
    if fast > 2.0 && body.falls() < fast * 0.5 && c.size > 0.18 {
        // it hits the ground
        let foot = body.at.with_y(body.lowest() + 0.05);
        fx.smoke(foot, 1 + (c.size * 4.0) as u32, c.size * 0.7, LinearRgba::new(0.10, 0.09, 0.11, 0.30));
        if c.size > 0.5 {
            fx.shake = fx.shake.max(0.35);
        }
    }
    if !held {
        let (at, turn) = body.place();
        (place.translation, place.rotation) = (at, turn);
    }
    for (limb, (bone, back)) in body.limbs.iter().zip(&c.bones) {
        if let Ok((mut t, _, _)) = bones.nodes.get_mut(*bone) {
            t.rotation = *back * limb.bent(&body.limbs, body.turn);
        }
    }
    c.rests = body.still;
}

/// They dry up like the shells that lie on them.
fn draw_stains(mut stains: ResMut<Stains>, mut canvas: ResMut<Canvas>, battle: Option<Res<Battle>>, time: Res<Time>) {
    let playing = battle.is_some_and(|b| !b.paused && (b.sim.phase == Phase::Fighting || stains.all.iter().any(|s| s.age < 0.5)));
    let dt = if playing { time.delta_secs() } else { 0.0 };
    stains.all.retain_mut(|s| {
        s.age += dt;
        let fast = s.going.as_mut().map_or(1.0, |g| {
            *g += dt;
            1.0 - (*g / GOES).max(0.0)
        });
        let left = fast * (1.0 - s.age / FADES);
        let there = (s.age * 2.0).min(1.0);
        canvas.decal(
            false,
            s.look,
            s.at,
            s.size * (0.6 + 0.4 * there),
            s.turn,
            s.colour.with_alpha(s.colour.alpha * there * left.max(0.0)),
        );
        left > 0.0
    });
}

/// The dead look different: gone out, burnt black, green, or ice.
fn dress(
    mut corpses: Query<(Entity, &mut Corpse)>,
    children: Query<&Children>,
    mut worn: Query<(&mut MeshMaterial3d<StandardMaterial>, Has<Thin>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
    moulds: Res<Moulds>,
) {
    for (e, mut c) in &mut corpses {
        let t = c.age;
        let how = match c.end {
            End::Burnt if t > 2.5 => Worn::Black,
            End::Burnt => Worn::Coal,
            End::Melts => Worn::Green,
            End::Shocked if t < c.end.held() => Worn::Lit,
            End::Shocked => Worn::Black,
            End::Topples if t > FROZEN + 0.5 => Worn::Rime,
            End::Shatters | End::Topples => Worn::Ice,
            End::Huge if t < BOSS_DIES * 0.6 => continue,
            End::Huge if t < BOSS_DIES => Worn::Hot,
            End::Falls | End::Thrown if t < 0.5 => Worn::Out,
            _ if c.kind.hollow() => Worn::Pale,
            End::Huge | End::Falls | End::Thrown => Worn::Dead,
        };
        if c.worn == Some(how) {
            continue;
        }
        let mut done = false;
        for part in children.iter_descendants(e) {
            if let Ok((mut m, thin)) = worn.get_mut(part) {
                if thin {
                    wardrobe.own.insert(part, moulds.coat.clone());
                }
                wardrobe.dress(part, &mut m, Some(how), &mut materials);
                done = true;
            }
        }
        // (its model may still be on its way)
        if done {
            c.bypass_change_detection().worn = Some(how);
        }
    }
    if wardrobe.own.len() > 300 {
        wardrobe.own.retain(|part, _| worn.contains(*part));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Worn {
    /// Its light goes out.
    Out,
    Dead,
    /// Dead, of those that are white with rose eyes.
    Pale,
    Coal,
    Black,
    Green,
    Lit,
    Ice,
    /// Ice without a light in it.
    Rime,
    Hot,
}

/// Copies of the materials as the dead and the frozen wear them, each made once.
#[derive(Resource, Default)]
pub struct Wardrobe {
    made: HashMap<(AssetId<StandardMaterial>, Worn), Handle<StandardMaterial>>,
    /// What each part of a model wore at first.
    own: HashMap<Entity, Handle<StandardMaterial>>,
}

impl Wardrobe {
    /// Puts this on a part of a model, or what it wore at first.
    pub fn dress(
        &mut self,
        part: Entity,
        wears: &mut MeshMaterial3d<StandardMaterial>,
        how: Option<Worn>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let plain = self.own.entry(part).or_insert_with(|| wears.0.clone()).clone();
        let Some(how) = how else {
            wears.0 = plain;
            return;
        };
        if let Some(copy) = self.made.get(&(plain.id(), how)) {
            wears.0 = copy.clone();
        } else if let Some(copy) = materials.get(&plain).cloned() {
            wears.0 = materials.add(tinted(copy, how));
            self.made.insert((plain.id(), how), wears.0.clone());
        }
    }
}

/// How the skin of a dead one looks.
pub struct Skin {
    /// All of it has this colour, or its own one times the tint.
    pub of: Option<Vec3>,
    pub tint: Vec3,
    pub glow: Vec3,
    pub shine: f32,
}

impl Worn {
    pub fn skin(self) -> Skin {
        let plain = Skin { of: None, tint: Vec3::ONE, glow: Vec3::ZERO, shine: 0.0 };
        let of = |r, g, b| Some(Vec3::new(r, g, b));
        match self {
            Self::Out | Self::Hot => Skin { tint: Vec3::splat(0.65), ..plain },
            // (with less of red, or their eyes would seem to glow)
            Self::Dead => Skin { tint: Vec3::new(0.38, 0.66, 0.84), ..plain },
            Self::Pale => Skin { tint: Vec3::new(0.17, 0.24, 0.27), ..plain },
            Self::Coal => Skin { of: of(0.015, 0.013, 0.014), ..plain },
            // (grey with ash, or nobody would see it on dark ground)
            Self::Black => Skin { of: of(0.060, 0.056, 0.060), ..plain },
            Self::Green => Skin { tint: Vec3::new(0.30, 0.62, 0.16), glow: Vec3::new(0.012, 0.07, 0.003), shine: 0.10, ..plain },
            Self::Lit => Skin { glow: Vec3::new(0.42, 0.20, 1.0) * 0.9, ..plain },
            Self::Ice => Skin { of: of(0.50, 0.85, 1.0), glow: Vec3::new(0.05, 0.16, 0.24), shine: 0.12, ..plain },
            Self::Rime => Skin { of: of(0.10, 0.24, 0.33), glow: Vec3::new(0.004, 0.014, 0.022), shine: 0.10, ..plain },
        }
    }
}

fn tinted(mut copy: StandardMaterial, how: Worn) -> StandardMaterial {
    if copy.unlit && how != Worn::Hot {
        // it glowed by its colour alone
        (copy.unlit, copy.base_color) = (false, Color::WHITE);
    }
    let skin = how.skin();
    let was = copy.base_color.to_linear().to_vec3();
    // (a shell without colours is white)
    let was = if how == Worn::Lit && copy.base_color_texture.is_none() { Vec3::splat(0.06) } else { was };
    let now = skin.of.unwrap_or(was * skin.tint);
    copy.base_color = Color::linear_rgba(now.x, now.y, now.z, if skin.of.is_some() { 1.0 } else { copy.base_color.alpha() });
    if skin.of.is_some() {
        copy.base_color_texture = None;
    }
    match how {
        Worn::Out => copy.emissive *= 0.10,
        Worn::Hot => copy.emissive *= 5.0,
        Worn::Coal => copy.emissive *= 0.25,
        _ => {
            copy.emissive = LinearRgba::from_vec3(skin.glow);
            copy.emissive_texture = None;
        }
    }
    match how {
        Worn::Dead | Worn::Pale | Worn::Coal | Worn::Black => {
            // nothing on it shines
            copy.metallic_roughness_texture = None;
            (copy.metallic, copy.perceptual_roughness, copy.reflectance) = (0.0, 0.95, 0.15);
        }
        Worn::Green | Worn::Rime => copy.perceptual_roughness = 0.25,
        Worn::Ice => copy.perceptual_roughness = 0.12,
        Worn::Out | Worn::Lit | Worn::Hot => {}
    }
    copy
}

/// When it all happens: after the view has said who died.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Dead;

pub fn plugin(app: &mut App) {
    app.init_resource::<Stains>()
        .init_resource::<Land>()
        .init_resource::<Wardrobe>()
        .add_systems(Update, (lie, dress, draw_stains).chain().in_set(Dead));
}
