//! Light that stands in the air: what the station's computer is made of when it shows itself.

use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Hologram {
    #[uniform(0)]
    pub colour: LinearRgba,
    /// How bright it is where, in greys.
    #[texture(1)]
    #[sampler(2)]
    pub tones: Option<Handle<Image>>,
}

impl Material for Hologram {
    fn fragment_shader() -> ShaderRef {
        "embedded://game3/hologram.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "hologram.wesl");
    app.add_plugins(MaterialPlugin::<Hologram>::default());
}
