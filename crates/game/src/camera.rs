//! One camera: over the whole field while playing, gliding round it behind the menus.

use bevy::camera::Hdr;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use game3_sim::map::{COLS, ROWS};

use crate::battle::Battle;
use crate::board::BIOMES;
use crate::effects::Effects;
use crate::save::Progress;

const FOV: f32 = 26.0;
const PITCH: f32 = 65.0;
/// What the bars at the top and the bottom take of the screen, in units of the interface.
const TOP: f32 = 132.0;
const BOTTOM: f32 = 128.0;

#[derive(Component)]
struct Key;
#[derive(Component)]
struct Fill;

fn start(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Tonemapping::TonyMcMapface,
        Msaa::Off,
        Projection::from(PerspectiveProjection { fov: FOV.to_radians(), near: 1.0, far: 200.0, ..default() }),
        Transform::from_xyz(0.0, 30.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Key,
        DirectionalLight { illuminance: 5_600.0, shadow_maps_enabled: false, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 1, minimum_distance: 1.0, maximum_distance: 60.0, ..default() }.build(),
        Transform::from_xyz(-5.0, 10.0, 3.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Fill,
        DirectionalLight { illuminance: 1_700.0, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(6.0, 5.0, -7.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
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

fn mood(
    battle: Option<Res<Battle>>,
    mut last: Local<Option<usize>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut key: Single<&mut DirectionalLight, With<Key>>,
    mut fill: Single<&mut DirectionalLight, (With<Fill>, Without<Key>)>,
) {
    let Some(b) = battle else { return };
    if *last == Some(b.sector()) {
        return;
    }
    *last = Some(b.sector());
    let m = &BIOMES[b.sector()];
    let c = |v: Vec3| Color::linear_rgb(v.x, v.y, v.z);
    clear.0 = c(m.sky);
    ambient.color = c(m.fill.lerp(Vec3::ONE, 0.4));
    ambient.brightness = 190.0;
    key.color = c(m.lamp);
    fill.color = c(m.fill);
}

/// The nearest place from which the whole field is seen between the bars.
fn overview(size: Vec2, scale: f32) -> Transform {
    let look = Quat::from_rotation_x(-PITCH.to_radians());
    let (ahead, up) = (look * Vec3::NEG_Z, look * Vec3::Y);
    let tan = (FOV.to_radians() / 2.0).tan();
    let aspect = size.x / size.y;
    let (high, low) = (1.0 - 2.0 * TOP * scale / size.y, -1.0 + 2.0 * BOTTOM * scale / size.y);
    let (x, z) = (COLS as f32 / 2.0 + 0.22, (ROWS as f32 - 1.0) * 0.433 + 0.5);
    let corner = |eye: Vec3, x: f32, z: f32| {
        let v = Vec3::new(x, 0.0, z) - eye;
        let depth = v.dot(ahead) * tan;
        Vec2::new(v.x / (depth * aspect), v.dot(up) / depth)
    };
    let (mut near, mut far) = (10.0f32, 120.0f32);
    let mut best = Vec3::ZERO;
    for _ in 0..24 {
        let d = (near + far) / 2.0;
        let mut eye = -ahead * d;
        for _ in 0..12 {
            let (a, b) = (corner(eye, x, -z).y, corner(eye, x, z).y);
            eye.z -= ((high + low) / 2.0 - (a + b) / 2.0) * -d * tan;
        }
        let (a, b) = (corner(eye, x, -z), corner(eye, x, z));
        if a.y <= high && b.y >= low && b.x <= 1.0 && a.x <= 1.0 {
            far = d;
            best = eye;
        } else {
            near = d;
        }
    }
    Transform::from_translation(best).with_rotation(look)
}

fn place(
    battle: Option<Res<Battle>>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut fx: ResMut<Effects>,
    progress: Res<Progress>,
    time: Res<Time>,
) {
    let size = Vec2::new(window.width(), window.height());
    if size.x < 1.0 || size.y < 1.0 {
        return;
    }
    let mut at = if battle.is_some_and(|b| b.demo.is_some()) {
        let t = time.elapsed_secs() * 0.045;
        let eye = Vec3::new(t.sin() * 13.0, 11.5, t.cos() * 13.0 + 1.0);
        Transform::from_translation(eye).looking_at(Vec3::new(0.0, 0.6, 0.5), Vec3::Y)
    } else {
        overview(size, scale.0)
    };
    if fx.shake > 0.0 && progress.settings.shake {
        let s = fx.shake * fx.shake * 0.22;
        at.translation += fx.any() * s;
    }
    **camera = at;
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, start).add_systems(Update, (settings, mood, place.after(crate::battle::Advance)));
}
