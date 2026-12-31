//! Everything that glows, burns or hovers is drawn into two meshes, made anew each frame: one that
//! adds light and one that covers. However much happens, that is two things to draw.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

#[derive(Default)]
pub struct Sheet {
    at: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    colour: Vec<[f32; 4]>,
    index: Vec<u32>,
}

/// The middle of the soft spot, where it is solid.
const SOLID: [[f32; 2]; 4] = [[0.5, 0.5]; 4];
const SPOT: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
/// Soft to the sides only.
const BAND: [[f32; 2]; 4] = [[0.5, 0.0], [0.5, 0.0], [0.5, 1.0], [0.5, 1.0]];

impl Sheet {
    fn quad(&mut self, corners: [Vec3; 4], uv: [[f32; 2]; 4], colours: [LinearRgba; 4]) {
        let n = self.at.len() as u32;
        for i in 0..4 {
            self.at.push(corners[i].to_array());
            self.uv.push(uv[i]);
            self.colour.push(colours[i].to_f32_array());
        }
        self.index.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }

    fn clear(&mut self) {
        self.at.clear();
        self.uv.clear();
        self.colour.clear();
        self.index.clear();
    }
}

#[derive(Resource, Default)]
pub struct Canvas {
    pub light: Sheet,
    pub cover: Sheet,
    eye: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Canvas {
    fn sheet(&mut self, light: bool) -> &mut Sheet {
        if light { &mut self.light } else { &mut self.cover }
    }

    /// A soft spot that faces the eye.
    pub fn spot(&mut self, light: bool, at: Vec3, size: f32, colour: LinearRgba) {
        let (r, u) = (self.right * size, self.up * size);
        // pulled out of the ground, which would cut it off in a straight line
        let at = at + (self.eye - at).normalize_or_zero() * size * 0.9;
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], SPOT, [colour; 4]);
    }

    /// A soft spot lying on the ground.
    pub fn pool(&mut self, light: bool, at: Vec3, size: f32, colour: LinearRgba) {
        let (r, u) = (Vec3::X * size, Vec3::NEG_Z * size);
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], SPOT, [colour; 4]);
    }

    /// A line whose broad side faces the eye.
    pub fn line(&mut self, light: bool, a: Vec3, b: Vec3, width: f32, from: LinearRgba, to: LinearRgba) {
        // nearer to the eye it covers the same place in the picture, but no rock cuts it off
        let near = |p: Vec3| if light { p + (self.eye - p).normalize_or_zero() * 1.3 } else { p };
        let (a, b) = (near(a), near(b));
        let side = (b - a).cross(self.eye - (a + b) * 0.5).normalize_or_zero() * width * 0.5;
        self.sheet(light).quad([a - side, b - side, b + side, a + side], BAND, [from, to, to, from]);
    }

    /// A line lying on the ground.
    pub fn strip(&mut self, light: bool, a: Vec3, b: Vec3, width: f32, from: LinearRgba, to: LinearRgba) {
        let side = (b - a).cross(Vec3::Y).normalize_or_zero() * width * 0.5;
        self.sheet(light).quad([a - side, b - side, b + side, a + side], BAND, [from, to, to, from]);
    }

    /// A circle on the ground.
    pub fn ring(&mut self, light: bool, at: Vec3, radius: f32, width: f32, colour: LinearRgba) {
        let n = (18.0 + radius * 10.0) as u32;
        let point = |i: u32| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            at + Vec3::new(a.cos(), 0.0, a.sin()) * radius
        };
        for i in 0..n {
            self.strip(light, point(i), point(i + 1), width, colour, colour);
        }
    }

    /// The outline of a hex on the ground.
    pub fn hex(&mut self, light: bool, at: Vec3, radius: f32, width: f32, colour: LinearRgba) {
        let point = |i: u32| {
            let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_3;
            at + Vec3::new(a.cos(), 0.0, a.sin()) * radius
        };
        for i in 0..6 {
            self.strip(light, point(i), point(i + 1), width, colour, colour);
        }
    }

    /// A hard-edged bar that faces the eye: `from` and `to` are parts of its width.
    pub fn bar(&mut self, at: Vec3, width: f32, height: f32, from: f32, to: f32, colour: LinearRgba) {
        let (r, u) = (self.right * width, self.up * height * 0.5);
        // in front of whatever stands around it
        let at = at + (self.eye - at).normalize_or_zero() * 1.6;
        let (a, b) = (at + r * (from - 0.5), at + r * (to - 0.5));
        self.cover.quad([a - u, b - u, b + u, a + u], SOLID, [colour; 4]);
    }
}

#[derive(Component)]
pub struct Shown(bool);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    for light in [true, false] {
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        let mut mesh = mesh;
        fill(&mut mesh, &mut Sheet::default());
        commands.spawn((
            Shown(light),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(assets.load("ui/soft.png")),
                unlit: true,
                alpha_mode: if light { AlphaMode::Add } else { AlphaMode::Blend },
                cull_mode: None,
                double_sided: true,
                // light over cover
                depth_bias: if light { 20.0 } else { 10.0 },
                ..default()
            })),
            NoFrustumCulling,
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
        ));
    }
}

fn fill(mesh: &mut Mesh, sheet: &mut Sheet) {
    if sheet.at.is_empty() {
        // a mesh must have something in it
        sheet.quad([Vec3::ZERO; 4], SOLID, [LinearRgba::NONE; 4]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, sheet.at.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; sheet.at.len()]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, sheet.uv.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, sheet.colour.clone());
    mesh.insert_indices(Indices::U32(sheet.index.clone()));
    sheet.clear();
}

fn look(mut canvas: ResMut<Canvas>, camera: Single<&Transform, With<Camera3d>>) {
    canvas.eye = camera.translation;
    canvas.right = *camera.right();
    canvas.up = *camera.up();
}

pub fn show(mut canvas: ResMut<Canvas>, shown: Query<(&Shown, &Mesh3d)>, mut meshes: ResMut<Assets<Mesh>>) {
    let canvas = &mut *canvas;
    for (which, mesh) in &shown {
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            fill(&mut mesh, if which.0 { &mut canvas.light } else { &mut canvas.cover });
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, look)
        .add_systems(PostUpdate, show.before(bevy::asset::AssetEventSystems));
}
