//! How they die: they are thrown by what killed them, fall limp, and leave a shell where they come to
//! rest (`shells.rs`), and stains on the ground. What each weapon makes of them is in `deaths.rs`.
//! It is only seen: the rules know nothing of it.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::animation::{AnimatedBy, AnimationTargetId};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{DynamicSkinnedMeshBounds, NoFrustumCulling};
use bevy::ecs::entity::{EntityClonerBuilder, OptOut};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::mesh::VertexAttributeValues;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::kinds::{Ending, Enemy, Harm, Tower};
use game3_sim::sim::{Event, Phase, Weapon};

use crate::battle::Battle;
use crate::board::{Land, height, world};
use crate::canvas::{Canvas, Look};
use crate::deaths::{self, BOSS_DIES, BREAKS, End, HALVES, Hole, MANY, SMALL};
use crate::effects::*;
use crate::models::{Models, Moves};
use crate::ragdoll::{Body, GRAVITY, Limb, Pillar, Solid};
use crate::shells::{BEFORE, FADES, GOES, Lamps, Mould, Moulds, Part, Rest, Shells, WAITS, Wanted};
use crate::view::{HIGH, model_of};

/// So many fall and lie there at most. Then the smallest and oldest go.
pub const MOST: usize = if cfg!(target_os = "android") { 40 } else { 70 };
/// So many more there may be while some of them go.
pub const SPARE: usize = MOST / 2;
/// So many fall at once at most. Of more of them nothing is left but light and splinters.
pub const FALLING: usize = if cfg!(target_os = "android") { 24 } else { 60 };
/// So many stains there are at most.
const MOST_STAINS: usize = if cfg!(target_os = "android") { 40 } else { 80 };
#[derive(Component)]
pub struct Corpse {
    pub kind: Enemy,
    pub id: u32,
    pub end: End,
    /// What killed it, and the colour of that.
    pub by: Option<Weapon>,
    pub tone: LinearRgba,
    pub age: f32,
    /// How large it is, in hexes.
    pub size: f32,
    pub from: Transform,
    /// The blow that killed it, how it moved before that, and what comes of both.
    pub blow: Vec3,
    pub own: Vec3,
    push: Vec3,
    spin: Vec3,
    /// From 0 to 1, for what differs from one to the next.
    pub luck: f32,
    player: Option<Entity>,
    /// Its limp body, once it has one, and the bones that follow it: each with what turns it back into
    /// the space of the bone before it.
    pub body: Option<Body>,
    bones: Vec<(Entity, Quat)>,
    /// The middle of its model and how far that reaches from there, not yet as large as it is.
    pub heart: Vec3,
    pub reach: Vec3,
    pub holes: Vec<Hole>,
    /// It loses a wing.
    pub tears: bool,
    /// Which way it is cut if it is, and what is left of it since then.
    pub way: u8,
    pub part: Option<Part>,
    /// The limbs that come off a boss one after the other, and those that did just now.
    limbs: Vec<Loss>,
    off: Vec<Entity>,
    /// It leans to where it has lost them.
    pub lean: Vec3,
    /// It lies there for long.
    lasts: bool,
    /// It was copied just now, and part of it still hangs on the bones of the other half.
    copied: bool,
    /// It has the light shell on that it will be in the end.
    thin: bool,
    rim: Option<Entity>,
    worn: Option<Worn>,
    begun: bool,
    /// It isn't cut in two, though others that die like this are.
    pub whole: bool,
    /// Nothing moves on it any more.
    rests: bool,
    /// The next wave has come before it lay still.
    late: bool,
}

/// A limb that comes off, and when.
struct Loss {
    when: f32,
    joint: u16,
    bone: Entity,
}

impl Corpse {
    /// Its model is still the whole one: bosses take their time to break.
    fn intact(&self) -> bool {
        self.end == End::Huge && self.age < BOSS_DIES
    }

    /// Where the middle of it is.
    pub fn middle(&self, place: &Transform) -> Vec3 {
        place.transform_point(self.heart)
    }

    /// One large shot killed it, and not many small ones.
    pub fn heavy(&self) -> bool {
        self.by.is_some_and(|b| b.kind != Tower::Pulse || matches!(b.ending(), Some(Ending::WhiteHeat | Ending::PowderKeg)))
    }

    /// It comes apart, and this is the first part from now on, that with its head if it is torn across. The
    /// other one is what comes of this.
    fn torn(&mut self) -> Self {
        let side = |second: bool| Part::Side(self.way, second);
        let head = self.from.rotation * side(false).out();
        let ahead = self.blow.normalize_or(head);
        // the half that is further along the shot goes with it, and the other hardly does
        let first = head.dot(ahead) >= 0.0;
        let light = (0.3 / self.size).sqrt().clamp(0.4, 1.3);
        let (whole, spin) = (self.push, self.spin);
        let fly = |front: bool| {
            let out = if front { head } else { -head };
            // (which way it tips over: its torn end down)
            let tip = out.cross(Vec3::Y);
            let (push, spin) = match self.end {
                End::Cut => (out * 1.15 + Vec3::Y * 0.45, tip * -2.5),
                End::Pierced if front == first => (whole + out * 0.5, spin),
                End::Pierced => (whole * 0.25 + out * 0.7 + Vec3::Y * 1.1, spin * -0.5),
                // large pieces of ice go on with what hit them
                End::Cracks if front == first => (ahead * 1.9 + out * 0.4 + Vec3::Y * 1.7, tip * -3.0),
                End::Cracks => (ahead * 0.5 + out * 0.6 + Vec3::Y * 0.6, tip * -2.0),
                End::Huge => (out * 1.0 + Vec3::Y * 2.2, tip * -2.2),
                // to both sides, high up, head over heels
                _ => (whole * 0.4 + (out * 1.15 + Vec3::Y * 1.4) * light, tip * -7.0),
            };
            (within(push, self.high(), if self.end == End::Pierced { 0.85 } else { 0.7 }), spin)
        };
        let (front, back) = (fly(true), fly(false));
        let size = self.size * 0.75;
        let other = Self { part: Some(side(true)), size, push: back.0, spin: back.1, ..self.copy() };
        (self.part, self.size, self.holes, self.body) = (Some(side(false)), size, vec![], None);
        (self.push, self.spin) = front;
        other
    }

    /// What goes on by itself from here, as a copy of all of it at first.
    fn copy(&self) -> Self {
        Self {
            holes: vec![],
            bones: vec![],
            limbs: vec![],
            off: vec![],
            body: None,
            worn: None,
            rim: None,
            player: None,
            copied: true,
            thin: false,
            ..*self
        }
    }

    /// A limb that comes off here.
    fn limb(&self, fx: &mut Effects, joint: u16, at: Vec3, middle: Vec3) -> Self {
        let out = (at - middle).with_y(0.0).normalize_or(Vec3::X);
        let push = within(out * fx.between(0.9, 1.4) + Vec3::Y * fx.between(2.0, 2.8), at.y, 0.9);
        let spin = Vec3::Y.cross(out) * fx.between(3.0, 6.0) + fx.any() * 3.0;
        let (part, size) = (Some(Part::Limb(joint)), self.size * 0.35);
        Self { end: End::Falls, age: 0.0, part, size, push, spin, lasts: self.lasts, ..self.copy() }
    }

    /// How high up it is.
    fn high(&self) -> f32 {
        if self.kind.spec().flies { HIGH } else { 0.0 }
    }

    /// Which way the cut goes that parts it, as near as its model is cut.
    pub fn beam(&self) -> Vec3 {
        self.from.rotation * Part::Side(self.way, true).out().cross(Vec3::Y)
    }

    /// A shot leaves a hole in it that glows. Where that is, seen from its model.
    pub fn hole(&mut self, fx: &mut Effects, size: f32, life: f32) -> Vec3 {
        let any = fx.any();
        let at = self.heart + self.reach * Vec3::new(any.x * 0.30, 0.25 + any.y * 0.10, any.z * 0.45);
        self.holes.push(Hole { at, size: size * (0.6 + self.size), colour: self.tone, age: 0.0, life });
        at
    }
}

/// Something that stays on the ground: a stain, a puddle, splinters of ice.
struct Stain {
    look: Look,
    at: Vec3,
    size: f32,
    turn: f32,
    /// A streak of this length to both sides, instead of a picture.
    along: Option<Vec3>,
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
        self.all.push(Stain { look, at, size, turn: fx.chance() * TAU, along: None, colour, age: 0.0, going: None });
    }

    /// A streak on the ground, which is so wide in its middle and comes to a point at both ends.
    fn streak(&mut self, fx: &mut Effects, land: &Land, at: Vec3, along: Vec3, wide: f32, colour: LinearRgba) {
        self.drop(fx, land, Look::Soft, at, wide, colour);
        if let Some(s) = self.all.last_mut() {
            s.along = Some(along);
        }
    }
}

/// A throw that doesn't go further than so far, from so high up: or it would be out of sight.
fn within(push: Vec3, high: f32, far: f32) -> Vec3 {
    let up = push.y;
    let time = (up + (up * up + 2.0 * GRAVITY * high).max(0.0).sqrt()) / GRAVITY;
    let most = far / time.max(0.15);
    push.xz().clamp_length_max(most).extend(up).xzy()
}

/// What a creature was when it died, for `begin`.
pub struct Death {
    pub id: u32,
    pub enemy: Enemy,
    pub at: Pos,
    pub way: Pos,
    pub harm: Harm,
    pub by: Option<Weapon>,
    pub cold: bool,
    /// It was seen as ice, and not only slowed by the cold.
    pub iced: bool,
}

/// What is seen at the moment of death, and how it goes on from there. `place` is where its model
/// stands, if it has one.
pub fn begin(fx: &mut Effects, b: &Battle, death: &Death, place: Option<Transform>, player: Option<Entity>) -> Option<Corpse> {
    let (enemy, spec) = (death.enemy, death.enemy.spec());
    let lance = b.events.iter().any(|e| matches!(e, Event::Struck { at, radius } if at.distance(death.at) < radius + 1.0));
    // (what is ice always breaks when it is hit)
    let luck = fx.chance() * if death.iced { BREAKS } else { 1.0 };
    let end = End::of(enemy, death.by, death.harm, death.cold, lance, luck);
    // when many die at once, each of them does so more simply
    let end = if fx.falling >= MANY { end.plain() } else { end };
    fx.falling += 1;
    let before = fx.bits();
    let ground = height(b.sim.setup.map.cell(game3_sim::hex::Hex::at(death.at)));
    let at = world(death.at, if spec.flies { HIGH } else { ground.max(0.0) + 0.15 });
    let tone = deaths::tone(death.by, death.id);
    let blow = blow(b, death);
    start_of_end(fx, enemy, end, tone, at);
    let from = place?;
    let size = spec.size * from.scale.x;
    deaths::starts(fx, end, death.by, tone, at, blow, size);
    if end != End::Huge {
        // the more of them, the less light and smoke of each, or one wouldn't see those that still walk
        fx.calm(before, fx.room());
    }
    let light = (0.3 / size).sqrt().clamp(0.4, 1.3);
    let side = fx.any();
    let own = Vec3::new(death.way.x, 0.0, death.way.y) * spec.speed.min(1.2) * 0.5;
    let flat = side.with_y(0.0);
    let ahead = blow.normalize_or(own.normalize_or(Vec3::X));
    let (push, wild) = match end {
        End::Thrown => (blow * 0.7 + Vec3::Y * (2.2 + side.y.abs()), 6.0),
        End::Falls | End::Burnt => (blow + own + Vec3::Y * (1.0 + side.y.abs() * 0.6), 2.0),
        End::Punched => (blow * 0.5 + Vec3::Y * (1.3 + side.y.abs() * 0.5), 2.0),
        End::Spun => (ahead * 0.3 + Vec3::Y * 0.4, 0.4),
        End::Pierced => (ahead * 2.6 + Vec3::Y * 2.2, 3.0),
        End::Tossed => (blow * 0.25 + flat * 0.3 + Vec3::Y * (3.5 + 0.5 * side.y.abs()), 3.0),
        End::Quaked => (flat * 0.2 + Vec3::Y * 0.9, 0.3),
        End::Blown => (blow * 0.5 + flat * 0.4 + Vec3::Y * (2.6 + 0.5 * side.y.abs()), 4.0),
        End::Carried => (ahead * 1.2 + Vec3::Y * 1.6, 5.0),
        End::Flipped => (flat * 0.35 + Vec3::Y * 3.2, 0.0),
        End::Downed => (ahead * 0.5 + Vec3::Y * 1.5, 2.0),
        End::Stung => (flat * 0.2 + Vec3::Y * 2.6, 0.3),
        End::Runs => (own.normalize_or_zero() * 0.8 + Vec3::Y * 1.0, 1.0),
        End::Cut => (Vec3::Y * 0.12, 0.0),
        End::Shocked => (blow * 0.15 + flat * 0.2, 0.6),
        End::Cracks => (blow * 0.4 + Vec3::Y * 0.7, 0.3),
        // (this one stays on its knees)
        End::Huge if enemy == Enemy::Titan => (Vec3::Y * 0.6, 0.0),
        End::Huge => (Vec3::Y * 2.0, 0.4),
        End::Lifted => (flat * 0.4, 1.0),
        End::Melts | End::Shatters | End::Slumps | End::Swells | End::Crushed | End::Shadow | End::Peels => (Vec3::ZERO, 0.0),
    };
    let loose = if matches!(end, End::Cut | End::Stung | End::Spun | End::Quaked) { 0.0 } else { 0.2 };
    let push = within(push * light + flat * loose, if spec.flies { HIGH } else { 0.0 }, 0.6);
    // it goes over backwards, and most of them roll onto their back or their side as well
    let over = Vec3::Y.cross(push)
        * match end {
            End::Flipped | End::Quaked | End::Spun | End::Stung => 0.3,
            _ => 1.7,
        };
    let roll = side.x.signum()
        * match end {
            End::Huge | End::Spun | End::Quaked | End::Cut | End::Cracks => 0.0,
            // half a turn until it comes down again
            End::Flipped | End::Stung => PI / (2.0 * push.y / GRAVITY) / light,
            _ => 2.0 + 4.5 * fx.chance(),
        };
    let spin = (over + from.rotation * Vec3::Z * roll * light + fx.any() * wild).clamp_length_max(14.0);
    // (the cut goes the way the beam does)
    let way = if end == End::Cut { Part::along(from.rotation.inverse() * ahead) } else { 0 };
    Some(Corpse {
        kind: enemy,
        id: death.id,
        end,
        by: death.by,
        tone,
        age: 0.0,
        size,
        from,
        blow,
        own: Vec3::new(death.way.x, 0.0, death.way.y) * spec.speed,
        push,
        spin,
        luck: fx.chance(),
        player,
        body: None,
        bones: vec![],
        heart: Vec3::Y * if spec.flies { HIGH } else { 0.15 },
        reach: Vec3::splat(0.2),
        holes: vec![],
        tears: false,
        way,
        part: None,
        limbs: vec![],
        off: vec![],
        lean: Vec3::ZERO,
        lasts: end == End::Huge,
        copied: false,
        thin: false,
        rim: None,
        worn: None,
        begun: false,
        whole: false,
        rests: false,
        late: false,
    })
}

/// The way and the strength in which it was hit, found in what happened at the same moment.
fn blow(b: &Battle, death: &Death) -> Vec3 {
    let at = death.at;
    let flat = |way: Pos, strong: f32| Vec3::new(way.x, 0.0, way.y) * strong;
    let tower = |id: u32| b.sim.tower(id);
    // where the tower stands that did it, if it still does
    let own = death.by.and_then(|w| tower(w.id));
    let from_it = own.map_or(Pos::default(), |t| (at - t.at).unit());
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
                    // (what hit it in its middle pushes it the way it came)
                    let way = if far < 0.12 { from_it } else { (at - from).unit() };
                    found(far / radius.max(0.2), flat(way, strong * (1.0 - 0.4 * (far / radius.max(0.2)).min(1.0))));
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
            if let Some(t) = own.filter(|t| t.kind == Tower::Flamer && t.at.distance(at) < t.stats.range + 0.5) {
                found(t.at.distance(at), flat((at - t.at).unit(), 1.3));
            }
        }
        Harm::Toxin => {}
    }
    if best.1 == Vec3::ZERO && !matches!(death.harm, Harm::Fire | Harm::Toxin) { flat(from_it, 1.2) } else { best.1 }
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

/// The same as a stain on the ground: amber or violet, and nothing that could be taken for blood.
fn sap(enemy: Enemy) -> LinearRgba {
    match enemy {
        Enemy::Mender => rgb(0.03, 0.12, 0.05),
        e if e.hollow() || e == Enemy::Wraith => rgb(0.075, 0.035, 0.150),
        _ => rgb(0.145, 0.088, 0.016),
    }
}

fn start_of_end(fx: &mut Effects, enemy: Enemy, end: End, tone: LinearRgba, at: Vec3) {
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
    // what runs out of them glows, and goes out
    let blood = (sap(enemy) * 2.6).with_alpha(0.75);
    match end {
        End::Falls | End::Punched | End::Spun | End::Stung | End::Downed => {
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
        End::Shatters | End::Cracks => {
            fx.bit(Bit { at, life: 0.3, size: (size * 0.9, size * 1.3), colour: FROST * 0.8, ..default() });
            fx.flash(ground, size * 2.0, FROST * 0.5, 0.35);
        }
        End::Huge => {
            // it is hit, in the colour of what brought it down; the rest is in `deaths::held`
            fx.sparks(at, 24, 4.0, tone);
            fx.wave(ground, 0.2, 2.2, tone * 2.2, 0.4);
            fx.shake = fx.shake.max(0.4);
            fx.after(BOSS_DIES, move |fx| {
                fx.wave(ground.with_y(0.02), 0.3, 4.5, tone * 2.4, 0.9);
                if enemy == Enemy::Titan { fx.erupts(at, colour) } else { fx.end(at, colour) }
            });
        }
        // (these begin in `deaths::starts`)
        _ => {}
    }
}

/// What its splinters look like.
fn shell_of(enemy: Enemy) -> LinearRgba {
    if enemy.hollow() { LinearRgba::new(0.48, 0.44, 0.50, 1.0) } else { LinearRgba::new(0.13, 0.075, 0.09, 1.0) }
}

/// What stays on the ground where it died.
fn stain(fx: &mut Effects, stains: &mut Stains, land: &Land, c: &Corpse, at: Vec3) {
    let size = c.size;
    let black = LinearRgba::new(0.006, 0.005, 0.007, 0.75);
    let wet = sap(c.kind).with_alpha(0.65);
    let ahead = c.blow.normalize_or(Vec3::X);
    let ice = LinearRgba::new(0.30, 0.55, 0.72, 0.9);
    let strew = |fx: &mut Effects, stains: &mut Stains, n: u32, far: f32, big: f32, colour: LinearRgba| {
        for _ in 0..n {
            let (off, part) = (fx.any().with_y(0.0) * far, fx.between(0.5, 1.0));
            stains.drop(fx, land, Look::Shard, at + off, big * part, colour);
        }
    };
    match c.end {
        End::Falls | End::Thrown | End::Punched | End::Spun | End::Stung => {
            stains.drop(fx, land, Look::Splash, at, size * 0.8, wet);
        }
        // drawn out along the line of the shot
        End::Pierced => {
            stains.streak(fx, land, at + ahead * (0.35 + size * 0.4), ahead * (0.5 + size), size * 0.7, wet.with_alpha(0.75));
            stains.drop(fx, land, Look::Splash, at, size * 0.55, wet);
        }
        End::Cut => {
            stains.streak(fx, land, at, c.beam() * (c.reach.x * c.from.scale.x * 1.6 + 0.12), 0.10, black.with_alpha(0.85));
        }
        End::Tossed | End::Quaked | End::Flipped | End::Crushed => {
            // turned-up earth round a dark middle
            stains.drop(fx, land, Look::Soot, at, size * 1.1, black.with_alpha(0.55));
            strew(fx, stains, 2 + (size * 4.0) as u32, size * 1.3, 0.04 + size * 0.08, LinearRgba::new(0.075, 0.055, 0.042, 0.95));
        }
        End::Blown | End::Carried => {
            stains.drop(fx, land, Look::Soot, at, size * 1.25, black.with_alpha(0.65));
        }
        // what it is burnt into is pale round the shadow
        End::Shadow => stains.drop(fx, land, Look::Splash, at, size * 1.7, LinearRgba::new(0.17, 0.13, 0.11, 0.50)),
        End::Melts | End::Swells => stains.drop(fx, land, Look::Splash, at, size * 1.5, LinearRgba::new(0.045, 0.19, 0.012, 0.8)),
        End::Slumps => stains.drop(fx, land, Look::Splash, at, size * 1.25, LinearRgba::new(0.035, 0.030, 0.030, 0.9)),
        End::Shocked => {
            stains.drop(fx, land, Look::Soot, at, size * 0.8, black.with_alpha(0.4));
            // where it ran into the ground it left its twigs
            let first = fx.chance() * TAU;
            for i in 0..4 {
                let a = first + (i as f32 + fx.chance() * 0.7) * TAU / 4.0;
                let way = Vec3::new(a.cos(), 0.0, a.sin()) * size * fx.between(0.45, 0.8);
                stains.streak(fx, land, at + way, way, 0.05, black.with_alpha(0.7));
            }
        }
        End::Burnt | End::Runs | End::Lifted => stains.drop(fx, land, Look::Soot, at, size * 0.9, black.with_alpha(0.4)),
        // it comes down somewhere else, and leaves its mark there
        End::Downed => strew(fx, stains, 3, size * 0.8, 0.05, LinearRgba::new(0.40, 0.26, 0.06, 0.9)),
        End::Huge => stains.drop(fx, land, Look::Soot, at, 1.6, black.with_alpha(0.5)),
        End::Peels => stains.drop(fx, land, Look::Splash, at, size * 1.1, LinearRgba::new(0.075, 0.085, 0.150, 0.75)),
        End::Shatters => strew(fx, stains, 2 + (size * 12.0) as u32, 0.25 + size * 0.7, 0.05 + size * 0.14, ice),
        End::Cracks => strew(fx, stains, 3 + (size * 6.0) as u32, 0.2 + size * 0.5, 0.05 + size * 0.12, ice),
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
    rims: Query<'w, 's, (), With<Rim>>,
    forms: Local<'s, HashMap<Enemy, Form>>,
}

impl Bones<'_, '_> {
    /// The parts of a model that hang on bones, without its rim.
    fn skins(&self, model: Entity) -> Vec<Entity> {
        self.children.iter_descendants(model).filter(|e| self.skins.contains(*e) && !self.rims.contains(*e)).collect()
    }

    /// The limbs that can come off, with all that hangs on each: the wings first, and at most so many.
    fn limbs(&self, model: Entity, most: usize) -> Vec<(u16, Entity, Vec<bool>)> {
        let Some(skin) = self.skins(model).first().and_then(|s| self.skins.get(*s).ok()) else { return vec![] };
        let joints = &skin.0.joints;
        let word = |e: Entity| self.nodes.get(e).ok().and_then(|n| n.2).and_then(|n| n.as_str().split('_').next());
        let first = |w: &str| ["wing", "crown", "tail", "mask", "thigh", "jaw"].iter().position(|n| *n == w);
        let mut all: Vec<_> = joints.iter().enumerate().filter_map(|(i, j)| Some((first(word(*j)?)?, i, *j))).collect();
        // (only where each begins)
        all.retain(|l| self.nodes.get(l.2).is_ok_and(|n| word(n.1.parent()) != word(l.2)));
        all.sort_by_key(|l| (l.0, l.1));
        all.truncate(most);
        let on = |bone: Entity| joints.iter().map(|j| *j == bone || self.children.iter_descendants(bone).any(|e| e == *j)).collect();
        all.into_iter().map(|(_, i, bone)| (i as u16, bone, on(bone))).collect()
    }

    /// A copy of a model hangs on bones of its own from here on: those with the same names.
    fn sort_out(&self, commands: &mut Commands, model: Entity) {
        let name = |e: Entity| self.nodes.get(e).ok().and_then(|n| n.2);
        let own: HashMap<&str, Entity> = self.children.iter_descendants(model).filter_map(|e| Some((name(e)?.as_str(), e))).collect();
        for part in self.children.iter_descendants(model) {
            let Ok((skin, _)) = self.skins.get(part) else { continue };
            let joints = skin.joints.iter().map(|j| name(*j).and_then(|n| own.get(n.as_str())).copied().unwrap_or(*j)).collect();
            commands.entity(part).try_insert(SkinnedMesh { inverse_bindposes: skin.inverse_bindposes.clone(), joints });
        }
    }

    /// What takes the skin of a model to where its bones were in the last picture.
    pub fn pose(&self, model: Entity) -> Option<Vec<Affine3A>> {
        let (skin, _) = self.skins.get(*self.skins(model).first()?).ok()?;
        let binds = self.binds.get(&skin.inverse_bindposes)?;
        let bone = |(joint, bind): (&Entity, &Mat4)| Some(self.places.get(*joint).ok()?.affine() * Affine3A::from_mat4(*bind));
        skin.joints.iter().zip(binds.iter()).map(bone).collect()
    }

    /// Where a model was in the last picture.
    pub fn place(&self, model: Entity) -> Option<Affine3A> {
        self.places.get(model).ok().map(GlobalTransform::affine)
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
    /// Of a part with only the bones it has.
    fn body(
        &mut self,
        model: Entity,
        kind: Enemy,
        place: &Transform,
        stiff: bool,
        part: Option<(Part, &Mould)>,
    ) -> Option<(Body, Vec<(Entity, Quat)>)> {
        let skins = self.skins(model);
        let skin = self.skins.get(*skins.first()?).ok()?.0;
        let (joints, binds) = (skin.joints.clone(), skin.inverse_bindposes.clone());
        let piece = match part {
            Some((p, m)) => Some((m, m.piece(p)?)),
            None => None,
        };
        // which bone each hangs on, and those before it first
        let on: Vec<Option<usize>> =
            joints.iter().map(|j| self.nodes.get(*j).ok().and_then(|(_, on, _)| joints.iter().position(|o| *o == on.parent()))).collect();
        let named: Vec<Option<f32>> = joints.iter().map(|j| bends(self.nodes.get(*j).ok()?.2?.as_str())).collect();
        // (what came off doesn't hang there any more)
        let there = |i: usize| self.nodes.get(joints[i]).is_ok_and(|n| n.0.scale.x > 0.1);
        let has = |i: usize| piece.is_none_or(|p| p.1.bones.get(i) == Some(&true));
        // (and those that others hang on which it has)
        let needs: Vec<bool> = (0..joints.len())
            .map(|i| (0..joints.len()).any(|k| has(k) && std::iter::successors(Some(k), |k| on[*k]).any(|k| k == i)))
            .collect();
        let rooted = |i: usize| std::iter::successors(Some(i), |i| on[*i]).all(there);
        let stiff = stiff || matches!(part, Some((Part::Limb(_), _)));
        let limp = |i: usize| named[i].filter(|_| on[i].is_some() && !stiff && needs[i] && rooted(i));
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
        // (which bone the box round it is seen from)
        let base = if let Some((Part::Limb(joint), _)) = part { joint as usize } else { first };
        let trunk = |i: usize| std::iter::successors(Some(i), |i| on[*i]).all(|i| named[i].is_none() || on[i].is_none());
        let [low, high] = match piece {
            Some((m, p)) => {
                let bind = *self.binds.get(&binds)?.get(base)?;
                let span = m.span(Some(p), bind, |i| stiff || trunk(i));
                if span[0].x > span[1].x { m.span(Some(p), bind, |_| true) } else { span }
            }
            None if stiff => form.whole,
            None => form.body,
        };
        // (it sinks in a little: things that lie are soft)
        let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0 * 0.82);
        let corners = std::array::from_fn(|n| {
            let side = |k: usize| if n >> k & 1 == 0 { -1.0 } else { 1.0 };
            seen[base].transform_point3(middle + half * Vec3::new(side(0), side(1), side(2))) * size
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
    (moulds, mut wanted): (Res<Moulds>, ResMut<Wanted>),
    light: (Query<(&DirectionalLight, &GlobalTransform)>, Res<GlobalAmbientLight>, Single<&GlobalTransform, With<Camera3d>>),
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let _part = crate::debug::part("corpses");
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
    fx.falling = falling;
    let mut halves = corpses.iter().filter(|c| c.1.part.is_some()).count();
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
                let peels = (c.end == End::Peels).then(|| (c.tone * 2.6, c.blow.normalize_or(Vec3::X)));
                let (kind, part, size, late, lasts) = (c.kind, c.part, c.size, c.late, c.lasts);
                shells.leave(&Rest { kind, part, size, at, radius, worn, bones: &pose, late, lasts, peels }, lamps, &land);
            }
            commands.entity(e).try_despawn();
            continue;
        }
        if std::mem::take(&mut c.copied) {
            bones.sort_out(&mut commands, e);
            continue;
        }
        for bone in c.off.drain(..) {
            // (all of it is drawn into its joint, and no animation brings it back)
            if let Ok((mut t, ..)) = bones.nodes.get_mut(bone) {
                t.scale = Vec3::splat(0.01);
            }
            commands.entity(bone).try_remove::<(AnimationTargetId, AnimatedBy)>();
        }
        let before = c.age;
        c.age += step;
        c.holes.iter_mut().for_each(|h| h.age += step);
        if !c.begun {
            c.begun = true;
            if let Some(m) = moulds.get(c.kind) {
                (c.heart, c.reach) = (m.heart, m.reach);
            }
            stop(c, &mut players, model_of(&models, c.kind).and_then(|m| m.moves.as_ref()));
            stain(&mut fx, &mut stains, &land, c, place.translation);
            if c.end == End::Cut {
                wanted.0.push((c.kind, Part::Side(c.way, false), vec![]));
            }
            if c.end == End::Huge {
                let mut all = bones.limbs(e, deaths::LOSES.len());
                if c.kind == Enemy::Titan && all.len() == 6 {
                    // its tail, its jaw, and one leg behind and one in front: it goes down on the other two
                    all = [0, 5, 1, 4].into_iter().map(|i| all[i].clone()).collect();
                }
                for (n, (joint, bone, all)) in all.into_iter().enumerate() {
                    c.limbs.push(Loss { when: deaths::LOSES[n], joint, bone });
                    wanted.0.push((c.kind, Part::Limb(joint), all));
                }
            }
            if c.end == End::Stung && c.size > SMALL && halves + deaths::STINGS.len() <= HALVES {
                // each shot takes something: a leg here and one there
                let all = bones.limbs(e, 6);
                let n = (all.len() / 2).min(deaths::STINGS.len());
                halves += n;
                for (k, when) in deaths::STINGS.into_iter().enumerate().take(n) {
                    let (joint, bone, hangs) = all[(k * all.len() / n + k) % all.len()].clone();
                    c.limbs.push(Loss { when, joint, bone });
                    wanted.0.push((c.kind, Part::Limb(joint), hangs));
                }
            }
        }
        while let Some(n) = c.limbs.iter().position(|l| l.when <= c.age) {
            let l = c.limbs.remove(n);
            let (middle, at) = (c.middle(&place), bones.places.get(l.bone).map_or(place.translation, GlobalTransform::translation));
            deaths::comes_off(&mut fx, c, at, middle);
            if moulds.piece(c.kind, Part::Limb(l.joint)).is_some() {
                let limb = c.limb(&mut fx, l.joint, at, middle);
                commands.entity(e).clone_and_spawn_with_opt_out(bare_copy).insert(limb);
            }
            // (gone from the body only in the next frame, or it would be gone from the copy as well)
            c.off.push(l.bone);
        }
        if !c.thin && !c.intact() {
            // from here on it is only as fine as its shell will be
            thin(&mut commands, &bones, &moulds, e, c);
        }
        let held = c.end.held();
        if c.age < held {
            deaths::held(&mut fx, c, &mut place, &land, step, time.elapsed_secs() + e.index_u32() as f32);
        } else if before < held || before == 0.0 {
            let cut = [Part::Side(c.way, false), Part::Side(0, false)].into_iter().find(|p| moulds.piece(c.kind, *p).is_some());
            let room = c.size > SMALL && halves < HALVES || c.end == End::Huge;
            let kneels = c.end == End::Huge && c.kind == Enemy::Titan;
            let apart = cut.filter(|_| c.end.splits() && c.part.is_none() && room && !kneels);
            c.whole |= apart.is_none();
            if c.part.is_none() && !deaths::let_go(&mut fx, c, &mut place) {
                commands.entity(e).try_despawn();
                continue;
            }
            if let Some(Part::Side(way, _)) = apart {
                halves += 2;
                c.way = way;
                let other = c.torn();
                commands.entity(e).clone_and_spawn_with_opt_out(bare_copy).insert(other);
                thin(&mut commands, &bones, &moulds, e, c);
            }
        }
        if std::mem::take(&mut c.tears) {
            tear(&mut bones, e);
        }
        burn(&mut fx, c, &place, step);
        if let Some((time, low)) = c.end.flat() {
            if c.age >= held {
                melt(&mut fx, c, &mut place, &land, step, time, low);
            }
            c.rests = c.age > held + time;
        } else if c.end.stands() {
            c.rests = c.age >= held;
        } else {
            let limp = c.body.is_some();
            let part = c.part.and_then(|p| Some((p, moulds.get(c.kind)?)));
            fall(&mut fx, c, &mut place, e, &mut bones, &near, &land, step, part);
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

/// What a part that comes off takes along: the model and its bones, but nothing that moves them.
fn bare_copy(b: &mut EntityClonerBuilder<OptOut>) {
    b.linked_cloning(true).deny::<(Corpse, WorldAssetRoot, AnimationPlayer, AnimatedBy, AnimationTargetId)>();
}

/// Takes the light shell of its kind instead of the skin it had, on the same bones.
fn thin(commands: &mut Commands, bones: &Bones, moulds: &Moulds, e: Entity, c: &mut Corpse) {
    let Some(mould) = moulds.get(c.kind) else { return };
    let (limp, bare, rim) = match c.part {
        Some(p) => {
            // (it may still be in the making)
            let Some(p) = mould.piece(p) else { return };
            (&p.limp, &p.bare, &p.rim)
        }
        None => (&mould.limp, &mould.bare, &mould.rim),
    };
    let mesh = if c.end.bare() { bare } else { limp };
    c.thin = true;
    for old in bones.children.iter_descendants(e).filter(|r| bones.rims.contains(*r)).chain(c.rim.take()) {
        commands.entity(old).try_despawn();
    }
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
        if let (Ok((skin, _)), Ok((_, on, _))) = (bones.skins.get(part), bones.nodes.get(part)) {
            let skin = SkinnedMesh { inverse_bindposes: skin.inverse_bindposes.clone(), joints: skin.joints.clone() };
            let looks = (Mesh3d(rim.clone()), MeshMaterial3d(moulds.rims[0].clone()), skin);
            let rim = commands.spawn((
                looks,
                Rim,
                NoFrustumCulling,
                NotShadowCaster,
                Visibility::Hidden,
                Transform::default(),
                ChildOf(on.parent()),
            ));
            c.rim = Some(rim.id());
        }
    }
    c.worn = None;
}

/// A wing comes off: all of it is drawn into its joint.
fn tear(bones: &mut Bones, model: Entity) {
    let parts: Vec<Entity> = bones.children.iter_descendants(model).collect();
    for part in parts {
        if let Ok((mut t, _, Some(name))) = bones.nodes.get_mut(part)
            && matches!(name.as_str(), "wing_0" | "wing_0_0" | "arm_0" | "tendril_1_0" | "tendril_2_0")
        {
            t.scale = Vec3::splat(0.01);
        }
    }
}

/// A part of a model that is now a shell.
#[derive(Component, Clone)]
struct Thin;

/// A rim of faint light round a dead one, or it would be lost on dark ground.
#[derive(Component, Clone)]
pub struct Rim;

/// Its animation ends here, except for those that still play their part.
fn stop(c: &Corpse, players: &mut Query<&mut AnimationPlayer>, moves: Option<&Moves>) {
    let Some(mut player) = c.player.and_then(|p| players.get_mut(p).ok()) else { return };
    player.stop_all();
    if let Some(moves) = moves {
        match c.end {
            End::Huge => _ = player.play(moves.death).set_speed(0.6),
            End::Melts => _ = player.play(moves.death).set_speed(1.2),
            End::Slumps | End::Swells | End::Peels => _ = player.play(moves.death).set_speed(0.7),
            end => {
                if let Some(faster) = end.walks() {
                    player.play(moves.walk).repeat().set_speed(faster);
                }
            }
        }
    }
}

/// Fire and smoke on a body that is burnt, and the trail of one that flies.
fn burn(fx: &mut Effects, c: &Corpse, place: &Transform, step: f32) {
    let middle = c.body.as_ref().map_or_else(|| c.middle(place), |b| b.at);
    deaths::goes_on(fx, c, middle, step);
    let mut often = |n: f32| fx.chance() < n * step;
    let (flames, ash, smoke, trail) = match c.end {
        End::Burnt | End::Runs => (often(24.0 * (1.0 - c.age / 1.0)), often(16.0 * (1.0 - c.age / 1.0)), often(2.5), false),
        End::Shocked if c.age > c.end.held() => (false, false, often(3.0 + 3.0 * c.size), false),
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

/// It runs flat in so long and is so low then, those that fly after they have come down.
fn melt(fx: &mut Effects, c: &Corpse, place: &mut Transform, land: &Land, step: f32, time: f32, low: f32) {
    let after = c.age - c.end.held();
    let flat = (after / time).min(1.0);
    let tall = 1.0 - (1.0 - low) * flat * flat;
    let wide = 1.0 + if c.end == End::Shadow { 0.12 } else { 0.35 } * flat;
    place.scale = c.from.scale * Vec3::new(wide, tall, wide);
    let down = (after * (2.2 / time).max(2.4)).min(1.0);
    let ground = c.from.translation.y.lerp(land.height(place.translation.xz()), down);
    // (the models of flyers have their height built in)
    let high = if c.kind.spec().flies { HIGH * ((1.0 - down * down) - tall) + 0.03 } else { 0.0 };
    // (a shadow lies over the soot and the ash round it, and those lie level with the hexes even where a path is lower)
    let ground = if c.end == End::Shadow { ground.max(0.0) + 0.10 } else { ground };
    place.translation.y = ground + high * c.from.scale.x;
    let colour = match c.end {
        End::Melts | End::Swells => POISON * 0.8,
        End::Slumps => FIRE * 1.6,
        _ => return,
    };
    if fx.chance() < 24.0 * step {
        let way = fx.any().with_y(0.0);
        let at = place.translation.with_y(ground + 0.08) + way * c.size * 0.7;
        fx.bit(Bit { at, speed: Vec3::Y * 0.5, life: 0.45, size: (0.03, 0.10), colour, ..default() });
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
    part: Option<(Part, &Mould)>,
) {
    let held = c.age < c.end.held();
    if held && !c.end.twitches() {
        return;
    }
    if c.body.is_none() {
        // (its model may still be on its way)
        let Some((mut body, limp)) = bones.body(e, c.kind, place, c.end == End::Cracks, part) else { return };
        if !held {
            body.push(c.push, c.spin);
        }
        (c.body, c.bones) = (Some(body), limp);
    } else if !held
        && c.age - step < c.end.held()
        && let Some(body) = &mut c.body
    {
        body.put(place.translation, place.rotation);
        body.push(c.push, c.spin);
    }
    let Some(body) = &mut c.body else { return };
    if !held {
        for (_, at, radius) in near.iter().filter(|o| o.0 != Some(e)) {
            body.yield_to(*at, *radius, step);
        }
    }
    if matches!(c.end, End::Flipped | End::Stung) {
        body.turn_over(step);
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
        let colour = s.colour.with_alpha(s.colour.alpha * there * left.max(0.0));
        if let Some(along) = s.along {
            let (a, b) = (s.at - along * there, s.at + along * there);
            canvas.strip(false, s.at, a, s.size, colour, colour.with_alpha(0.0));
            canvas.strip(false, s.at, b, s.size, colour, colour.with_alpha(0.0));
        } else {
            canvas.decal(false, s.look, s.at, s.size * (0.6 + 0.4 * there), s.turn, colour);
        }
        left > 0.0
    });
}

/// The dead look different: gone out, burnt black, green, or ice.
fn dress(
    mut corpses: Query<(Entity, &mut Corpse)>,
    children: Query<&Children>,
    mut worn: Query<(&mut MeshMaterial3d<StandardMaterial>, Has<Thin>), Without<Rim>>,
    mut rims: Query<(&mut MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Rim>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut wardrobe: ResMut<Wardrobe>,
    moulds: Res<Moulds>,
) {
    for (e, mut c) in &mut corpses {
        let t = c.age;
        let (held, pale) = (c.end.held(), c.kind.hollow());
        let how = match c.end {
            End::Burnt | End::Runs if t > 0.9 => Worn::Black,
            End::Burnt | End::Runs => Worn::Glowing,
            End::Melts | End::Swells => Worn::Green,
            End::Shocked if t < held => Worn::Lit,
            End::Lifted if t < held => Worn::Bright,
            End::Shocked | End::Lifted => Worn::Black,
            End::Cracks if t > held + 0.9 => Worn::Rime,
            End::Shatters | End::Cracks => Worn::Ice,
            End::Peels => Worn::Blue,
            End::Slumps if t < held + 0.35 => Worn::White,
            End::Slumps if t < held + 0.95 => Worn::Red,
            End::Slumps => Worn::Slag,
            End::Shadow if t < held => Worn::White,
            End::Shadow => Worn::Shade,
            End::Huge if t < deaths::SILENT => continue,
            End::Huge if t < BOSS_DIES => Worn::Hot,
            // dark before the fire that threw it
            End::Tossed | End::Blown | End::Thrown | End::Flipped | End::Quaked | End::Crushed if t < 0.40 => Worn::Against,
            End::Carried if t < held + 0.30 => Worn::Against,
            End::Quaked if t < 0.60 => Worn::Against,
            _ if c.end != End::Huge && t < 0.12 => Worn::Out,
            _ if pale => Worn::Pale,
            _ => Worn::Dead,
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
            if let Ok((mut m, mut seen)) = rims.get_mut(part) {
                let rim = how.rim();
                // (what falls from the sky has a light of its own)
                m.0 = moulds.rims[if rim == Some(true) {
                    1
                } else if c.end == End::Downed {
                    2
                } else {
                    0
                }]
                .clone();
                *seen = if rim.is_some() { Visibility::Inherited } else { Visibility::Hidden };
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
    /// Black before a fire.
    Against,
    /// Coal that glows from within.
    Glowing,
    Black,
    Green,
    Lit,
    /// All light, as in the lance from the sky.
    Bright,
    /// White-hot, red-hot, and what that is when it has cooled.
    White,
    /// White-hot in a blue flame.
    Blue,
    Red,
    Slag,
    /// Burnt into the ground.
    Shade,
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
    /// Whether a rim is seen round it, and whether that is a warm one.
    fn rim(self) -> Option<bool> {
        match self {
            Self::Against => Some(true),
            Self::Out | Self::Dead | Self::Pale | Self::Black | Self::Green | Self::Slag | Self::Rime => Some(false),
            _ => None,
        }
    }

    pub fn skin(self) -> Skin {
        let plain = Skin { of: None, tint: Vec3::ONE, glow: Vec3::ZERO, shine: 0.0 };
        let of = |r, g, b| Some(Vec3::new(r, g, b));
        match self {
            Self::Out | Self::Hot => Skin { tint: Vec3::splat(0.65), ..plain },
            // (with less of red, or their eyes would seem to glow)
            // (and grey with dust, which is what makes them seen)
            Self::Dead => Skin { tint: Vec3::new(1.25, 1.95, 2.30), glow: Vec3::new(0.062, 0.068, 0.083), ..plain },
            Self::Pale => Skin { tint: Vec3::new(0.29, 0.37, 0.43), glow: Vec3::new(0.020, 0.023, 0.030), ..plain },
            Self::Against => Skin { of: of(0.012, 0.008, 0.010), ..plain },
            Self::Glowing => Skin { of: of(0.025, 0.015, 0.012), glow: Vec3::new(0.34, 0.055, 0.006), ..plain },
            // (grey with ash, or nobody would see it on dark ground)
            Self::Black => Skin { of: of(0.150, 0.150, 0.167), ..plain },
            Self::Green => Skin { tint: Vec3::new(0.60, 1.25, 0.30), glow: Vec3::new(0.025, 0.105, 0.008), shine: 0.10, ..plain },
            Self::Lit => Skin { glow: Vec3::new(0.42, 0.20, 1.0) * 0.9, ..plain },
            Self::Bright => Skin { of: of(0.7, 0.95, 1.0), glow: Vec3::new(0.35, 1.15, 1.6), ..plain },
            Self::White => Skin { of: of(1.0, 0.85, 0.65), glow: Vec3::new(2.6, 1.5, 0.62), ..plain },
            Self::Blue => Skin { of: of(0.55, 0.65, 1.0), glow: Vec3::new(0.75, 0.95, 2.9), ..plain },
            Self::Red => Skin { of: of(0.30, 0.06, 0.02), glow: Vec3::new(1.25, 0.24, 0.025), ..plain },
            Self::Slag => Skin { of: of(0.075, 0.066, 0.064), glow: Vec3::new(0.012, 0.004, 0.001), shine: 0.30, ..plain },
            Self::Shade => Skin { of: of(0.003, 0.003, 0.004), ..plain },
            Self::Ice => Skin { of: of(0.34, 0.64, 0.86), glow: Vec3::new(0.05, 0.16, 0.24), shine: 0.12, ..plain },
            Self::Rime => Skin { of: of(0.10, 0.24, 0.33), glow: Vec3::new(0.004, 0.014, 0.022), shine: 0.10, ..plain },
        }
    }
}

pub fn tinted(mut copy: StandardMaterial, how: Worn) -> StandardMaterial {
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
        _ => {
            copy.emissive = LinearRgba::from_vec3(skin.glow);
            copy.emissive_texture = None;
        }
    }
    match how {
        Worn::Dead | Worn::Pale | Worn::Against | Worn::Glowing | Worn::Black | Worn::Shade => {
            // nothing on it shines
            copy.metallic_roughness_texture = None;
            (copy.metallic, copy.perceptual_roughness, copy.reflectance) = (0.0, 0.95, 0.15);
        }
        Worn::Green | Worn::Rime | Worn::Slag => copy.perceptual_roughness = 0.25,
        Worn::Ice => copy.perceptual_roughness = 0.12,
        Worn::Out | Worn::Lit | Worn::Hot | Worn::Bright | Worn::White | Worn::Blue | Worn::Red => {}
    }
    if how == Worn::Against {
        copy.depth_bias = BEFORE;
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
        .add_systems(Update, (lie, dress, deaths::shine, draw_stains).chain().in_set(Dead));
}
