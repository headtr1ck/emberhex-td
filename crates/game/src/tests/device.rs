use std::panic::{AssertUnwindSafe, catch_unwind};

use bevy::app::{Plugin, SubApp};
use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::{RenderApp, RenderStartup};

use super::game::*;
use crate::device::{PlainMeshes, watch};

#[test]
fn the_reason_of_a_fall_is_kept() {
    let file = std::env::temp_dir().join(format!("emberhex-trouble-{}.txt", std::process::id()));
    let told = || std::fs::read_to_string(&file).unwrap_or_default();
    // without a place for it the game just runs
    let mut ran = false;
    watch(|| {
        ran = true;
        AppExit::Success
    });
    assert!(ran);
    set("GAME3_TROUBLE", &file);
    watch(|| AppExit::Success);
    assert_eq!(told(), "");
    watch(|| AppExit::from_code(7));
    assert!(told().contains("the game gave up, code 7"), "{}", told());
    let fell = catch_unwind(AssertUnwindSafe(|| watch(|| panic!("the drill is stuck"))));
    assert!(fell.is_err());
    assert!(told().contains("the drill is stuck"), "{}", told());
    // the first troubles are the ones that count
    std::fs::write(&file, "x".repeat(20_001)).unwrap();
    watch(|| AppExit::from_code(9));
    assert!(!told().contains("code 9"));
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn the_last_words_of_the_log_are_in_the_report() {
    let file = std::env::temp_dir().join(format!("emberhex-trouble-{}.txt", std::process::id()));
    set("GAME3_TROUBLE", &file);
    let _g = Game::new();
    (0..90).for_each(|n| warn!(depth = n, "drilling"));
    (0..5).for_each(|_| warn!("the same again"));
    watch(AppExit::error);
    let told = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(told.contains("drilling depth=89"), "{told}");
    assert!(!told.contains("depth=5\n"), "only the last are kept: {told}");
    assert_eq!(told.matches("the same again").count(), 1, "{told}");
}

#[test]
fn meshes_can_be_prepared_without_compute_shaders() {
    let mode = |app: &App| app.sub_app(RenderApp).world().get_resource::<GpuPreprocessingSupport>().map(|s| s.max_supported_mode);
    let mut app = App::new();
    PlainMeshes.finish(&mut app);
    app.insert_sub_app(RenderApp, SubApp::new());
    PlainMeshes.finish(&mut app);
    assert!(mode(&app).is_none(), "nobody asked for it");
    set("GAME3_PLAIN", "1");
    PlainMeshes.finish(&mut app);
    assert!(mode(&app) == Some(GpuPreprocessingMode::None));
    let render = app.sub_app_mut(RenderApp).world_mut();
    render.remove_resource::<GpuPreprocessingSupport>();
    render.run_schedule(RenderStartup);
    assert!(mode(&app) == Some(GpuPreprocessingMode::None), "it stays so when the renderer starts again");
}
