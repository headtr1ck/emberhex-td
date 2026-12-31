//! What has to be done for particular devices, and what is kept when the game dies.

use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::{RenderApp, RenderStartup, init_gpu_resource};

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

impl Plugin for PlainMeshes {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        if !cfg!(target_os = "android") && std::env::var_os("GAME3_PLAIN").is_none() {
            return;
        }
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render
            .insert_resource(GpuPreprocessingSupport { max_supported_mode: GpuPreprocessingMode::None })
            // the renderer asks the device again whenever it starts
            .add_systems(RenderStartup, plain.after(init_gpu_resource::<GpuPreprocessingSupport>));
    }
}

/// On Android, the words of a panic are kept for `MainActivity`, which shows them at the next start.
pub fn keep_panics() {
    #[cfg(target_os = "android")]
    {
        let Some(path) = bevy::android::ANDROID_APP.get().and_then(|a| a.internal_data_path()) else { return };
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let _ = std::fs::write(path.join("panic.txt"), format!("{}: {info}", thread.name().unwrap_or("a thread")));
            usual(info);
        }));
    }
}
