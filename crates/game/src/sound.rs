//! Sounds and music.

use std::collections::HashMap;

use bevy::audio::{PlaybackMode, Volume};
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use crate::save::Progress;

/// Every sound, how loud it is among the others, and how soon it may come again, in seconds.
const SOUNDS: [(&str, f32, f32); 34] = [
    ("tap", 0.6, 0.03),
    ("open", 0.6, 0.05),
    ("refuse", 0.7, 0.1),
    ("build", 0.9, 0.05),
    ("upgrade", 0.8, 0.05),
    ("sell", 0.8, 0.05),
    ("pulse", 0.32, 0.07),
    ("mortar", 0.7, 0.09),
    ("burst", 0.65, 0.07),
    ("burst_big", 0.8, 0.15),
    ("flak", 0.45, 0.08),
    ("rail", 0.75, 0.1),
    ("tesla", 0.6, 0.1),
    ("rocket", 0.5, 0.08),
    ("glob", 0.6, 0.1),
    ("freeze", 0.7, 0.2),
    ("lay", 0.5, 0.1),
    ("drone", 0.3, 0.07),
    ("beam", 0.45, 0.42),
    ("flame", 0.5, 0.42),
    ("die", 0.4, 0.06),
    ("die_big", 1.0, 0.3),
    ("leak", 0.9, 0.25),
    ("horn", 0.7, 0.5),
    ("boss", 1.0, 1.0),
    ("stamp", 1.0, 0.3),
    ("lance_call", 0.8, 0.3),
    ("lance", 1.0, 0.3),
    ("stasis", 0.9, 0.3),
    ("surge", 0.9, 0.3),
    ("aegis", 0.9, 0.3),
    ("ward", 0.7, 0.15),
    ("win", 1.0, 1.0),
    ("lose", 1.0, 1.0),
];

#[derive(Resource, Default)]
pub struct Sounds {
    handles: HashMap<&'static str, Handle<AudioSource>>,
    last: HashMap<&'static str, f32>,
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
struct Music {
    name: &'static str,
    now: f32,
}

fn start(mut sounds: ResMut<Sounds>, assets: Res<AssetServer>) {
    for (name, loud, _) in SOUNDS {
        if loud > 0.0 {
            sounds.handles.insert(name, assets.load(format!("sounds/{name}.ogg")));
        }
    }
    for name in ["menu", "field", "deep", "boss_music"] {
        sounds.handles.insert(name, assets.load(format!("sounds/{name}.ogg")));
    }
}

fn effects(mut commands: Commands, mut sounds: ResMut<Sounds>, playing: Query<&Effect>, progress: Res<Progress>, time: Res<Time<Real>>) {
    let mut room = 20usize.saturating_sub(playing.iter().count());
    let volume = f32::from(progress.settings.sound) / 10.0;
    for name in std::mem::take(&mut sounds.wanted) {
        let Some((_, loud, gap)) = SOUNDS.iter().find(|s| s.0 == name) else { continue };
        let now = time.elapsed_secs();
        if room == 0 || volume == 0.0 || sounds.last.get(name).is_some_and(|t| now - t < *gap) {
            continue;
        }
        let Some(handle) = sounds.handles.get(name) else { continue };
        // never quite the same twice
        let pitch = 0.94 + 0.12 * ((now * 7919.0).fract());
        commands.spawn((
            Effect,
            AudioPlayer(handle.clone()),
            PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(volume * loud), speed: pitch, ..default() },
        ));
        sounds.last.insert(name, now);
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
        music.now = (music.now + time.delta_secs() * if wanted { 0.7 } else { -0.9 }).clamp(0.0, 1.0);
        if !wanted && music.now <= 0.0 {
            commands.entity(entity).try_despawn();
        } else if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(volume * music.now));
        }
    }
    if !there && let Some(handle) = sounds.handles.get(sounds.music) {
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
