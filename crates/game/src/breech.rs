//! A new rocket comes out of the dark mouth behind its tube: what of it is still in there can't be seen.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

/// In so many steps it comes out. (Each is shorter than the breeches are deep, so that nobody sees them.)
const STEPS: u8 = 24;

/// What is seen of each rocket at each step, as far as it was needed yet.
#[derive(Resource, Default)]
pub(crate) struct Breeches(HashMap<(AssetId<Mesh>, u8), Handle<Mesh>>);

impl Breeches {
    /// The part of a rocket that is out while it still has `behind` of its way before it, which is `back` long.
    pub(crate) fn out(&mut self, whole: &Handle<Mesh>, back: f32, behind: f32, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        let step = ((behind * f32::from(STEPS)) as u8).min(STEPS - 1);
        if step == 0 || back <= 0.0 {
            return whole.clone();
        }
        if let Some(known) = self.0.get(&(whole.id(), step)) {
            return known.clone();
        }
        let Some(part) = meshes.get(whole).and_then(|m| before(m, back * f32::from(step) / f32::from(STEPS))) else { return whole.clone() };
        let part = meshes.add(part);
        self.0.insert((whole.id(), step), part.clone());
        part
    }
}

/// A corner: where it is, its normal, and its place in the texture.
type Corner = ([f32; 3], [f32; 3], [f32; 2]);

/// What of a mesh is further ahead (that is -z) than its tail by so much.
pub(crate) fn before(mesh: &Mesh, far: f32) -> Option<Mesh> {
    let three = |a| mesh.attribute(a).and_then(VertexAttributeValues::as_float3);
    let (at, normal) = (three(Mesh::ATTRIBUTE_POSITION)?, three(Mesh::ATTRIBUTE_NORMAL)?);
    let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { return None };
    let edge = at.iter().map(|p| p[2]).fold(f32::MIN, f32::max) - far;
    let corners: Vec<Corner> = mesh.indices()?.iter().map(|i| (at[i], normal[i], uv[i])).collect();
    let mut left: Vec<Corner> = vec![];
    for three in corners.as_chunks::<3>().0 {
        // (each side gives its first corner if that is ahead, and where it goes through the edge)
        let mut shape: Vec<Corner> = vec![];
        for (a, b) in [(three[0], three[1]), (three[1], three[2]), (three[2], three[0])] {
            let (da, db) = (edge - a.0[2], edge - b.0[2]);
            if da >= 0.0 {
                shape.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                shape.push(between(a, b, da / (da - db)));
            }
        }
        for k in 2..shape.len() {
            left.extend([shape[0], shape[k - 1], shape[k]]);
        }
    }
    let part = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, left.iter().map(|c| c.0).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, left.iter().map(|c| c.1).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, left.iter().map(|c| c.2).collect::<Vec<_>>());
    Some(part)
}

fn between(a: Corner, b: Corner, part: f32) -> Corner {
    fn mix<const N: usize>(a: [f32; N], b: [f32; N], part: f32) -> [f32; N] {
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
    }
    (mix(a.0, b.0, part), mix(a.1, b.1, part), mix(a.2, b.2, part))
}
