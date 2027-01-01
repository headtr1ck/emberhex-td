//! Draws the field in one go.
//!
//! The engine draws what is solid first and what one can see through in a second pass, and keeps the whole picture in
//! memory in between: with smooth edges four colours and four depths for each pixel. A phone draws a picture in small
//! tiles, in a memory of its own, and to write all of them out and read them in again takes it longer than much of
//! the drawing. In one pass only the finished picture leaves the tiles. It looks the same to the last pixel.

use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d, main_opaque_pass_3d, main_transparent_pass_3d};
use bevy::core_pipeline::{Core3d, Core3dSystems};
use bevy::ecs::schedule::ScheduleCleanupPolicy;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_phase::{ViewBinnedRenderPhases, ViewSortedRenderPhases};
use bevy::render::render_resource::{RenderPassDescriptor, StoreOp};
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::view::{ExtractedView, ViewDepthStencilTexture, ViewTarget};

pub fn field(
    world: &World,
    view: ViewQuery<(&ExtractedCamera, &ExtractedView, &ViewTarget, &ViewDepthStencilTexture)>,
    (solid, holed): (Res<ViewBinnedRenderPhases<Opaque3d>>, Res<ViewBinnedRenderPhases<AlphaMask3d>>),
    clear: Res<ViewSortedRenderPhases<Transparent3d>>,
    mut ctx: RenderContext,
) {
    let entity = view.entity();
    let (camera, seen, target, depth) = view.into_inner();
    let eye = &seen.retained_view_entity;
    let (Some(solid), Some(holed), Some(clear)) = (solid.get(eye), holed.get(eye), clear.get(eye)) else { return };
    let mut colour = target.get_color_attachment();
    if colour.resolve_target.is_some() {
        // the four colours of a pixel have become one by then
        colour.ops.store = StoreOp::Discard;
    }
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("field"),
        color_attachments: &[Some(colour)],
        // nothing asks how far away things are once they are drawn
        depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Discard)),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if let Some(part) = &camera.viewport {
        pass.set_camera_viewport(part);
    }
    let drawn = solid.render(&mut pass, world, entity).and_then(|()| holed.render(&mut pass, world, entity));
    if let Err(wrong) = drawn.and_then(|()| clear.render(&mut pass, world, entity)) {
        error!("The field can't be drawn: {wrong:?}");
    }
}

/// Comes after the plugins of the engine: it takes the place of their passes.
pub fn plugin(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let policy = || ScheduleCleanupPolicy::RemoveSystemsOnly;
    let solid = render.remove_systems_in_set(Core3d, main_opaque_pass_3d, policy());
    let clear = render.remove_systems_in_set(Core3d, main_transparent_pass_3d, policy());
    if !matches!((&solid, &clear), (Ok(1), Ok(1))) {
        error!("The engine's passes are others than they were: {solid:?}, {clear:?}");
    }
    render.add_systems(Core3d, field.in_set(Core3dSystems::MainPass));
}
