//! How many frames a second the game makes, in the corner of every screen, if the settings say so.

use bevy::prelude::*;

use crate::menus::Nav;
use crate::save::Progress;
use crate::ui::*;

/// Counted for this many seconds at a time, so that the number can be read.
const SPAN: f32 = 0.5;

#[derive(Component)]
struct Counter;

#[derive(Component)]
struct Count;

fn start(mut commands: Commands, art: Res<Art>) {
    // above the row of the field, left of the camera's hole and clear of the round corner
    let node = Node { position_type: PositionType::Absolute, top: px(18), left: px(26), padding: UiRect::axes(px(7), px(2)), ..default() };
    commands
        .spawn((Counter, node, BackgroundColor(NIGHT.with_alpha(0.7)), GlobalZIndex(30), Visibility::Hidden, Pickable::IGNORE))
        .with_children(|c| {
            c.spawn((Count, art.strong("", 14.0, INK)));
        });
}

fn count(
    time: Res<Time<Real>>,
    progress: Res<Progress>,
    (nav, notch): (Res<Nav>, Res<Notch>),
    counter: Single<(&mut Visibility, &mut Node), With<Counter>>,
    mut text: Single<&mut Text, With<Count>>,
    mut so_far: Local<(u32, f32)>,
) {
    let (mut seen, mut node) = counter.into_inner();
    // in a fight the boxes may be up there, and then it is below them, unless the overlay is there and tells the same
    let taken = nav.screen == Screen::Battle && notch.gap.is_some();
    let there = progress.settings.fps && !(taken && progress.settings.debug);
    seen.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    let (top, left) = if taken { (px(134.0 + notch.field), px(SIDE)) } else { (px(18), px(26)) };
    if node.top != top {
        (node.top, node.left) = (top, left);
    }
    so_far.0 += 1;
    so_far.1 += time.delta_secs();
    if so_far.1 >= SPAN {
        if progress.settings.fps {
            text.0 = format!("{:.0} FPS", so_far.0 as f32 / so_far.1);
        }
        *so_far = (0, 0.0);
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, start).add_systems(Update, count);
}
