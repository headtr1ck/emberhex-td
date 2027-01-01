//! Where all that lasts is bought: mastery of towers in the tech lab for cinders, research in the bio lab for the
//! cores of creatures, and powers in the command cockpit for stars. (Who is there and what they say: `station.rs`, `talk.rs`.)

use bevy::prelude::*;
use game3_sim::cores::SUBJECTS;
use game3_sim::kinds::{TOP, TOWERS, Tower};
use game3_sim::levels::unlocked;
use game3_sim::perks::{MASTERY, MASTERY_PRICE, RANKS, RESEARCH, THIRD};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use crate::hud::{against, facts};
use crate::menus::{tabs, title};
use crate::powers::colour;
use crate::save::Progress;
use crate::station::{self, Thing};
use crate::story::{Voice, Who, spoken};
use crate::talk;
use crate::ui::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bench {
    Towers,
    Research,
    Powers,
}

/// Where a tower stands on the shelf: they are in the order in which they are found.
pub fn place(t: Tower) -> usize {
    TOWERS.iter().position(|o| *o == t).unwrap_or(0)
}

pub const BENCHES: [Bench; 3] = [Bench::Towers, Bench::Research, Bench::Powers];

impl Bench {
    /// Who works there, and what the room is called.
    pub fn is(self) -> (Who, &'static str) {
        match self {
            Self::Towers => (Who::Reyes, "TECH LAB"),
            Self::Research => (Who::Nwosu, "BIO LAB"),
            Self::Powers => (Who::Tally, "COMMAND"),
        }
    }
    fn tab(self) -> &'static str {
        ["TOWERS", "RESEARCH", "POWERS"][self as usize]
    }
    /// How many things there are to choose from.
    pub fn many(self) -> usize {
        [TOWERS.len(), RESEARCH.len(), POWERS.len()][self as usize]
    }
    /// What lies there: a tower as good as it has become, one of the dead, or a power as a picture of light.
    pub fn shows(self, chosen: usize, progress: &Progress) -> Option<Thing> {
        match self {
            Self::Towers => {
                let t = TOWERS[chosen];
                let (level, form) = station::mastered(progress.perks.mastered(t));
                unlocked(t, progress.won()).then_some(Thing::Tower(t, level, form))
            }
            Self::Research => self.there(chosen, progress).then_some(Thing::Dead(SUBJECTS[chosen])),
            Self::Powers => Some(Thing::Power(POWERS[chosen])),
        }
    }
    /// What is said about it.
    pub fn about(self, chosen: usize, progress: &Progress) -> String {
        match self {
            Self::Towers if !self.there(chosen, progress) => talk::UNKNOWN.into(),
            Self::Towers => talk::about_tower(TOWERS[chosen]).into(),
            Self::Research if !self.there(chosen, progress) => talk::UNMET.into(),
            Self::Research => talk::about_research(chosen).into(),
            Self::Powers if !self.there(chosen, progress) => talk::not_yet(POWERS[chosen]),
            Self::Powers => talk::about_power(POWERS[chosen]).into(),
        }
    }
    /// Whether it was found yet.
    fn there(self, which: usize, progress: &Progress) -> bool {
        match self {
            Self::Towers => unlocked(TOWERS[which], progress.won()),
            Self::Research => progress.met(SUBJECTS[which]),
            Self::Powers => progress.won() >= POWERS[which].spec().after,
        }
    }
    /// What is paid with there, and how much of it there is.
    fn purse(self, chosen: usize, progress: &Progress) -> (Coin, u32) {
        match self {
            Self::Towers => (Coin::cinder(), progress.cinders),
            Self::Research => (Coin::core(SUBJECTS[chosen]), progress.free_cores(chosen)),
            Self::Powers => (Coin::star(), progress.free_stars()),
        }
    }
    /// The price of the next step, if there is one.
    fn price(self, which: usize, progress: &Progress) -> Option<u32> {
        match self {
            Self::Towers => progress.mastery_price(TOWERS[which]),
            Self::Research => progress.perks.price(which),
            Self::Powers => progress.power_price(POWERS[which]),
        }
    }
    /// Whether the next step can be paid.
    fn can(self, which: usize, progress: &Progress) -> bool {
        self.there(which, progress) && self.price(which, progress).is_some_and(|p| p <= self.purse(which, progress).1)
    }
    /// What is new, to lie there when somebody comes in.
    pub fn news(self, progress: &Progress) -> Option<usize> {
        match self {
            Self::Towers => talk::newest_tower(progress.won()).map(place),
            Self::Research => None,
            Self::Powers => talk::newest_power(progress.won()).map(|p| p as usize),
        }
    }
}

impl Progress {
    /// The price of the next step, if there is one.
    pub fn mastery_price(&self, t: Tower) -> Option<u32> {
        MASTERY_PRICE.get(usize::from(self.perks.mastered(t))).copied()
    }
    pub fn power_price(&self, p: Power) -> Option<u32> {
        Power::price(self.perks.power(p) + 1)
    }
    pub fn master(&mut self, t: Tower) -> bool {
        let price = self.mastery_price(t).filter(|p| *p <= self.cinders && unlocked(t, self.won()));
        if let Some(p) = price {
            self.cinders -= p;
            self.perks.mastery[t as usize] += 1;
        }
        price.is_some()
    }
    pub fn raise(&mut self, power: Power) -> bool {
        let price = self.power_price(power).filter(|p| *p <= self.free_stars() && self.won() >= power.spec().after);
        if price.is_some() {
            self.perks.powers[power as usize] += 1;
        }
        price.is_some()
    }
    /// Whether there is something in the workshop that could be bought now.
    pub fn can_buy(&self) -> bool {
        BENCHES.into_iter().any(|b| (0..b.many()).any(|i| b.can(i, self)))
    }
}

fn pips(p: &mut ChildSpawnerCommands, art: &Art, have: u8, of: u8, wide: f32, colour: Color) {
    p.spawn((row(3.0), Pickable::IGNORE)).with_children(|r| {
        for k in 0..of {
            r.spawn((
                Node { width: px(wide), height: px(7), ..default() },
                BackgroundColor(if k < have { colour } else { FAINT.with_alpha(0.45) }),
                Pickable::IGNORE,
            ));
        }
        r.spawn((
            art.text(format!("{have}/{of}"), 12.0, if have > 0 { colour } else { DIM }),
            Node { margin: UiRect::left(px(3)), ..default() },
        ));
    });
}

/// The room of a bench: whoever works there says something, and below are the things to choose from.
pub fn draw(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, bench: Bench, chosen: usize, voice: &Voice) {
    let (who, name) = bench.is();
    let (coin, have) = bench.purse(chosen, progress);
    title(p, art, Screen::Menu, name, Some((coin, have.to_string())));
    // the room itself: whoever is touched there says something more
    p.spawn((Act::Ask, Node { flex_grow: 1.0, ..default() }));
    let (name, does, _, colour) = who.is();
    p.spawn((shade(Node { padding: UiRect::axes(px(12), px(8)), min_height: px(92), ..column(2.0) }), Act::Ask)).with_children(|c| {
        c.spawn((row(7.0), Pickable::IGNORE)).with_children(|r| {
            r.spawn(art.strong(name, 16.0, colour));
            r.spawn(art.text(does, 13.0, DIM));
        });
        spoken(c, art, voice, 15.5);
    });
    tabs(p, art, BENCHES.map(|b| (Act::Bench(b), b.tab(), b == bench)));
    p.spawn((shade(Node { padding: UiRect::all(px(10)), height: px(BENCH), ..column(8.0) }), Pickable::IGNORE)).with_children(|p| {
        match bench {
            Bench::Towers => towers(p, art, progress, TOWERS[chosen]),
            Bench::Research => research(p, art, progress, chosen),
            Bench::Powers => powers(p, art, progress, POWERS[chosen]),
        }
    });
}

/// So high is the part with the things and their prices, in units of the interface.
const BENCH: f32 = 254.0;

/// A panel through which one can just make out the room.
fn shade(node: Node) -> impl Bundle {
    let node = Node { border: UiRect::all(px(1)), border_radius: cut(14.0), flex_shrink: 0.0, ..node };
    (node, BackgroundColor(PANEL), BorderColor::all(EDGE))
}

/// Something to put on the bench: small, one beside the other.
fn thing(p: &mut ChildSpawnerCommands, i: usize, here: bool, can: Option<Color>, size: Vec2, what: impl FnOnce(&mut ChildSpawnerCommands)) {
    let node = Node { width: px(size.x), height: px(size.y), ..column(3.0) };
    let edge = if here { OURS } else { can.map_or(EDGE, |c| c.with_alpha(0.75)) };
    p.spawn(button(Act::Choose(i), if here { Kind::Main } else { Kind::Plain }, middle(node)))
        .insert(BorderColor::all(edge))
        .with_children(what);
}

/// A tower nobody has found yet, or a creature nobody has met: its outline behind a lock. There is nothing to be had by touching it.
fn hidden(p: &mut ChildSpawnerCommands, art: &Art, id: &str, size: Vec2) {
    let node = Node { width: px(size.x), height: px(size.y), border: UiRect::all(px(1)), ..default() };
    p.spawn((middle(node), BorderColor::all(EDGE.with_alpha(0.4)), Pickable::IGNORE)).with_children(|b| {
        b.spawn(art.portrait(id, 38.0, DARK));
        b.spawn((Node { position_type: PositionType::Absolute, ..default() }, Pickable::IGNORE)).with_children(|b| {
            b.spawn(art.picture("lock", 16.0, DIM));
        });
    });
}

fn shelf() -> impl Bundle {
    (Node { flex_wrap: FlexWrap::Wrap, row_gap: px(5), justify_content: JustifyContent::Center, ..row(5.0) }, Pickable::IGNORE)
}

/// A few small strokes for how far it has got.
fn strokes(p: &mut ChildSpawnerCommands, have: u8, of: u8, colour: Color) {
    p.spawn((row(2.0), Pickable::IGNORE)).with_children(|r| {
        for k in 0..of {
            let back = BackgroundColor(if k < have { colour } else { FAINT.with_alpha(0.45) });
            r.spawn((Node { width: px(6), height: px(3), ..default() }, back, Pickable::IGNORE));
        }
    });
}

/// What it is called, and how far it has got.
fn head(p: &mut ChildSpawnerCommands, art: &Art, name: &str, have: u8, of: u8, colour: Color) {
    p.spawn((Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
        r.spawn(art.strong(name, 18.0, INK));
        if have > 0 || of > 0 {
            pips(r, art, have, of, 18.0, colour);
        }
    });
}

/// What pushes the price to the bottom, so that it is always in the same place.
fn gap(p: &mut ChildSpawnerCommands) {
    p.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
}

fn locked(p: &mut ChildSpawnerCommands, art: &Art, after: usize) {
    p.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
        r.spawn(art.picture("lock", 16.0, FAINT));
        r.spawn(art.text(format!("Win level {after}"), 14.0, DIM));
    });
}

fn towers(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, chosen: Tower) {
    p.spawn(shelf()).with_children(|s| {
        for (i, t) in TOWERS.into_iter().enumerate() {
            let known = unlocked(t, progress.won());
            let size = Vec2::new(46.0, 52.0);
            if !known {
                hidden(s, art, t.spec().id, size);
                continue;
            }
            let can = Bench::Towers.can(i, progress).then_some(CINDER);
            thing(s, i, t == chosen, can, size, |b| {
                b.spawn(art.portrait(t.spec().id, 38.0, Color::WHITE));
                strokes(b, progress.perks.mastered(t), MASTERY, CINDER);
            });
        }
    });
    head(p, art, chosen.spec().name, progress.perks.mastered(chosen), MASTERY, CINDER);
    p.spawn(art.text(step(chosen), 14.0, DIM));
    gap(p);
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        let node = Node { width: px(118), height: px(54), ..default() };
        r.spawn(button(Act::ShowTower(chosen), Kind::Plain, middle(node))).with_children(|b| {
            b.spawn(art.strong("DRAWINGS", 15.0, INK));
        });
        price(r, art, Act::Master(chosen), Bench::Towers, place(chosen), progress);
    });
}

/// What each step of mastery does.
fn step(t: Tower) -> &'static str {
    match t {
        Tower::Relay => "Each step: it helps 5% more",
        Tower::Cryo => "Each step: +2% cold, +1% range",
        _ => "Each step: +4% damage, +1% range",
    }
}

const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.95);

/// One tower from close up, with what the next step costs.
pub fn tower(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, t: Tower) {
    let s = t.spec();
    let rank = progress.perks.mastered(t);
    p.spawn((row(12.0), Pickable::IGNORE)).with_children(|r| {
        r.spawn(art.portrait(s.id, 108.0, Color::WHITE));
        r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(4.0) }, Pickable::IGNORE)).with_children(|c| {
            c.spawn(art.strong(s.name, 22.0, INK));
            c.spawn(art.text(s.about, 14.0, DIM));
            c.spawn(art.text(format!("{}. {} ember.", against(t), s.cost), 14.0, DIM));
        });
    });
    p.spawn((Node { flex_wrap: FlexWrap::Wrap, row_gap: px(2), ..row(16.0) }, Pickable::IGNORE)).with_children(|f| {
        for ((name, a), (_, b)) in facts(t, &t.stats(1, 0)).into_iter().zip(facts(t, &t.stats(3, 0))) {
            f.spawn((row(5.0), Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.text(name, 14.0, DIM));
                c.spawn(art.strong(if a == b { a } else { format!("{a} > {b}") }, 14.0, INK));
            });
        }
    });
    p.spawn(art.strong(format!("AT LEVEL {TOP}, ONE OF"), 13.0, OURS));
    for (i, (name, about)) in s.forms.into_iter().enumerate() {
        let there = i < 2 || rank >= THIRD;
        p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.strong(name, 16.0, if there { INK } else { FAINT }));
                c.spawn(art.text(about, 14.0, if there { DIM } else { FAINT }));
                for e in s.ends[i] {
                    let (name, about) = e.told();
                    c.spawn(art.text(format!("> {name}: {about}"), 13.0, if there { OURS } else { FAINT }));
                }
            });
            if !there {
                r.spawn(art.text(format!("Mastery {THIRD}"), 13.0, CINDER));
                r.spawn(art.picture("lock", 18.0, CINDER));
            }
        });
    }
}

/// What the next step costs, and the button to buy it.
fn price(p: &mut ChildSpawnerCommands, art: &Art, act: Act, bench: Bench, which: usize, progress: &Progress) {
    let node = Node { height: px(54), flex_grow: 1.0, flex_basis: px(0), justify_content: JustifyContent::Center, ..row(8.0) };
    let Some(n) = bench.price(which, progress) else {
        p.spawn((middle(node), Pickable::IGNORE)).with_children(|b| {
            b.spawn(art.picture("tick", 20.0, OURS));
            b.spawn(art.strong("As good as it gets", 16.0, OURS));
        });
        return;
    };
    let can = bench.can(which, progress);
    let (coin, _) = bench.purse(which, progress);
    p.spawn(button(act, if can { Kind::Main } else { Kind::Off }, node)).with_children(|b| {
        b.spawn(art.strong("IMPROVE", 18.0, if can { INK } else { FAINT }));
        if bench == Bench::Research {
            b.spawn(art.portrait(SUBJECTS[which].spec().id, 34.0, Color::WHITE.with_alpha(if can { 1.0 } else { 0.35 })));
        }
        b.spawn(coin.picture(art, 24.0, can));
        b.spawn(art.strong(n.to_string(), 18.0, if can { coin.ink } else { FAINT }));
    });
}

/// Gives back all that went into this room.
fn refund(p: &mut ChildSpawnerCommands, art: &Art, spent: u32, what: &str, colour: Color) {
    let node = Node { width: px(118), height: px(54), ..column(0.0) };
    p.spawn(button(Act::Refund, if spent > 0 { Kind::Plain } else { Kind::Off }, middle(node))).with_children(|b| {
        b.spawn(art.strong("TAKE BACK", 14.0, if spent > 0 { INK } else { FAINT }));
        let what = if spent == 1 { what.trim_end_matches('s') } else { what };
        b.spawn(art.text(format!("{spent} {what}"), 13.0, if spent > 0 { colour } else { FAINT }));
    });
}

fn powers(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, chosen: Power) {
    let there = |p: Power| progress.won() >= p.spec().after;
    p.spawn(shelf()).with_children(|s| {
        for (i, power) in POWERS.into_iter().enumerate() {
            let can = Bench::Powers.can(i, progress).then_some(GOLD);
            thing(s, i, power == chosen, can, Vec2::new(85.0, 64.0), |b| {
                b.spawn(art.picture(power.spec().id, 40.0, if there(power) { colour(power) } else { FAINT }));
                if there(power) {
                    strokes(b, progress.perks.power(power) + 1, POWER_RANKS, GOLD);
                } else {
                    b.spawn(art.picture("lock", 12.0, FAINT));
                }
            });
        }
    });
    let s = chosen.spec();
    if !there(chosen) {
        head(p, art, s.name, 0, 0, GOLD);
        p.spawn(art.text(s.about, 14.0, DIM));
        locked(p, art, s.after);
        return;
    }
    head(p, art, s.name, progress.perks.power(chosen) + 1, POWER_RANKS, GOLD);
    p.spawn(art.text(s.about, 14.0, DIM));
    let next = progress.power_price(chosen).map_or(String::new(), |_| format!(" Next: {}", s.more));
    p.spawn(art.text(format!("Ready every {:.0} s.{next}", s.charge), 13.0, INK));
    gap(p);
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        refund(r, art, progress.spent_stars(), "stars", GOLD);
        price(r, art, Act::Raise(chosen), Bench::Powers, chosen as usize, progress);
    });
}

fn research(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, chosen: usize) {
    p.spawn(shelf()).with_children(|s| {
        for (i, who) in SUBJECTS.into_iter().enumerate() {
            let size = Vec2::new(67.0, 52.0);
            if !Bench::Research.there(i, progress) {
                hidden(s, art, who.spec().id, size);
                continue;
            }
            let can = Bench::Research.can(i, progress).then_some(CORE);
            let (coin, have) = Bench::Research.purse(i, progress);
            thing(s, i, i == chosen, can, size, |b| {
                b.spawn((row(2.0), Pickable::IGNORE)).with_children(|r| {
                    r.spawn(art.portrait(who.spec().id, 38.0, Color::WHITE));
                    r.spawn((Node { align_items: AlignItems::Center, ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
                        c.spawn(coin.picture(art, 18.0, have > 0));
                        c.spawn(art.strong(have.to_string(), 13.0, if have > 0 { CORE } else { FAINT }));
                    });
                });
                strokes(b, progress.perks.ranks[i], RANKS, CORE);
            });
        }
    });
    if !Bench::Research.there(chosen, progress) {
        // (so it is before the first fight)
        p.spawn(art.text("There is nothing to look at until you have met one of them.", 14.0, DIM));
        return;
    }
    let (name, about) = RESEARCH[chosen];
    head(p, art, name, progress.perks.ranks[chosen], RANKS, CORE);
    p.spawn(art.text(format!("Each step: {about}"), 14.0, DIM));
    gap(p);
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        refund(r, art, (0..RESEARCH.len()).map(|i| progress.perks.spent(i)).sum(), "cores", CORE);
        price(r, art, Act::Buy(chosen), Bench::Research, chosen, progress);
    });
}
