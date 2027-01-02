//! What is looked at in the archive turns on a plate of its own, far beside the field: a tower in any of its forms, or a
//! creature, alive. The one camera of the game goes there, and the demonstration behind the menus stands still meanwhile.
//!
//! A creature walks or flies on the spot, and turns. A tower is at work on a shooting range, which is a small fight of its own
//! (`range.rs` in the rules): there it is the camera that goes round.

use std::f32::consts::{FRAC_PI_3, PI, TAU};

use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use game3_sim::hex::Hex;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels;
use game3_sim::sim::Sim;

use crate::battle::Battle;
use crate::board::{height, world};
use crate::canvas::Canvas;
use crate::effects::{Effects, rgb};
use crate::models::{Models, stride};
use crate::save::Progress;
use crate::ui::THEIRS;
use crate::view::{self, Shown, model_of};

/// Where it is on the map: too far from the field for either to be seen from the other.
const PLACE: Hex = Hex::new(240, 0);
pub const FOV: f32 = 30.0;
/// How steeply one looks down on it, in degrees.
const DOWN: f32 = 21.0;
/// What is above and below the sheet, in units of the interface.
const HEAD: f32 = 104.0;
const FOOT: f32 = 40.0;
/// How fast it turns by itself, in radians a second, and how soon it does so again after it was drawn.
const SPEED: f32 = 0.45;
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
    /// What is there, and the model of a creature.
    there: Option<(Exhibit, Option<Entity>)>,
    /// The fight behind the menus and all that is seen of it, while a tower has the range.
    kept: Option<(Option<Battle>, Shown)>,
    /// How many ranges there were.
    ranges: u32,
    turned: f32,
    speed: f32,
    /// Seconds since there was something new.
    time: f32,
}

/// Where the plate is in the world.
fn middle() -> Vec3 {
    world(PLACE.centre(), height(None))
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
        let up = Vec3::Y * tall * reach / wide * 0.5;
        let from = up - look * Vec3::NEG_Z * far - look * Vec3::Y * middle * far * tan;
        let round = Quat::from_rotation_y(-self.round());
        Some(Transform::from_translation(self::middle() + round * from).with_rotation(round * look))
    }

    /// How far the camera has gone round, and the lights with it: round a tower, which has to stand still to aim.
    pub fn round(&self) -> f32 {
        if matches!(self.show, Some(Exhibit::Tower(..))) { self.turned } else { 0.0 }
    }
}

/// Puts on it what is asked for. A tower in another form is still the same one: it only changes its parts.
fn put(
    mut commands: Commands,
    mut table: ResMut<Turntable>,
    battle: Option<ResMut<Battle>>,
    models: Res<Models>,
    mut plates: Query<(Entity, &mut Transform), With<Plate>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let old = table.there;
    if old.map(|o| o.0) == table.show {
        return;
    }
    table.time = 0.0;
    if let Some(show) = table.show {
        let plate = Transform::from_translation(middle()).with_scale(Vec3::splat(table.wide()));
        if let Ok((_, mut at)) = plates.single_mut() {
            *at = plate;
        } else {
            let stone =
                StandardMaterial { base_color: Color::srgb(0.10, 0.09, 0.17), perceptual_roughness: 0.55, metallic: 0.3, ..default() };
            let mesh = meshes.add(Extrusion::new(RegularPolygon::new(1.0, 6), 0.12));
            // (it is made standing upright)
            let lies = Transform::from_xyz(0.0, -0.066, 0.0).with_rotation(Quat::from_rotation_x(-PI / 2.0));
            commands.spawn((Plate, plate, Visibility::Inherited)).with_child((Mesh3d(mesh), MeshMaterial3d(materials.add(stone)), lies));
        }
        if let (Exhibit::Tower(_, level, form), Some(mut b)) = (show, battle.filter(|b| b.range))
            && old.is_some_and(|o| o.0.same(show))
        {
            table.there = Some((show, None));
            b.sim.becomes(level, form);
            return;
        }
    } else {
        plates.iter().for_each(|p| commands.entity(p.0).despawn());
    }
    match old {
        Some((Exhibit::Tower(..), _)) => commands.queue(close),
        Some((_, Some(e))) => commands.entity(e).despawn(),
        _ => {}
    }
    table.there = None;
    let Some(show) = table.show else { return };
    // (so that one sees its face first)
    (table.turned, table.speed) = (PI + 0.45, SPEED);
    let made = match show {
        Exhibit::Tower(t, level, form) => {
            commands.queue(move |world: &mut World| open(world, t, level, form));
            None
        }
        Exhibit::Creature(kind) => {
            let Some(model) = model_of(&models, kind) else { return };
            let at = Transform::from_translation(middle() - Vec3::Y * show.low());
            Some(commands.spawn((WorldAssetRoot(model.scene.clone()), at, Visibility::Inherited)).observe(wake).id())
        }
    };
    table.there = Some((show, made));
}

/// The fight behind the menus is put away as it is, and a tower gets the range to itself. All who draw a fight draw this one
/// then, so that a tower does here what it does on the field: it looks for somebody, turns to them, fires and loads.
fn open(world: &mut World, t: Tower, level: u8, form: u8) {
    let mut sim = Sim::range(levels::setup(0, world.resource::<Progress>().equipped()), t, PLACE);
    sim.becomes(level, form);
    let fight = world.remove_resource::<Battle>();
    let shown = std::mem::take(&mut *world.resource_mut::<Shown>());
    let mut table = world.resource_mut::<Turntable>();
    // (it must not be taken for any other fight, nor for the range before it)
    table.ranges += 1;
    let number = u32::MAX - table.ranges;
    table.kept = Some((fight, shown));
    world.insert_resource(Battle::range(number, sim));
    world.resource_mut::<Effects>().clear();
}

/// The fight behind the menus goes on where it was, unless a mission has begun meanwhile.
fn close(world: &mut World) {
    let Some((fight, shown)) = world.resource_mut::<Turntable>().kept.take() else { return };
    if !world.get_resource::<Battle>().is_some_and(|b| b.range) {
        return;
    }
    let gone = std::mem::replace(&mut *world.resource_mut::<Shown>(), shown).all();
    for e in gone {
        world.despawn(e);
    }
    world.remove_resource::<Battle>();
    if let Some(fight) = fight {
        world.insert_resource(fight);
    }
    world.resource_mut::<Effects>().clear();
}

/// When the model of a creature has come, it walks or flies.
fn wake(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    table: Res<Turntable>,
    models: Res<Models>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let Some((Exhibit::Creature(kind), _)) = table.there else { return };
    let Some(moves) = model_of(&models, kind).and_then(|m| m.moves.as_ref()) else { return };
    for e in children.iter_descendants(ready.entity) {
        if let Ok(mut player) = players.get_mut(e) {
            let pace = kind.spec().speed / (stride(kind) * kind.body().scale) * moves.walk_time;
            player.play(moves.walk).repeat().set_speed((pace * 0.8).min(3.0));
            commands.entity(e).insert(AnimationGraphHandle(moves.graph.clone()));
        }
    }
}

fn turn(mut table: ResMut<Turntable>, mut places: Query<&mut Transform>, mut canvas: ResMut<Canvas>, time: Res<Time>) {
    let Some((exhibit, made)) = table.there else { return };
    let dt = time.delta_secs().min(0.1);
    table.time += dt;
    table.speed = SPEED + (table.speed - SPEED) * (-CALM * dt).exp();
    table.turned = (table.turned + table.speed * dt) % TAU;
    let (wide, now, middle) = (table.wide(), time.elapsed_secs(), middle());
    if let (Exhibit::Creature(kind), Some(Ok(mut at))) = (exhibit, made.map(|e| places.get_mut(e))) {
        let grown = 1.0 - (1.0 - (table.time / GROW).min(1.0)).powi(3);
        at.rotation = Quat::from_rotation_y(table.turned);
        at.scale = Vec3::splat(kind.body().scale * (0.8 + 0.2 * grown));
    }
    // the edge of the plate shines in the colour of whoever stands there, and a wave runs out from it when something is new
    let colour = if matches!(exhibit, Exhibit::Tower(..)) { rgb(0.10, 0.75, 1.0) } else { THEIRS.to_linear() };
    let mut edge = |radius: f32, width: f32, light: f32| {
        let corner = |i: u8| {
            let a = f32::from(i) * FRAC_PI_3 + PI / 6.0;
            middle + Vec3::new(a.cos(), 0.0, a.sin()) * radius * wide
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
    canvas.lying(|c| c.pool(true, middle - Vec3::Y * 0.14 * wide, 3.0 * wide, colour * 0.11));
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
    /// The model of the creature there.
    pub fn made(world: &World) -> Option<Entity> {
        world.resource::<Self>().there.and_then(|t| t.1)
    }
    /// What stands there, how far it has turned, and, of a tower, which of its parts are seen.
    pub fn told(world: &World) -> (Option<Exhibit>, f32, Vec<Entity>) {
        let table = world.resource::<Self>();
        let range = world.get_resource::<Battle>().filter(|b| b.range);
        let worn = range.map_or(vec![], |b| world.resource::<Shown>().worn(world, b.sim.towers[0].id));
        (table.there.map(|t| t.0), table.turned, worn)
    }
}
