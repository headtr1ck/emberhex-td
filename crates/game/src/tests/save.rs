use std::path::PathBuf;

use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::LEVELS;
use game3_sim::powers::Power;

use super::game::set;
use crate::save::Progress;

/// A folder of its own for each test, gone when that is over.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let at = std::env::temp_dir().join(format!("emberhex-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&at).unwrap();
        Self(at)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn forget(name: &str) {
    // SAFETY: nothing else runs in the process of this test
    unsafe { std::env::remove_var(name) };
}

#[test]
fn what_is_saved_is_there_again() {
    let folder = Folder::new();
    set("GAME3_SAVE", folder.0.join("not/there/yet.json"));
    assert_eq!(Progress::load().won(), 0);
    let mut p = Progress { cinders: 12, loadout: vec![Tower::Tesla], ..Default::default() };
    p.win(2, 1);
    p.win(0, 2);
    p.win(0, 1);
    p.hold(3, 17);
    p.hold(3, 9);
    p.killed(Enemy::Brood);
    p.killed(Enemy::Brood);
    p.save();
    let p = Progress::load();
    assert_eq!((p.stars.as_slice(), p.cinders, p.loadout.as_slice()), ([2, 0, 1].as_slice(), 12, [Tower::Tesla].as_slice()));
    assert_eq!((p.held(3), p.held(4), p.kills(Enemy::Brood), p.kills(Enemy::Queen)), (17, 0, 2, 0));
    assert_eq!((p.won(), p.all_stars(), p.stars(2), p.stars(9)), (1, 3, 1, 0));
    assert!(p.open(1) && !p.open(2));
}

#[test]
fn a_broken_file_is_a_new_beginning() {
    let folder = Folder::new();
    let file = folder.0.join("save.json");
    set("GAME3_SAVE", &file);
    std::fs::write(&file, "{ \"stars\": [3, 3").unwrap();
    assert_eq!(Progress::load().stars, Vec::<u8>::new());
    std::fs::write(&file, "{ \"stars\": [3, 3], \"what is this\": 1 }").unwrap();
    assert_eq!(Progress::load().stars, [3, 3], "what isn't known does no harm, and what is missing is as at first");
}

#[test]
fn stars_beyond_the_last_level_are_left_out() {
    let folder = Folder::new();
    set("GAME3_SAVE", folder.0.join("save.json"));
    Progress { stars: vec![1; LEVELS.len() + 5], ..Default::default() }.save();
    let p = Progress::load();
    assert_eq!(p.stars.len(), LEVELS.len());
    assert!(!p.open(LEVELS.len()));
}

#[test]
fn without_a_place_of_its_own_it_is_saved_with_the_other_programs() {
    let folder = Folder::new();
    forget("GAME3_SAVE");
    set("HOME", &folder.0);
    set("XDG_DATA_HOME", folder.0.join("data"));
    Progress { cinders: 1, ..Default::default() }.save();
    assert!(folder.0.join("data/game3/progress.json").exists());
    forget("XDG_DATA_HOME");
    Progress { cinders: 2, ..Default::default() }.save();
    assert!(folder.0.join(".local/share/game3/progress.json").exists());
    assert_eq!(Progress::load().cinders, 2);
    forget("HOME");
    Progress { cinders: 3, ..Default::default() }.save();
    assert_eq!(Progress::load().cinders, 0, "there is no place at all, and that is no trouble");
}

#[test]
fn a_full_or_locked_disk_does_not_end_the_game() {
    let folder = Folder::new();
    std::fs::write(folder.0.join("file"), "").unwrap();
    // (the last has no name at all)
    for place in [folder.0.join("file/save.json"), PathBuf::new()] {
        set("GAME3_SAVE", place);
        Progress { stars: vec![3], ..Default::default() }.save();
        assert_eq!(Progress::load().won(), 0);
    }
}

#[test]
fn powers_come_with_the_levels_and_their_ranks_on_top() {
    let mut p = Progress { stars: vec![1; 8], ..Default::default() };
    p.perks.powers = [2, 0, 1, 0];
    assert_eq!(p.equipped().power(Power::Lance), 3);
    assert_eq!(p.equipped().power(Power::Stasis), 1);
    assert_eq!(p.equipped().power(Power::Surge), 0, "it isn't there yet, whatever was paid for it");
}

#[test]
fn what_was_bought_before_there_were_cores_is_given_back() {
    let folder = Folder::new();
    let at = folder.0.join("old.json");
    std::fs::write(
        &at,
        r#"{"stars":[3,2],"cinders":900,"perks":{"ranks":[1,0,0,0,0,0,0,0,0,2],"mastery":[1,0,0,0,0,0,0,0,0,0,0,0,0],"powers":[3,0,0,0]}}"#,
    )
    .unwrap();
    set("GAME3_SAVE", at);
    let p = Progress::load();
    assert_eq!((p.perks.ranks, p.perks.powers, p.perks.mastery[0]), ([0; 10], [0; 4], 1));
    assert_eq!((p.free_stars(), p.cinders), (5, 900));
}
