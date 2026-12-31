//! The ground: one mesh of hexagons in the colours of its sector, with rocks and crystals.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::levels::DEEP;
use game3_sim::map::{COLS, Cell, Map, ROWS};

use crate::ragdoll::{Pillar, Solid};
/// So much is taken off the corners of the walls that stand out into a way, or they would leave little of it.
const BLUNT: f32 = 0.08;

/// The middle of the map lies in the middle of the world.
pub fn middle() -> Pos {
    Pos::new((COLS as f32 - 0.5) / 2.0, (ROWS as f32 - 1.0) * game3_sim::hex::ROW / 2.0)
}

pub fn world(p: Pos, height: f32) -> Vec3 {
    let m = middle();
    Vec3::new(p.x - m.x, height, p.y - m.y)
}

pub fn on_map(p: Vec3) -> Pos {
    let m = middle();
    Pos::new(p.x + m.x, p.z + m.y)
}

pub fn height(cell: Option<Cell>) -> f32 {
    match cell {
        Some(Cell::Path | Cell::Entrance) => -0.14,
        Some(Cell::Plateau) => 0.12,
        Some(Cell::Rock | Cell::Crystal) => 0.16,
        Some(Cell::Ground | Cell::Reactor) => 0.0,
        None => 0.1,
    }
}

/// Where the three hexes of the reactor meet.
pub fn middle_of_reactor(map: &Map) -> Pos {
    map.reactor.centre() + Pos::new(0.0, 0.577)
}

/// Whether the reactor stands here: on the hex they walk to, and the two behind it.
fn under_reactor(map: &Map, hex: Hex) -> bool {
    let (at, heart) = (hex.centre(), map.reactor.centre());
    [(0.0, 0.0), (-0.5, 0.866), (0.5, 0.866)].iter().any(|(x, y)| (heart.x + x - at.x).hypot(heart.y + y - at.y) < 0.2)
}

/// Which way it is from an entrance into the ground they come out of. It lies outside the field,
/// and where one can see it.
pub fn into_ground(map: &Map, entrance: Hex) -> Pos {
    let from = entrance.centre();
    let middle = Pos::new(COLS as f32 / 2.0 - 0.25, from.y);
    let mut ways: Vec<Pos> = entrance.neighbours().into_iter().filter(|h| !built_on(map, *h)).map(|h| h.centre() - from).collect();
    // no part of it may lie where one walks or builds
    let fields = |way: &Pos| {
        let near = |i: &usize| game3_sim::map::hex_of(*i).centre().distance(from + *way * (4.0 / 3.0)) < 0.95;
        (0..map.cells.len()).filter(near).filter(|i| built_on(map, game3_sim::map::hex_of(*i))).count() as f32
    };
    // nor may two of them grow into one
    let others = || map.entrances.iter().filter(|e| **e != entrance);
    let beside = |way: &Pos| others().map(|e| (2.6 - (from + *way * (4.0 / 3.0)).distance(e.centre())).max(0.0) * 6.0).sum::<f32>();
    let seen = |way: &Pos| (from + *way * 1.5).distance(middle) - way.y.abs() * 3.0 + fields(way) * 100.0 + beside(way);
    ways.sort_by(|a, b| seen(a).total_cmp(&seen(b)));
    ways.first().copied().unwrap_or(Pos::new(0.0, -1.0))
}

fn built_on(map: &Map, hex: Hex) -> bool {
    !matches!(map.cell(hex), None | Some(Cell::Rock))
}

/// Where the shaft of an entrance is deepest.
pub fn deep(map: &Map, entrance: Hex) -> Pos {
    entrance.centre() + into_ground(map, entrance) * (4.0 / 3.0)
}

pub struct Biome {
    pub ground: Vec3,
    pub path: Vec3,
    pub plateau: Vec3,
    pub rock: Vec3,
    pub sky: Vec3,
    pub lamp: Vec3,
    pub fill: Vec3,
    pub crystal: LinearRgba,
}

/// One for each sector.
pub const BIOMES: [Biome; 7] = [
    Biome {
        ground: Vec3::new(0.0483, 0.0357, 0.0735),
        path: Vec3::new(0.0296, 0.0207, 0.0420),
        plateau: Vec3::new(0.0850, 0.0625, 0.1275),
        rock: Vec3::new(0.0441, 0.0294, 0.0630),
        sky: Vec3::new(0.012, 0.009, 0.024),
        lamp: Vec3::new(1.0, 0.93, 0.88),
        fill: Vec3::new(0.62, 0.58, 1.0),
        crystal: LinearRgba::rgb(1.0, 0.25, 0.03),
    },
    Biome {
        ground: Vec3::new(0.1260, 0.1638, 0.2016),
        path: Vec3::new(0.0543, 0.0889, 0.1284),
        plateau: Vec3::new(0.2150, 0.2600, 0.3000),
        rock: Vec3::new(0.0840, 0.1260, 0.1680),
        sky: Vec3::new(0.012, 0.022, 0.036),
        lamp: Vec3::new(0.92, 0.97, 1.0),
        fill: Vec3::new(0.50, 0.75, 1.0),
        crystal: LinearRgba::rgb(0.12, 0.75, 1.0),
    },
    Biome {
        ground: Vec3::new(0.0357, 0.0525, 0.0294),
        path: Vec3::new(0.0173, 0.0296, 0.0167),
        plateau: Vec3::new(0.0600, 0.0900, 0.0475),
        rock: Vec3::new(0.0294, 0.0399, 0.0315),
        sky: Vec3::new(0.006, 0.014, 0.010),
        lamp: Vec3::new(1.0, 0.98, 0.84),
        fill: Vec3::new(0.55, 1.0, 0.65),
        crystal: LinearRgba::rgb(0.35, 1.0, 0.10),
    },
    Biome {
        ground: Vec3::new(0.0720, 0.0405, 0.0300),
        path: Vec3::new(0.0290, 0.0145, 0.0115),
        plateau: Vec3::new(0.1200, 0.0700, 0.0510),
        rock: Vec3::new(0.0252, 0.0160, 0.0151),
        sky: Vec3::new(0.020, 0.007, 0.004),
        lamp: Vec3::new(1.0, 0.86, 0.74),
        fill: Vec3::new(1.0, 0.62, 0.50),
        crystal: LinearRgba::rgb(1.0, 0.16, 0.01),
    },
    Biome {
        ground: Vec3::new(0.0525, 0.0210, 0.0315),
        path: Vec3::new(0.0247, 0.0084, 0.0158),
        plateau: Vec3::new(0.0875, 0.0360, 0.0525),
        rock: Vec3::new(0.0357, 0.0126, 0.0231),
        sky: Vec3::new(0.016, 0.004, 0.012),
        lamp: Vec3::new(1.0, 0.88, 0.92),
        fill: Vec3::new(1.0, 0.55, 0.85),
        crystal: LinearRgba::rgb(1.0, 0.10, 0.45),
    },
    // glass and pale sand under a low sun
    Biome {
        ground: Vec3::new(0.1750, 0.1480, 0.1650),
        path: Vec3::new(0.0820, 0.0600, 0.0900),
        plateau: Vec3::new(0.2700, 0.2300, 0.2450),
        rock: Vec3::new(0.1180, 0.0900, 0.1250),
        sky: Vec3::new(0.030, 0.018, 0.034),
        lamp: Vec3::new(1.0, 0.90, 0.84),
        fill: Vec3::new(0.80, 0.62, 1.0),
        crystal: LinearRgba::rgb(0.34, 0.26, 0.85),
    },
    // the root: old wood-dark stone, with gold in it
    Biome {
        ground: Vec3::new(0.0560, 0.0620, 0.0600),
        path: Vec3::new(0.0240, 0.0310, 0.0330),
        plateau: Vec3::new(0.1000, 0.0980, 0.0820),
        rock: Vec3::new(0.0360, 0.0400, 0.0410),
        sky: Vec3::new(0.004, 0.008, 0.010),
        lamp: Vec3::new(1.0, 0.92, 0.76),
        fill: Vec3::new(0.45, 0.80, 0.86),
        crystal: LinearRgba::rgb(1.0, 0.50, 0.06),
    },
];

/// The same everywhere and always for the same place.
fn luck(hex: Hex, n: i32) -> f32 {
    let mut h = (hex.col.wrapping_mul(73_856_093) ^ hex.row.wrapping_mul(19_349_663) ^ n.wrapping_mul(83_492_791)) as u32;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65536.0
}

#[derive(Default)]
struct Shape {
    at: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    colour: Vec<[f32; 4]>,
}

impl Shape {
    fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, colours: [Vec3; 3]) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        for (p, k) in [a, b, c].into_iter().zip(colours) {
            self.at.push(p.to_array());
            self.normal.push(n.to_array());
            self.colour.push([k.x, k.y, k.z, 1.0]);
        }
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, low: Vec3, high: Vec3) {
        self.triangle(a, b, c, [low, low, high]);
        self.triangle(a, c, d, [low, high, high]);
    }

    /// A column with a bevelled rim. Its corners can be blunt.
    fn column(&mut self, at: Vec3, low: f32, colour: Vec3, edge: Vec3, tilt: Vec2, blunt: [bool; 6]) {
        let ring = |r: f32, y: f32| {
            std::array::from_fn::<Vec3, 6, _>(|i| {
                let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_3;
                let r = if blunt[i] { r - BLUNT } else { r };
                let (x, z) = (a.cos() * r, a.sin() * r);
                at + Vec3::new(x, y + x * tilt.x + z * tilt.y, z)
            })
        };
        let (top, rim, foot) = (ring(0.525, 0.0), ring(0.568, -0.045), ring(0.572, low));
        let dark = colour * 0.18;
        for i in 0..6 {
            let j = (i + 1) % 6;
            self.triangle(at, top[j], top[i], [colour * 1.04, colour * 0.96, colour * 0.96]);
            self.quad(rim[i], top[i], top[j], rim[j], edge, edge);
            self.quad(foot[i], rim[i], rim[j], foot[j], dark, colour * 0.75);
        }
    }

    /// The floor where the corner of a wall beside it is blunt.
    fn nook(&mut self, at: Vec3, corner: usize, wall: usize, colour: Vec3) {
        let point = |i: usize| {
            let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_3;
            at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.577 + Vec3::Y * -0.045
        };
        let a = wall as f32 * std::f32::consts::FRAC_PI_3;
        let middle = at + Vec3::new(a.cos(), 0.0, a.sin());
        let (tip, end) = (point(corner), point(if wall == corner { corner + 5 } else { corner + 1 }));
        let back = tip + (middle - tip).with_y(0.0).normalize() * (BLUNT + 0.03);
        let (b, c) = if (back - tip).cross(end - tip).y > 0.0 { (back, end) } else { (end, back) };
        self.triangle(tip, b, c, [colour; 3]);
    }

    /// A leaning, pointed stone.
    fn stone(&mut self, at: Vec3, radius: f32, tall: f32, lean: Vec2, turn: f32, colour: Vec3, sides: usize) {
        let point = |i: usize, r: f32, h: f32| {
            let a = turn + i as f32 / sides as f32 * std::f32::consts::TAU;
            at + Vec3::new(a.cos() * r + lean.x * h, h, a.sin() * r + lean.y * h)
        };
        let peak = at + Vec3::new(lean.x * tall, tall, lean.y * tall);
        for i in 0..sides {
            let j = (i + 1) % sides;
            let (a, b) = (point(i, radius, -0.1), point(j, radius, -0.1));
            let (c, d) = (point(i, radius * 0.72, tall * 0.62), point(j, radius * 0.72, tall * 0.62));
            self.quad(b, a, c, d, colour * 0.5, colour * 1.1);
            self.triangle(d, c, peak, [colour * 1.1, colour * 1.1, colour * 1.7]);
        }
    }

    fn mesh(self) -> Mesh {
        let n = self.at.len() as u32;
        // seen from above; walls get the height as well, or they would be streaks
        let uv: Vec<[f32; 2]> = self.at.iter().map(|p| [(p[0] + p[1] * 0.6) * 0.30, (p[2] + p[1] * 0.8) * 0.30]).collect();
        let tangent = vec![[1.0, 0.0, 0.0, 1.0]; self.at.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.at)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangent)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colour)
            .with_inserted_indices(Indices::U32((0..n).collect()))
    }
}

fn repeating(colour: bool) -> impl Fn(&mut ImageLoaderSettings) + Send + Sync {
    move |s| {
        s.is_srgb = colour;
        s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
    }
}

/// Belongs to the field and goes with it.
/// What they come out of: caves, but in the hive a mound they have built, and later a rift.
pub fn den(sector: usize) -> &'static str {
    match sector {
        s if s >= DEEP => "rift",
        s if s == DEEP - 1 => "nest",
        _ => "cave",
    }
}

#[derive(Component)]
pub struct OnField;

/// The land lies this many hexes further than the field, to the sides and up and down.
const AROUND: (i32, i32) = (6, 7);

/// The ground as something can lie on it: how high each hex is, what stands on it, and where it goes
/// down. Laid with the field.
#[derive(Resource, Default)]
pub struct Land {
    /// The height of each hex, and of the stones in its middle.
    tops: Vec<(f32, f32)>,
    /// The colour of each.
    tones: Vec<Vec3>,
    /// Where a shaft begins, and which way it goes from there.
    shafts: Vec<(Vec2, Vec2)>,
    /// The reactor, the mounds, and the towers of the moment.
    pillars: Vec<Pillar>,
    /// How many of them were there before any tower.
    always: usize,
}

impl Land {
    fn new(map: &Map, open: bool) -> Self {
        let flat = |p: Pos| world(p, 0.0).xz();
        let mut land = Self::default();
        land.pillars.push(Pillar { at: flat(middle_of_reactor(map)), radius: 0.85, top: 1.0 });
        for e in &map.entrances {
            let way = into_ground(map, *e);
            if open {
                land.pillars.push(Pillar { at: flat(deep(map, *e)), radius: 1.05, top: 0.6 });
            } else {
                land.shafts.push((flat(e.centre() + way * 0.5), Vec2::new(way.x, way.y)));
            }
        }
        land.always = land.pillars.len();
        land
    }

    /// The hex at a place, and which of all it is.
    fn hex(at: Vec2) -> (Hex, Option<usize>) {
        let hex = Hex::at(on_map(Vec3::new(at.x, 0.0, at.y)));
        let wide = COLS + 2 * AROUND.0;
        let (col, row) = (hex.col + AROUND.0, hex.row + AROUND.1);
        (hex, (0..wide).contains(&col).then(|| usize::try_from(row * wide + col).ok()).flatten())
    }

    /// The colour of the ground, before any light falls on it.
    pub fn colour(&self, at: Vec2) -> Vec3 {
        if self.in_shaft(at).is_some() {
            return Vec3::splat(0.01);
        }
        Self::hex(at).1.and_then(|n| self.tones.get(n)).copied().unwrap_or(Vec3::splat(0.02))
    }

    /// Where the towers are now. Says whether that is news.
    pub fn build(&mut self, towers: impl Iterator<Item = Pillar>) -> bool {
        let now: Vec<Pillar> = towers.collect();
        let news = self.pillars[self.always..] != now;
        if news {
            self.pillars.truncate(self.always);
            self.pillars.extend(now);
        }
        news
    }

    /// What is under a place that lies in a shaft: a ramp that goes 2 deep, or the heap round it. See
    /// `tools/models/shaft.py`.
    fn in_shaft(&self, at: Vec2) -> Option<f32> {
        self.shafts.iter().find_map(|(from, way)| {
            let along = (at - *from).dot(*way) / 1.4;
            let aside = (at - *from).perp_dot(*way).abs();
            if !(0.0..1.4).contains(&along) || aside > 1.2 {
                return None;
            }
            let smooth = |a: f32, b: f32| {
                let t = ((along - a) / (b - a)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let hole = along < 1.0 && aside < 0.31 + 0.33 * smooth(0.20, 0.75);
            hole.then(|| -0.14 - 1.8 * smooth(0.0, 0.92))
        })
    }
}

impl Solid for Land {
    fn height(&self, at: Vec2) -> f32 {
        if let Some(low) = self.in_shaft(at) {
            return low;
        }
        let (hex, n) = Self::hex(at);
        let (top, stone) = n.and_then(|n| self.tops.get(n)).copied().unwrap_or((0.1, 0.0));
        let off = world(hex.centre(), 0.0).xz().distance(at);
        top + stone * (1.0 - off / 0.42).max(0.0)
    }

    fn pillars(&self) -> &[Pillar] {
        &self.pillars
    }
}

pub fn lay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    assets: &AssetServer,
    map: &Map,
    sector: usize,
) {
    let biome = &BIOMES[sector];
    let open = den(sector) == "nest";
    let mut land = Land::new(map, open);
    let mut ground = Shape::default();
    let mut glow = Shape::default();
    for row in -AROUND.1..ROWS + AROUND.1 {
        for col in -AROUND.0..COLS + AROUND.0 {
            let hex = Hex::new(col, row);
            let cell = if under_reactor(map, hex) { Some(Cell::Reactor) } else { map.cell(hex) };
            // a shaft takes up the hex before the entrance and those behind it, and the land round it is level
            let shaft = map.entrances.iter().map(|e| deep(map, *e).distance(hex.centre())).fold(9.0, f32::min);
            let free = !built_on(map, hex);
            if free && shaft < 0.95 && !open {
                // (the heap round the shaft)
                land.tops.push((0.2, 0.0));
                land.tones.push(biome.rock * 0.6);
                continue;
            }
            let base = middle_of_reactor(map).distance(hex.centre());
            let level = free && (shaft < 1.9 || base < 1.9);
            let out = (-col).max(col - COLS + 1).max(-row).max(row - ROWS + 1).max(0) as f32;
            // the land around rises and fades into the dark
            let far = 1.0 / (1.0 + 0.42 * out * out);
            let (tone, rough) = match cell {
                Some(Cell::Ground | Cell::Reactor) => (biome.ground, 0.10),
                Some(Cell::Path | Cell::Entrance) => (biome.path, 0.14),
                Some(Cell::Plateau) => (biome.plateau, 0.10),
                Some(Cell::Rock | Cell::Crystal) | None => (biome.rock, 0.22),
            };
            let tone = tone * (1.0 + rough * 2.0 * (luck(hex, 1) - 0.5)) * if cell.is_none() { 0.8 * far } else { 1.0 };
            let edge = tone * if matches!(cell, Some(Cell::Plateau)) { 2.6 } else { 1.5 };
            let up = if level { 0.0 } else { height(cell) }
                + if level {
                    0.0
                } else if cell.is_none() {
                    luck(hex, 2) * 0.35 + out * 0.10
                } else {
                    (luck(hex, 2) - 0.5) * 0.015
                };
            let at = world(hex.centre(), up);
            let tilt = if cell.is_none() { Vec2::new(luck(hex, 3) - 0.5, luck(hex, 4) - 0.5) * 0.15 } else { Vec2::ZERO };
            let walked = |i: usize| map.cell(hex.neighbours()[i % 6]).is_some_and(Cell::walkable);
            let wall = !cell.is_some_and(Cell::walkable);
            ground.column(at, -0.6 - up, tone, edge, tilt, std::array::from_fn(|i| wall && walked(i) && walked(i + 1)));
            for i in (0..6).filter(|i| !wall && walked(*i) != walked(*i + 1)) {
                ground.nook(at, i, if walked(i) { (i + 1) % 6 } else { i }, tone * 0.9);
            }
            land.tones.push(tone);
            let stones = match cell {
                _ if level => 0,
                Some(Cell::Rock) => 4,
                None if luck(hex, 5) > 0.62 && out < 4.0 => 2,
                _ => 0,
            };
            land.tops.push((up, if cell == Some(Cell::Crystal) { 0.6 } else { 0.1 * stones as f32 }));
            for n in 0..stones {
                let k = n * 7 + 10;
                let a = luck(hex, k) * std::f32::consts::TAU;
                let r = if n == 0 { 0.06 } else { 0.16 + 0.16 * luck(hex, k + 1) };
                let tall = (if n == 0 { 0.62 } else { 0.32 }) * (0.65 + 0.7 * luck(hex, k + 2));
                let lean = Vec2::new(luck(hex, k + 3) - 0.5, luck(hex, k + 4) - 0.5) * 0.5;
                let wide = (if n == 0 { 0.30 } else { 0.18 }) * (0.8 + 0.4 * luck(hex, k + 5));
                ground.stone(at + Vec3::new(a.cos() * r, 0.0, a.sin() * r), wide, tall, lean, a, tone * 1.15, 5);
            }
            if cell == Some(Cell::Crystal) {
                for n in 0..6 {
                    let k = n * 7 + 60;
                    let a = n as f32 * 1.05 + luck(hex, k);
                    let r = if n == 0 { 0.0 } else { 0.2 };
                    let tall = if n == 0 { 0.95 } else { 0.35 + 0.35 * luck(hex, k + 2) };
                    let lean = if n == 0 { Vec2::ZERO } else { Vec2::new(a.cos(), a.sin()) * 0.5 };
                    let c = biome.crystal;
                    glow.stone(at + Vec3::new(a.cos() * r, 0.0, a.sin() * r), 0.11, tall, lean, a, Vec3::new(c.red, c.green, c.blue), 6);
                }
            }
        }
    }
    commands.insert_resource(land);
    commands.spawn((
        OnField,
        Mesh3d(meshes.add(ground.mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(assets.load_builder().with_settings(repeating(true)).load("ui/ground.png")),
            normal_map_texture: Some(assets.load_builder().with_settings(repeating(false)).load("ui/ground_relief.png")),
            perceptual_roughness: 0.82,
            reflectance: 0.3,
            ..default()
        })),
    ));
    if !glow.at.is_empty() {
        commands.spawn((
            OnField,
            Mesh3d(meshes.add(glow.mesh())),
            MeshMaterial3d(materials.add(StandardMaterial { perceptual_roughness: 0.2, emissive: biome.crystal * 2.2, ..default() })),
        ));
    }
}
