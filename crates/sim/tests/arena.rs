//! The laboratory in `examples/arena.rs` measures what it says it does.

#[path = "../examples/arena.rs"]
#[allow(dead_code)]
mod arena;

use arena::{Arena, Build, act, danger, worth};
use game3_sim::hex::Hex;
use game3_sim::kinds::Enemy;
use game3_sim::sim::Breed;

fn all(a: &mut Arena, moves: &[&str]) -> String {
    moves.iter().map(|m| act(a, m).unwrap_or_else(|e| panic!("{m}: {e}"))).collect()
}

#[test]
fn every_tower_has_a_name_of_its_own() {
    let builds = Build::all();
    assert_eq!(builds.len(), 13 * 6 + 20);
    for b in &builds {
        assert_eq!(Build::from_name(&b.name()), Some(*b), "{}", b.name());
    }
    assert_eq!(Build::from_name("ricochet").unwrap().price(), 740);
    assert!(Build::from_name("pulse").unwrap().price() < Build::from_name("pulse-2").unwrap().price());
}

#[test]
fn what_it_holds_is_just_what_nobody_gets_through() {
    let mut a = Arena::new(0);
    all(&mut a, &["send crawler 12", "send shellback 3", "best gatling 2"]);
    let most = a.hold().unwrap();
    assert!(most > 1.0, "{most}");
    assert!(a.fight(most * 0.9).unwrap().held && !a.fight(most * 1.1).unwrap().held);
    // more of the same holds more
    all(&mut a, &["best gatling"]);
    assert!(a.hold().unwrap() > most);
}

#[test]
fn a_fight_tells_who_came_and_how_far() {
    let mut a = Arena::new(0);
    all(&mut a, &["send crawler 10", "send crawler 1 mending", "best siege-shell"]);
    let o = a.fight(1.0).unwrap();
    let ordinary = &o.fates["crawler"];
    assert!(o.held && (ordinary.came, ordinary.killed, ordinary.through) == (10, 10, 0));
    assert!(ordinary.best > 0.0 && ordinary.best < 1.0, "{}", ordinary.best);
    assert_eq!(o.fates["mending crawler"].came, 1);
    let lost = a.fight(500.0).unwrap();
    assert!(!lost.held && lost.fates["crawler"].through > 0);
    assert_eq!(Arena { towers: vec![], ..a.clone() }.hold().unwrap(), 0.0, "nothing holds nobody");
}

#[test]
fn the_moves_do_what_they_say_and_refuse_what_cannot_be() {
    let mut a = Arena::new(3);
    let said = all(&mut a, &["map 0", "send crawler 5", "best pulse-3", "fight", "hold", "show", "names", "", "# nothing"]);
    for part in ["HELD at 1", "holds them up to", "PUL", "ricochet", "sorts of alphas"] {
        assert!(said.contains(part), "{part} in {said}");
    }
    let hex = a.towers[0].1;
    for wrong in ["map 99", "put pulse 0 0", "put cannon 1 1", "best", "send dragon 3", "send crawler 1 purple", "fight x", "dance"] {
        assert!(act(&mut a, wrong).is_err(), "{wrong}");
    }
    assert_eq!(a.towers.len(), 1, "what was refused changed nothing");
    all(&mut a, &[&format!("remove {} {}", hex.col, hex.row), &format!("put cryo {} {}", hex.col, hex.row), "best relay", "nobody"]);
    assert_eq!(a.towers[0].1, Hex::new(hex.col, hex.row));
    assert!(["fight", "hold", "best pulse"].iter().all(|m| act(&mut a, m).is_err()), "against nobody");
    all(&mut a, &["clear"]);
    assert!(a.towers.is_empty());
}

#[test]
fn the_tables_know_who_is_no_match_for_whom() {
    let of = |name: &str, enemy| worth(Build::from_name(name).unwrap(), enemy);
    assert_eq!((of("mortar", Enemy::Spore), of("flak", Enemy::Crawler)), (0.0, 0.0), "out of reach");
    assert!(of("white-heat", Enemy::Shellback) > of("ricochet", Enemy::Shellback), "against armour");
    assert!(of("relay", Enemy::Crawler) > 0.0, "it helps others");
    let guns = ["gatling", "pulse-3"];
    assert!(danger((Enemy::Titan, 1, None), &guns) < danger((Enemy::Swarmling, 40, None), &guns));
    assert!(danger((Enemy::Crawler, 1, Some(Breed::Plated)), &guns) > 0.0);
}
