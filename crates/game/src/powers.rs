//! What the player does with their own hand: a row of buttons, and a finger that aims.
//!
//! Touch a power, then the place, or slide from one to the other. While you aim, time runs slowly.

use bevy::prelude::*;
use game3_sim::hex::Pos;
use game3_sim::powers::{POWERS, Power};
use game3_sim::sim::Phase;

use crate::battle::{Advance, Battle};
use crate::bloom::{Control, Finger};
use crate::board::{on_map, world};
use crate::canvas::{Canvas, Look};
use crate::effects::{CYAN, FROST};
use crate::sound::Sounds;
use crate::ui::*;

const SIZE: f32 = 66.0;

/// How fast time runs while a power is being aimed.
const SLOW: f32 = 0.3;

#[derive(Component)]
struct PowerButton(Power);

/// Rises as it charges.
#[derive(Component)]
struct Charge(Power);

#[derive(Component)]
struct Face(Power);

#[derive(Component)]
struct Left(Power);

/// The row they stand in, out of the way while a tower is being chosen.
#[derive(Component)]
struct Row;

pub fn colour(power: Power) -> Color {
    match power {
        Power::Lance => Color::srgb(0.36, 0.88, 1.0),
        Power::Stasis => Color::srgb(0.72, 0.90, 1.0),
        Power::Surge => Color::srgb(1.0, 0.86, 0.35),
        Power::Aegis => Color::srgb(0.62, 0.55, 1.0),
    }
}

/// Puts the buttons for the powers that are there.
pub fn buttons(low: &mut ChildSpawnerCommands, art: &Art, have: &[u8; 4]) {
    if have.iter().all(|h| *h == 0) {
        return;
    }
    low.spawn((Row, Node { justify_content: JustifyContent::Center, margin: UiRect::bottom(px(8)), ..row(4.0) }, Pickable::IGNORE))
        .with_children(|r| {
            for p in POWERS.into_iter().filter(|p| have[*p as usize] > 0) {
                let whole = || Node { position_type: PositionType::Absolute, width: px(SIZE), height: px(SIZE), ..default() };
                r.spawn((PowerButton(p), Blocks, UiTransform::default(), middle(Node { width: px(SIZE), height: px(SIZE), ..default() })))
                    .with_children(|b| {
                        b.spawn((ImageNode::new(art.image("hex")).with_color(NIGHT.with_alpha(0.92)), whole(), Pickable::IGNORE));
                        // the same hexagon again, seen only as far up as it is charged
                        let part = Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            bottom: px(0),
                            width: px(SIZE),
                            height: percent(0),
                            overflow: Overflow::clip(),
                            ..default()
                        };
                        b.spawn((Charge(p), part, Pickable::IGNORE)).with_children(|c| {
                            let low = Node {
                                position_type: PositionType::Absolute,
                                bottom: px(0),
                                width: px(SIZE),
                                height: px(SIZE),
                                ..default()
                            };
                            c.spawn((ImageNode::new(art.image("hex")).with_color(NIGHT.mix(&colour(p), 0.38)), low, Pickable::IGNORE));
                        });
                        b.spawn((Face(p), ImageNode::new(art.image("hex_line")), whole(), Pickable::IGNORE));
                        b.spawn((Face(p), art.picture(p.spec().id, 34.0, INK)));
                        let name = p.spec().name.split(' ').find(|w| !["Orbital", "Ember"].contains(w)).unwrap_or_default();
                        let label = Node { position_type: PositionType::Absolute, bottom: px(-9), ..default() };
                        b.spawn((art.text(name, 11.0, DIM), label));
                        let under = Node { position_type: PositionType::Absolute, bottom: px(9), ..default() };
                        b.spawn((Left(p), art.strong("", 13.0, INK), under));
                    });
            }
        });
}

fn aim(
    battle: Option<ResMut<Battle>>,
    mut control: ResMut<Control>,
    finger: Res<Finger>,
    buttons: Query<(&PowerButton, &ComputedNode, &UiGlobalTransform)>,
    blockers: Query<(&ComputedNode, &UiGlobalTransform), Or<(With<Blocks>, With<Act>)>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    mut sounds: ResMut<Sounds>,
) {
    let Some(mut b) = battle.filter(|b| b.demo.is_none() && b.sim.phase == Phase::Fighting && !b.paused) else {
        (control.aiming, control.mark) = (None, None);
        return;
    };
    let real = finger.at * window.scale_factor() * scale.0;
    let over = buttons.iter().find(|(_, n, t)| n.contains_point(**t, real)).map(|p| p.0.0);
    if finger.pressed {
        if let Some(p) = over {
            control.bloom = None;
            if control.aiming.take() == Some(p) {
                sounds.play("tap");
            } else if !b.sim.power_ready(p) {
                sounds.play("refuse");
            } else if p.spec().aimed {
                sounds.play("open");
                control.aiming = Some(p);
            } else {
                b.sim.power(p, Pos::default());
            }
            return;
        }
        if blockers.iter().any(|(n, t)| n.contains_point(*t, real)) {
            control.aiming = None;
        }
    }
    let Some(p) = control.aiming else { return };
    let blocked = blockers.iter().any(|(n, t)| n.contains_point(*t, real));
    if finger.down {
        let (camera, eye) = *camera;
        control.mark = camera.viewport_to_world(eye, finger.at * scale.0).ok().filter(|_| !blocked).map(|ray| {
            let hit = ray.origin - *ray.direction * (ray.origin.y / ray.direction.y);
            on_map(hit)
        });
    } else if finger.released
        && let Some(at) = control.mark.take()
    {
        b.sim.power(p, at);
        control.aiming = None;
    }
}

/// Time runs slowly while the player aims.
fn slow(battle: Option<ResMut<Battle>>, control: Res<Control>, time: Res<Time<Real>>) {
    let Some(mut b) = battle else { return };
    let want = if control.aiming.is_some() { SLOW } else { 1.0 };
    let step = time.delta_secs() * 5.0;
    let now = b.pace + (want - b.pace).clamp(-step, step);
    if now != b.pace {
        b.pace = now;
    }
}

fn show(
    battle: Option<Res<Battle>>,
    control: Res<Control>,
    mut rows: Query<&mut Visibility, With<Row>>,
    mut charges: Query<(&Charge, &mut Node)>,
    mut faces: Query<(&Face, &mut ImageNode)>,
    mut lefts: Query<(&Left, &mut Text)>,
    mut buttons: Query<(&PowerButton, &mut UiTransform)>,
    mut canvas: ResMut<Canvas>,
    time: Res<Time<Real>>,
) {
    let Some(b) = battle else { return };
    let now = time.elapsed_secs();
    for mut v in &mut rows {
        let want = if control.bloom.is_some() { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
    let part = |p: Power| 1.0 - b.sim.charge[p as usize] / p.spec().charge;
    for (c, mut node) in &mut charges {
        // (the hexagon doesn't fill its picture)
        node.height = px(SIZE * (0.06 + 0.88 * part(c.0)));
    }
    for (f, mut image) in &mut faces {
        let ready = b.sim.power_ready(f.0);
        let want = if control.aiming == Some(f.0) {
            INK
        } else if ready {
            colour(f.0).mix(&INK, 0.25 + 0.25 * (now * 3.0).sin())
        } else {
            FAINT
        };
        if image.color != want {
            image.color = want;
        }
    }
    for (l, mut text) in &mut lefts {
        let left = b.sim.charge[l.0 as usize];
        let want = if left > 0.0 { format!("{:.0} s", left.ceil()) } else { String::new() };
        if text.0 != want {
            text.0 = want;
        }
    }
    for (p, mut form) in &mut buttons {
        let want = Vec2::splat(if control.aiming == Some(p.0) { 1.16 } else { 1.0 });
        if form.scale != want {
            form.scale = want;
        }
    }
    if let (Some(p), Some(at)) = (control.aiming, control.mark) {
        let radius = p.radius(b.sim.setup.perks.power(p));
        let at = world(at, 0.26);
        let light = if p == Power::Stasis { FROST } else { CYAN };
        canvas.pool(true, at, radius * 1.3, light * 0.22);
        canvas.ring(false, at, radius, 0.13, light.with_alpha(0.8));
        canvas.ring(true, at, radius, 0.10, light * 1.6);
        canvas.decal(true, Look::Star, at, radius * 0.7, now, light * 0.8);
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (aim.after(Advance).before(crate::bloom::Touch), slow, show.after(aim)));
}
