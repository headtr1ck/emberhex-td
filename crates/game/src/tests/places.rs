use std::path::PathBuf;

use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, TOWERS};
use game3_sim::map::{Cell, Map};
use game3_sim::maps::{self, MAPS};
use game3_sim::sim::WALL;

use crate::board::{deep, den, into_ground, middle_of_reactor};

fn assets() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets"))
}

/// The hexes of the field round a place that one can walk or build on.
fn used(map: &Map, at: game3_sim::hex::Pos, near: f32) -> Vec<Hex> {
    let all = (0..map.cells.len()).map(game3_sim::map::hex_of);
    all.filter(|h| h.centre().distance(at) < near && !matches!(map.cell(*h), Some(Cell::Rock | Cell::Reactor))).collect()
}

#[test]
fn every_entrance_has_room_for_the_shaft_they_come_out_of() {
    for (n, map) in MAPS.iter().enumerate() {
        let m = maps::load(n);
        for e in &m.entrances {
            let way = into_ground(&m, *e);
            assert!((way.length() - 1.0).abs() < 0.01, "{}: no way into the ground at {e:?}", map.name);
            assert_eq!(used(&m, deep(&m, *e), 0.95), vec![], "{}: the shaft at {e:?} lies on the field", map.name);
            let seen = (e.centre() + way).x;
            assert!((-0.6..=9.6).contains(&seen), "{}: nobody sees the shaft at {e:?}", map.name);
        }
    }
}

#[test]
fn nothing_can_be_built_under_the_reactor() {
    for (n, map) in MAPS.iter().enumerate() {
        let m = maps::load(n);
        assert_eq!(used(&m, middle_of_reactor(&m), 0.7), vec![], "{}", map.name);
    }
}

#[test]
fn all_that_is_shown_has_a_model_and_a_portrait() {
    let there = |path: String| assert!(assets().join(&path).exists(), "{path} is missing");
    for t in TOWERS {
        let id = t.spec().id;
        there(format!("models/{id}.glb"));
        there(format!("icons/{id}.png"));
        (0..3).for_each(|form| there(format!("icons/{id}_{form}.png")));
    }
    for e in ENEMIES {
        there(format!("models/{}.glb", e.spec().id));
        there(format!("icons/{}.png", e.spec().id));
    }
    (0..7).for_each(|sector| there(format!("models/{}.glb", den(sector))));
}

#[test]
fn every_form_of_a_tower_has_parts_and_a_mouth_of_its_own() {
    for t in TOWERS {
        let id = t.spec().id;
        let data = std::fs::read(assets().join(format!("models/{id}.glb"))).unwrap();
        let long = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let about = String::from_utf8_lossy(&data[20..20 + long]).into_owned();
        for form in 0..3 {
            assert!(about.contains(&format!("form_{form}")), "{id} looks the same in form {form}");
        }
    }
}

/// The rules know how much room a body takes. Here it is compared with the model as it stands there.
#[test]
fn every_body_is_as_large_as_its_model() {
    for e in ENEMIES {
        let data = std::fs::read(assets().join(format!("models/{}.glb", e.spec().id))).unwrap();
        let long = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let about: serde_json::Value = serde_json::from_slice(&data[20..20 + long]).unwrap();
        // left and right, ahead and behind
        let (mut wide, mut far) = (0.0f64, 0.0f64);
        for part in about["meshes"].as_array().unwrap().iter().flat_map(|m| m["primitives"].as_array().unwrap()) {
            let at = &about["accessors"][part["attributes"]["POSITION"].as_u64().unwrap() as usize];
            for end in ["min", "max"] {
                wide = wide.max(at[end][0].as_f64().unwrap().abs());
                far = far.max(at[end][2].as_f64().unwrap().abs());
            }
        }
        let body = e.body();
        let (legs, wide, head, far) = (body.legs / body.scale, wide as f32, body.head / body.scale, far as f32);
        // (the crown of a warden floats above the walls)
        assert!((0.95..1.25).contains(&(legs / wide)) || e == Enemy::Warden, "{e:?} is {wide} wide, not {legs}");
        assert!((0.4..1.15).contains(&(head / far)), "{e:?} is {far} long, not {head}");
        assert!(body.flank < body.legs);
        // nothing is so small that one can't see what it is, and what walks fits between the walls: giants just so
        assert!(body.scale >= 0.55);
        assert!(e.spec().flies || body.legs <= WALL || e.spec().boss, "{e:?} is wider than its way");
    }
}
