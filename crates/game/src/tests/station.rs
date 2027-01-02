//! The rooms, who is in them, and what they say.

use bevy::mesh::morph::MorphWeights;
use bevy::prelude::*;
use game3_sim::cores::SUBJECTS;
use game3_sim::kinds::{ENEMIES, TOWERS, Tower};
use game3_sim::levels::{LEVELS, unlocked};
use game3_sim::perks::{MASTERY, RANKS, RESEARCH, THIRD};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use super::game::*;
use crate::battle::Battle;
use crate::better;
use crate::save::Progress;
use crate::station::{self, Mouth, Station, Thing};
use crate::story::{NOTES, Voice, Who};
use crate::talk;
use crate::ui::{Act, Screen};
use crate::workshop::{BENCHES, Bench, place};

const ALL: [Who; 6] = [Who::Varga, Who::Reyes, Who::Nwosu, Who::Tally, Who::Hive, Who::Hollow];

fn eye(g: &mut Game) -> Vec3 {
    let world = g.app.world_mut();
    world.query_filtered::<&Transform, With<Camera3d>>().single(world).unwrap().translation
}

fn lit(g: &mut Game) {
    g.until("the room", |g| g.get::<Station>().lit());
}

#[test]
fn each_bench_has_its_room_and_the_field_waits_below() {
    let mut g = Game::with(&veteran(12));
    let low = eye(&mut g).y;
    g.tap(Act::Go(Screen::Workshop));
    let mut seen = vec![];
    for b in BENCHES {
        g.tap(Act::Bench(b));
        lit(&mut g);
        let at = eye(&mut g);
        assert!(at.y > low + 200.0 && seen.iter().all(|o: &Vec3| o.distance(at) > 50.0), "{b:?}: {at}");
        seen.push(at);
    }
    let way = |g: &Game| -> f32 { g.get::<Battle>().sim.creatures.iter().map(|c| c.left).sum() };
    let then = way(&g);
    g.seconds(1.0);
    assert_eq!(way(&g), then, "nobody sees it, so it stands still");
    g.tap(Act::Go(Screen::Menu));
    g.seconds(1.0);
    assert_ne!(way(&g), then);
    assert!((eye(&mut g).y - low).abs() < 30.0, "and the camera is back");
}

#[test]
fn a_talk_shows_whoever_speaks() {
    let mut g = Game::with(&veteran(12));
    g.tap(Act::Go(Screen::Archive));
    g.tap(Act::Replay(0));
    let lines = NOTES[0].lines;
    for (who, _) in lines {
        assert_eq!(g.get::<Station>().show.map(|s| (s.who, s.near)), Some((*who, true)));
        lit(&mut g);
        g.tap(Act::Hear);
    }
    assert_eq!(g.screen(), Screen::Archive);
    assert!(g.get::<Station>().show.is_none());
}

#[test]
fn lips_move_while_somebody_speaks() {
    let mut g = Game::with(&veteran(12));
    g.tap(Act::Go(Screen::Workshop));
    lit(&mut g);
    let faces = |g: &mut Game| -> Vec<f32> {
        let world = g.app.world_mut();
        world.query::<&MorphWeights>().iter(world).flat_map(|w| w.weights().to_vec()).collect()
    };
    g.tap(Act::Ask);
    let mut moved = vec![];
    while g.get::<Voice>().speaks() {
        g.frame();
        moved.push(faces(&mut g));
    }
    assert!(moved.len() > 30 && moved.iter().any(|m| m.iter().any(|w| *w > 0.35)), "{:?}", moved.last());
}

#[test]
fn lips_are_no_faster_than_people_speak() {
    let mut g = Game::with(&veteran(12));
    g.tap(Act::Go(Screen::Workshop));
    lit(&mut g);
    g.until("the end of it", |g| !g.get::<Voice>().speaks());
    g.app
        .world_mut()
        .resource_mut::<Voice>()
        .say("a banana and a papaya and a banana and a papaya and a banana and a papaya and a banana and a papaya");
    let (mut open, mut turns, mut up, mut frames) = (vec![], 0, false, 0);
    while g.get::<Voice>().speaks() {
        g.frame();
        frames += 1;
        open.push(station::mouth(g.app.world_mut()).open);
        let n = open.len();
        if n > 1 && (open[n - 1] > open[n - 2]) != up {
            (up, turns) = (!up, turns + 1);
        }
    }
    let seconds = frames as f32 / 60.0;
    assert!(seconds > 1.5 && (2.0..14.0).contains(&(turns as f32 / seconds)), "{turns} turns in {seconds} s");
}

#[test]
fn every_room_is_rehearsed_behind_the_menu() {
    let mut g = Game::with(&Progress::default());
    g.until("all of it", |g| g.get::<Station>().rehearsed());
    let world = g.app.world_mut();
    assert_eq!(world.query::<&station::Set>().iter(world).count(), 0, "nothing is left of it");
}

#[test]
fn asked_again_they_say_something_else() {
    let mut g = Game::with(&veteran(3));
    g.tap(Act::Go(Screen::Workshop));
    let mut said = std::collections::BTreeSet::new();
    for _ in 0..4 {
        g.tap(Act::Ask);
        g.until("the end of it", |g| !g.get::<Voice>().speaks());
        g.frame();
        said.insert(g.words());
    }
    assert_eq!(said.len(), 4);
}

#[test]
fn what_is_new_lies_on_the_bench() {
    let new = talk::newest_tower(9).unwrap();
    assert_eq!(Some(new), TOWERS.into_iter().rfind(|t| unlocked(*t, 9)));
    assert_eq!(talk::newest_tower(40), None, "that was long ago");
    let mut g = Game::with(&veteran(9));
    g.tap(Act::Go(Screen::Workshop));
    assert!(matches!(g.get::<Station>().show.unwrap().thing, Some(Thing::Tower(t, 1, _)) if t == new));
    g.until("the end of it", |g| !g.get::<Voice>().speaks());
    g.frame();
    assert!(g.words().contains(&format!("New on the bench: the {}", new.spec().name)), "{}", g.words());
}

#[test]
fn everybody_has_words_for_everything() {
    for won in [0, 1, 9, 25, 41, 55, 69, LEVELS.len()] {
        let p = veteran(won);
        for b in BENCHES {
            assert!(!talk::greeting(b, &p).is_empty());
            for i in 0..b.many() {
                assert!(b.about(i, &p).len() > 20, "{b:?} {i}");
                if let Some(Thing::Dead(e)) = b.shows(i, &p) {
                    assert!(p.met(e), "{e:?} can't lie there: nobody has met it");
                }
            }
            let all: Vec<_> = (0..12).map(|n| talk::remark(b, &p, n)).collect();
            // three lines are all the panel has room for
            let said =
                all.iter().map(|r| r.to_string()).chain([talk::greeting(b, &p)]).chain((0..b.many()).map(|i| b.about(i, &p).to_string()));
            for line in said {
                assert!(line.chars().count() <= 130, "too long: {line}");
            }
            assert!(all.iter().any(|r| *r != all[0]));
        }
    }
    assert!(talk::not_yet(Power::Aegis).contains("21"));
    assert_eq!(talk::newest_power(POWERS[1].spec().after), Some(POWERS[1]));
    let everything = veteran(LEVELS.len());
    let on: std::collections::HashSet<_> = SUBJECTS.into_iter().collect();
    assert_eq!(on.len(), RESEARCH.len(), "another one for each subject");
    assert!(SUBJECTS.iter().enumerate().all(|(i, e)| Bench::Research.shows(i, &everything) == Some(Thing::Dead(*e))));
    assert!(ENEMIES.iter().all(|e| everything.met(*e)));
}

#[test]
fn each_step_has_a_line_of_its_own() {
    let reyes: Vec<_> = TOWERS.into_iter().flat_map(|t| (1..=MASTERY).map(move |r| better::mastered(t, r))).collect();
    let nwosu: Vec<_> = (0..RESEARCH.len()).flat_map(|i| (1..=RANKS).map(move |r| better::studied(i, r, LEVELS.len()))).collect();
    let tally: Vec<_> = POWERS.into_iter().flat_map(|p| (2..=POWER_RANKS).map(move |r| better::raised(p, r))).collect();
    let all: Vec<_> = [reyes, nwosu, tally.clone()].concat();
    assert_eq!(all.iter().collect::<std::collections::HashSet<_>>().len(), 13 * 5 + 10 * 5 + 4 * 3);
    assert!(all.iter().all(|l| (20..=130).contains(&l.chars().count())), "three lines are all there is room for");
    // the third step brings a new form, and it is called by its name
    for t in TOWERS {
        let form = t.spec().forms[2].0;
        assert!(better::mastered(t, THIRD).contains(form), "{form}");
    }
    assert!(tally.iter().all(|l| !l.contains('\'')), "Tally never shortens a word");
    // what ember is, nobody knows before the story tells
    let end = |won| better::studied(0, RANKS, won);
    assert!(end(17) == better::studied(9, RANKS, 17) && end(18) != end(17));
}

#[test]
fn whoever_makes_something_better_hears_about_it() {
    let mut g = Game::with(&Progress { cinders: 1000, ..veteran(12) });
    g.tap(Act::Go(Screen::Workshop));
    g.tap(Act::Choose(place(Tower::Mortar)));
    for rank in 1..=2 {
        g.tap(Act::Master(Tower::Mortar));
        g.until("the end of it", |g| !g.get::<Voice>().speaks());
        g.frame();
        assert!(g.words().contains(better::mastered(Tower::Mortar, rank)), "{}", g.words());
    }
}

#[test]
fn a_tower_on_the_bench_looks_as_good_as_it_is() {
    assert_eq!(station::mastered(0), (1, 2));
    assert_eq!(station::mastered(3), (4, 2), "the form that comes with the third step");
    assert_eq!(station::mastered(MASTERY), (5, 5));
    let p = veteran(1);
    assert_eq!(Bench::Towers.shows(place(Tower::Dronepad), &p), None, "only drawings");
}

#[test]
fn letters_have_shapes() {
    assert_eq!(Mouth::of('m'), Mouth::default());
    assert!(Mouth::of('A').open > 0.6 && Mouth::of('i').wide > 0.6 && Mouth::of('u').round > 0.6);
    assert!(ALL.iter().all(|w| w.at().0.starts_with("room_")));
}
