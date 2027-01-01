//! Tells Android how long a picture may take, and how long it took.
//!
//! The processor of a phone is as slow as it can afford to be, and judges that by how busy each of its threads is. In
//! this game none is ever busy for long: the game waits for the drawing, and that for the graphics chip. So everything
//! stays slow although the pictures come too late. An app may say so: Android calls that performance hints.
//!
//! The functions are looked up when the game starts, as they are missing before Android 13 (and everywhere else).

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use bevy::prelude::*;
use bevy::render::{Render, RenderApp, RenderSystems};

use crate::debug::kept;

/// Each of the two threads should be done after this many nanoseconds: a bit less than a picture is shown for.
pub const GOAL: i64 = 14_000_000;

/// Whether they are given.
pub static ON: AtomicBool = AtomicBool::new(true);
/// Whether the system takes them.
pub static TAKEN: AtomicBool = AtomicBool::new(false);
/// The thread of the game, and how long it took for the last picture.
static GAME: AtomicI32 = AtomicI32::new(0);
static TOOK: AtomicU64 = AtomicU64::new(0);

type Manager = unsafe extern "C" fn() -> *mut c_void;
type Create = unsafe extern "C" fn(*mut c_void, *const i32, usize, i64) -> *mut c_void;
type Report = unsafe extern "C" fn(*mut c_void, i64) -> c_int;
type Shut = unsafe extern "C" fn(*mut c_void);

/// What Android has for it.
#[derive(Clone, Copy)]
struct Api {
    manager: Manager,
    create: Create,
    report: Report,
    shut: Shut,
}

#[cfg(unix)]
fn api() -> Option<Api> {
    unsafe extern "C" {
        fn dlopen(name: *const c_char, how: c_int) -> *mut c_void;
        fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const NOW: c_int = 2;
    // SAFETY: both only look for a name. The library is part of Android and is never closed, and the types are those
    // of its header performance_hint.h.
    unsafe {
        let library = dlopen(c"libandroid.so".as_ptr(), NOW);
        if library.is_null() {
            return None;
        }
        let find = |name: &CStr| Some(dlsym(library, name.as_ptr())).filter(|f| !f.is_null());
        Some(Api {
            manager: std::mem::transmute::<*mut c_void, Manager>(find(c"APerformanceHint_getManager")?),
            create: std::mem::transmute::<*mut c_void, Create>(find(c"APerformanceHint_createSession")?),
            report: std::mem::transmute::<*mut c_void, Report>(find(c"APerformanceHint_reportActualWorkDuration")?),
            shut: std::mem::transmute::<*mut c_void, Shut>(find(c"APerformanceHint_closeSession")?),
        })
    }
}

#[cfg(not(unix))]
fn api() -> Option<Api> {
    None
}

/// The threads that work on the same pictures.
struct Session {
    api: Api,
    what: *mut c_void,
}

// SAFETY: it belongs to the game and not to a thread, and only one thread has it at a time.
unsafe impl Send for Session {}

impl Session {
    fn new(api: Api, threads: &[i32]) -> Option<Self> {
        // SAFETY: Android copies the numbers of the threads, and a session it gives out is good until it is closed.
        let what = unsafe {
            let manager = (api.manager)();
            if manager.is_null() {
                return None;
            }
            (api.create)(manager, threads.as_ptr(), threads.len(), GOAL)
        };
        (!what.is_null()).then_some(Self { api, what })
    }

    fn report(&self, took: u64) {
        // SAFETY: the session is open as long as `self` is there. (It takes no zero.)
        unsafe { (self.api.report)(self.what, took.max(1) as i64) };
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: nobody else has it.
        unsafe { (self.api.shut)(self.what) };
    }
}

/// The number of the thread this runs in.
fn me() -> i32 {
    let link = std::fs::read_link("/proc/thread-self").unwrap_or_default();
    link.file_name().and_then(|n| n.to_str()?.parse().ok()).unwrap_or_default()
}

/// Those that help both with their work.
fn helpers() -> Vec<i32> {
    let Ok(all) = std::fs::read_dir("/proc/self/task") else { return Vec::new() };
    let helps = |path: &std::path::Path| std::fs::read_to_string(path.join("comm")).is_ok_and(|n| n.starts_with("Compute"));
    all.flatten().filter(|t| helps(&t.path())).filter_map(|t| t.file_name().to_str()?.parse().ok()).collect()
}

fn game_begins(mut since: ResMut<Since>) {
    since.0 = Some(Instant::now());
}

fn game_ends(since: Res<Since>) {
    if GAME.load(Relaxed) == 0 {
        GAME.store(me(), Relaxed);
    }
    TOOK.store(since.0.map_or(0, |s| s.elapsed().as_nanos() as u64), Relaxed);
}

/// When the work on this picture began, and how long the driver had kept the thread by then.
#[derive(Resource, Default)]
struct Since(Option<Instant>, u64);

/// How long it was kept until there was a picture to draw on. That isn't work, unlike all the other waiting.
fn idle() -> u64 {
    kept()[..3].iter().sum()
}

fn drawing_begins(mut since: ResMut<Since>) {
    *since = Since(Some(Instant::now()), idle());
}

/// What the thread of the drawing keeps: what Android has for it, as soon as one has looked, and the session.
#[derive(Default)]
struct Talks {
    asked: bool,
    session: Option<Session>,
}

impl Talks {
    /// Opens a session the first time, and doesn't try again if there is none to be had.
    fn report(&mut self, api: impl FnOnce() -> Option<Api>, game: i32, took: u64) {
        if !self.asked {
            self.asked = true;
            let threads: Vec<i32> = [game, me()].into_iter().chain(helpers()).collect();
            self.session = api().and_then(|api| Session::new(api, &threads));
            TAKEN.store(self.session.is_some(), Relaxed);
            info!("the system takes hints for {} threads: {}", threads.len(), self.session.is_some());
        }
        self.session.iter().for_each(|s| s.report(took));
    }
}

fn drawing_ends(since: Res<Since>, mut talks: Local<Talks>) {
    let game = GAME.load(Relaxed);
    let (Some(begun), true) = (since.0, game != 0) else { return };
    if !ON.load(Relaxed) {
        *talks = Talks::default();
        return;
    }
    let took = (begun.elapsed().as_nanos() as u64).saturating_sub(idle() - since.1);
    talks.report(api, game, took.max(TOOK.load(Relaxed)));
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Since>().add_systems(First, game_begins).add_systems(Last, game_ends);
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        let systems = (drawing_begins.before(RenderSystems::ExtractCommands), drawing_ends.after(RenderSystems::PostCleanup));
        render.init_resource::<Since>().add_systems(Render, systems);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static THREADS: AtomicU64 = AtomicU64::new(0);
    static TOLD: AtomicU64 = AtomicU64::new(0);
    static OPEN: AtomicI32 = AtomicI32::new(0);

    unsafe extern "C" fn manager() -> *mut c_void {
        std::ptr::dangling_mut()
    }
    unsafe extern "C" fn none() -> *mut c_void {
        std::ptr::null_mut()
    }
    unsafe extern "C" fn create(_: *mut c_void, _: *const i32, many: usize, goal: i64) -> *mut c_void {
        assert_eq!(goal, GOAL);
        THREADS.store(many as u64, Relaxed);
        OPEN.fetch_add(1, Relaxed);
        std::ptr::dangling_mut()
    }
    unsafe extern "C" fn report(_: *mut c_void, took: i64) -> c_int {
        TOLD.store(took as u64, Relaxed);
        0
    }
    unsafe extern "C" fn shut(_: *mut c_void) {
        OPEN.fetch_sub(1, Relaxed);
    }

    #[test]
    fn android_is_told_how_long_each_picture_took() {
        let api = Api { manager, create, report, shut };
        let mut talks = Talks::default();
        talks.report(|| Some(api), 1, 20_000_000);
        talks.report(|| panic!("asked already"), 1, 0);
        assert!(THREADS.load(Relaxed) >= 2);
        assert_eq!((TOLD.load(Relaxed), OPEN.load(Relaxed)), (1, 1), "a zero is not allowed");
        drop(talks);
        assert_eq!(OPEN.load(Relaxed), 0);
    }

    #[test]
    fn without_the_functions_nothing_happens() {
        let mut talks = Talks::default();
        talks.report(|| Some(Api { manager: none, create, report, shut }), 1, 5);
        talks.report(|| panic!("asked already"), 1, 5);
        assert!(talks.session.is_none());
        #[cfg(not(target_os = "android"))]
        assert!(api().is_none());
    }
}
