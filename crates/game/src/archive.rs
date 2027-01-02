//! The archive: every talk that was heard, and a sheet for each creature that was met and each tower that was found. What
//! a sheet is about turns above it (`turntable.rs`).

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, LAST, TOP, TOWERS, Tower, ending, path};
use game3_sim::levels::{LEVELS, Level, unlocked};
use game3_sim::perks::{MASTERY, THIRD};
use game3_sim::sim::{BREEDS, Breed, boosted};

use crate::better;
use crate::dress;
use crate::hud::{against, facts, traits};
use crate::menus::{fixed, header, list, sector_colour, tabs, title};
use crate::save::Progress;
use crate::story;
use crate::talk;
use crate::turntable::{Exhibit, Handle};
use crate::ui::*;

const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.95);

pub fn shelves(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, shelf: Shelf, at: Vec2) {
    title(p, art, Screen::Menu, "ARCHIVE", None);
    let all = [(Shelf::Story, "STORY"), (Shelf::Creatures, "CREATURES"), (Shelf::Towers, "TOWERS")];
    tabs(p, art, all.map(|(s, name)| (Act::Shelf(s), name, s == shelf)));
    let gap = if shelf == Shelf::Story { 8.0 } else { 0.0 };
    list(p, at, gap).with_children(|l| match shelf {
        Shelf::Story => talks(l, art, progress),
        Shelf::Creatures => creatures(l, art, progress),
        Shelf::Towers => towers(l, art, progress),
    });
}

fn talks(l: &mut ChildSpawnerCommands, art: &Art, progress: &Progress) {
    let mut order: Vec<usize> = (0..story::NOTES.len()).filter(|n| story::known(*n, progress)).collect();
    order.sort_by_key(|n| story::NOTES[*n].before);
    if order.is_empty() {
        l.spawn(art.text("What is said over the radio is kept here.", 16.0, DIM));
    }
    for n in order {
        let note = &story::NOTES[n];
        let node = fixed(Node { height: px(54), padding: UiRect::horizontal(px(16)), ..row(12.0) });
        l.spawn(button(Act::Replay(n), Kind::Plain, node)).with_children(|b| {
            let (mark, colour) = match note.before {
                0 => ("-".into(), DIM),
                b if b <= LEVELS.len() => (b.to_string(), sector_colour(Level::sector(b - 1))),
                _ => ("*".into(), GOLD),
            };
            b.spawn((art.strong(mark, 17.0, colour), Node { width: px(26), ..default() }));
            b.spawn((Node { flex_grow: 1.0, ..default() }, art.strong(note.title, 18.0, INK)));
            if !progress.heard.contains(&n) {
                b.spawn(art.strong("NEW", 13.0, GOLD));
            }
        });
    }
}

/// One beside the other: small pictures to touch, and the outlines of those nobody knows yet.
fn grid<T: Copy>(
    l: &mut ChildSpawnerCommands,
    art: &Art,
    all: &[T],
    of: impl Fn(T) -> (&'static str, &'static str, Act, bool),
    none: &str,
) {
    let grid = fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(10), justify_content: JustifyContent::Center, ..row(10.0) });
    l.spawn((grid, Pickable::IGNORE)).with_children(|g| {
        for (id, name, act, known) in all.iter().map(|t| of(*t)) {
            let node = Node { width: px(116), height: px(134), ..column(2.0) };
            if !known {
                // only an outline, and nothing to be had by touching it
                let node = Node { border: UiRect::all(px(1)), ..node };
                g.spawn((middle(node), BorderColor::all(EDGE.with_alpha(0.4)), Pickable::IGNORE)).with_children(|b| {
                    b.spawn(art.portrait(id, 88.0, DARK));
                    b.spawn((art.strong(none, 14.0, FAINT), TextLayout::justify(Justify::Center)));
                });
                continue;
            }
            g.spawn(button(act, Kind::Plain, middle(node))).with_children(|b| {
                b.spawn(art.portrait(id, 88.0, Color::WHITE));
                b.spawn((art.strong(name, 14.0, INK), TextLayout::justify(Justify::Center)));
            });
        }
    });
}

fn count(l: &mut ChildSpawnerCommands, art: &Art, text: String) {
    l.spawn((art.text(text, 15.0, DIM), Node { margin: UiRect::bottom(px(8)), ..default() }));
}

fn creatures(l: &mut ChildSpawnerCommands, art: &Art, progress: &Progress) {
    let met = ENEMIES.into_iter().filter(|e| progress.met(*e)).count();
    count(l, art, format!("{met} of {} met. Touch one to read about it.", ENEMIES.len()));
    grid(l, art, &ENEMIES, |e| (e.spec().id, e.spec().name, Act::ShowEnemy(e), progress.met(e)), "Not met yet");
    l.spawn((art.strong("WHO LEADS THEM", 15.0, BAD), Node { margin: UiRect::vertical(px(8)), ..default() }));
    for b in BREEDS {
        let known = progress.met_leader(b);
        let node = fixed(Node { padding: UiRect::all(px(10)), margin: UiRect::bottom(px(8)), ..row(12.0) });
        l.spawn((panel(node), Pickable::IGNORE)).with_children(|r| {
            let kind = if b == Breed::Drifter { Enemy::Spore } else { Enemy::Crawler };
            let colour = if known { Color::WHITE } else { DARK };
            r.spawn(art.portrait(&dress::portrait(kind, Some(b)), 88.0, colour));
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(3.0) }, Pickable::IGNORE)).with_children(|c| {
                let (name, about) = b.told();
                c.spawn(art.strong(if known { name } else { "Not met yet" }, 17.0, if known { INK } else { FAINT }));
                if known {
                    c.spawn(art.text(format!("{about}."), 14.0, DIM));
                    c.spawn(art.text(story::leads(b), 14.0, INK));
                }
            });
        });
    }
}

fn towers(l: &mut ChildSpawnerCommands, art: &Art, progress: &Progress) {
    let found = |t| unlocked(t, progress.won());
    let many = TOWERS.into_iter().filter(|t| found(*t)).count();
    count(l, art, format!("{many} of {} found. Touch one to see all it can become.", TOWERS.len()));
    grid(l, art, &TOWERS, |t| (t.spec().id, t.spec().name, Act::ShowTower(t), found(t)), "Not found yet");
}

/// The place above a sheet in which something turns: a finger turns it as well.
fn stage(p: &mut ChildSpawnerCommands, art: &Art, arrows: bool) {
    let node = Node { flex_grow: 1.0, justify_content: JustifyContent::SpaceBetween, ..row(0.0) };
    p.spawn((Handle, node)).with_children(|s| {
        for (by, turned) in [(-1, 0.0), (1, std::f32::consts::PI)].into_iter().filter(|_| arrows) {
            s.spawn(button(Act::Flip(by), Kind::Plain, middle(Node { width: px(46), height: px(64), ..default() }))).with_children(|b| {
                b.spawn(art.picture("back", 24.0, INK)).insert(UiTransform::from_rotation(Rot2::radians(turned)));
            });
        }
    });
}

/// What is told of it, drawn with the finger where there is more.
fn sheet(
    p: &mut ChildSpawnerCommands,
    of: Exhibit,
    at: Vec2,
    head: impl FnOnce(&mut ChildSpawnerCommands),
    rest: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let node = Node { height: vh(of.sheet()), flex_shrink: 0.0, padding: UiRect::all(px(12)), ..column(10.0) };
    p.spawn((panel(node), Pickable::IGNORE)).with_children(|p| {
        head(p);
        list(p, at, 7.0).with_children(rest);
    });
}

/// A number and what it is.
fn fact(p: &mut ChildSpawnerCommands, art: &Art, name: &str, was: Option<String>, value: String) {
    p.spawn((fixed(Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
        r.spawn(art.text(name, 15.0, DIM));
        r.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
            if let Some(was) = was {
                r.spawn(art.text(format!("{was}  >"), 14.0, FAINT));
            }
            r.spawn(art.strong(value, 15.0, INK));
        });
    });
}

/// What somebody wrote about it, below a line.
fn notes(p: &mut ChildSpawnerCommands, art: &Art, whose: &str, colour: Color, lines: &[&str], more: Option<String>) {
    let node = fixed(Node { padding: UiRect::top(px(6)), border: UiRect::top(px(1)), ..column(5.0) });
    p.spawn((node, BorderColor::all(EDGE), Pickable::IGNORE)).with_children(|c| {
        c.spawn(art.strong(whose, 13.0, colour));
        for line in lines {
            c.spawn(art.text(*line, 15.0, INK));
        }
        if let Some(more) = more {
            c.spawn(art.text(more, 14.0, FAINT));
        }
    });
}

pub fn creature(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, e: Enemy, at: Vec2) {
    header(p, art, Act::Close, e.spec().name, None);
    stage(p, art, false);
    let about = |p: &mut ChildSpawnerCommands| {
        p.spawn(art.text(e.spec().about, 15.0, DIM));
    };
    sheet(p, Exhibit::Creature(e), at, about, |p| known(p, art, progress, e));
}

/// All that is known about a creature but its name.
pub fn known(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, e: Enemy) {
    let s = e.spec();
    let killed = progress.kills(e);
    let (seen, found) = story::lore(e);
    for (name, value) in [
        ("Health", format!("{:.0}", s.health)),
        ("Speed", format!("{:.1} hexes/s", s.speed)),
        ("Ember", s.ember.to_string()),
        ("Costs the reactor", s.bite.to_string()),
        ("Killed by you", killed.to_string()),
    ] {
        fact(p, art, name, None, value);
    }
    p.spawn((fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(6), ..row(6.0) }), Pickable::IGNORE)).with_children(|r| {
        for (text, colour) in traits(e) {
            let node = Node { padding: UiRect::axes(px(9), px(3)), border: UiRect::all(px(1)), border_radius: cut(7.0), ..default() };
            r.spawn((node, BorderColor::all(colour), Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.text(text, 14.0, colour));
            });
        }
    });
    let whole = killed >= story::enough(e);
    let lines = [seen, found];
    let more = (!whole).then(|| match story::enough(e) {
        1 => "More when one of them is dead.".into(),
        n => format!("More when {n} of them are dead ({killed} so far)."),
    });
    notes(p, art, "DR. NWOSU'S NOTES", GOOD, if whole { &lines } else { &lines[..1] }, more);
}

/// All a tower can be, one after the other: its levels, and then each path with its endings.
pub fn pages(t: Tower) -> Vec<(u8, u8)> {
    let paths = (0..3).flat_map(|p| {
        let ends = 0..t.spec().ends[p as usize].len() as u8;
        std::iter::once((TOP, p)).chain(ends.map(move |e| (LAST, ending(p, e))))
    });
    (1..TOP).map(|l| (l, 0)).chain(paths).collect()
}

/// The one that comes so many after it, round and round.
pub fn flip(t: Tower, page: (u8, u8), by: i8) -> (u8, u8) {
    let all = pages(t);
    let here = all.iter().position(|p| *p == page).unwrap_or(0) as i32;
    all[(here + i32::from(by)).rem_euclid(all.len() as i32) as usize]
}

/// What it was one step before.
fn before((level, form): (u8, u8)) -> Option<(u8, u8)> {
    match level {
        1 => None,
        LAST => Some((TOP, path(form))),
        _ => Some((level - 1, 0)),
    }
}

/// Whether one comes past the first on the way to the second, or is there.
fn leads((level, form): (u8, u8), to: (u8, u8)) -> bool {
    level < TOP && level <= to.0 || level == TOP && to.0 >= TOP && path(form) == path(to.1) || (level, form) == to
}

pub fn tower(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, t: Tower, page: (u8, u8), at: Vec2) {
    let s = t.spec();
    let (level, form) = page;
    header(p, art, Act::Close, s.name, None);
    stage(p, art, true);
    let rank = progress.perks.mastered(t);
    let now = |(level, form): (u8, u8)| facts(t, &boosted(t, level, form, Hex::new(0, 0), &[], &progress.perks));
    let (name, about) = match (level, t.ending(level, form)) {
        (_, Some(e)) => e.told(),
        (TOP.., None) => s.forms[path(form) as usize],
        _ => (s.name, s.about),
    };
    sheet(
        p,
        Exhibit::Tower(t, level, form),
        at,
        |p| tree(p, art, t, page, rank >= THIRD),
        |p| {
            p.spawn((fixed(Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
                r.spawn(art.strong(name, 18.0, INK));
                r.spawn(art.strong(format!("LEVEL {level}"), 13.0, OURS));
            });
            p.spawn(art.text(about, 15.0, DIM));
            if path(form) == 2 && level >= TOP && rank < THIRD {
                p.spawn(art.text(format!("Yours from mastery {THIRD} on, in the tech lab."), 14.0, CINDER));
            }
            let all: u32 = (1..=level).map(|l| t.price(l)).sum();
            let price = t.price(level);
            fact(p, art, "Ember", None, if level == 1 { price.to_string() } else { format!("{price}, {all} in all") });
            let reach = if t.reach(level, form) == t.spec().reach { against(t) } else { "Air and ground" };
            if t != Tower::Relay {
                fact(p, art, "Hits", None, reach.into());
            }
            let old = before(page).map(now).unwrap_or_default();
            for (name, value) in now(page) {
                let was = old.iter().find(|o| o.0 == name && o.1 != value).map(|o| o.1.clone());
                fact(p, art, name, was, value);
            }
            let said: Vec<&str> = std::iter::once(talk::about_tower(t)).chain((1..=rank).map(|r| better::mastered(t, r))).collect();
            let more = (rank < MASTERY).then(|| format!("More with each step of mastery ({rank} of {MASTERY} so far)."));
            notes(p, art, "REYES' NOTES", THEIRS, &said, more);
        },
    );
}

/// Its levels, and below them the three paths with what each can end in: all of it to touch.
fn tree(p: &mut ChildSpawnerCommands, art: &Art, t: Tower, page: (u8, u8), third: bool) {
    let leaf = |p: &mut ChildSpawnerCommands, to: (u8, u8), text: &str, high: f32, size: f32| {
        let (here, on) = (to == page, leads(to, page));
        let shut = to.0 >= TOP && path(to.1) == 2 && !third;
        let node = Node { height: px(high), flex_grow: 1.0, flex_basis: px(0), flex_shrink: 0.0, ..row(5.0) };
        let mut leaf = p.spawn(button(Act::Page(to.0, to.1), if here { Kind::Main } else { Kind::Plain }, middle(node)));
        if on {
            leaf.insert(BorderColor::all(OURS));
        }
        leaf.with_children(|b| {
            if shut {
                b.spawn(art.picture("lock", 12.0, CINDER));
            }
            b.spawn((art.strong(text, size, if here || on { INK } else { DIM }), TextLayout::justify(Justify::Center)));
        });
    };
    let line = |p: &mut ChildSpawnerCommands, on: bool, node: Node| {
        p.spawn((Node { position_type: PositionType::Absolute, ..node }, BackgroundColor(if on { OURS } else { EDGE }), Pickable::IGNORE));
    };
    p.spawn((fixed(column(0.0)), Pickable::IGNORE)).with_children(|p| {
        p.spawn((row(0.0), Pickable::IGNORE)).with_children(|r| {
            for level in 1..TOP {
                if level > 1 {
                    let on = leads((level, 0), page);
                    r.spawn((
                        Node { width: px(8), height: px(2), ..default() },
                        BackgroundColor(if on { OURS } else { EDGE }),
                        Pickable::IGNORE,
                    ));
                }
                leaf(r, (level, 0), &format!("LEVEL {level}"), 38.0, 13.0);
            }
        });
        fork(p, line, (page.0 >= TOP).then(|| path(page.1)));
        p.spawn((Node { align_items: AlignItems::FlexStart, ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
            for (i, (name, _)) in t.spec().forms.into_iter().enumerate() {
                let (ends, i) = (t.spec().ends[i], i as u8);
                r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
                    // (in a row of its own, so that it is as wide as its path)
                    c.spawn((row(0.0), Pickable::IGNORE)).with_children(|r| leaf(r, (TOP, i), name, 38.0, 13.0));
                    let chosen = (0..ends.len()).find(|k| (LAST, ending(i, *k as u8)) == page);
                    for (k, e) in ends.iter().enumerate() {
                        let node = Node { padding: UiRect { left: px(13), top: px(6), ..default() }, ..row(0.0) };
                        c.spawn((node, Pickable::IGNORE)).with_children(|r| {
                            // both come from the path: it is one or the other
                            line(r, chosen == Some(k), Node { left: px(5), top: px(21), width: px(8), height: px(2), ..default() });
                            line(r, chosen >= Some(k), Node { left: px(5), top: px(0), width: px(2), height: px(23), ..default() });
                            if k + 1 < ends.len() {
                                line(r, chosen > Some(k), Node { left: px(5), top: px(23), bottom: px(0), width: px(2), ..default() });
                            }
                            leaf(r, (LAST, ending(i, k as u8)), e.told().0, 32.0, 12.5);
                        });
                    }
                });
            }
        });
    });
}

/// The lines from the third level to each of the paths; the one to the path that is taken is lit.
fn fork(p: &mut ChildSpawnerCommands, line: impl Fn(&mut ChildSpawnerCommands, bool, Node), taken: Option<u8>) {
    // (where the middle of a column is: a third of the width each, and a little between them)
    let at = |i: u8, top: f32| {
        let (left, more) = (100.0 / 6.0 + 100.0 / 3.0 * f32::from(i), (f32::from(i) - 1.0) * 2.7 - 1.0);
        Node { left: percent(left), margin: UiRect::left(px(more)), top: px(top), ..default() }
    };
    p.spawn((Node { height: px(14), ..default() }, Pickable::IGNORE)).with_children(|p| {
        line(p, taken.is_some(), Node { width: px(2), height: px(7), ..at(2, 0.0) });
        // what is lit lies over the rest
        for (i, on) in [(0, false), (taken.unwrap_or(2), taken.is_some())] {
            let from = at(i, 6.0);
            let margin = UiRect { right: px(-3.7), ..from.margin };
            line(p, on, Node { right: percent(100.0 / 6.0), height: px(2), margin, ..from });
        }
        (0..3).for_each(|i| line(p, taken == Some(i), Node { width: px(2), height: px(8), ..at(i, 6.0) }));
    });
}
