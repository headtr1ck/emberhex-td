use bevy::prelude::{AnimationPlayer, Children, KeyCode};
use game3_sim::kinds::{ENEMIES, Enemy, TOWERS, Tower};
use game3_sim::levels::{LEVELS, unlocked};
use game3_sim::sim::{BREEDS, Breed, Event};

use super::field::{at_level, send};
use super::game::*;
use crate::archive::{flip, pages};
use crate::battle::Battle;
use crate::better;
use crate::save::Progress;
use crate::story::{NOTES, enough, lore};
use crate::talk;
use crate::turntable::{Exhibit, Turntable};
use crate::ui::{Act, Screen, Shelf};
use crate::view::CreatureView;

impl Game {
    /// What turns in the archive, how far it has turned, and which of its parts are seen.
    fn turns(&mut self) -> (Option<Exhibit>, f32, Vec<bevy::prelude::Entity>) {
        Turntable::told(self.app.world())
    }
}

fn archive(progress: &Progress) -> Game {
    let mut g = Game::with(progress);
    g.tap(Act::Go(Screen::Archive));
    g
}

#[test]
fn the_archive_is_empty_at_first() {
    let mut g = archive(&Progress::default());
    assert!(g.words().contains("What is said over the radio is kept here."), "{}", g.words());
}

#[test]
fn a_talk_that_was_missed_is_new_until_it_is_heard() {
    let mut g = archive(&Progress { heard: Default::default(), ..veteran(1) });
    assert!(g.words().contains("NEW"), "{}", g.words());
    let first = crate::story::before(0).unwrap();
    g.tap(Act::Replay(first));
    assert_eq!(g.screen(), Screen::Story);
    g.tap(Act::Skip);
    assert_eq!(g.screen(), Screen::Archive);
    assert!(g.saved().heard.contains(&first));
}

#[test]
fn every_talk_can_be_heard_again() {
    let mut g = archive(&veteran(LEVELS.len()));
    for (n, note) in NOTES.iter().enumerate() {
        g.find(Act::Replay(n));
        assert_eq!(g.screen(), Screen::Story, "{}", note.title);
        assert!(g.words().contains(note.title));
        // (some of them to the end)
        let lines = if n % 6 == 0 { note.lines.len() } else { 1 };
        (1..lines).for_each(|_| g.tap(Act::Hear));
        assert_eq!(g.screen(), Screen::Story, "{}", note.title);
        g.key(KeyCode::Escape);
        assert_eq!(g.screen(), Screen::Archive, "{}", note.title);
    }
}

#[test]
fn every_creature_can_be_read_about() {
    let mut progress = veteran(LEVELS.len());
    progress.kills.insert(Enemy::Crawler.spec().id.into(), enough(Enemy::Crawler));
    progress.kills.insert(Enemy::Hollow.spec().id.into(), enough(Enemy::Hollow));
    let mut g = archive(&progress);
    g.tap(Act::Shelf(Shelf::Creatures));
    assert!(g.words().contains(&format!("{0} of {0} met", ENEMIES.len())), "{}", g.words());
    for e in ENEMIES {
        g.find(Act::ShowEnemy(e));
        let words = g.words();
        let (seen, found) = lore(e);
        assert!(words.contains(e.spec().about) && words.contains(seen), "{words}");
        assert_eq!(words.contains(found), matches!(e, Enemy::Crawler | Enemy::Hollow), "{words}");
        assert_eq!(g.turns().0, Some(Exhibit::Creature(e)));
        g.tap(Act::Close);
    }
}

#[test]
fn whoever_was_not_met_has_no_name() {
    let mut g = archive(&veteran(1));
    g.tap(Act::Shelf(Shelf::Creatures));
    assert!(g.words().contains("Not met yet"), "{}", g.words());
    assert!(!g.words().contains(Enemy::Titan.spec().name), "{}", g.words());
}

#[test]
fn only_who_was_met_can_be_touched() {
    let progress = veteran(4);
    let mut g = archive(&progress);
    g.tap(Act::Shelf(Shelf::Creatures));
    let met = ENEMIES.map(|e| progress.met(e));
    assert!(met.contains(&true) && met.contains(&false));
    assert_eq!(ENEMIES.map(|e| g.place(Act::ShowEnemy(e)).is_some()), met);
}

#[test]
fn a_level_that_is_open_is_not_one_that_was_played() {
    for won in 0..LEVELS.len() {
        let progress = veteran(won);
        let before: Vec<Enemy> = LEVELS[..won].iter().flat_map(|l| l.enemies()).collect();
        ENEMIES.iter().for_each(|e| assert_eq!(progress.met(*e), before.contains(e), "{e:?} after {won} levels"));
    }
}

#[test]
fn whoever_comes_out_of_the_hive_is_met_even_if_it_gets_away() {
    let mut g = Game::new();
    assert!(ENEMIES.iter().all(|e| !g.saved().met(*e)), "the fight behind the menu doesn't count");
    at_level(&mut g, 0, &[Tower::Pulse]);
    send(&mut g, &[(Enemy::Manta, 1)]);
    g.seconds(2.0);
    let saved = g.saved();
    assert!(saved.met(Enemy::Manta) && saved.kills(Enemy::Manta) == 0);
    assert!(!saved.met(Enemy::Crawler) && !saved.met_leader(Breed::Leader));
    let sim = &mut g.change::<Battle>().sim;
    (sim.creatures[0].alpha, sim.creatures[0].breed) = (4.0, Breed::Plated);
    g.seconds(0.2);
    let saved = g.saved();
    assert!(saved.met_leader(Breed::Plated) && !saved.met_leader(Breed::Leader));
}

#[test]
fn the_sorts_of_alphas_are_told_of_once_they_were_met() {
    let told = |won: usize| {
        let mut g = archive(&veteran(won));
        g.tap(Act::Shelf(Shelf::Creatures));
        let words = g.words();
        BREEDS.map(|b| words.lines().any(|l| l == b.told().0) && words.contains(crate::story::leads(b)))
    };
    assert_eq!(told(0), [false; 5]);
    assert_eq!(told(LEVELS.len()), [true; 5]);
}

#[test]
fn a_list_is_drawn_with_the_finger_and_turned_with_the_wheel() {
    let mut g = archive(&veteran(LEVELS.len()));
    let first = crate::story::before(0).unwrap();
    let height = |g: &mut Game| g.place(Act::Replay(first)).unwrap().y;
    let was = height(&mut g);
    g.drag((200.0, 600.0).into(), (200.0, 400.0).into());
    assert_eq!(g.screen(), Screen::Archive, "a drag is not a tap");
    let drawn = height(&mut g);
    assert!(drawn < was - 100.0, "{was} {drawn}");
    g.point((200.0, 500.0).into());
    g.wheel(-2.0);
    assert!(height(&mut g) < drawn - 50.0);
    g.wheel(100.0);
    assert!((height(&mut g) - was).abs() < 1.0, "it stops at its top");
}

#[test]
fn only_a_tower_that_was_found_can_be_looked_at() {
    let mut g = archive(&veteran(4));
    g.tap(Act::Shelf(Shelf::Towers));
    let found = TOWERS.map(|t| unlocked(t, 4));
    assert!(found.contains(&true) && found.contains(&false));
    assert_eq!(TOWERS.map(|t| g.place(Act::ShowTower(t)).is_some()), found);
    assert!(g.words().contains("Not found yet"), "{}", g.words());
}

#[test]
fn every_tower_can_be_leafed_through() {
    let mut g = archive(&veteran(LEVELS.len()));
    g.tap(Act::Shelf(Shelf::Towers));
    for t in TOWERS {
        let all = pages(t);
        let ends: usize = t.spec().ends.iter().map(|e| e.len()).sum();
        assert_eq!(all.len(), 6 + ends);
        g.find(Act::ShowTower(t));
        let mut looks = vec![];
        for (n, &(level, form)) in all.iter().enumerate() {
            g.until("its model", |g| g.turns().0 == Some(Exhibit::Tower(t, level, form)) && !g.turns().2.is_empty() || level == 1);
            let words = g.words();
            let (name, about) = match t.ending(level, form) {
                Some(e) => e.told(),
                None if level == 4 => t.spec().forms[form as usize],
                None => (t.spec().name, t.spec().about),
            };
            assert!(words.contains(name) && words.contains(about) && words.contains(&format!("LEVEL {level}")), "{words}");
            looks.push(g.turns().2);
            assert_eq!(flip(t, all[(n + 1) % all.len()], -1), (level, form));
            g.tap(Act::Flip(1));
        }
        assert!((1..looks.len()).all(|n| !looks[..n].contains(&looks[n])), "{t:?} looks the same twice: {looks:?}");
        // and round again to the first, or straight to any of them
        g.tap(Act::Page(4, 1));
        assert!(g.words().contains(t.spec().forms[1].1));
        g.tap(Act::Close);
    }
}

#[test]
fn a_tower_is_as_good_there_as_its_player_has_made_it() {
    let mut progress = veteran(20);
    progress.perks.mastery[Tower::Pulse as usize] = 2;
    let mut g = archive(&progress);
    g.tap(Act::Shelf(Shelf::Towers));
    g.tap(Act::ShowTower(Tower::Pulse));
    let words = g.words();
    assert!(words.contains("8.6") && words.contains(talk::about_tower(Tower::Pulse)), "{words}");
    assert!(words.contains(better::mastered(Tower::Pulse, 2)) && !words.contains(better::mastered(Tower::Pulse, 3)), "{words}");
    g.tap(Act::Page(4, 2));
    assert!(g.words().contains("from mastery 3 on"), "{}", g.words());
}

#[test]
fn what_is_looked_at_turns_by_itself_and_with_the_finger() {
    let mut g = archive(&veteran(20));
    g.tap(Act::Shelf(Shelf::Creatures));
    g.drag((200.0, 700.0).into(), (200.0, 500.0).into());
    let was = g.place(Act::ShowEnemy(Enemy::Mender)).unwrap();
    g.tap(Act::ShowEnemy(Enemy::Mender));
    g.until("the model", |g| g.turns().0.is_some());
    let first = g.turns().1;
    g.seconds(1.0);
    let second = g.turns().1;
    assert!((0.3..0.7).contains(&(second - first)), "{first} {second}");
    g.drag((150.0, 250.0).into(), (250.0, 250.0).into());
    // (it may be round once by then)
    let drawn = (g.turns().1 - second).rem_euclid(std::f32::consts::TAU);
    assert!((1.0..4.0).contains(&drawn), "{second} and then {drawn}");
    // the list is where it was, and nothing is left up there
    g.key(KeyCode::Escape);
    assert_eq!(g.screen(), Screen::Archive);
    assert!(g.place(Act::ShowEnemy(Enemy::Mender)).unwrap().distance(was) < 1.0);
    assert_eq!(g.turns().0, None);
}

#[test]
fn a_tower_is_at_work_there_and_the_fight_behind_the_menus_waits() {
    let mut g = archive(&veteran(20));
    g.until("the fight", |g| g.app.world().get_resource::<Battle>().is_some_and(|b| b.sim.ticks > 0));
    g.tap(Act::Shelf(Shelf::Towers));
    let fight = |g: &Game| (g.get::<Battle>().number, g.get::<Battle>().sim.towers.len());
    let seen = |g: &mut Game| g.app.world_mut().query::<&CreatureView>().iter(g.app.world()).count();
    let was = (fight(&g), seen(&mut g));
    g.tap(Act::ShowTower(Tower::Pulse));
    g.until("the model", |g| g.get::<Battle>().range && !g.turns().2.is_empty());
    // it fires, and nobody is seen that it fires at
    g.until("a shot", |g| g.get::<Battle>().events.iter().any(|e| matches!(e, Event::Fired { .. })));
    g.seconds(1.0);
    assert!(g.get::<Battle>().sim.creatures.len() == 3 && seen(&mut g) == was.1);
    g.key(KeyCode::Escape);
    g.frames(2);
    assert!(!g.get::<Battle>().range);
    // (it goes on at once, so somebody may have come or died already)
    assert!(fight(&g) == was.0 && seen(&mut g).abs_diff(was.1) < 4);
    let ticks = g.get::<Battle>().sim.ticks;
    g.seconds(0.5);
    assert!(g.get::<Battle>().sim.ticks > ticks, "the fight doesn't go on");
}

#[test]
fn a_creature_moves_there() {
    let mut g = archive(&veteran(LEVELS.len()));
    g.tap(Act::Shelf(Shelf::Creatures));
    for e in [Enemy::Crawler, Enemy::Manta] {
        g.find(Act::ShowEnemy(e));
        let moves = |g: &mut Game| {
            let world = g.app.world();
            let mut all = vec![Turntable::made(world)?];
            while let Some(e) = all.pop() {
                if let Some((_, a)) = world.get::<AnimationPlayer>(e).and_then(|p| p.playing_animations().next()) {
                    return Some(a.elapsed());
                }
                all.extend(world.get::<Children>(e).into_iter().flatten().copied());
            }
            None
        };
        g.until("its walk", |g| moves(g).is_some());
        let was = moves(&mut g);
        g.seconds(0.4);
        assert!(moves(&mut g) > was, "{e:?} stands still");
        g.tap(Act::Close);
    }
}
