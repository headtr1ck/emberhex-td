//! What has to be done for particular devices, and what is kept when the game dies.

use std::collections::VecDeque;
use std::fmt::{Debug, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

use bevy::app::{SubApp, TaskPoolOptions, TaskPoolPlugin};
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::light::cluster::GlobalClusterSettings;
use bevy::log::LogPlugin;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::{Event, Subscriber};
use bevy::log::tracing_subscriber::Layer;
use bevy::log::tracing_subscriber::layer::Context;
use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems, init_gpu_resource};

use crate::debug::Timed;

/// Keeps the engine from preparing its meshes with compute shaders.
///
/// On every start Bevy compiles shaders for culling what is hidden, used or not. They hand a texture
/// to a function, and the driver of the Mali chips in Pixel phones dies while it compiles that
/// (<https://github.com/gfx-rs/wgpu/issues/10186>). There is little to cull here anyway. `GAME3_PLAIN`
/// does the same on the desktop, to try it out.
///
/// It must be added between the renderer and the materials: those look at the setting in `finish`.
pub struct PlainMeshes;

fn plain(mut commands: Commands) {
    commands.insert_resource(GpuPreprocessingSupport { max_supported_mode: GpuPreprocessingMode::None });
}

/// On Android the engine sorts lamps into parts of the picture without the graphics chip.
fn by_hand(mut clusters: ResMut<GlobalClusterSettings>) {
    clusters.gpu_clustering = None;
}

impl Plugin for PlainMeshes {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        if !cfg!(target_os = "android") && std::env::var_os("GAME3_PLAIN").is_none() {
            return;
        }
        app.add_systems(PreStartup, by_hand.run_if(resource_exists::<GlobalClusterSettings>));
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render
            .insert_resource(GpuPreprocessingSupport { max_supported_mode: GpuPreprocessingMode::None })
            // the renderer asks the device again whenever it starts
            .add_systems(RenderStartup, plain.after(init_gpu_resource::<GpuPreprocessingSupport>));
    }
}

/// How many shaders are still being made ready by the driver: what needs them isn't drawn until then. Nobody else
/// tells the game, and on a phone the first start takes seconds for it.
#[derive(Resource, Clone, Default)]
pub struct Shaders(Arc<AtomicUsize>);

impl Shaders {
    pub fn waiting(&self) -> usize {
        self.0.load(Relaxed)
    }
}

fn count_shaders(cache: Res<PipelineCache>, shaders: Res<Shaders>) {
    shaders.0.store(cache.waiting_pipelines().count(), Relaxed);
}

pub fn shaders(app: &mut App) {
    let shaders = Shaders::default();
    app.insert_resource(shaders.clone());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(shaders).add_systems(Render, count_shaders.in_set(RenderSystems::Cleanup));
    }
}

/// How many threads help with the bones of creatures and other work on many things at once.
const HELPERS: usize = 2;

/// Few threads: a frame of this game is hundreds of tiny tasks, and to hand each to another core costs
/// more than to do it. On a phone it also keeps the slow cores out of what the fast ones wait for.
pub fn threads() -> TaskPoolPlugin {
    let mut all = TaskPoolOptions::default();
    all.compute.min_threads = HELPERS;
    all.compute.max_threads = HELPERS;
    TaskPoolPlugin { task_pool_options: all }
}

/// For the same reason the systems of a frame run one after the other. The game and its drawing still
/// have a thread each. In a fight that takes 6.6 ms of the processor for each frame instead of 16.
///
/// It is for the schedules that are there, so it comes after all plugins.
pub fn one_after_the_other(app: &mut App) {
    let single = |app: &mut SubApp, draws: bool| {
        for (label, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
            let name = match format!("{label:?}").as_str() {
                "Update" => "the rest of the game".into(),
                "ExtractSchedule" => "hands over to the drawing".into(),
                // (its stages are measured one by one)
                _ if draws => {
                    schedule.set_executor(SingleThreadedExecutor::new());
                    continue;
                }
                other => format!("engine: {other}"),
            };
            // (there are a few dozen of them, once)
            schedule.set_executor(Timed(name.leak(), SingleThreadedExecutor::new()));
        }
    };
    single(app.main_mut(), false);
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        single(drawing, true);
    }
}

/// The last things that were logged, for the report.
static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
const LINES: usize = 60;

struct Keep;

struct Words(String);

impl Visit for Words {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?} {}", self.0);
        } else if !field.name().starts_with("log.") {
            let _ = write!(self.0, "{}={value:?} ", field.name());
        }
    }
}

impl<S: Subscriber> Layer<S> for Keep {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let mut words = Words(String::new());
        event.record(&mut words);
        let line = format!("{} {}: {}", event.metadata().level(), event.metadata().target(), words.0.trim_end());
        if let Ok(mut recent) = RECENT.lock() {
            // the same complaint each frame says no more than one
            if recent.back() != Some(&line) {
                recent.push_back(line);
            }
            while recent.len() > LINES {
                recent.pop_front();
            }
        }
    }
}

pub fn log() -> LogPlugin {
    LogPlugin { custom_layer: |_| Some(Box::new(Keep)), ..default() }
}

/// Where the reason is written if the game gives up. `MainActivity` shows it at the next start.
fn trouble() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join("trouble.txt"))
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::var_os("GAME3_TROUBLE").map(Into::into)
    }
}

/// One trouble often makes another: the first comes first, and not more than a few are kept.
fn note(path: &Path, what: &str) {
    let mut all = std::fs::read_to_string(path).unwrap_or_default();
    if all.len() > 20_000 {
        return;
    }
    let recent: Vec<String> = RECENT.lock().map(|mut r| r.drain(..).collect()).unwrap_or_default();
    let _ = write!(all, "{what}\n\nlast in the log:\n{}\n\n", recent.join("\n"));
    let _ = std::fs::write(path, all);
}

/// Runs the game, and keeps the reason if it ends in any other way than it should.
pub fn watch(game: impl FnOnce() -> AppExit) {
    let Some(path) = trouble() else {
        game();
        return;
    };
    let usual = std::panic::take_hook();
    let at = path.clone();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let trace = std::backtrace::Backtrace::force_capture().to_string();
        let trace: Vec<&str> = trace.lines().take(80).collect();
        note(&at, &format!("panic in {}: {info}\n{}", thread.name().unwrap_or("a thread"), trace.join("\n")));
        usual(info);
    }));
    if let AppExit::Error(code) = game() {
        note(&path, &format!("the game gave up, code {code}"));
    }
}
