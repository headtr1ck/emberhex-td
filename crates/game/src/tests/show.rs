//! The fight behind the menu, and where shots hit.

use bevy::prelude::*;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels;
use game3_sim::perks::Perks;
use game3_sim::sim::{DT, Event, Phase, Sim};

use super::field::{at_level, send};
use super::game::*;
use crate::battle::{Battle, entertain, show};
use crate::fire::{aim, spot};
use crate::menus::demo;

const MINUTES: u32 = 10;

#[test]
fn behind_the_menu_there_is_always_a_crowd_and_hardly_ever_a_lance() {
    for n in 0..7 {
        let begin = demo(n);
        let mut sim = Sim::new(levels::setup(begin.level, Perks::default()));
        let mut bot = show(&mut sim, begin.level, &begin.loadout);
        let (mut lances, mut through, mut crowd, mut died) = (0, 0, 0, 0);
        let ticks = (MINUTES as f32 * 60.0 / DT) as usize;
        let mut long = 0;
        for _ in 0..ticks {
            if sim.phase == Phase::Won {
                break;
            }
            long += 1;
            sim.step();
            entertain(&mut sim, &mut bot);
            for e in sim.events.drain(..) {
                match e {
                    Event::Power { .. } => lances += 1,
                    Event::Leaked { .. } => through += 1,
                    Event::Died { .. } => died += 1,
                    _ => {}
                }
            }
            crowd += sim.creatures.len();
        }
        let (minutes, crowd) = (long as f32 * DT / 60.0, crowd / long);
        let told = format!("{n}: {lances} lances and {through} through in {minutes:.1} minutes, {died} died, {crowd} are there");
        assert!(lances as f32 <= minutes && through as f32 <= 3.0 * minutes && crowd >= 8, "{told}");
    }
}

/// The ground needs its pictures: whatever isn't loaded isn't drawn, and the others would run over nothing.
#[test]
fn the_ground_is_there_when_the_title_is_shown() {
    let g = Game::with(&veteran(3));
    let assets = g.get::<AssetServer>();
    for path in ["ui/ground.png", "ui/ground_relief.png"] {
        let image = assets.get_handle::<Image>(path).expect("somebody holds it");
        assert!(assets.is_loaded_with_dependencies(&image), "{path}");
    }
}

#[test]
fn shots_hit_a_body_here_and_there() {
    let mut g = Game::with(&veteran(3));
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Shellback, 1), (Enemy::Manta, 1)]);
    g.seconds(4.0);
    for kind in [Enemy::Shellback, Enemy::Manta] {
        let mut spots: Vec<Vec3> = vec![];
        for _ in 0..30 {
            g.frames(2);
            let b = g.get::<Battle>();
            let Some(c) = b.sim.creatures.iter().find(|c| c.kind == kind) else { break };
            let (at, body) = (spot(b, c.at), c.body());
            assert_eq!(at, spot(b, c.at), "what is told of one shot is in one place");
            let off = at - aim(b, c.at);
            assert!(off.xz().length() < body.head.max(body.flank) && off.y.abs() < body.tall, "{kind:?}: {off}");
            spots.push(off);
        }
        let middle = spots.iter().sum::<Vec3>() / spots.len() as f32;
        let wide = spots.iter().map(|s| s.distance(middle)).sum::<f32>() / spots.len() as f32;
        assert!(spots.len() == 30 && wide > 0.06, "{kind:?}: {wide}");
    }
}
