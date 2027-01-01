//! Sounds and music.

use std::collections::HashMap;

use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use crate::save::Progress;

/// Every sound, how loud it is among the others, how soon it may come again, in seconds, and how
/// many of it there are to choose from.
const SOUNDS: [(&str, f32, f32, usize); 47] = [
    ("tap", 0.30, 0.03, 1),
    ("type", 0.10, 0.045, 3),
    ("open", 0.32, 0.05, 1),
    ("refuse", 0.35, 0.1, 1),
    ("build", 0.60, 0.05, 2),
    ("upgrade", 0.50, 0.05, 1),
    ("sell", 0.45, 0.05, 1),
    ("gather", 0.16, 0.09, 4),
    ("star", 0.60, 0.1, 1),
    ("shiny", 0.50, 0.5, 1),
    ("core", 0.55, 0.3, 1),
    ("core_in", 0.50, 0.1, 1),
    ("pulse", 0.14, 0.07, 4),
    ("mortar", 0.42, 0.09, 3),
    ("burst", 0.38, 0.07, 4),
    ("burst_big", 0.65, 0.15, 3),
    ("flak", 0.24, 0.08, 3),
    ("rail", 0.50, 0.1, 2),
    ("tesla", 0.32, 0.1, 3),
    ("rocket", 0.28, 0.08, 3),
    ("glob", 0.30, 0.1, 3),
    ("freeze", 0.35, 0.2, 2),
    ("lay", 0.22, 0.1, 2),
    ("drone", 0.09, 0.07, 3),
    ("beam", 0.16, 0.42, 1),
    ("flame", 0.22, 0.42, 2),
    ("die", 0.22, 0.06, 5),
    ("die_glass", 0.26, 0.07, 4),
    ("die_big", 0.95, 0.3, 1),
    ("boss", 0.90, 1.0, 1),
    ("stamp", 0.85, 0.3, 2),
    ("shield", 0.35, 0.25, 2),
    ("drain", 0.42, 0.3, 2),
    ("rise", 0.36, 0.15, 2),
    ("shed", 0.70, 0.3, 1),
    ("close", 0.70, 0.5, 1),
    ("leak", 0.60, 0.25, 1),
    ("horn", 0.55, 0.5, 1),
    ("wave", 0.16, 0.5, 4),
    ("win", 0.75, 1.0, 1),
    ("lose", 0.75, 1.0, 1),
    ("lance_call", 0.50, 0.3, 1),
    ("lance", 1.00, 0.3, 1),
    ("stasis", 0.70, 0.3, 1),
    ("surge", 0.75, 0.3, 1),
    ("aegis", 0.65, 0.3, 1),
    ("ward", 0.45, 0.15, 2),
];

/// Every piece of music, and how many semitones its key lies above A, in which the horn and the notes of the waves are.
const PIECES: [(&str, i8); 6] = [("menu", -1), ("field", 0), ("deep", -1), ("cold", 3), ("boss_music", -1), ("finale", 0)];

/// The pieces for bosses: while they play, that of the place waits, and goes on where it was.
const BOSSES: [&str; 2] = ["boss_music", "finale"];

/// How fast something with notes has to be played to be in tune with a piece.
pub fn tuned(piece: &str) -> f32 {
    let up = PIECES.iter().find(|p| p.0 == piece).map_or(0, |p| p.1);
    (f32::from(up) / 12.0).exp2()
}

#[derive(Resource, Default)]
pub struct Sounds {
    handles: HashMap<&'static str, Vec<Handle<AudioSource>>>,
    last: HashMap<&'static str, (f32, usize)>,
    wanted: Vec<&'static str>,
    pub music: &'static str,
}

impl Sounds {
    pub fn play(&mut self, name: &'static str) {
        if !self.wanted.contains(&name) {
            self.wanted.push(name);
        }
    }
}

#[derive(Component)]
struct Effect;

#[derive(Component)]
pub struct Music {
    pub name: &'static str,
    /// How much of it is heard, from 0 to 1.
    pub now: f32,
}

fn start(mut sounds: ResMut<Sounds>, assets: Res<AssetServer>) {
    for (name, _, _, count) in SOUNDS {
        let all = if count == 1 {
            vec![assets.load(format!("sounds/{name}.ogg"))]
        } else {
            (0..count).map(|n| assets.load(format!("sounds/{name}_{n}.ogg"))).collect()
        };
        sounds.handles.insert(name, all);
    }
    for (name, _) in PIECES {
        sounds.handles.insert(name, vec![assets.load(format!("sounds/{name}.ogg"))]);
    }
}

fn effects(mut commands: Commands, mut sounds: ResMut<Sounds>, playing: Query<&Effect>, progress: Res<Progress>, time: Res<Time<Real>>) {
    let mut room = 20usize.saturating_sub(playing.iter().count());
    let volume = f32::from(progress.settings.sound) / 10.0;
    for name in std::mem::take(&mut sounds.wanted) {
        let Some((_, loud, gap, count)) = SOUNDS.iter().find(|s| s.0 == name) else { continue };
        let now = time.elapsed_secs();
        let (before, turn) = sounds.last.get(name).copied().unwrap_or((f32::MIN, 0));
        if room == 0 || volume == 0.0 || now - before < *gap {
            continue;
        }
        // never the same twice in a row, and never quite the same at all
        let chance = (now * 7919.0).fract();
        let turn = if *count > 1 { (turn + 1 + (chance * (*count - 1) as f32) as usize) % count } else { 0 };
        // (but what has notes stays in tune with the music)
        let pitch = if matches!(name, "horn" | "wave" | "shiny" | "core" | "core_in") {
            tuned(sounds.music)
        } else {
            0.94 + 0.12 * (now * 6101.0).fract()
        };
        let Some(handle) = sounds.handles.get(name).and_then(|all| all.get(turn)) else { continue };
        commands.spawn((
            Effect,
            AudioPlayer(handle.clone()),
            PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(volume * loud), speed: pitch, ..default() },
        ));
        sounds.last.insert(name, (now, turn));
        room -= 1;
    }
}

/// One piece fades out while the next fades in.
fn music(
    mut commands: Commands,
    sounds: Res<Sounds>,
    mut playing: Query<(Entity, &mut Music, Option<&mut AudioSink>)>,
    progress: Res<Progress>,
    time: Res<Time<Real>>,
) {
    let volume = f32::from(progress.settings.music) / 10.0 * 0.6;
    let mut there = false;
    for (entity, mut music, sink) in &mut playing {
        let wanted = music.name == sounds.music;
        there |= wanted;
        let silent = music.now <= 0.0;
        music.now = (music.now + time.delta_secs() * if wanted { 0.7 } else { -0.9 }).clamp(0.0, 1.0);
        let waits = BOSSES.contains(&sounds.music) && !BOSSES.contains(&music.name);
        if !wanted && music.now <= 0.0 && !waits {
            commands.entity(entity).try_despawn();
        } else if let Some(mut sink) = sink {
            if !wanted && music.now <= 0.0 {
                sink.pause();
            } else if wanted && silent {
                sink.play();
            }
            sink.set_volume(Volume::Linear(volume * music.now));
        }
    }
    if !there && let Some(handle) = sounds.handles.get(sounds.music).and_then(|all| all.first()) {
        commands.spawn((
            Music { name: sounds.music, now: 0.0 },
            AudioPlayer(handle.clone()),
            PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(0.0), ..default() },
        ));
    }
}

/// Nothing sounds on while another app is in front.
fn rest(mut life: MessageReader<AppLifecycle>, sinks: Query<&AudioSink>) {
    for change in life.read() {
        for sink in &sinks {
            match change {
                AppLifecycle::WillSuspend | AppLifecycle::Suspended => sink.pause(),
                AppLifecycle::WillResume | AppLifecycle::Running => sink.play(),
                AppLifecycle::Idle => {}
            }
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Sounds>().add_systems(Startup, start).add_systems(Update, (effects, music, rest));
}
