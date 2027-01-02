//! One camera: over the whole field while playing, gliding round it behind the menus.
//!
//! The screen of a phone has more pixels than its graphics chip can light in time. Unless the settings
//! ask for a fine picture, the field is drawn smaller and enlarged; the interface over it stays sharp.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::{Hdr, ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::light::cluster::ClusterConfig;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::WindowRef;
use game3_sim::map::{COLS, Map, ROWS};
use game3_sim::sim::Sim;

use crate::battle::Battle;
use crate::board::{BIOMES, deep, middle_of_reactor, world};
use crate::debug::Trial;

use crate::effects::Effects;
use crate::save::Progress;
use crate::station::{self, Station};
use crate::turntable::{self, Turntable};
use crate::ui::{NIGHT, Notch};

const FOV: f32 = 26.0;
pub const PITCH: f32 = 65.0;
/// What the bars at the top and the bottom take of the screen, in units of the interface.
const TOP: f32 = 132.0;
const BOTTOM: f32 = 96.0;
/// The row of powers above it.
const POWERS: f32 = 74.0;
/// How far a cave reaches from its middle, and the reactor.
const CAVE: f32 = 1.12;
const REACTOR: f32 = 0.85;

/// So many pixels wide is the picture of the field at most, if it needn't be fine.
pub const COARSE: u32 = 880;

/// How bright the two lights of the field are.
const KEY: f32 = 7_000.0;
const FILL: f32 = 2_600.0;
/// And where they shine from.
const KEY_FROM: Vec3 = Vec3::new(-5.0, 10.0, 3.5);
const FILL_FROM: Vec3 = Vec3::new(6.0, 5.0, -7.0);

/// Shows the small picture on the whole screen, and the camera that sees this and the interface.
#[derive(Component)]
struct Enlarged;
/// Put this in to look at one place from close by, from the side the camera is always on: where, from
/// how far, and how many degrees down. Only scripts do.
#[derive(Resource)]
pub struct Near(pub Vec3, pub f32, pub f32);

#[derive(Component)]
struct Key;
#[derive(Component)]
struct Fill;

/// A light from there, turned so far to the right with the camera.
fn sun(from: Vec3, round: f32) -> Transform {
    Transform::from_translation(Quat::from_rotation_y(-round) * from).looking_at(Vec3::ZERO, Vec3::Y)
}

/// When the camera goes round a tower the light goes with it, as if it was the tower that turns.
fn suns(
    table: Res<Turntable>,
    mut key: Single<&mut Transform, With<Key>>,
    mut fill: Single<&mut Transform, (With<Fill>, Without<Key>)>,
    mut last: Local<f32>,
) {
    let round = table.round();
    if *last != round {
        *last = round;
        (**key, **fill) = (sun(KEY_FROM, round), sun(FILL_FROM, round));
    }
}

fn start(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        // (few lamps, and only in the rooms: to sort them into thousands of parts of the picture costs more than it saves)
        ClusterConfig::Single,
        Hdr,
        Tonemapping::AcesFitted,
        Msaa::Off,
        Projection::from(PerspectiveProjection { fov: FOV.to_radians(), near: 1.0, far: 200.0, ..default() }),
        Transform::from_xyz(0.0, 30.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Key,
        DirectionalLight { illuminance: KEY, shadow_maps_enabled: false, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 1.0, maximum_distance: 60.0, ..default() }.build(),
        sun(KEY_FROM, 0.0),
    ));
    commands.spawn((Fill, DirectionalLight { illuminance: FILL, shadow_maps_enabled: false, ..default() }, sun(FILL_FROM, 0.0)));
}

fn settings(
    mut commands: Commands,
    progress: Res<Progress>,
    camera: Single<(Entity, &mut Msaa), With<Camera3d>>,
    mut key: Single<&mut DirectionalLight, With<Key>>,
) {
    if !progress.is_changed() {
        return;
    }
    let s = &progress.settings;
    let (e, mut msaa) = camera.into_inner();
    if s.glow {
        commands.entity(e).insert(Bloom { intensity: 0.17, ..Bloom::NATURAL });
    } else {
        commands.entity(e).remove::<Bloom>();
    }
    let want = if s.smooth { Msaa::Sample4 } else { Msaa::Off };
    if *msaa != want {
        *msaa = want;
    }
    if key.shadow_maps_enabled != s.shadows {
        key.shadow_maps_enabled = s.shadows;
    }
}

/// Has the field drawn as large as it should be.
fn detail(
    mut commands: Commands,
    (progress, trial): (Res<Progress>, Res<Trial>),
    window: Single<&Window>,
    camera: Single<(Entity, &RenderTarget, &mut Projection), With<Camera3d>>,
    shown: Query<Entity, With<Enlarged>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<UVec2>,
) {
    let (have, (e, target, mut eye)) = (window.physical_size(), camera.into_inner());
    let wide = trial.width;
    let coarse = (!progress.settings.fine || wide < COARSE) && have.x > wide;
    let want = if coarse { UVec2::new(wide, (wide * have.y).div_ceil(have.x)) } else { UVec2::ZERO };
    if *last == want || have.min_element() == 0 {
        return;
    }
    *last = want;
    // or the engine wouldn't look at the new size
    eye.set_changed();
    shown.iter().for_each(|e| commands.entity(e).despawn());
    if let RenderTarget::Image(old) = target {
        images.remove(&old.handle);
    }
    if !coarse {
        commands.entity(e).insert(RenderTarget::Window(WindowRef::Primary)).remove::<Fxaa>();
        return;
    }
    let image = images.add(Image::new_target_texture(want.x, want.y, TextureFormat::Rgba8UnormSrgb, None));
    // (places on the screen are the same for both)
    let small = ImageRenderTarget { handle: image.clone(), scale_factor: want.x as f32 / window.width() };
    // steps along the edges would be enlarged as well
    commands.entity(e).insert((RenderTarget::Image(small), Fxaa::default()));
    commands.spawn((Enlarged, Camera2d, ClusterConfig::Single, Camera { order: 1, ..default() }, Msaa::Off));
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Enlarged, ImageNode::new(image), whole, GlobalZIndex(-2), Pickable::IGNORE));
}

fn mood(
    battle: Option<Res<Battle>>,
    (station, table): (Res<Station>, Res<Turntable>),
    mut last: Local<Option<(usize, bool, bool)>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut key: Single<&mut DirectionalLight, With<Key>>,
    mut fill: Single<&mut DirectionalLight, (With<Fill>, Without<Key>)>,
) {
    let Some(b) = battle else { return };
    let (inside, shown) = (station.show.is_some(), table.show.is_some());
    if *last == Some((b.sector(), inside, shown)) {
        return;
    }
    *last = Some((b.sector(), inside, shown));
    // the sun of the field doesn't shine into the rooms: they have lamps
    (key.illuminance, fill.illuminance) = if inside { (0.0, 0.0) } else { (KEY, FILL) };
    if inside {
        clear.0 = NIGHT;
        ambient.color = Color::srgb(0.80, 0.88, 1.0);
        ambient.brightness = 140.0;
        return;
    }
    if shown {
        // plain light, so that one sees what it is made of
        (clear.0, ambient.color, ambient.brightness) = (NIGHT, Color::srgb(0.80, 0.86, 1.0), 420.0);
        (key.color, fill.color) = (Color::srgb(1.0, 0.95, 0.88), Color::srgb(0.55, 0.70, 1.0));
        return;
    }
    let m = &BIOMES[b.sector()];
    let c = |v: Vec3| Color::linear_rgb(v.x, v.y, v.z);
    clear.0 = c(m.sky);
    ambient.color = c(m.fill.lerp(Vec3::ONE, 0.4));
    ambient.brightness = 300.0;
    key.color = c(m.lamp);
    fill.color = c(m.fill);
}

/// The nearest place from which the whole field is seen between the bars, with every cave and the reactor.
fn overview(size: Vec2, scale: f32, notch: f32, map: &Map, powers: bool) -> Transform {
    let look = Quat::from_rotation_x(-PITCH.to_radians());
    let (ahead, up) = (look * Vec3::NEG_Z, look * Vec3::Y);
    let tan = (FOV.to_radians() / 2.0).tan();
    let aspect = size.x / size.y;
    let (high, low) =
        (1.0 - 2.0 * (TOP + notch) * scale / size.y, -1.0 + 2.0 * (BOTTOM + if powers { POWERS } else { 0.0 }) * scale / size.y);
    let (x, z) = (COLS as f32 / 2.0 + 0.22, (ROWS as f32 - 1.0) * 0.433 + 0.5);
    // caves lie outside of the field, and the reactor reaches out of it
    let caves: Vec<Vec3> = map.entrances.iter().map(|e| world(deep(map, *e), 0.0)).collect();
    let left = caves.iter().fold(-x, |x, c| x.min(c.x - CAVE));
    let right = caves.iter().fold(x, |x, c| x.max(c.x + CAVE));
    let (middle, x) = ((left + right) / 2.0, (right - left) / 2.0);
    let head = caves.iter().fold(-z, |z, c| z.min(c.z - CAVE));
    let foot = caves.iter().fold(z.max(world(middle_of_reactor(map), 0.0).z + REACTOR), |z, c| z.max(c.z + CAVE));
    let corner = |eye: Vec3, x: f32, z: f32| {
        let v = Vec3::new(middle + x, 0.0, z) - eye;
        let depth = v.dot(ahead) * tan;
        Vec2::new(v.x / (depth * aspect), v.dot(up) / depth)
    };
    let (mut near, mut far) = (10.0f32, 120.0f32);
    let mut best = Vec3::ZERO;
    for _ in 0..24 {
        let d = (near + far) / 2.0;
        let mut eye = Vec3::X * middle - ahead * d;
        for _ in 0..12 {
            let (a, b) = (corner(eye, x, head).y, corner(eye, x, foot).y);
            eye.z -= ((high + low) / 2.0 - (a + b) / 2.0) * -d * tan;
        }
        let (a, b) = (corner(eye, x, head), corner(eye, x, foot));
        if a.y <= high && b.y >= low && b.x <= 1.0 && a.x <= 1.0 {
            far = d;
            best = eye;
        } else {
            near = d;
        }
    }
    Transform::from_translation(best).with_rotation(look)
}

/// The middle of those who have got furthest.
fn front(sim: &Sim) -> Option<Vec3> {
    let mut all: Vec<_> = sim.creatures.iter().map(|c| (c.left, c.at)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.truncate(5);
    let sum: Vec3 = all.iter().map(|(_, at)| world(*at, 0.4)).sum();
    (!all.is_empty()).then(|| sum / all.len() as f32)
}

fn place(
    battle: Option<Res<Battle>>,
    window: Single<&Window>,
    (scale, notch): (Res<UiScale>, Res<Notch>),
    camera: Single<(&mut Transform, &mut Projection, &mut Tonemapping), With<Camera3d>>,
    (station, sets, places): (Res<Station>, Query<&station::Set>, Query<&GlobalTransform, Without<Camera3d>>),
    table: Res<Turntable>,
    mut fx: ResMut<Effects>,
    progress: Res<Progress>,
    time: Res<Time>,
    near: Option<Res<Near>>,
    mut last: Local<(u32, Vec3)>,
    mut lens: Local<f32>,
) {
    let size = Vec2::new(window.width(), window.height());
    if size.x < 1.0 || size.y < 1.0 {
        return;
    }
    let (mut camera, mut eye, mut tones) = camera.into_inner();
    let inside = station::eye(&station, &sets, &places);
    // the rooms are painted as they are to be seen
    let want = if inside.is_some() { Tonemapping::Linear } else { Tonemapping::AcesFitted };
    if *tones != want {
        *tones = want;
    }
    let shown = table.eye(size, scale.0, notch.menu).filter(|_| inside.is_none());
    let (fov, close) = match () {
        () if inside.is_some() => (station::FOV, 0.05),
        () if shown.is_some() => (turntable::FOV, 0.1),
        () => (FOV, 1.0),
    };
    if *lens != fov {
        *lens = fov;
        *eye = Projection::from(PerspectiveProjection { fov: fov.to_radians(), near: close, far: 200.0, ..default() });
    }
    if let Some(at) = inside.or(shown) {
        *camera = at;
        return;
    }
    let Some(b) = battle else { return };
    let mut at = if b.demo.is_some() {
        // round where the fight is, and there without haste when it moves
        if let Some(there) = front(&b.sim) {
            let pull = if last.0 == b.number { 1.0 - (-0.35 * time.delta_secs()).exp() } else { 1.0 };
            last.1 = last.1.lerp(there, pull);
            last.0 = b.number;
        }
        let t = time.elapsed_secs() * 0.06;
        let eye = last.1 + Vec3::new(t.sin() * 16.5, 14.6, t.cos() * 16.5);
        Transform::from_translation(eye).looking_at(last.1, Vec3::Y)
    } else if let Some(near) = near {
        let look = Quat::from_rotation_x(-near.2.to_radians());
        Transform::from_translation(near.0 - look * Vec3::NEG_Z * near.1).with_rotation(look)
    } else {
        overview(size, scale.0, notch.field, &b.sim.setup.map, progress.equipped().powers.iter().any(|p| *p > 0))
    };
    if fx.shake > 0.0 && progress.settings.shake {
        let s = fx.shake * fx.shake * 0.22;
        at.translation += fx.any() * s;
    }
    *camera = at;
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, start).add_systems(Update, (settings, detail, mood, (suns, place).after(crate::battle::Advance)));
}
