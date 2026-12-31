//! The proof that the whole campaign can be won, without any research, and is lost by doing nothing.
//!
//! Each level is a test of its own, so that they can be spread over all cores and over many machines.

use game3_sim::bot::play_best;
use game3_sim::kinds::Tower;
use game3_sim::levels::{LEVELS, setup, unlocked};
use game3_sim::perks::Perks;
use game3_sim::sim::{Phase, Sim};
use game3_sim::strengths::ADVISED;

fn is_won_with_the_advised_towers(level: usize) {
    let n = level - 1;
    let six: Vec<Tower> = ADVISED[n].iter().filter_map(|id| Tower::from_id(id)).collect();
    let named = ADVISED[n].iter().filter(|id| !id.is_empty()).count();
    assert_eq!(six.len(), named, "level {level} advises a tower that does not exist");
    assert!(six.iter().all(|t| unlocked(*t, n)), "level {level} advises what is still locked");
    let (sim, _) = play_best(&setup(n, Perks::default()), &six);
    assert_eq!(sim.phase, Phase::Won, "level {level} {}", LEVELS[n].name);
}

fn is_lost_without_towers(level: usize) {
    let mut sim = Sim::new(setup(level - 1, Perks::default()));
    sim.call_wave();
    for _ in 0..600 * 30 {
        sim.step();
    }
    assert_eq!(sim.phase, Phase::Lost, "level {level}");
}

macro_rules! levels {
    ($($name:ident: $level:literal,)*) => {
        mod won {
            $(#[test] fn $name() { super::is_won_with_the_advised_towers($level); })*
        }
        mod lost {
            $(#[test] fn $name() { super::is_lost_without_towers($level); })*
        }
        const TESTED: &[usize] = &[$($level),*];
    };
}

levels! {
    level_01: 1, level_02: 2, level_03: 3, level_04: 4, level_05: 5,
    level_06: 6, level_07: 7, level_08: 8, level_09: 9, level_10: 10,
    level_11: 11, level_12: 12, level_13: 13, level_14: 14, level_15: 15,
    level_16: 16, level_17: 17, level_18: 18, level_19: 19, level_20: 20,
    level_21: 21, level_22: 22, level_23: 23, level_24: 24, level_25: 25,
    level_26: 26, level_27: 27, level_28: 28, level_29: 29, level_30: 30,
    level_31: 31, level_32: 32, level_33: 33, level_34: 34, level_35: 35,
    level_36: 36, level_37: 37, level_38: 38, level_39: 39, level_40: 40,
    level_41: 41, level_42: 42, level_43: 43, level_44: 44, level_45: 45,
    level_46: 46, level_47: 47, level_48: 48, level_49: 49, level_50: 50,
    level_51: 51, level_52: 52, level_53: 53, level_54: 54, level_55: 55,
    level_56: 56, level_57: 57, level_58: 58, level_59: 59, level_60: 60,
    level_61: 61, level_62: 62, level_63: 63, level_64: 64, level_65: 65,
    level_66: 66, level_67: 67, level_68: 68, level_69: 69, level_70: 70,
}

#[test]
fn every_level_is_tested() {
    assert_eq!(TESTED, (1..=LEVELS.len()).collect::<Vec<_>>());
}
