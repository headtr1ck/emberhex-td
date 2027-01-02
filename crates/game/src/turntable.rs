//! What is looked at in the archive turns on a plate of its own, high above the field: a tower in any of its forms, or a
//! creature, alive. The one camera of the game goes there, and the demonstration behind the menus stands still meanwhile.

use std::f32::consts::{FRAC_PI_3, PI, TAU};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use game3_sim::kinds::{Enemy, Tower};

use crate::canvas::Canvas;
use crate::effects::{Effects, rgb};
use crate::models::{Models, stride};
use crate::ui::THEIRS;
use crate::view::{self, Step, model_of};

/// So far above the field: lower than the rooms, and too far for either to be seen from here.
const AT: Vec3 = Vec3::new(0.0, 230.0, 0.0);
pub const FOV: f32 = 30.0;
/// How steeply one looks down on it, in degrees.
const DOWN: f32 = 21.0;
/// What is above and below the sheet, in units of the interface.
const HEAD: f32 = 104.0;
const FOOT: f32 = 40.0;
/// How fast it turns by itself, in radians a second, how fast right after it was changed, and how soon it is calm again.
const SPEED: f32 = 0.45;
const WHIRL: f32 = 8.5;
const CALM: f32 = 3.6;
/// Seconds until something new has its full size.
const GROW: f32 = 0.28;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exhibit {
    Tower(Tower, u8, u8),
    Creature(Enemy),
}

impl Exhibit {
    /// How far it reaches from its middle, and how high.
    fn size(self) -> (f32, f32) {
        match self {
            Self::Tower(..) => (0.74, 1.0),
            Self::Creature(e) => {
                let b = e.body();
                if e.spec().flies {
                    let (wide, tall) = (b.legs.max(b.head), Self::hovers(e) + 0.6 * b.legs.max(b.head));
                    return (wide.max(tall * 0.55), tall);
                }
                (b.legs.max(b.head).max(b.tall * 0.55), b.tall)
            }
        }
    }
    /// The part of the screen's height that the sheet below it takes, in percent.
    pub fn sheet(self) -> f32 {
        if matches!(self, Self::Tower(..)) { 51.0 } else { 44.0 }
    }
    /// How high the middle of a flyer is here: nothing that hangs from it reaches the plate.
    fn hovers(e: Enemy) -> f32 {
        let b = e.body();
        (0.7 * b.legs.max(b.head)).max(0.78 * b.tall)
    }
    /// How much lower than on the field it is: flyers would be out of sight.
    fn low(self) -> f32 {
        match self {
            Self::Creature(e) if e.spec().flies => view::HIGH * e.body().scale - Self::hovers(e),
            _ => 0.0,
        }
    }
    /// The same model, whatever it wears.
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Tower(a, ..), Self::Tower(b, ..)) => a == b,
            _ => self == other,
        }
    }
}

#[derive(Resource, Default)]
pub struct Turntable {
    /// What is asked for.
    pub show: Option<Exhibit>,
    there: Option<(Exhibit, Entity)>,
    turned: f32,
    speed: f32,
    /// Seconds since there was something new.
    time: f32,
}

/// Its parts: when each is there, and which of them move.
#[derive(Component, Default)]
struct Parts {
    steps: Vec<(Entity, Step)>,
    spins: Vec<Entity>,
}

/// A finger that is drawn over this turns it.
#[derive(Component)]
pub struct Handle;

#[derive(Component)]
struct Plate;

impl Turntable {
    /// How large the plate is: the small ones look a little smaller than the large ones, but not as much as they are.
    fn wide(&self) -> f32 {
        self.show.map_or(1.0, |e| 1.06 * e.size().0.powf(0.75))
    }

    /// Where the camera is: so that the exhibit stands in the middle of what the sheet leaves of the screen.
    pub fn eye(&self, screen: Vec2, scale: f32, notch: f32) -> Option<Transform> {
        let exhibit = self.show?;
        let (reach, tall) = exhibit.size();
        let wide = self.wide();
        let tall = tall * wide / reach;
        let (above, below) = ((HEAD + notch) * scale / screen.y, exhibit.sheet() / 100.0 + FOOT * scale / screen.y);
        let part = (1.0 - above - below).max(0.1);
        let middle = 1.0 - 2.0 * (above + part / 2.0);
        let look = Quat::from_rotation_x(-DOWN.to_radians());
        let tan = (FOV.to_radians() / 2.0).tan();
        let (sin, cos) = DOWN.to_radians().sin_cos();
        let high = (tall * cos / 2.0 + wide * sin) / (tan * part);
        let far = high.max(wide * 1.12 / (tan * screen.x / screen.y)) + wide * 0.5;
        // (lower things don't stand lower in the picture)
        let at = AT + Vec3::Y * tall * reach / wide * 0.5;
        Some(Transform::from_translation(at - look * Vec3::NEG_Z * far - look * Vec3::Y * middle * far * tan).with_rotation(look))
    }
}

/// Puts on it what is asked for. A tower in another form is still the same one: it only changes its parts.
fn put(
    mut commands: Commands,
    mut table: ResMut<Turntable>,
    models: Res<Models>,
    mut plates: Query<(Entity, &mut Transform), With<Plate>>,
    mut parts: Query<&mut Parts>,
    mut seen: Query<&mut Visibility>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let old = table.there;
    if old.map(|o| o.0) == table.show {
        return;
    }
    table.time = 0.0;
    let Some(show) = table.show else {
        plates.iter().map(|p| p.0).chain(old.map(|o| o.1)).for_each(|e| commands.entity(e).despawn());
        table.there = None;
        return;
    };
    let plate = Transform::from_translation(AT).with_scale(Vec3::splat(table.wide()));
    if let Ok((_, mut at)) = plates.single_mut() {
        *at = plate;
    } else {
        let stone = StandardMaterial { base_color: Color::srgb(0.10, 0.09, 0.17), perceptual_roughness: 0.55, metallic: 0.3, ..default() };
        let mesh = meshes.add(Extrusion::new(RegularPolygon::new(1.0, 6), 0.12));
        // (it is made standing upright)
        let lies = Transform::from_xyz(0.0, -0.066, 0.0).with_rotation(Quat::from_rotation_x(-PI / 2.0));
        commands.spawn((Plate, plate, Visibility::Inherited)).with_child((Mesh3d(mesh), MeshMaterial3d(materials.add(stone)), lies));
    }
    if let Some((was, e)) = old {
        if was.same(show) {
            table.speed = WHIRL;
            table.there = Some((show, e));
            if let (Ok(parts), Exhibit::Tower(_, level, form)) = (parts.get_mut(e), show) {
                dress(&parts, level, form, &mut seen);
            }
            return;
        }
        commands.entity(e).despawn();
    }
    // (so that one sees its face first)
    (table.turned, table.speed) = (PI + 0.45, SPEED);
    let model = match show {
        Exhibit::Tower(t, ..) => models.get(t.spec().id),
        Exhibit::Creature(e) => model_of(&models, e),
    };
    let Some(model) = model else { return };
    let new = (
        Parts::default(),
        WorldAssetRoot(model.scene.clone()),
        Transform::from_translation(AT - Vec3::Y * show.low()),
        Visibility::Inherited,
    );
    table.there = Some((show, commands.spawn(new).observe(wake).id()));
}

fn dress(parts: &Parts, level: u8, form: u8, seen: &mut Query<&mut Visibility>) {
    for (e, step) in &parts.steps {
        if let Ok(mut seen) = seen.get_mut(*e) {
            *seen = if step.there(level, form) { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}

/// When its model has come: finds its parts, and lets a creature walk.
fn wake(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    table: Res<Turntable>,
    models: Res<Models>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut all: Query<&mut Parts>,
    mut seen: Query<&mut Visibility>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let (Ok(mut parts), Some((exhibit, _))) = (all.get_mut(ready.entity), table.there) else { return };
    for e in children.iter_descendants(ready.entity) {
        match exhibit {
            Exhibit::Tower(..) => {
                let Ok(name) = names.get(e).map(Name::as_str) else { continue };
                if name.ends_with("_mesh") {
                    continue;
                }
                let step = Step::part(name);
                if view::is(name, "fire") {
                    // it doesn't shoot here
                    parts.steps.push((e, Step::Never));
                } else if step != Step::Always {
                    parts.steps.push((e, step));
                }
                if view::is(name, "spin") {
                    parts.spins.push(e);
                }
            }
            Exhibit::Creature(kind) => {
                let Some(moves) = model_of(&models, kind).and_then(|m| m.moves.as_ref()) else { continue };
                if let Ok(mut player) = players.get_mut(e) {
                    let pace = kind.spec().speed / (stride(kind) * kind.body().scale) * moves.walk_time;
                    player.play(moves.walk).repeat().set_speed((pace * 0.8).min(3.0));
                    commands.entity(e).insert(AnimationGraphHandle(moves.graph.clone()));
                }
            }
        }
    }
    if let Exhibit::Tower(_, level, form) = exhibit {
        dress(&parts, level, form, &mut seen);
    }
}

fn turn(
    mut table: ResMut<Turntable>,
    mut places: Query<&mut Transform>,
    mut seen: Query<&mut Visibility>,
    parts: Query<&Parts>,
    mut canvas: ResMut<Canvas>,
    mut fx: ResMut<Effects>,
    time: Res<Time>,
) {
    let Some((exhibit, e)) = table.there else { return };
    let dt = time.delta_secs().min(0.1);
    table.time += dt;
    table.speed = SPEED + (table.speed - SPEED) * (-CALM * dt).exp();
    table.turned = (table.turned + table.speed * dt) % TAU;
    let (size, wide) = (if let Exhibit::Creature(e) = exhibit { e.body().scale } else { 1.0 }, table.wide());
    let (grown, now) = (1.0 - (1.0 - (table.time / GROW).min(1.0)).powi(3), time.elapsed_secs());
    if let Ok(mut at) = places.get_mut(e) {
        at.rotation = Quat::from_rotation_y(table.turned);
        at.scale = Vec3::splat(size * (0.8 + 0.2 * grown));
    }
    if let Ok(parts) = parts.get(e) {
        for s in &parts.spins {
            let lightning = matches!(exhibit, Exhibit::Tower(Tower::Tesla, ..));
            if let Ok(mut at) = places.get_mut(*s) {
                at.rotation = Quat::from_rotation_y(if lightning { fx.chance() * TAU } else { now * 1.6 });
            }
            // (it jumps, and is gone again)
            if lightning && let Ok(mut seen) = seen.get_mut(*s) {
                *seen = if fx.chance() < 0.22 { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
    // the edge of the plate shines in the colour of whoever stands there, and a wave runs out from it when something is new
    let colour = if matches!(exhibit, Exhibit::Tower(..)) { rgb(0.10, 0.75, 1.0) } else { THEIRS.to_linear() };
    let mut edge = |radius: f32, width: f32, light: f32| {
        let corner = |i: u8| {
            let a = f32::from(i) * FRAC_PI_3 + PI / 6.0;
            AT + Vec3::new(a.cos(), 0.0, a.sin()) * radius * wide
        };
        canvas.lying(|c| (0..6).for_each(|i| c.line(true, corner(i), corner(i + 1), width * wide, colour * light, colour * light)));
    };
    // faint ones round it, as if more of the field lay there in the dark
    for (n, light) in [(1.45, 0.22), (2.0, 0.12), (2.7, 0.07)] {
        edge(n, 0.035, light);
    }
    edge(0.985, 0.05, 1.1 + 0.2 * (now * 1.7).sin());
    let out = (table.time / 0.7).min(1.0);
    edge(1.0 + 1.7 * out, 0.06, 1.4 * (1.0 - out).powi(2));
    canvas.lying(|c| c.pool(true, AT - Vec3::Y * 0.14 * wide, 3.0 * wide, colour * 0.11));
}

/// The finger has it: it turns as far as that is drawn, and goes on a little.
fn drag(drag: On<PointerDrag>, handles: Query<(), With<Handle>>, mut table: ResMut<Turntable>, scale: Res<UiScale>, time: Res<Time>) {
    if handles.contains(drag.entity) {
        let by = drag.delta.x / scale.0 * 0.012;
        table.turned += by;
        table.speed = (by / time.delta_secs().max(0.004)).clamp(-9.0, 9.0);
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Turntable>().add_systems(Update, (put, turn).chain().before(crate::battle::Advance)).add_observer(drag);
}

#[cfg(test)]
impl Turntable {
    /// What stands there, how far it has turned, and which of its parts are seen.
    pub fn told(world: &mut World) -> (Option<Exhibit>, f32, Vec<Entity>) {
        let table = world.resource::<Self>();
        let (there, turned) = (table.there, table.turned);
        let Some((exhibit, e)) = there else { return (None, turned, vec![]) };
        let steps = world.get::<Parts>(e).map_or(vec![], |p| p.steps.clone());
        let seen = steps.iter().map(|s| s.0).filter(|e| world.get::<Visibility>(*e) == Some(&Visibility::Inherited)).collect();
        (Some(exhibit), turned, seen)
    }
}
