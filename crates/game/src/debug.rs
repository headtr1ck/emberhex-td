//! What a picture costs, as text over the game: to find out on a phone why it isn't faster, as nobody can look
//! into it there from outside.
//!
//! The stopwatches are in three places: around each of the engine's schedules (`Timed`), between the stages of the
//! drawing, and in the large systems of the game (`part`). While the overlay is off they only look at a switch. The
//! engine could measure each single system itself (its feature `trace`), but is slower by a tenth even if it doesn't.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::upscaling::upscaling;
use bevy::core_pipeline::{Core2d, Core2dSystems, Core3d, Core3dSystems};
use bevy::diagnostic::{Diagnostic, DiagnosticsStore};
use bevy::ecs::error::{BevyError, ErrorContext};
use bevy::ecs::schedule::{FixedBitSet, SingleThreadedExecutor, SystemExecutor, SystemSchedule};
use bevy::prelude::*;
use bevy::render::diagnostic::{RecordDiagnostics, RenderDiagnosticsPlugin};
use bevy::render::renderer::{RenderContext, RenderGraph, RenderGraphSystems};
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::battle::Battle;
use crate::camera::COARSE;
use crate::menus::Nav;
use crate::save::{Progress, Settings};
use crate::ui::*;
use bevy::ui_render::ui_pass;

/// Measured for so many seconds at a time, so that the numbers can be read.
const SPAN: f32 = 1.0;
/// So many parts of the game are told, those that take the longest.
const MOST: usize = 8;
/// How large its letters are.
const SMALL: f32 = 9.5;

/// Whether anybody looks.
static ON: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// What the thread is in, each since when, and how long it was in others meanwhile.
    static INSIDE: RefCell<Vec<(Instant, u64)>> = const { RefCell::new(Vec::new()) };
    /// How many nanoseconds it was in each, and in nothing inside of it.
    static TIMES: RefCell<BTreeMap<&'static str, u64>> = const { RefCell::new(BTreeMap::new()) };
    /// When the last stage of the drawing ended.
    static STAGE: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn add(name: &'static str, took: u64) {
    TIMES.with_borrow_mut(|all| *all.entry(name).or_default() += took);
}

/// Measures until it is dropped.
pub struct Part(&'static str);

pub fn part(name: &'static str) -> Option<Part> {
    if !ON.load(Relaxed) {
        return None;
    }
    INSIDE.with_borrow_mut(|all| all.push((Instant::now(), 0)));
    Some(Part(name))
}

impl Drop for Part {
    fn drop(&mut self) {
        let Some((since, others)) = INSIDE.with_borrow_mut(|all| all.pop()) else { return };
        let took = since.elapsed().as_nanos() as u64;
        INSIDE.with_borrow_mut(|all| all.last_mut().into_iter().for_each(|outer| outer.1 += took));
        add(self.0, took.saturating_sub(others));
    }
}

/// Runs the systems of a schedule one after the other, and measures how long they take together.
pub struct Timed(pub &'static str, pub SingleThreadedExecutor);

impl SystemExecutor for Timed {
    fn init(&mut self, schedule: &SystemSchedule) {
        self.1.init(schedule);
    }

    fn run(&mut self, all: &mut SystemSchedule, world: &mut World, skip: Option<&FixedBitSet>, error: fn(BevyError, ErrorContext)) {
        let _part = part(self.0);
        self.1.run(all, world, skip, error);
    }

    fn set_apply_final_deferred(&mut self, value: bool) {
        self.1.set_apply_final_deferred(value);
    }
}

/// Ends a stage of the drawing.
fn stage(name: &'static str) -> impl FnMut() {
    move || {
        if ON.load(Relaxed) {
            let now = Instant::now();
            if let Some(since) = STAGE.replace(Some(now)) {
                add(name, (now - since).as_nanos() as u64);
            }
        }
    }
}

/// Around steps of the graphics chip that the engine measures from within. There a phone can't: it collects all of a step
/// before it begins to draw.
fn opens(name: &'static str) -> impl FnMut(RenderContext) {
    move |mut ctx| {
        if let Some(recorder) = ctx.diagnostic_recorder() {
            recorder.begin_time_span(ctx.command_encoder(), name.into());
        }
    }
}

fn closes(mut ctx: RenderContext) {
    if let Some(recorder) = ctx.diagnostic_recorder() {
        recorder.end_time_span(ctx.command_encoder());
    }
}

/// Takes what was measured since the last time: how long the thread was in each part for a frame, the longest first.
fn taken(frames: u32) -> Vec<(f32, &'static str)> {
    let all = TIMES.with_borrow_mut(std::mem::take);
    let mut all: Vec<_> = all.into_iter().map(|(name, took)| (took as f32 / 1e6 / frames.max(1) as f32, name)).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all
}

/// How long a thread has worked since the last time it was asked. To wait isn't to work.
#[derive(Default)]
struct Worked {
    before: u64,
    frames: u32,
}

impl Worked {
    /// In milliseconds for each frame. Only Linux and Android know it.
    fn each(&mut self) -> f32 {
        let all = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
        let all: u64 = all.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or_default();
        let each = all.saturating_sub(self.before) as f32 / 1e6 / self.frames.max(1) as f32;
        *self = Self { before: all, frames: 0 };
        each
    }
}

/// On which core of the processor the thread runs now, and how fast that is, if one may know.
fn core() -> String {
    let about = std::fs::read_to_string("/proc/thread-self/stat").unwrap_or_default();
    let Some(core) = about.rsplit(')').next().and_then(|a| a.split_whitespace().nth(36)) else { return String::new() };
    let speed = |what: &str| {
        let told = std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{core}/cpufreq/{what}")).ok()?;
        Some(format!("{:.1}", told.trim().parse::<f32>().ok()? / 1e6))
    };
    let (now, most) = (speed("scaling_cur_freq"), speed("cpuinfo_max_freq"));
    let unknown = || "?".to_string();
    format!("core {core}, {} of {} GHz", now.unwrap_or_else(unknown), most.unwrap_or_else(unknown))
}

/// How many nanoseconds the driver of the graphics chip has kept the thread of the drawing so far: see `KEPT`.
pub fn kept() -> [u64; 5] {
    #[cfg(any(target_os = "android", target_os = "linux"))]
    return wgpu_hal::vulkan::KEPT.each_ref().map(|k| k.load(Relaxed));
    #[cfg(not(any(target_os = "android", target_os = "linux")))]
    [0; 5]
}

const KEEPS: [&str; 5] = ["the picture before", "a free picture", "the screen", "taking orders", "showing it"];

/// How long the threads have worked that aren't ours to name: helpers, and those of the driver.
fn others(before: &mut BTreeMap<String, u64>, frames: u32) -> String {
    let mut all: Vec<(f32, String)> = Vec::new();
    let mut now = BTreeMap::new();
    for thread in std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten() {
        let read = |what: &str| std::fs::read_to_string(thread.path().join(what)).unwrap_or_default();
        let works = read("schedstat").split(' ').next().and_then(|n| n.parse().ok()).unwrap_or_default();
        let id = thread.file_name().to_string_lossy().into_owned();
        let took = before.get(&id).map_or(0, |b| works - b.min(&works));
        now.insert(id, works);
        all.push((took as f32 / 1e6 / frames.max(1) as f32, read("comm").trim().into()));
    }
    *before = now;
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.iter().filter(|a| a.0 >= 0.05).take(7).fold(String::new(), |mut t, (took, name)| {
        let _ = writeln!(t, "{took:5.2}  {name}");
        t
    })
}

/// What the thread of the drawing tells of itself: how many microseconds it works for a frame and is
/// kept by the driver, and the text.
#[derive(Resource, Clone, Default)]
struct Drawing(Arc<(AtomicU32, AtomicU32, Mutex<String>)>);

fn draws(drawing: Res<Drawing>, mut worked: Local<Worked>, mut since: Local<Option<Instant>>, mut before: Local<[u64; 5]>) {
    worked.frames += 1;
    if since.get_or_insert_with(Instant::now).elapsed().as_secs_f32() < SPAN {
        return;
    }
    *since = Some(Instant::now());
    let parts = taken(worked.frames);
    let (now, frames) = (kept(), worked.frames);
    let keeps: [f32; 5] = std::array::from_fn(|k| (now[k] - before[k]) as f32 / 1e6 / frames as f32);
    *before = now;
    drawing.0.1.store((keeps.iter().sum::<f32>() * 1000.0) as u32, Relaxed);
    let works = worked.each();
    drawing.0.0.store((works * 1000.0) as u32, Relaxed);
    if let Ok(mut told) = drawing.0.2.lock() {
        *told = format!("drawing: works {works:.1} ms, {}\n", core());
        for (took, name) in parts {
            let _ = writeln!(told, "{took:5.2}  {name}");
        }
        let _ = writeln!(told, "the driver keeps it for:");
        for (took, name) in keeps.iter().zip(KEEPS) {
            let _ = writeln!(told, "{took:5.2}  {name}");
        }
    }
}

/// How many milliseconds the two threads worked for each of the last frames, the driver kept the drawing, and the chip
/// worked.
#[derive(Resource, Default, Clone, Copy)]
pub struct Pace {
    pub game: f32,
    pub drawing: f32,
    kept: f32,
    chip: f32,
}

/// What is different while the game compares. Otherwise nothing is.
#[derive(Resource, PartialEq)]
pub struct Trial {
    /// So many pixels wide is a small picture.
    pub width: u32,
    /// Whether anything of the field is drawn.
    field: bool,
}

impl Default for Trial {
    fn default() -> Self {
        Self { width: COARSE, field: true }
    }
}

/// One after the other, in the same still picture: what does it cost?
type Try = (&'static str, fn(&mut Settings, &mut Trial));
pub const TRIES: [Try; 9] = [
    ("as it is", |_, _| {}),
    ("no smooth edges", |s, _| s.smooth = false),
    ("no glow", |s, _| s.glow = false),
    ("no shadows", |s, _| s.shadows = false),
    ("small picture", |s, _| s.fine = false),
    ("tiny picture", |_, t| t.width = COARSE / 2),
    ("small, and all of it off", |s, _| (s.glow, s.shadows, s.smooth, s.fine) = (false, false, false, false)),
    ("nothing on the field", |_, t| t.field = false),
    ("as it is, again", |_, _| {}),
];
/// So many seconds each of it gets to settle, and is measured.
const SETTLE: f32 = 2.0;
const MEASURE: f32 = 2.5;

/// Goes through all of `TRIES` while the fight is paused.
#[derive(Resource, Default)]
pub struct Compare {
    /// The settings of the player, as long as it runs.
    before: Option<Settings>,
    at: usize,
    time: f32,
    frames: u32,
    told: String,
}

impl Compare {
    pub fn start(&mut self, settings: &Settings) {
        if self.before.is_none() {
            *self = Self { before: Some(settings.clone()), ..default() };
        }
    }
}

fn compare(
    (time, battle, nav): (Res<Time<Real>>, Option<Res<Battle>>, Res<Nav>),
    (mut all, mut progress, mut trial): (ResMut<Compare>, ResMut<Progress>, ResMut<Trial>),
    pace: Res<Pace>,
) {
    let still = nav.screen == Screen::Battle && battle.is_some_and(|b| b.paused);
    let Some(before) = all.before.clone() else {
        if !still && !all.told.is_empty() {
            all.told.clear();
        }
        return;
    };
    let after = if all.time >= SETTLE + MEASURE {
        let each = 1000.0 * (all.time - SETTLE) / all.frames.max(1) as f32;
        let Pace { game, drawing, kept, chip } = *pace;
        let line =
            format!("{each:4.1} ms: {}\n      chip {chip:.1}, game {game:.1}, drawing {drawing:.1}, kept {kept:.1}\n", TRIES[all.at].0);
        all.told += &line;
        (all.at, all.time, all.frames) = (all.at + 1, 0.0, 0);
        true
    } else {
        all.time == 0.0
    };
    if !still || all.at == TRIES.len() {
        (progress.settings, *trial, all.before) = (before, Trial::default(), None);
        return;
    }
    if after {
        let (mut settings, mut other) = (before, Trial::default());
        TRIES[all.at].1(&mut settings, &mut other);
        (progress.settings, *trial) = (settings, other);
    }
    if all.time >= SETTLE {
        all.frames += 1;
    }
    all.time += time.delta_secs();
}

/// On the button that starts it: how far it is.
#[derive(Component)]
pub struct Counts;

fn counts(all: Res<Compare>, mut words: Query<&mut Text, With<Counts>>) {
    for mut text in &mut words {
        let runs = all.before.as_ref().map(|_| format!("COMPARING {} OF {}", (all.at + 1).min(TRIES.len()), TRIES.len()));
        text.set_if_neq(Text(runs.unwrap_or_else(|| if all.told.is_empty() { "COMPARE SPEED" } else { "COMPARE AGAIN" }.into())));
    }
}

/// What of it isn't a setting.
fn tries(mut commands: Commands, trial: Res<Trial>, camera: Single<Entity, With<Camera3d>>) {
    if trial.is_changed() {
        commands.entity(*camera).insert(if trial.field { RenderLayers::default() } else { RenderLayers::layer(7) });
    }
}

#[derive(Component)]
struct Overlay;

fn start(mut commands: Commands, art: Res<Art>) {
    let node = Node { position_type: PositionType::Absolute, left: px(4), padding: UiRect::all(px(5)), ..default() };
    commands
        .spawn((
            Overlay,
            Below::Top(112.0),
            node,
            BackgroundColor(NIGHT.with_alpha(0.75)),
            GlobalZIndex(29),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_child(art.text("", SMALL, INK));
}

/// What was seen of the frames since the text was last written.
#[derive(Default)]
struct Seen {
    frames: u32,
    time: f32,
    longest: f32,
}

fn tell(
    time: Res<Time<Real>>,
    progress: Res<Progress>,
    overlay: Single<(&mut Visibility, &mut BackgroundColor, &Children), With<Overlay>>,
    mut texts: Query<(&mut Text, &mut TextFont), Without<Counts>>,
    (drawing, mut pace): (Res<Drawing>, ResMut<Pace>),
    (mut worked, mut seen): (Local<Worked>, Local<Seen>),
    battle: Option<Res<Battle>>,
    (meshes, things): (Query<&ViewVisibility, With<Mesh3d>>, Query<(), With<GlobalTransform>>),
    (spans, compared): (Res<DiagnosticsStore>, Res<Compare>),
    mut before: Local<BTreeMap<String, u64>>,
) {
    ON.store(progress.settings.debug, Relaxed);
    let (mut shown, mut ground, children) = overlay.into_inner();
    shown.set_if_neq(if progress.settings.debug { Visibility::Inherited } else { Visibility::Hidden });
    worked.frames += 1;
    let now = time.delta_secs();
    *seen = Seen { frames: seen.frames + 1, time: seen.time + now, longest: seen.longest.max(now) };
    if seen.time < SPAN {
        return;
    }
    let Seen { frames, time, longest } = std::mem::take(&mut *seen);
    // (the steps of its work are told as paths, and some are inside others; old ones are of what isn't drawn any more)
    let fresh = |d: &&Diagnostic| d.measurement().is_some_and(|m| m.time.elapsed().as_secs_f32() < SPAN);
    let chip = spans.iter().filter(fresh).filter_map(|d| Some((d.average()? as f32, d.path().as_str().strip_suffix("/elapsed_gpu")?)));
    let mut chip: Vec<_> = chip.map(|(took, path)| (took, path.trim_start_matches("render/"))).filter(|p| !p.1.contains('/')).collect();
    chip.sort_by(|a, b| b.0.total_cmp(&a.0));
    let tell = |k: &AtomicU32| k.load(Relaxed) as f32 / 1000.0;
    *pace = Pace { game: worked.each(), drawing: tell(&drawing.0.0), kept: tell(&drawing.0.1), chip: chip.iter().map(|c| c.0).sum() };
    let parts = taken(frames);
    if !progress.settings.debug {
        return;
    }
    let each = 1000.0 * time / frames as f32;
    let mut t = format!("{:.0} FPS: {each:.1} ms each, the longest {:.0} ms\n", 1000.0 / each, 1000.0 * longest);
    if let Some(b) = battle {
        let _ = write!(t, "{} creatures, {} towers, ", b.sim.creatures.len(), b.sim.towers.len());
    }
    let drawn = meshes.iter().filter(|m| m.get()).count();
    let _ = writeln!(t, "{drawn} of {} meshes drawn, {} things", meshes.iter().len(), things.iter().len());
    let Settings { glow, shadows, smooth, fine, .. } = progress.settings;
    let on = [(glow, "glow"), (shadows, "shadows"), (smooth, "smooth edges"), (fine, "full resolution")];
    let on: Vec<_> = on.iter().filter(|o| o.0).map(|o| o.1).collect();
    let _ = writeln!(t, "on: {}", on.join(", "));
    if chip.is_empty() {
        let _ = writeln!(t, "\n(the graphics chip: after a restart of the game)");
    } else {
        let _ = writeln!(t, "\ngraphics chip: {:.1} ms", pace.chip);
        for (took, name) in chip.iter().take(6) {
            let _ = writeln!(t, "{took:5.2}  {name}");
        }
    }
    if let Ok(told) = drawing.0.2.lock() {
        let _ = write!(t, "\n{told}");
    }
    let _ = writeln!(t, "\ngame: works {:.1} ms, {}", pace.game, core());
    for (took, name) in parts.iter().take(MOST) {
        let _ = writeln!(t, "{took:5.2}  {name}");
    }
    let _ = write!(t, "\nall threads:\n{}", others(&mut before, frames));
    let compares = compared.before.is_some() || !compared.told.is_empty();
    // (the sheet of the pause is behind it then)
    ground.0 = NIGHT.with_alpha(if compares { 0.95 } else { 0.75 });
    if compares {
        let goes = TRIES.get(compared.at).map_or("Done.".into(), |next| format!("Now: {} ...\nIt takes 40 seconds, don't resume.", next.0));
        t = format!("WHAT EACH PICTURE TAKES\n\n{}\n{goes}", compared.told);
    }
    for child in children {
        if let Ok((mut text, mut font)) = texts.get_mut(*child) {
            font.font_size = FontSize::Px(if compares { 12.5 } else { SMALL });
            text.0 = t.trim_end().into();
        }
    }
}

pub fn plugin(app: &mut App) {
    let drawing = Drawing::default();
    app.insert_resource(drawing.clone()).init_resource::<Pace>().init_resource::<Trial>().init_resource::<Compare>();
    app.add_systems(Startup, start).add_systems(Update, (compare, tries, counts, tell).chain());
    if app.world().resource::<Progress>().settings.debug && !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        use RenderSystems::{Cleanup, CreateViews, ExtractCommands, PhaseSort, Prepare, PrepareMeshes, PrepareViews, Queue, Specialize};
        let stages = (
            // (since the end of the last frame: it also waits for the game to hand over the next)
            stage("waits for the game").before(ExtractCommands),
            stage("takes over").after(ExtractCommands).before(PrepareMeshes),
            stage("sends meshes").after(PrepareMeshes).before(CreateViews),
            stage("looks at materials").after(Specialize).before(PrepareViews),
            stage("WAITS FOR CHIP OR SCREEN").after(PrepareViews).before(Queue),
            stage("sorts").after(PhaseSort).before(Prepare),
            stage("sends places and bones").after(Prepare).before(RenderSystems::Render),
            stage("shows the picture").after(RenderSystems::Render).before(Cleanup),
        );
        // (and these are inside of `Render`)
        let orders = (
            stage("writes orders").after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit),
            stage("finishes and hands over orders").after(RenderGraphSystems::Submit).before(RenderGraphSystems::Finish),
        );
        render.add_systems(RenderGraph, orders);
        let (begin, end) = (Core3dSystems::MainPass, Core3dSystems::EarlyPostProcess);
        render.add_systems(Core3d, (opens("scene").after(Core3dSystems::Prepass).before(begin.clone()), closes.after(begin).before(end)));
        let interface = || (opens("interface").before(ui_pass), closes.after(ui_pass).before(upscaling));
        render.add_systems(Core3d, interface().after(Core3dSystems::PostProcess));
        render.add_systems(Core2d, interface().after(Core2dSystems::PostProcess));
        render.insert_resource(drawing).add_systems(Render, stages).add_systems(Render, draws.in_set(Cleanup));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_does_not_count_what_is_inside_of_it() {
        let sleep = |n| std::thread::sleep(std::time::Duration::from_millis(n));
        assert!(part("nobody looks").is_none());
        ON.store(true, Relaxed);
        {
            let _outer = part("outer");
            sleep(4);
            let _inner = part("inner");
            sleep(20);
        }
        let times = taken(2);
        assert!(times[0].1 == "inner" && times[0].0 >= 10.0, "{times:?}");
        assert!(times[1].1 == "outer" && (2.0..10.0).contains(&times[1].0), "{times:?}");
        assert!(taken(1).is_empty());
    }
}
