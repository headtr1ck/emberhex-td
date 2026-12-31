//! How many frames a second the game makes, in the corner of every screen, if the settings say so.

use bevy::prelude::*;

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
    mut counter: Single<&mut Visibility, With<Counter>>,
    mut text: Single<&mut Text, With<Count>>,
    mut so_far: Local<(u32, f32)>,
) {
    let want = if progress.settings.fps { Visibility::Inherited } else { Visibility::Hidden };
    counter.set_if_neq(want);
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
