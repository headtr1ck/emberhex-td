//! The game under test, and the finger that plays it.

use std::path::PathBuf;
use std::time::Duration;

use bevy::app::PluginGroupBuilder;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::time::TimeUpdateStrategy;
use bevy::ui::ComputedStackIndex;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent, WindowResized};
use bevy::winit::WinitPlugin;

use game3_sim::hex::Hex;

use crate::battle::Battle;
use crate::board::height;
use crate::menus::Nav;
use crate::save::Progress;
use crate::ui::{Act, Screen};

pub const FRAME: f32 = 1.0 / 60.0;

pub struct Game {
    pub app: App,
    pub save: PathBuf,
    /// How it ended, if it has.
    pub ended: Option<AppExit>,
}

/// The engine, but nothing that needs a screen.
fn engine() -> PluginGroupBuilder {
    let none = WgpuSettings { backends: None, ..default() };
    DefaultPlugins
        .build()
        .disable::<WinitPlugin>()
        .set(RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(none)), ..default() })
}

/// Something in the environment, set before the game begins.
pub fn set(name: &str, value: impl AsRef<std::ffi::OsStr>) {
    // SAFETY: nothing else runs yet in the process of this test
    unsafe { std::env::set_var(name, value) };
}

impl Game {
    /// With what was saved before; it waits until the menu is there.
    pub fn with(progress: &Progress) -> Self {
        let mut game = Self::loading(progress);
        game.until("the menu", |g| g.screen() == Screen::Menu && g.app.world().contains_resource::<Battle>());
        game
    }

    /// Before anything is loaded.
    pub fn loading(progress: &Progress) -> Self {
        let save = std::env::temp_dir().join(format!("emberhex-{}-{:?}.json", std::process::id(), std::thread::current().id()));
        std::fs::write(&save, serde_json::to_string(progress).unwrap()).unwrap();
        set("GAME3_SAVE", &save);
        if std::env::var_os("ALSA_CONFIG_PATH").is_none() {
            // no test is heard
            set("ALSA_CONFIG_PATH", "/dev/null");
        }
        let mut app = crate::app(engine());
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)));
        app.finish();
        app.cleanup();
        Self { app, save, ended: None }
    }

    pub fn new() -> Self {
        Self::with(&Progress::default())
    }

    pub fn frame(&mut self) {
        self.app.update();
        self.ended = self.ended.take().or_else(|| self.app.should_exit());
    }

    pub fn frames(&mut self, n: u32) {
        (0..n).for_each(|_| self.frame());
    }

    pub fn seconds(&mut self, n: f32) {
        self.frames((n / FRAME) as u32);
    }

    /// Goes on until it is so. The files are read in other threads, so this may take a while.
    pub fn until(&mut self, what: &str, so: impl Fn(&mut Self) -> bool) {
        let start = std::time::Instant::now();
        while !so(self) {
            assert!(start.elapsed() < Duration::from_secs(120), "{what} never came");
            self.frame();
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

    /// Where a button is, in units of the window. If there are two of them it is the one on top.
    pub fn place(&mut self, act: Act) -> Option<Vec2> {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Act, &ComputedNode, &UiGlobalTransform, &ComputedStackIndex)>();
        let found = all.iter(world).filter(|b| *b.0 == act && b.1.size().x > 0.0).max_by_key(|b| b.3.0)?;
        Some(found.2.translation * found.1.inverse_scale_factor() * world.resource::<UiScale>().0)
    }

    /// Where some words stand on the screen, in units of the window.
    pub fn word(&mut self, words: &str) -> Vec2 {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Text, &ComputedNode, &UiGlobalTransform)>();
        let found = all.iter(world).find(|(t, _, _)| t.0 == words);
        let (_, node, at) = found.unwrap_or_else(|| panic!("nowhere does it say {words}"));
        at.translation * node.inverse_scale_factor() * world.resource::<UiScale>().0
    }

    /// How many units of the window one of the interface is.
    pub fn scale(&self) -> f32 {
        self.get::<UiScale>().0
    }

    /// Where the middle of a hex is seen, in units of the window.
    pub fn on_screen(&mut self, hex: Hex) -> Vec2 {
        let up = height(self.get::<Battle>().sim.setup.map.cell(hex));
        let world = self.app.world_mut();
        let (camera, eye) = world.query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>().single(world).unwrap();
        camera.world_to_viewport(eye, crate::board::world(hex.centre(), up)).unwrap()
    }

    fn window(&mut self) -> Entity {
        let world = self.app.world_mut();
        world.query_filtered::<Entity, With<PrimaryWindow>>().single(world).unwrap()
    }

    pub fn size(&mut self, width: f32, height: f32) {
        let window = self.window();
        let world = self.app.world_mut();
        world.get_mut::<Window>(window).unwrap().resolution.set(width, height);
        world.write_message(WindowResized { window, width, height });
    }

    fn touch(&mut self, phase: TouchPhase, at: Vec2) {
        let window = self.window();
        let world = self.app.world_mut();
        let t = TouchInput { phase, position: at, window, force: None, id: 1 };
        world.write_message(t);
        world.write_message(WindowEvent::TouchInput(t));
        self.frame();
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

    /// Touches some words on the screen.
    pub fn press(&mut self, words: &str) {
        let at = self.word(words);
        self.tap_at(at);
    }

    /// Draws the list up until a button is in the middle of the screen, and touches it.
    pub fn find(&mut self, act: Act) {
        for _ in 0..12 {
            match self.place(act) {
                Some(at) if at.y > 760.0 => self.drag(Vec2::new(200.0, 600.0), Vec2::new(200.0, 330.0)),
                _ => break,
            }
        }
        self.tap(act);
    }

    pub fn key(&mut self, key_code: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let window = self.window();
            self.app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Escape,
                state,
                text: None,
                repeat: false,
                window,
            });
            self.frame();
        }
        self.frames(2);
    }

    /// The mouse goes there, without a button.
    pub fn point(&mut self, at: Vec2) {
        let window = self.window();
        let world = self.app.world_mut();
        world.get_mut::<Window>(window).unwrap().set_cursor_position(Some(at));
        world.write_message(WindowEvent::CursorMoved(CursorMoved { window, position: at, delta: None }));
        self.frames(2);
    }

    pub fn click_at(&mut self, at: Vec2) {
        self.point(at);
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let window = self.window();
            let input = MouseButtonInput { button: MouseButton::Left, state, window };
            self.app.world_mut().write_message(input);
            self.app.world_mut().write_message(WindowEvent::MouseButtonInput(input));
            self.frames(2);
        }
    }

    pub fn wheel(&mut self, y: f32) {
        let window = self.window();
        let turned = MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y, window, phase: TouchPhase::Moved };
        self.app.world_mut().write_message(WindowEvent::MouseWheel(turned));
        self.frames(2);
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
