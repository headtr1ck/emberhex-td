//! How the dead lie on the table of the bio lab. They died on their backs, sideways or in a heap; here they are laid
//! out on their bellies. The numbers are those of `LIES` and `CUTS` in tools/models/room_bio.py, in the game's axes.

use bevy::prelude::*;
use game3_sim::kinds::Enemy;

/// How long a creature is as it was made (see `docs/models.md`).
fn length(e: Enemy) -> f32 {
    match e {
        Enemy::Swarmling | Enemy::Shard => 0.3,
        Enemy::Skitterer => 0.5,
        Enemy::Spore | Enemy::Mender => 0.6,
        Enemy::Crawler | Enemy::Wraith | Enemy::Husk | Enemy::Geode => 0.7,
        Enemy::Magmite | Enemy::Warden => 0.8,
        Enemy::Shellback | Enemy::Manta | Enemy::Brood => 0.9,
        Enemy::Siphon => 1.0,
        Enemy::Burrower => 1.6,
        Enemy::Queen => 1.7,
        Enemy::Titan | Enemy::Hulk | Enemy::Hollow => 2.0,
    }
}

/// How it is turned, where it is put, and how large it is, all in the measure of the bench.
fn laid(turn: [f32; 4], at: [f32; 3], size: f32) -> Transform {
    Transform { translation: at.into(), rotation: Quat::from_array(turn).normalize(), scale: Vec3::splat(size) }
}

/// Where one of the dead is put, at the end of its `death`.
#[rustfmt::skip]
pub fn lies(e: Enemy) -> Transform {
    let place = match e {
        Enemy::Swarmling => laid([0.301, -0.102, 0.944, 0.094], [0.092, 0.185, 0.104], 0.85),
        Enemy::Shard => laid([0.285, -0.298, 0.620, 0.668], [0.103, 0.152, 0.016], 0.75),
        Enemy::Skitterer => laid([-0.956, -0.040, 0.244, 0.157], [-0.086, 0.159, -0.102], 0.95),
        Enemy::Spore => laid([-0.049, -0.707, 0.122, 0.695], [0.022, -0.166, -0.187], 0.85),
        Enemy::Mender => laid([0.000, 0.000, 0.189, 0.982], [0.085, -0.056, 0.166], 1.05),
        Enemy::Crawler => laid([0.197, -0.176, 0.950, 0.164], [0.127, 0.296, 0.025], 1.05),
        Enemy::Wraith => laid([0.067, -0.434, -0.033, 0.898], [-0.158, 0.022, -0.139], 0.85),
        Enemy::Husk => laid([0.197, -0.176, 0.950, 0.164], [0.119, 0.256, 0.018], 0.95),
        Enemy::Geode => laid([0.157, -0.076, 0.428, 0.887], [0.087, -0.033, -0.031], 0.75),
        Enemy::Magmite => laid([0.072, 0.002, 0.080, 0.994], [0.031, 0.000, 0.081], 0.82),
        Enemy::Warden => laid([0.443, 0.113, 0.220, 0.862], [0.017, -0.015, 0.016], 0.7),
        Enemy::Shellback => laid([0.124, -0.012, 0.987, 0.099], [0.153, 0.413, -0.045], 0.86),
        Enemy::Manta => laid([-0.027, 0.342, 0.075, 0.936], [0.038, -0.044, 0.086], 1.0),
        Enemy::Brood => laid([0.071, -0.006, 0.174, 0.982], [0.054, -0.066, 0.033], 1.25),
        Enemy::Siphon => laid([-0.955, 0.189, 0.223, 0.044], [0.021, 0.197, 0.112], 1.1),
        Enemy::Burrower => laid([0.096, 0.069, 0.371, 0.921], [0.125, -0.077, 0.115], 1.15),
        Enemy::Queen => laid([0.007, -0.169, 0.151, 0.974], [-0.043, -0.056, -0.120], 1.05),
        Enemy::Titan => laid([0.024, -0.008, 0.305, 0.952], [0.070, -0.058, 0.035], 0.82),
        Enemy::Hulk => laid([0.024, -0.008, 0.305, 0.952], [0.071, -0.069, 0.038], 0.8),
        Enemy::Hollow => laid([0.079, -0.014, 0.169, 0.982], [0.047, -0.149, -0.015], 0.8),
    };
    place.with_scale(place.scale / length(e))
}

/// Where the opening lies on its back. It doesn't suit what is flat or made of stones.
#[rustfmt::skip]
pub fn cut(e: Enemy) -> Option<Transform> {
    Some(match e {
        Enemy::Swarmling => laid([-0.037, 0.000, 0.086, 0.996], [-0.050, 0.209, 0.000], 0.75),
        Enemy::Skitterer => laid([-0.030, 0.000, 0.321, 0.947], [-0.030, 0.083, 0.100], 0.62),
        Enemy::Spore => laid([0.049, 0.000, 0.040, 0.998], [-0.050, 0.093, 0.000], 1.0),
        Enemy::Mender => laid([-0.098, 0.000, 0.077, 0.992], [-0.060, 0.173, 0.100], 0.85),
        Enemy::Crawler => laid([-0.046, 0.000, 0.289, 0.956], [-0.070, 0.232, 0.100], 0.95),
        Enemy::Shellback => laid([0.044, 0.000, 0.185, 0.982], [-0.130, 0.353, 0.050], 1.05),
        Enemy::Brood => laid([0.105, 0.000, 0.354, 0.929], [-0.050, 0.072, 0.200], 0.75),
        Enemy::Burrower => laid([0.100, 0.000, 0.092, 0.991], [-0.060, 0.189, 0.020], 0.8),
        _ => return None,
    })
}
