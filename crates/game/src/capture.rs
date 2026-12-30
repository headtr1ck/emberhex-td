//! Scripted screenshots, for checking how the game looks without a person at the keyboard.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

#[derive(Resource)]
struct Shot {
    path: String,
    frame: u32,
}

pub fn add(app: &mut App) {
    if let Ok(path) = std::env::var("GAME3_SHOT") {
        app.insert_resource(Shot { path, frame: 0 })
            .add_systems(Update, shoot);
    }
}

fn shoot(mut shot: ResMut<Shot>, mut commands: Commands, mut exit: MessageWriter<AppExit>) {
    shot.frame += 1;
    match shot.frame {
        120 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(shot.path.clone()));
        }
        240 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
