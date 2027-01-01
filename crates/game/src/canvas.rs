//! Everything that glows, burns or hovers is drawn into four meshes, made anew each frame: one that
//! adds light, one that covers, fire, which does both, and signs, which nothing may hide. However much
//! happens, that is four things to draw.

use std::collections::HashMap;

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

/// The pictures on the sheet `effects.png`, four beside each other in two rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Soft,
    Smoke,
    Smoke2,
    Fire,
    Star,
    Shard,
    Splash,
    Soot,
    /// A puff of burning gas, filmed: see `Canvas::blaze` and tools/fire.py.
    Blaze,
}

impl Look {
    fn corners(self) -> [[f32; 2]; 4] {
        let n = self as u32;
        let (u, v) = ((n % 4) as f32 / 4.0, (n / 4) as f32 / 2.0);
        let (w, h) = (0.25, 0.5);
        [[u, v + h], [u + w, v + h], [u + w, v], [u, v]]
    }
}

/// The middle of the soft spot, where it is solid.
const SOLID: [[f32; 2]; 4] = [[0.125, 0.25]; 4];
/// Soft to the sides only.
const BAND: [[f32; 2]; 4] = [[0.125, 0.002], [0.125, 0.002], [0.125, 0.498], [0.125, 0.498]];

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
    pub fire: Sheet,
    pub signs: Sheet,
    /// Where everybody is now, by their ids, for what clings to them.
    pub there: HashMap<u32, Vec3>,
    /// And where the guns of each drone end now.
    pub guns: HashMap<u32, Vec3>,
    /// See `lying`.
    lies: bool,
    eye: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Canvas {
    fn sheet(&mut self, light: bool) -> &mut Sheet {
        if light { &mut self.light } else { &mut self.cover }
    }

    /// What is drawn in there lies where it is, and what is before it hides it, as the barrel does the fire
    /// inside. (Otherwise light is drawn nearer to the eye than it is, so that no rock cuts it off.)
    pub fn lying(&mut self, draw: impl FnOnce(&mut Self)) {
        self.lies = true;
        draw(self);
        self.lies = false;
    }

    /// Nearer to the eye it covers the same place in the picture.
    fn near(&self, at: Vec3, by: f32) -> Vec3 {
        if self.lies { at } else { self.behind(at, -by) }
    }

    /// The place so far behind that one as seen from the eye, or before it if that is less than 0.
    pub fn behind(&self, at: Vec3, by: f32) -> Vec3 {
        at + (at - self.eye).normalize_or_zero() * by
    }

    /// So far to the right and up, as it is seen from the eye.
    pub fn facing(&self, right: f32, up: f32) -> Vec3 {
        self.right * right + self.up * up
    }

    /// What is right and what is up in the picture.
    pub fn sides(&self) -> (Vec3, Vec3) {
        (self.right, self.up)
    }

    /// How thick fire of that size may be there, up to 1: it is thin where somebody stands behind it, so that one sees them.
    pub fn clear(&self, at: Vec3, size: f32) -> f32 {
        let to = (self.eye - at).normalize_or_zero();
        let beside = |c: &Vec3| (*c - at).reject_from_normalized(to).length();
        let near = self.there.values().map(beside).fold(f32::MAX, f32::min);
        if to == Vec3::ZERO { 1.0 } else { 0.35 + 0.65 * ((near - 0.08 - 0.5 * size) / 0.30).clamp(0.0, 1.0) }
    }

    /// A face with sharp edges that stands in the field like any other thing: what is before it hides it.
    pub fn face(&mut self, light: bool, corners: [Vec3; 4], colours: [LinearRgba; 4]) {
        self.sheet(light).quad(corners, SOLID, colours);
    }

    /// A soft spot that faces the eye.
    pub fn spot(&mut self, light: bool, at: Vec3, size: f32, colour: LinearRgba) {
        let (r, u) = (self.right * size, self.up * size);
        // pulled out of the ground, which would cut it off in a straight line
        let at = self.near(at, size * 0.9);
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], Look::Soft.corners(), [colour; 4]);
    }

    /// A soft spot lying on the ground.
    pub fn pool(&mut self, light: bool, at: Vec3, size: f32, colour: LinearRgba) {
        let (r, u) = (Vec3::X * size, Vec3::NEG_Z * size);
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], Look::Soft.corners(), [colour; 4]);
    }

    /// A soft spot as wide and as high as that, whichever way it is turned.
    pub fn soft_face(&mut self, at: Vec3, wide: Vec3, high: Vec3, colour: LinearRgba) {
        let at = self.near(at, 0.1);
        self.light.quad([at - wide - high, at + wide - high, at + wide + high, at - wide + high], Look::Soft.corners(), [colour; 4]);
    }

    /// A picture that faces the eye, turned.
    pub fn stamp(&mut self, light: bool, look: Look, at: Vec3, size: f32, turn: f32, colour: LinearRgba) {
        let (sin, cos) = turn.sin_cos();
        let (r, u) = ((self.right * cos + self.up * sin) * size, (self.up * cos - self.right * sin) * size);
        let at = self.near(at, size * 0.9);
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], look.corners(), [colour; 4]);
    }

    /// A picture lying on the ground, turned.
    pub fn decal(&mut self, light: bool, look: Look, at: Vec3, size: f32, turn: f32, colour: LinearRgba) {
        let (sin, cos) = turn.sin_cos();
        let (r, u) = (Vec3::new(cos, 0.0, sin) * size, Vec3::new(sin, 0.0, -cos) * size);
        self.sheet(light).quad([at - r - u, at + r - u, at + r + u, at - r + u], look.corners(), [colour; 4]);
    }

    /// A puff of burning gas that faces the eye, `part` of its time after it caught fire. Its colours
    /// are its own; `colour` makes it brighter and thinner. With `along` it is drawn out that way, as
    /// long as that is.
    pub fn blaze(&mut self, at: Vec3, size: f32, turn: f32, along: Vec3, part: f32, which: u32, colour: LinearRgba) {
        const EACH: u32 = 32;
        // four films, and each of them also as in a mirror
        let n = (which % 4) * EACH + ((part * EACH as f32) as u32).min(EACH - 1);
        let (u, v, w, h) = ((n % 8) as f32 / 8.0, (n / 8) as f32 / 16.0, 1.0 / 8.0, 1.0 / 16.0);
        let (u, w) = if which & 4 == 0 { (u, w) } else { (u + w, -w) };
        let (sin, cos) = turn.sin_cos();
        let (mut r, mut u2) = ((self.right * cos + self.up * sin) * size, (self.up * cos - self.right * sin) * size);
        let to = self.eye - at;
        if along != Vec3::ZERO {
            // (as it is seen from here)
            let flat = along - to.normalize_or_zero() * along.dot(to.normalize_or_zero());
            let way = flat.normalize_or(self.right);
            (r, u2) = (way * (size + flat.length()), way.cross(to.normalize_or_zero()) * size);
        }
        let at = self.near(at, size * 0.9);
        let uv = [[u, v + h], [u + w, v + h], [u + w, v], [u, v]];
        self.fire.quad([at - r - u2, at + r - u2, at + r + u2, at - r + u2], uv, [colour; 4]);
    }

    /// A line whose broad side faces the eye.
    pub fn line(&mut self, light: bool, a: Vec3, b: Vec3, width: f32, from: LinearRgba, to: LinearRgba) {
        let near = |p: Vec3| if light { self.near(p, 1.3) } else { p };
        let (a, b) = (near(a), near(b));
        let side = (b - a).cross(self.eye - (a + b) * 0.5).normalize_or_zero() * width * 0.5;
        self.sheet(light).quad([a - side, b - side, b + side, a + side], BAND, [from, to, to, from]);
    }

    /// A line of light that is as wide as the first of `width` where it begins, and as the second at its end.
    pub fn taper(&mut self, a: Vec3, b: Vec3, width: (f32, f32), from: LinearRgba, to: LinearRgba) {
        self.glow(1, |i| if i == 0 { (a, width.0, from) } else { (b, width.1, to) });
    }

    /// Light along a crooked way of `n` pieces, without gaps where it bends: where each of its points is, how
    /// wide it is there and in which colour.
    pub fn glow(&mut self, n: usize, point: impl Fn(usize) -> (Vec3, f32, LinearRgba)) {
        let near = |i: usize| {
            let (p, width, colour) = point(i);
            (self.near(p, 1.3), width, colour)
        };
        let all: Vec<_> = (0..=n).map(near).collect();
        let side = |i: usize| {
            let way = all[(i + 1).min(n)].0 - all[i.saturating_sub(1)].0;
            way.cross(self.eye - all[i].0).normalize_or_zero() * all[i].1 * 0.5
        };
        let sides: Vec<Vec3> = (0..=n).map(side).collect();
        for i in 0..n {
            let ((a, _, from), (b, _, to)) = (all[i], all[i + 1]);
            self.light.quad([a - sides[i], b - sides[i + 1], b + sides[i + 1], a + sides[i]], BAND, [from, to, to, from]);
        }
    }

    /// Like a line, but it comes to a point.
    pub fn ray(&mut self, a: Vec3, b: Vec3, width: f32, colour: LinearRgba) {
        let near = |p: Vec3| self.near(p, 1.3);
        let (a, b) = (near(a), near(b));
        let side = (b - a).cross(self.eye - (a + b) * 0.5).normalize_or_zero() * width * 0.5;
        let out = LinearRgba::BLACK;
        self.sheet(true).quad([a - side, b - side * 0.05, b + side * 0.05, a + side], BAND, [colour, out, out, colour]);
    }

    /// A band whose broad side faces the eye, through all these points: how wide it is at each, and its
    /// colour. Unlike single lines it has no gaps where it bends.
    pub fn ribbon(&mut self, light: bool, points: &[(Vec3, f32, LinearRgba)]) {
        let last = points.len().saturating_sub(1);
        let edge = |i: usize| {
            let (at, wide, colour) = points[i];
            let along = points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0;
            let side = along.cross(self.eye - at).normalize_or_zero() * wide * 0.5;
            let at = if light { self.near(at, 1.3) } else { at };
            (at - side, at + side, colour)
        };
        let edges: Vec<_> = (0..points.len()).map(edge).collect();
        for w in edges.windows(2) {
            self.sheet(light).quad([w[0].0, w[1].0, w[1].1, w[0].1], BAND, [w[0].2, w[1].2, w[1].2, w[0].2]);
        }
    }

    /// A picture drawn out from here to there, so wide. It faces the eye, and lies where it is: what is
    /// before it hides it.
    pub fn plume(&mut self, look: Look, a: Vec3, b: Vec3, width: f32, from: LinearRgba, to: LinearRgba) {
        let side = (b - a).cross(self.eye - (a + b) * 0.5).normalize_or_zero() * width * 0.5;
        self.sheet(false).quad([a - side, a + side, b + side, b - side], look.corners(), [from, from, to, to]);
    }

    /// A small flame that lies where it is: so wide at its foot, and it comes to a tip.
    pub fn tongue(&mut self, foot: Vec3, tip: Vec3, width: f32, low: LinearRgba, high: LinearRgba) {
        let side = (tip - foot).cross(self.eye - foot).normalize_or_zero() * width;
        // (the picture is soft, also at its foot)
        let foot = foot - (tip - foot) * 0.35;
        self.light.quad([foot - side, foot + side, tip + side * 0.3, tip - side * 0.3], Look::Soft.corners(), [low, low, high, high]);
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
        // (its pieces share their corners, or one would see where they meet)
        let half = (width * 0.5 / radius.max(0.001)).min(1.0);
        for i in 0..n {
            let (a, b) = (point(i) - at, point(i + 1) - at);
            let corners = [a * (1.0 - half), b * (1.0 - half), b * (1.0 + half), a * (1.0 + half)].map(|p| at + p);
            self.sheet(light).quad(corners, BAND, [colour; 4]);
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
    /// With `sign` it lies over all light and fire.
    pub fn bar(&mut self, sign: bool, at: Vec3, width: f32, height: f32, from: f32, to: f32, colour: LinearRgba) {
        let (r, u) = (self.right * width, self.up * height * 0.5);
        // in front of whatever stands around it
        let at = at + (self.eye - at).normalize_or_zero() * 1.6;
        let (a, b) = (at + r * (from - 0.5), at + r * (to - 0.5));
        let sheet = if sign { &mut self.signs } else { &mut self.cover };
        sheet.quad([a - u, b - u, b + u, a + u], SOLID, [colour; 4]);
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Light,
    Cover,
    Fire,
    Signs,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
) {
    for which in [Shown::Light, Shown::Cover, Shown::Fire, Shown::Signs] {
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        let mut mesh = mesh;
        fill(&mut mesh, &mut Sheet::default());
        commands.spawn((
            which,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(assets.load(if which == Shown::Fire { "ui/fire.png" } else { "ui/effects.png" })),
                unlit: true,
                alpha_mode: if which == Shown::Light { AlphaMode::Add } else { AlphaMode::Blend },
                cull_mode: None,
                double_sided: true,
                // signs over light over fire over cover
                depth_bias: match which {
                    Shown::Signs => 30.0,
                    Shown::Light => 20.0,
                    Shown::Fire => 15.0,
                    Shown::Cover => 10.0,
                },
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
    let _part = crate::debug::part("effects are drawn");
    let canvas = &mut *canvas;
    for (which, mesh) in &shown {
        if let Some(mut mesh) = meshes.get_mut(&mesh.0) {
            let sheet = match which {
                Shown::Light => &mut canvas.light,
                Shown::Cover => &mut canvas.cover,
                Shown::Fire => &mut canvas.fire,
                Shown::Signs => &mut canvas.signs,
            };
            fill(&mut mesh, sheet);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Canvas>()
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, look)
        .add_systems(PostUpdate, show.before(bevy::asset::AssetEventSystems));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fire_is_thin_where_somebody_stands_behind_it() {
        let mut canvas = Canvas { eye: Vec3::Y * 10.0, ..default() };
        assert_eq!(canvas.clear(Vec3::Y, 0.2), 1.0, "nobody is there");
        canvas.there.insert(1, Vec3::ZERO);
        let thick = |x: f32| canvas.clear(Vec3::new(x, 0.5, 0.0), 0.2);
        assert_eq!((thick(0.0), thick(2.0)), (0.35, 1.0));
        assert!(thick(0.0) < thick(0.3) && thick(0.3) < thick(2.0));
    }
}
