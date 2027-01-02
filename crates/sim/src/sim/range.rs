//! A shooting range: one tower by itself, and a few marks for it to fire at, which never fall. That way a tower can be
//! looked at while it works, with all that it does on a real field. Nobody is to be seen where the marks are: most
//! of them are too far off for that anyway.

use std::f32::consts::PI;

use super::{Creature, DT, Phase, Setup, Sim};
use crate::hex::{Hex, Pos};
use crate::kinds::{Ending, Enemy, Reach, Tower};

/// How many marks there are, and how far they stand from each other.
const COUNT: usize = 3;
const GAP: f32 = 0.7;
/// As far off as that is what can fly there.
const FAR: f32 = 20.0;
/// The way they are from the tower: where its front is.
const AHEAD: f32 = -PI / 2.0;
/// They move to and fro before it, so far to each side (in radians) and so fast, so that it has to follow them.
const SWINGS: f32 = 0.55;
const SWING: f32 = 0.55;
/// Drones would never be seen if they were out there all the time. For them the marks are only there now and then: so many
/// seconds of so many.
const OUT: (f32, f32) = (3.0, 8.0);
/// More than anybody can take in one step.
const TOUGH: f32 = 1e9;
/// Seconds until a tower fires that has just been put there, or changed.
const BREATH: f32 = 0.5;

/// Where the marks are.
#[derive(Clone, Copy, Debug)]
pub(super) struct Marks {
    middle: Pos,
    radius: f32,
    swings: f32,
}

impl Marks {
    fn at(&self, angle: f32) -> Pos {
        self.middle + Pos::new(angle.cos(), angle.sin()) * self.radius
    }

    /// Where one of them is, so long after the beginning: the first in the middle, and the others beside it.
    fn of(&self, n: usize, time: f32) -> Pos {
        let beside = [0.0, 1.0, -1.0][n % 3] * GAP / self.radius;
        self.at(AHEAD + self.swings * (time * SWING).sin() + beside)
    }

    /// A place that they come over again and again.
    pub(super) fn before(&self, luck: f32) -> Pos {
        self.at(AHEAD + (2.0 * luck - 1.0) * self.swings)
    }

    /// From where a wall of fire burns to both sides, and which way one would walk through it.
    fn wall(&self, angle: f32) -> (Pos, Pos) {
        (self.at(angle), Pos::new(-angle.sin(), angle.cos()))
    }
}

/// How far from a tower its marks are.
fn distance(kind: Tower, range: f32) -> f32 {
    match kind {
        // what doesn't leave it, or not for long, is to be seen where it is
        Tower::Flamer | Tower::Cryo | Tower::Tesla | Tower::Minelayer | Tower::Relay | Tower::Dronepad => (0.85 * range).clamp(1.2, 2.3),
        _ => FAR,
    }
}

impl Sim {
    /// A tower on a hex that is far from everything, with its marks. (The field of the setup only has to be there.)
    pub fn range(setup: Setup, kind: Tower, hex: Hex) -> Self {
        let mut sim = Self::new(Setup { waves: vec![], carriers: vec![], ..setup });
        (sim.phase, sim.ember) = (Phase::Fighting, u32::MAX / 2);
        let free = (0..sim.setup.map.cells.len()).map(crate::map::hex_of).find(|h| sim.room(*h).is_ok());
        let built = free.map(|h| sim.build(kind, h));
        assert!(matches!(built, Some(Ok(_))), "no room for a {kind:?}");
        let t = &mut sim.towers[0];
        (t.hex, t.at, t.way) = (hex, hex.centre(), Pos::new(0.0, -1.0));
        sim.drones.clear();
        sim.becomes(1, 0);
        sim
    }

    /// The tower on the range is of that level and form from now on.
    pub fn becomes(&mut self, level: u8, form: u8) {
        let Some(t) = self.towers.first_mut() else { return };
        (t.level, t.form) = (level, form);
        (t.wait, t.clock, t.heat, t.out) = (BREATH, 0.0, 0.0, 0.0);
        t.on.clear();
        // (what the one before has laid isn't its own)
        self.mines.clear();
        self.zones.clear();
        self.changed();
        let t = &mut self.towers[0];
        let walls = t.kind == Tower::Flamer && t.stats.count == 2;
        let marks = Marks { middle: t.at, radius: distance(t.kind, t.stats.range), swings: if walls { 0.0 } else { SWINGS } };
        if marks.radius == FAR {
            t.stats.range = FAR + 2.0;
        }
        if walls {
            t.wall = Some(marks.wall(AHEAD));
            t.second_wall = (t.stats.ending == Some(Ending::TwinWalls)).then(|| marks.wall(AHEAD + PI));
        }
        let who = if t.kind.reach(level, form) == Reach::Air { Enemy::Spore } else { Enemy::Crawler };
        self.marks = Some(marks);
        self.creatures = (0..COUNT).map(|_| self.new_creature(who, 1.0)).collect();
        self.swing(marks);
    }

    /// The marks go to and fro, and are as good as new.
    pub(super) fn swing(&mut self, marks: Marks) {
        let time = self.ticks as f32 * DT;
        let away = self.towers[0].kind == Tower::Dronepad && time % OUT.1 < OUT.1 - OUT.0;
        for (n, c) in self.creatures.iter_mut().enumerate() {
            let place = |c: &mut Creature, at: Pos| (c.at, c.here, c.from) = (at, Hex::at(at), Hex::at(at));
            place(c, marks.of(n, time));
            (c.most, c.health, c.left, c.pace, c.stun) = (TOUGH, TOUGH, n as f32, 0.0, 0.0);
            c.inside = if away { 1.0 } else { 0.0 };
        }
    }
}
