//! A touch test, to find out how well Bevy runs on the phone before there is a game.
//!
//! Tap the ground to put up a block, drag to move the view. Shadows and anti-aliasing have made
//! some Android devices crash, so both start switched off and have a button each.
//!
//! `GAME3_SHOT=<file.png>` saves a picture of the window after a short warm-up and exits.

mod capture;

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowMode};
use bevy::winit::{UpdateMode, WinitSettings};
use std::time::Duration;

/// Half the width of the ground, in metres.
const GROUND: f32 = 8.0;
/// A finger that has moved further than this (in logical pixels) was dragging, not tapping.
const TAP_SLOP: f32 = 12.0;

/// What the test has seen so far, shown at the top of the screen.
#[derive(Resource, Default)]
struct Seen {
    blocks: u32,
    resumes: u32,
}

/// How far the finger now on the ground has moved.
#[derive(Resource, Default)]
struct Dragged(f32);

#[derive(Component)]
struct Status;

#[derive(Resource)]
struct BlockLook {
    mesh: Handle<Mesh>,
    materials: [Handle<StandardMaterial>; 3],
}

#[bevy_main]
pub fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Game 3".into(),
            // the shape of a phone held upright, when run on the desktop
            resolution: (412, 915).into(),
            mode: if cfg!(target_os = "android") {
                WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
            } else {
                WindowMode::Windowed
            },
            ..default()
        }),
        ..default()
    }))
    .add_plugins((MeshPickingPlugin, FrameTimeDiagnosticsPlugin::default()))
    // As fast as the screen allows while playing, next to nothing in the background.
    .insert_resource(WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(1)),
    })
    .insert_resource(ClearColor(Color::srgb(0.55, 0.72, 0.82)))
    .init_resource::<Seen>()
    .init_resource::<Dragged>()
    .add_systems(Startup, (setup_scene, setup_ui))
    .add_systems(Update, (count_resumes, show_status).chain());
    capture::add(&mut app);
    app.run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(BlockLook {
        mesh: meshes.add(Cuboid::new(0.8, 1.2, 0.8)),
        materials: [
            Color::srgb(0.85, 0.42, 0.28),
            Color::srgb(0.93, 0.76, 0.36),
            Color::srgb(0.36, 0.48, 0.72),
        ]
        .map(|colour| materials.add(colour)),
    });
    commands
        .spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(GROUND * 2.0, GROUND * 2.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.42, 0.6, 0.35),
                perceptual_roughness: 1.0,
                ..default()
            })),
        ))
        .observe(|_: On<PointerPress>, mut dragged: ResMut<Dragged>| dragged.0 = 0.0)
        .observe(move_view)
        .observe(put_up_block);
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(4.0, 9.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Transform::from_xyz(0.0, 15.0, 11.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// The ground follows the finger.
fn move_view(
    drag: On<PointerDrag>,
    mut dragged: ResMut<Dragged>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    window: Single<&Window>,
) {
    dragged.0 += drag.delta.length();
    if dragged.0 < TAP_SLOP {
        return;
    }
    let metres = GROUND * 2.0 / window.width();
    camera.translation.x = (camera.translation.x - drag.delta.x * metres).clamp(-GROUND, GROUND);
    camera.translation.z =
        (camera.translation.z - drag.delta.y * metres).clamp(11.0 - GROUND, 11.0 + GROUND);
}

fn put_up_block(
    tap: On<PointerClick>,
    dragged: Res<Dragged>,
    look: Res<BlockLook>,
    mut seen: ResMut<Seen>,
    mut commands: Commands,
) {
    let Some(at) = tap.hit.position else { return };
    if dragged.0 >= TAP_SLOP {
        return;
    }
    let material = look.materials[seen.blocks as usize % look.materials.len()].clone();
    seen.blocks += 1;
    commands.spawn((
        Mesh3d(look.mesh.clone()),
        MeshMaterial3d(material),
        Transform::from_xyz(at.x.round(), 0.6, at.z.round()),
    ));
}

fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Status,
        Text::default(),
        TextFont {
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor(Color::srgb(0.1, 0.14, 0.18)),
        Node {
            position_type: PositionType::Absolute,
            // clear of the camera hole and the rounded corners
            top: px(56),
            left: px(24),
            ..default()
        },
        Pickable::IGNORE,
    ));
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(48),
                left: px(24),
                right: px(24),
                column_gap: px(12),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn(button("Shadows")).observe(
                |_: On<PointerClick>, mut light: Single<&mut DirectionalLight>| {
                    light.shadow_maps_enabled = !light.shadow_maps_enabled;
                },
            );
            row.spawn(button("Smooth edges")).observe(
                |_: On<PointerClick>, mut msaa: Single<&mut Msaa>| {
                    **msaa = match **msaa {
                        Msaa::Off => Msaa::Sample4,
                        _ => Msaa::Off,
                    };
                },
            );
        });
}

fn button(label: &str) -> impl Bundle {
    (
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            height: px(56),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.13, 0.2, 0.28)),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

/// Coming back from another app is where games on Android tend to break.
fn count_resumes(mut lifecycle: MessageReader<AppLifecycle>, mut seen: ResMut<Seen>) {
    for change in lifecycle.read() {
        if *change == AppLifecycle::WillResume {
            seen.resumes += 1;
        }
    }
}

fn show_status(
    seen: Res<Seen>,
    diagnostics: Res<DiagnosticsStore>,
    light: Single<&DirectionalLight>,
    msaa: Single<&Msaa>,
    mut text: Single<&mut Text, With<Status>>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
        .unwrap_or(0.0);
    let on = |yes| if yes { "on" } else { "off" };
    let now = format!(
        "Build {}\n{fps:.0} frames a second\n{} blocks, came back {} times\nShadows {}, smooth edges {}",
        option_env!("GAME3_BUILD").unwrap_or("local"),
        seen.blocks,
        seen.resumes,
        on(light.shadow_maps_enabled),
        on(**msaa != Msaa::Off),
    );
    if text.0 != now {
        text.0 = now;
    }
}
