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

use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::error::{BevyError, ErrorContext};
use bevy::ecs::schedule::{FixedBitSet, SingleThreadedExecutor, SystemExecutor, SystemSchedule};
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::battle::Battle;
use crate::save::Progress;
use crate::ui::*;

/// Measured for so many seconds at a time, so that the numbers can be read.
const SPAN: f32 = 1.0;
/// So many parts of the game are told, those that take the longest.
const MOST: usize = 18;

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

/// What the thread of the drawing tells of itself: how many microseconds it works for a frame, and the text.
#[derive(Resource, Clone, Default)]
struct Drawing(Arc<(AtomicU32, Mutex<String>)>);

fn draws(drawing: Res<Drawing>, mut worked: Local<Worked>, mut since: Local<Option<Instant>>) {
    worked.frames += 1;
    if since.get_or_insert_with(Instant::now).elapsed().as_secs_f32() < SPAN {
        return;
    }
    *since = Some(Instant::now());
    let parts = taken(worked.frames);
    let works = worked.each();
    drawing.0.0.store((works * 1000.0) as u32, Relaxed);
    if let Ok(mut told) = drawing.0.1.lock() {
        *told = format!("drawing: works {works:.1} ms, {}\n", core());
        for (took, name) in parts {
            let _ = writeln!(told, "{took:5.2}  {name}");
        }
    }
}

/// How many milliseconds the two threads worked for each of the last frames.
#[derive(Resource, Default)]
pub struct Pace {
    pub game: f32,
    pub drawing: f32,
}

#[derive(Component)]
struct Overlay;

fn start(mut commands: Commands, art: Res<Art>) {
    let node = Node { position_type: PositionType::Absolute, top: px(112), left: px(4), padding: UiRect::all(px(5)), ..default() };
    commands
        .spawn((Overlay, node, BackgroundColor(NIGHT.with_alpha(0.75)), GlobalZIndex(29), Visibility::Hidden, Pickable::IGNORE))
        .with_child(art.text("", 9.5, INK));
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
    overlay: Single<(&mut Visibility, &Children), With<Overlay>>,
    mut texts: Query<&mut Text>,
    (drawing, mut pace): (Res<Drawing>, ResMut<Pace>),
    (mut worked, mut seen): (Local<Worked>, Local<Seen>),
    battle: Option<Res<Battle>>,
    (meshes, things): (Query<&ViewVisibility, With<Mesh3d>>, Query<(), With<GlobalTransform>>),
    spans: Res<DiagnosticsStore>,
) {
    ON.store(progress.settings.debug, Relaxed);
    let (mut shown, children) = overlay.into_inner();
    shown.set_if_neq(if progress.settings.debug { Visibility::Inherited } else { Visibility::Hidden });
    worked.frames += 1;
    let now = time.delta_secs();
    *seen = Seen { frames: seen.frames + 1, time: seen.time + now, longest: seen.longest.max(now) };
    if seen.time < SPAN {
        return;
    }
    let Seen { frames, time, longest } = std::mem::take(&mut *seen);
    *pace = Pace { game: worked.each(), drawing: drawing.0.0.load(Relaxed) as f32 / 1000.0 };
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
    // (the steps of its work are told as paths, and some are inside others)
    let chip = spans.iter().filter_map(|d| Some((d.smoothed()? as f32, d.path().as_str().strip_suffix("/elapsed_gpu")?)));
    let mut chip: Vec<_> = chip.map(|(took, path)| (took, path.trim_start_matches("render/"))).filter(|p| !p.1.contains('/')).collect();
    chip.sort_by(|a, b| b.0.total_cmp(&a.0));
    if chip.is_empty() {
        let _ = writeln!(t, "\n(the graphics chip: after a restart of the game)");
    } else {
        let _ = writeln!(t, "\ngraphics chip: {:.1} ms", chip.iter().map(|c| c.0).sum::<f32>());
        for (took, name) in chip.iter().take(6) {
            let _ = writeln!(t, "{took:5.2}  {name}");
        }
    }
    if let Ok(told) = drawing.0.1.lock() {
        let _ = write!(t, "\n{told}");
    }
    let _ = writeln!(t, "\ngame: works {:.1} ms, {}", pace.game, core());
    for (took, name) in parts.iter().take(MOST) {
        let _ = writeln!(t, "{took:5.2}  {name}");
    }
    for child in children {
        if let Ok(mut text) = texts.get_mut(*child) {
            text.0 = t.trim_end().into();
        }
    }
}

pub fn plugin(app: &mut App) {
    let drawing = Drawing::default();
    app.insert_resource(drawing.clone()).init_resource::<Pace>().add_systems(Startup, start).add_systems(Update, tell);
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
            stage("gives orders to the chip").after(RenderSystems::Render).before(Cleanup),
        );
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
