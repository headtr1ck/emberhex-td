//! The game under test, and the finger that plays it.

use std::path::PathBuf;
use std::time::Duration;

use bevy::app::PluginGroupBuilder;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowEvent};
use bevy::winit::WinitPlugin;

use crate::battle::Battle;
use crate::menus::Nav;
use crate::save::Progress;
use crate::ui::{Act, Screen};

pub const FRAME: f32 = 1.0 / 60.0;

pub struct Game {
    pub app: App,
    pub save: PathBuf,
}

/// The engine, but nothing that needs a screen.
fn engine() -> PluginGroupBuilder {
    let none = WgpuSettings { backends: None, ..default() };
    DefaultPlugins
        .build()
        .disable::<WinitPlugin>()
        .set(RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(none)), ..default() })
}

impl Game {
    /// With what was saved before; it waits until the menu is there.
    pub fn with(progress: &Progress) -> Self {
        let save = std::env::temp_dir().join(format!("emberhex-{}-{:?}.json", std::process::id(), std::thread::current().id()));
        std::fs::write(&save, serde_json::to_string(progress).unwrap()).unwrap();
        // SAFETY: nothing else runs yet in the process of this test
        unsafe { std::env::set_var("GAME3_SAVE", &save) };
        let mut app = crate::app(engine());
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)));
        app.finish();
        app.cleanup();
        let mut game = Self { app, save };
        game.until("the menu", |g| g.screen() == Screen::Menu && g.app.world().contains_resource::<Battle>());
        game
    }

    pub fn new() -> Self {
        Self::with(&Progress::default())
    }

    pub fn frames(&mut self, n: u32) {
        (0..n).for_each(|_| self.app.update());
    }

    pub fn seconds(&mut self, n: f32) {
        self.frames((n / FRAME) as u32);
    }

    /// Goes on until it is so. The files are read in other threads, so this may take a while.
    pub fn until(&mut self, what: &str, so: impl Fn(&mut Self) -> bool) {
        let start = std::time::Instant::now();
        while !so(self) {
            assert!(start.elapsed() < Duration::from_secs(120), "{what} never came");
            self.app.update();
        }
    }

    pub fn get<R: Resource>(&self) -> &R {
        self.app.world().resource::<R>()
    }

    pub fn change<R: Resource<Mutability = bevy::ecs::component::Mutable>>(&mut self) -> Mut<'_, R> {
        self.app.world_mut().resource_mut::<R>()
    }

    pub fn screen(&self) -> Screen {
        self.get::<Nav>().screen
    }

    /// All words on the screen.
    pub fn words(&mut self) -> String {
        let world = self.app.world_mut();
        let all: Vec<String> = world.query::<&Text>().iter(world).map(|t| t.0.clone()).collect();
        all.join("\n")
    }

    /// Where a button is, in units of the window.
    pub fn place(&mut self, act: Act) -> Option<Vec2> {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Act, &ComputedNode, &UiGlobalTransform)>();
        let found = all.iter(world).find(|(a, n, _)| **a == act && n.size().x > 0.0)?;
        Some(found.2.translation * found.1.inverse_scale_factor() * world.resource::<UiScale>().0)
    }

    fn touch(&mut self, phase: TouchPhase, at: Vec2) {
        let world = self.app.world_mut();
        let window = world.query_filtered::<Entity, With<PrimaryWindow>>().single(world).unwrap();
        let t = TouchInput { phase, position: at, window, force: None, id: 1 };
        world.write_message(t);
        world.write_message(WindowEvent::TouchInput(t));
        self.app.update();
    }

    /// From one place to another in a few steps, in units of the window.
    pub fn drag(&mut self, from: Vec2, to: Vec2) {
        self.touch(TouchPhase::Started, from);
        for n in 1..=6 {
            self.touch(TouchPhase::Moved, from.lerp(to, n as f32 / 6.0));
        }
        self.touch(TouchPhase::Ended, to);
        self.frames(3);
    }

    pub fn tap_at(&mut self, at: Vec2) {
        self.touch(TouchPhase::Started, at);
        self.frames(2);
        self.touch(TouchPhase::Ended, at);
        self.frames(3);
    }

    /// Touches a button where it stands on the screen.
    pub fn tap(&mut self, act: Act) {
        let Some(at) = self.place(act) else { panic!("no button for {act:?} on {:?}:\n{}", self.screen(), self.words()) };
        self.tap_at(at);
    }

    /// What is on the disk.
    pub fn saved(&self) -> Progress {
        serde_json::from_str(&std::fs::read_to_string(&self.save).unwrap()).unwrap()
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.save);
    }
}

/// Someone who has won so many levels, with three stars each, and heard every talk.
pub fn veteran(won: usize) -> Progress {
    Progress { stars: vec![3; won], cinders: 10_000, heard: (0..crate::story::NOTES.len()).collect(), ..default() }
}
