//! Creatures that shimmer, and the core that is left of one: it rises, opens in light, and flies to a small counter.
//! Who has one: `game3_sim::cores`. What the shell is made of: `pearl.rs`.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::prelude::*;
use game3_sim::cores::subject;
use game3_sim::hex::Hex;
use game3_sim::kinds::Enemy;
use game3_sim::sim::Event;

use crate::battle::{Advance, Battle};
use crate::board::{OnField, height, world};
use crate::canvas::{Canvas, Look};
use crate::deaths::BOSS_DIES;
use crate::effects::{Bit, Effects};
use crate::models::Models;
use crate::pearl::Pearl;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::ui::*;
use crate::view::HIGH;

/// What the heart of each jewel glows in, in the order of the subjects (and in tools/models/cores.py).
const HEARTS: [[f32; 3]; 10] = [
    [1.0, 0.52, 0.16],
    [0.45, 0.50, 1.0],
    [0.25, 1.0, 0.50],
    [1.0, 0.80, 0.25],
    [0.10, 0.80, 1.0],
    [1.0, 0.40, 0.18],
    [0.85, 1.0, 0.30],
    [1.0, 0.16, 0.07],
    [1.0, 0.30, 0.70],
    [0.65, 0.30, 1.0],
];

/// When what happens, in seconds from when it leaves the body.
const OPENS: f32 = 0.85;
const COMES: f32 = 1.05;
const LEAVES: f32 = 1.8;
const LANDS: f32 = 2.75;
const GOES: f32 = 4.2;
const GONE: f32 = 4.7;
/// So long a fight that is won waits for it.
pub const WAITS: f32 = 3.0;

/// The counter: how far down it is, its size, and where in it the jewel lands, from its right edge.
const DOWN: f32 = 138.0;
const TALL: f32 = 50.0;
const WIDE: f32 = 134.0;
const LANDING: f32 = 70.0;

/// Something short to be said at the top of the field, and for how long still.
#[derive(Resource, Default)]
pub struct Word(pub Option<(String, f32)>);

/// A core on its way.
#[derive(Component)]
pub struct Core {
    kind: Enemy,
    from: Vec3,
    age: f32,
    /// Which place among the counters it has.
    slot: usize,
    counter: Entity,
}

/// What moves in a counter: itself, the jewel and the number.
#[derive(Component)]
pub struct Counter(Entity);
#[derive(Component)]
struct Jewel(Entity);
#[derive(Component)]
struct Number(Entity, u32);

/// The colours of mother-of-pearl, one after the other.
fn tone(at: f32) -> LinearRgba {
    let (aqua, rose) = (Vec3::new(0.12, 0.80, 0.90), Vec3::new(1.0, 0.30, 0.55));
    let c = aqua.lerp(rose, 0.5 - 0.5 * (at * TAU).cos());
    LinearRgba::rgb(c.x, c.y, c.z)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// There fast, and slower towards the end.
fn arrives(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Once bigger and back.
fn bounce(t: f32) -> f32 {
    if (0.0..1.0).contains(&t) { (t * PI).sin() * (1.0 - t) } else { 0.0 }
}

/// Says who has come and who got away, and sends off the cores of the dead.
fn news(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    progress: Res<Progress>,
    models: Res<Models>,
    (files, parts): (Res<Assets<Gltf>>, Res<Assets<GltfMesh>>),
    mut pearls: ResMut<Assets<Pearl>>,
    mut word: ResMut<Word>,
    mut sounds: ResMut<Sounds>,
    flying: Query<&Core>,
    art: Res<Art>,
    time: Res<Time>,
) {
    if let Some((_, left)) = &mut word.0 {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            word.0 = None;
        }
    }
    let Some(b) = battle.filter(|b| b.demo.is_none()) else { return };
    let mut slots: Vec<usize> = flying.iter().map(|c| c.slot).collect();
    for event in &b.events {
        match event {
            Event::Shines(kind) => {
                sounds.play("shiny");
                let first = progress.cores.found.iter().sum::<u32>() == 0;
                word.0 = Some(if first {
                    ("This one shimmers: it has a core in it. Don't let it get away.".into(), 7.0)
                } else {
                    (format!("A shimmering {}", kind.spec().name), 3.5)
                });
            }
            Event::Leaked { core: true, .. } => word.0 = Some(("It got away, and its core with it. There will be others.".into(), 4.0)),
            Event::Core { enemy, at, .. } => {
                let Some(which) = subject(*enemy) else { continue };
                word.0 = None;
                let spec = enemy.spec();
                let slot = (0..).find(|s| !slots.contains(s)).unwrap_or(0);
                slots.push(slot);
                let low = height(b.sim.setup.map.cell(Hex::at(*at))).max(0.0) + 0.15;
                let from = world(*at, if spec.flies { HIGH } else { low });
                let jewel = models.file("cores").and_then(|f| files.get(f)?.named_meshes.get(spec.id));
                let jewel = jewel.and_then(|m| parts.get(m)?.primitives.first()).map(|p| p.mesh.clone());
                let [r, g, bl] = HEARTS[which];
                let heart = pearls.add(Pearl { heart: LinearRgba::new(r, g, bl, 1.0) });
                let core = commands.spawn((OnField, Transform::from_translation(from).with_scale(Vec3::ZERO), NoFrustumCulling)).id();
                let counter = counter(&mut commands, &art, core, *enemy, progress.free_cores(which), slot);
                // (a boss takes its time to die)
                let age = if spec.boss { -BOSS_DIES } else { -0.12 };
                commands.entity(core).insert((Core { kind: *enemy, from, age, slot, counter }, MeshMaterial3d(heart)));
                if let Some(mesh) = jewel {
                    commands.entity(core).insert(Mesh3d(mesh));
                }
            }
            _ => {}
        }
    }
}

/// The picture of the creature, its core, and how many of those there are to spend. It waits outside.
fn counter(commands: &mut Commands, art: &Art, core: Entity, kind: Enemy, count: u32, slot: usize) -> Entity {
    let node = Node {
        position_type: PositionType::Absolute,
        right: px(-WIDE),
        width: px(WIDE),
        height: px(TALL),
        padding: UiRect::horizontal(px(8)),
        ..row(6.0)
    };
    let mut panel = commands.spawn((
        OnField,
        Counter(core),
        Below::Top(DOWN + slot as f32 * (TALL + 6.0)),
        panel(node),
        GlobalZIndex(5),
        Pickable::IGNORE,
    ));
    panel.with_children(|p| {
        p.spawn(art.portrait(kind.spec().id, 42.0, Color::WHITE));
        p.spawn((Jewel(core), Coin::core(kind).picture(art, 32.0, false)));
        p.spawn((Node { width: px(28), justify_content: JustifyContent::Center, ..default() }, Pickable::IGNORE)).with_children(|n| {
            n.spawn((Number(core, count), art.strong(count.saturating_sub(1).to_string(), 22.0, CORE)));
        });
    });
    panel.id()
}

/// The core flies, and its counter comes and goes.
fn flies(
    mut commands: Commands,
    mut cores: Query<(Entity, &mut Core, &mut Transform)>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    (window, scale, notch): (Single<&Window>, Res<UiScale>, Res<Notch>),
    mut panels: Query<(&Counter, &mut Node, &mut BorderColor)>,
    mut jewels: Query<(&Jewel, &mut ImageNode, &mut UiTransform), Without<Number>>,
    mut numbers: Query<(&Number, &mut Text, &mut UiTransform)>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    mut sounds: ResMut<Sounds>,
    time: Res<Time>,
) {
    let (camera, eye) = *camera;
    for (e, mut core, mut place) in &mut cores {
        let before = core.age;
        core.age += time.delta_secs().min(0.1);
        let t = core.age;
        let passes = |when: f32| before < when && t >= when;
        let heart = HEARTS[subject(core.kind).unwrap_or(0)];
        let heart = LinearRgba::rgb(heart[0], heart[1], heart[2]);

        // where it hovers, and the place on the glass before the field where the counter is
        let hover = core.from + Vec3::Y * if core.kind.spec().flies { 0.5 } else { 1.0 };
        let far = eye.translation().distance(hover) * 0.6;
        let glass = |x: f32, y: f32| camera.viewport_to_world(eye, Vec2::new(x, y) * scale.0).ok().map(|ray| ray.get_point(far));
        let (x, y) = (window.width() / scale.0 - LANDING, notch.field + DOWN + core.slot as f32 * (TALL + 6.0) + TALL / 2.0);
        let goal = glass(x, y).unwrap_or(hover);
        let small = glass(x + 32.0, y).map_or(0.3, |p| p.distance(goal));

        let fly = smooth((t - LEAVES) / (LANDS - LEAVES));
        let fly = fly * (0.55 + 0.45 * fly);
        let up = eye.up() * 1.6 - eye.right() * 0.9;
        let way = |f: f32| {
            let middle = hover.lerp(goal, 0.35) + up;
            hover.lerp(middle, f).lerp(middle.lerp(goal, f), f)
        };
        let float = Vec3::Y * 0.04 * (t * 2.6).sin() * (1.0 - fly);
        let at = core.from.lerp(way(fly), arrives(t / (OPENS + 0.15))) + float;
        let size = 1.05 * arrives(t / 0.6) * (1.0 + 0.45 * bounce((t - OPENS) / 0.7));
        place.translation = at;
        place.scale = Vec3::splat(if (0.0..LANDS).contains(&t) { size + (small - size) * fly } else { 0.0 });
        // it turns as it rises, and then shows its face
        let turn = TAU * arrives(t / 1.5) + 0.45 * (t * 1.5).sin();
        place.rotation = eye.rotation() * Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.10 * (t * 1.1).sin());

        if (0.0..LANDS).contains(&t) {
            let seen = smooth(t / 0.4);
            let shines = bounce((t - OPENS) / 1.3) * 1.6;
            let hue = tone(t * 0.35);
            let back = canvas.behind(at, 0.35);
            let wide = place.scale.x;
            canvas.lying(|c| {
                c.spot(true, back, wide * (1.0 + 0.5 * shines), heart * (0.5 * seen));
                c.spot(true, back, wide * (0.8 + 0.7 * shines), hue * (0.35 * seen + 0.45 * shines));
            });
            // the light it leaves the body on
            let thread = (1.0 - smooth((t - 0.7) / 0.6)) * seen;
            canvas.taper(core.from, at, (0.02, 0.20), LinearRgba::BLACK, hue * (0.9 * thread));
            canvas.pool(true, core.from.with_y(core.from.y.min(0.3)), 0.95, hue * (0.5 * seen * (1.0 - fly)));
            if shines > 0.0 {
                // it opens
                canvas.stamp(true, Look::Star, back, 0.7 + 0.9 * shines, 0.3 + t * 0.25, tone(0.0) * (1.0 * shines));
                canvas.stamp(true, Look::Star, back, 0.6 + 0.7 * shines, 1.1 - t * 0.2, tone(0.5) * (1.1 * shines));
            }
            if fly > 0.0 {
                let trail = |i: usize| {
                    let back = 1.0 - i as f32 / 14.0;
                    let f = (fly - 0.28 * back * (fly * (1.0 - fly) * 4.0).min(1.0)).max(0.0);
                    (way(f), (size + (small - size) * f) * 0.55 * (1.0 - back), hue.mix(&heart, 0.4) * (1.3 * (1.0 - back)))
                };
                canvas.glow(14, trail);
            }
        }
        if passes(0.0) {
            sounds.play("core");
        }
        if passes(OPENS) {
            fx.wave(hover, 0.1, 1.3, tone(0.0) * 1.1, 0.8);
            for k in 0..12 {
                let a = k as f32 * TAU / 12.0 + fx.between(-0.2, 0.2);
                let speed = (eye.right() * a.cos() + eye.up() * a.sin()) * fx.between(0.5, 1.1);
                let colour = tone(k as f32 / 12.0) * 2.2;
                fx.bit(Bit { at: hover, speed, drag: 1.4, life: 1.1, size: (0.10, 0.0), colour, ..default() });
            }
        }
        if passes(LANDS) {
            sounds.play("core_in");
            fx.show(0.5, move |c, part| c.spot(true, goal, small * (2.5 + 2.0 * part), heart * (1.0 - part).powi(2)));
        }

        // its counter slides in, is glad, and slides out
        let inside = arrives((t - COMES) / 0.45) * (1.0 - smooth((t - GOES) / (GONE - GOES)));
        let glad = bounce((t - LANDS) / 0.55);
        if let Some((_, mut node, mut edge)) = panels.iter_mut().find(|p| p.0.0 == e) {
            node.right = px(-WIDE + (WIDE + 10.0) * inside);
            *edge = BorderColor::all(EDGE.mix(&CORE, (glad * 2.0).min(1.0)));
        }
        if let Some((_, mut image, mut form)) = jewels.iter_mut().find(|j| j.0.0 == e) {
            image.color = Color::WHITE.with_alpha(if t >= LANDS { 1.0 } else { 0.3 });
            form.scale = Vec2::splat(1.0 + 0.9 * glad);
        }
        if let Some((number, mut text, mut form)) = numbers.iter_mut().find(|n| n.0.0 == e) {
            if passes(LANDS) {
                text.0 = number.1.to_string();
            }
            form.scale = Vec2::splat(1.0 + 0.8 * glad);
        }
        if t > GONE {
            commands.entity(core.counter).try_despawn();
            commands.entity(e).try_despawn();
        }
    }
}

/// The light round those that shimmer: soft on the ground, and a slow glint here and there.
fn glimmers(
    battle: Option<Res<Battle>>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    time: Res<Time>,
    mut out: Local<HashSet<u32>>,
) {
    let Some(b) = battle else { return };
    let now = time.elapsed_secs();
    for c in b.sim.creatures.iter().filter(|c| c.shiny() && !c.under && c.inside <= 0.0 && c.health > 0.0) {
        let flies = c.spec().flies;
        let at = b.at(c.id, c.at);
        let ground = if flies { 0.14 } else { height(b.sim.setup.map.cell(c.here)).max(0.0) + 0.03 };
        // two lights that go slowly round each other, so that it is no colour that means something else
        let turn = now * 0.7 + c.id as f32;
        let off = Vec3::new(turn.cos(), 0.0, turn.sin()) * (c.size() * 0.35 + 0.16);
        canvas.pool(true, world(at, ground) + off, c.size() + 0.55, tone(0.0) * 0.70);
        canvas.pool(true, world(at, ground) - off, c.size() + 0.55, tone(0.5) * 0.75);
        let body = world(at, if flies { HIGH } else { 0.22 + c.over });
        for k in 0..3 {
            let turn = now * 0.38 + k as f32 / 3.0 + c.id as f32 * 0.37;
            let light = (turn.fract() * PI).sin().powi(4);
            let a = (turn.floor() * 2.4 + k as f32 * 2.1).rem_euclid(TAU);
            let spot = body + Vec3::new(a.cos() * 0.45, 0.25, a.sin() * 0.45) * c.size();
            canvas.stamp(true, Look::Star, spot, 0.06 + (0.12 + 0.22 * c.size()) * light, 0.4, LinearRgba::WHITE * (1.5 * light));
        }
        if out.insert(c.id) {
            fx.wave(world(at, ground + 0.05), 0.1, 1.5, tone(0.5) * 1.3, 1.0);
        }
    }
    out.retain(|id| b.sim.creatures.iter().any(|c| c.id == *id));
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Word>().add_systems(Update, (news, flies, glimmers).chain().after(Advance));
}
