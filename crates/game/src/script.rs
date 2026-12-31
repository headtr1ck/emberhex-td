//! Plays from a list of touches and takes pictures, to check the game without a person.
//!
//! `GAME3_SCRIPT="wait 3; shot menu.png; tap 200 600; quit"`: positions are in units of the
//! interface (412 wide). `hex COL ROW` touches a hex, `press`, `move` and `release` are single
//! steps, `level N` starts a level, `bot N` lets the scripted player play for N seconds of the
//! game, `fps` prints how fast it runs.

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowEvent};
use game3_sim::bot::Bot;
use game3_sim::hex::Hex;
use game3_sim::kinds::Tower;
use game3_sim::strengths::ADVISED;

use crate::battle::{Battle, Begin};
use crate::board::{height, world};
use crate::menus::Nav;
use crate::save::Progress;
use crate::ui::Screen;

#[derive(Resource)]
struct Script {
    lines: std::collections::VecDeque<String>,
    wait: f32,
    frames: u32,
    time: f32,
}

fn play(
    mut script: ResMut<Script>,
    mut commands: Commands,
    window: Single<Entity, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform)>,
    battle: Option<ResMut<Battle>>,
    mut nav: ResMut<Nav>,
    mut progress: ResMut<Progress>,
    mut touches: MessageWriter<TouchInput>,
    mut events: MessageWriter<WindowEvent>,
    mut exit: MessageWriter<AppExit>,
    time: Res<Time<Real>>,
) {
    script.frames += 1;
    script.time += time.delta_secs();
    if script.wait > 0.0 {
        script.wait -= time.delta_secs();
        return;
    }
    if nav.screen == Screen::Loading {
        return;
    }
    let Some(line) = script.lines.pop_front() else { return };
    let words: Vec<&str> = line.split_whitespace().collect();
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0);
    let mut touch = |phase, at: Vec2| {
        let t = TouchInput { phase, position: at * scale.0, window: *window, force: None, id: 1 };
        touches.write(t);
        events.write(WindowEvent::TouchInput(t));
    };
    let at = Vec2::new(number(1), number(2));
    match words.first().copied().unwrap_or("") {
        "wait" => script.wait = number(1),
        "press" => touch(TouchPhase::Started, at),
        "move" => touch(TouchPhase::Moved, at),
        "release" => touch(TouchPhase::Ended, at),
        "tap" => {
            touch(TouchPhase::Started, at);
            script.lines.push_front(format!("release {} {}", at.x, at.y));
            script.wait = 0.08;
        }
        "hex" => {
            let hex = Hex::new(number(1) as i32, number(2) as i32);
            let up = battle.map_or(0.0, |b| height(b.sim.setup.map.cell(hex)));
            let (camera, eye) = *camera;
            if let Ok(p) = camera.world_to_viewport(eye, world(hex.centre(), up)) {
                let p = p / scale.0;
                script.lines.push_front(format!("tap {} {}", p.x, p.y));
            }
        }
        "level" => {
            let level = number(1) as usize - 1;
            let loadout: Vec<Tower> = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
            nav.level = level;
            nav.screen = Screen::Battle;
            nav.dirty = true;
            commands.insert_resource(Begin { level, loadout, demo: false });
        }
        "won" => progress.stars = vec![3; number(1) as usize],
        "bot" => {
            if let Some(mut b) = battle {
                let mut bot = Bot::new(&b.loadout);
                while bot.act(&mut b.sim) {}
                b.sim.call_wave();
                for n in 0..(number(1) * 30.0) as u32 {
                    b.sim.step();
                    if n % 20 == 0 {
                        bot.act(&mut b.sim);
                    }
                }
                b.sim.events.clear();
            }
        }
        "give" => {
            if let Some(mut b) = battle {
                b.sim.ember += number(1) as u32;
            }
        }
        "shot" => {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(words[1].to_string()));
            script.wait = 0.4;
        }
        "fps" => {
            info!("{:.0} frames a second, {} creatures", script.frames as f32 / script.time, battle.map_or(0, |b| b.sim.creatures.len()));
            (script.frames, script.time) = (0, 0.0);
        }
        "quit" => {
            exit.write(AppExit::Success);
        }
        other => warn!("what is {other}?"),
    }
}

pub fn plugin(app: &mut App) {
    if let Ok(text) = std::env::var("GAME3_SCRIPT") {
        let lines = text.split(';').map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        app.insert_resource(Script { lines, wait: 0.0, frames: 0, time: 0.0 }).add_systems(First, play);
    }
}
