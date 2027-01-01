//! What creatures that shimmer wear, and what their cores are made of: mother-of-pearl.

use bevy::asset::embedded_asset;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::battle::Battle;
use crate::view::CreatureView;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Pearl {
    /// What shines through from inside, and how solid it is: 0 lies over something, 1 is a jewel.
    #[uniform(0)]
    pub heart: LinearRgba,
}

impl Material for Pearl {
    fn fragment_shader() -> ShaderRef {
        "embedded://game3/pearl.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.heart.alpha < 1.0 { AlphaMode::Premultiplied } else { AlphaMode::Opaque }
    }

    fn depth_bias(&self) -> f32 {
        1.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// The shell over each part of its body.
#[derive(Component)]
pub struct Shell(pub Vec<Entity>);

/// Whoever shimmers gets a shell over its own skin. It goes the moment it dies, so that the dead look as always.
pub fn wear(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    bare: Query<(Entity, &CreatureView), Without<Shell>>,
    dead: Query<(Entity, &Shell), Without<CreatureView>>,
    children: Query<&Children>,
    skins: Query<(&Mesh3d, &SkinnedMesh, &ChildOf), Without<MeshMaterial3d<Pearl>>>,
    mut pearls: ResMut<Assets<Pearl>>,
    mut pearl: Local<Option<Handle<Pearl>>>,
) {
    for (e, shell) in &dead {
        shell.0.iter().for_each(|s| commands.entity(*s).try_despawn());
        commands.entity(e).try_remove::<Shell>();
    }
    let Some(b) = battle else { return };
    for c in b.sim.creatures.iter().filter(|c| c.shiny()) {
        let Some((e, _)) = bare.iter().find(|(_, v)| v.id() == c.id) else { continue };
        let pearl = pearl.get_or_insert_with(|| pearls.add(Pearl { heart: LinearRgba::NONE }));
        let parts = children.iter_descendants(e).filter_map(|p| skins.get(p).ok()).map(|(mesh, skin, on)| {
            let skin = SkinnedMesh { inverse_bindposes: skin.inverse_bindposes.clone(), joints: skin.joints.clone() };
            let looks = (mesh.clone(), MeshMaterial3d(pearl.clone()), skin);
            commands.spawn((looks, NoFrustumCulling, NotShadowCaster, Transform::default(), ChildOf(on.parent()))).id()
        });
        let parts: Vec<Entity> = parts.collect();
        // (its model may not be there yet)
        if !parts.is_empty() {
            commands.entity(e).try_insert(Shell(parts));
        }
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "pearl.wesl");
    app.add_plugins(MaterialPlugin::<Pearl>::default());
}
