//! Where all that lasts is bought: research for stars, mastery of towers and powers for cinders.

use bevy::prelude::*;
use game3_sim::kinds::{TOP, TOWERS, Tower};
use game3_sim::levels::unlocked;
use game3_sim::perks::{MASTERY, MASTERY_PRICE, RANKS, RESEARCH, THIRD};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use crate::hud::{against, facts, wide};
use crate::menus::{fixed, list, purse, tabs, title};
use crate::powers::colour;
use crate::save::Progress;
use crate::ui::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bench {
    Towers,
    Powers,
    Research,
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
        let price = self.power_price(power).filter(|p| *p <= self.cinders && self.won() >= power.spec().after);
        if let Some(p) = price {
            self.cinders -= p;
            self.perks.powers[power as usize] += 1;
        }
        price.is_some()
    }
    /// Whether there is something in the workshop that could be bought now.
    pub fn can_buy(&self) -> bool {
        let stars = self.free_stars();
        (0..RESEARCH.len()).any(|i| self.perks.price(i).is_some_and(|p| p <= stars))
            || self.towers().into_iter().any(|t| self.mastery_price(t).is_some_and(|p| p <= self.cinders))
            || POWERS.into_iter().any(|p| self.won() >= p.spec().after && self.power_price(p).is_some_and(|c| c <= self.cinders))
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

pub fn draw(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, bench: Bench, at: Vec2) {
    title(p, art, Screen::Menu, "WORKSHOP", purse(progress));
    let all = [(Bench::Towers, "TOWERS"), (Bench::Powers, "POWERS"), (Bench::Research, "RESEARCH")];
    tabs(p, art, all.map(|(b, text)| (Act::Bench(b), text, b == bench)));
    match bench {
        Bench::Towers => towers(p, art, progress, at),
        Bench::Powers => powers(p, art, progress, at),
        Bench::Research => research(p, art, progress, at),
    }
}

fn towers(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    list(p, at, 10.0).with_children(|l| {
        l.spawn(art.text("Every fight leaves cinders. They make a tower better for good.", 15.0, DIM));
        let grid = fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(10), justify_content: JustifyContent::Center, ..row(10.0) });
        l.spawn((grid, Pickable::IGNORE)).with_children(|g| {
            for t in TOWERS {
                let known = unlocked(t, progress.won());
                let can = known && progress.mastery_price(t).is_some_and(|p| p <= progress.cinders);
                let node = Node { width: px(116), height: px(138), ..column(4.0) };
                g.spawn(button(Act::ShowTower(t), Kind::Plain, middle(node)))
                    .insert(BorderColor::all(if can { CINDER.with_alpha(0.8) } else { EDGE }))
                    .with_children(|b| {
                        b.spawn(art.portrait(t.spec().id, 80.0, if known { Color::WHITE } else { Color::srgba(0.0, 0.0, 0.0, 0.95) }));
                        b.spawn((
                            art.strong(if known { t.spec().name } else { "Not found yet" }, 14.0, if known { INK } else { FAINT }),
                            TextLayout::justify(Justify::Center),
                        ));
                        if known {
                            pips(b, art, progress.perks.mastered(t), MASTERY, 11.0, CINDER);
                        }
                    });
            }
        });
    });
}

/// One tower from close up, with what the next step costs.
pub fn tower(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, t: Tower) {
    let s = t.spec();
    let known = unlocked(t, progress.won());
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
    if !known {
        return;
    }
    p.spawn((Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(px(4)), ..row(8.0) }, Pickable::IGNORE))
        .with_children(|r| {
            r.spawn(art.strong("MASTERY", 15.0, CINDER));
            pips(r, art, rank, MASTERY, 32.0, CINDER);
        });
    let what = match t {
        Tower::Relay => "Each step: it helps 5% more",
        Tower::Cryo => "Each step: +2% cold, +1% range",
        _ => "Each step: +4% damage, +1% range",
    };
    p.spawn(art.text(what, 14.0, DIM));
    price(p, art, Act::Master(t), progress.mastery_price(t), progress.cinders);
}

fn price(p: &mut ChildSpawnerCommands, art: &Art, act: Act, price: Option<u32>, have: u32) {
    let Some(n) = price else {
        p.spawn((art.strong("As good as it gets", 16.0, OURS), TextLayout::justify(Justify::Center)));
        return;
    };
    let can = n <= have;
    let node = Node { height: px(54), justify_content: JustifyContent::Center, flex_shrink: 0.0, ..row(8.0) };
    p.spawn(button(act, if can { Kind::Main } else { Kind::Off }, node)).with_children(|b| {
        b.spawn(art.strong("IMPROVE", 18.0, if can { INK } else { FAINT }));
        b.spawn(art.picture("cinder", 20.0, if can { CINDER } else { FAINT }));
        b.spawn(art.strong(n.to_string(), 18.0, if can { CINDER } else { FAINT }));
    });
}

fn powers(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    list(p, at, 10.0).with_children(|l| {
        l.spawn(art.text("What you do with your own hand in a fight. Better with cinders.", 15.0, DIM));
        for power in POWERS {
            let s = power.spec();
            let there = progress.won() >= s.after;
            let rank = if there { progress.perks.power(power) + 1 } else { 0 };
            let node = Node { padding: UiRect::all(px(12)), flex_shrink: 0.0, ..column(8.0) };
            l.spawn((panel(node), Pickable::IGNORE)).with_children(|c| {
                c.spawn((row(12.0), Pickable::IGNORE)).with_children(|r| {
                    r.spawn(art.picture(s.id, 52.0, if there { colour(power) } else { FAINT }));
                    r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(3.0) }, Pickable::IGNORE)).with_children(|c| {
                        c.spawn(art.strong(s.name, 18.0, if there { INK } else { FAINT }));
                        c.spawn(art.text(s.about, 14.0, DIM));
                    });
                });
                if !there {
                    c.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
                        r.spawn(art.picture("lock", 16.0, FAINT));
                        r.spawn(art.text(format!("Win level {}", s.after), 14.0, DIM));
                    });
                    return;
                }
                c.spawn((Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
                    r.spawn(art.text(format!("Ready every {:.0} s. Next: {}", s.charge, s.more), 13.0, DIM));
                });
                pips(c, art, rank, POWER_RANKS, 40.0, CINDER);
                price(c, art, Act::Raise(power), progress.power_price(power), progress.cinders);
            });
        }
    });
}

fn research(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    list(p, at, 8.0).with_children(|l| {
        l.spawn(art.text("Winning levels brings stars. Spend them here, and take them back whenever you like.", 15.0, DIM));
        for (i, (name, about)) in RESEARCH.iter().enumerate() {
            let price = progress.perks.price(i);
            let can = price.is_some_and(|p| p <= progress.free_stars());
            let node = Node { padding: UiRect { left: px(14), right: px(12), top: px(9), bottom: px(9) }, min_height: px(74), ..row(10.0) };
            l.spawn(button(Act::Buy(i), if can { Kind::Plain } else { Kind::Off }, fixed(node))).with_children(|b| {
                b.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(4.0) }, Pickable::IGNORE)).with_children(|c| {
                    c.spawn(art.strong(*name, 17.0, INK));
                    c.spawn(art.text(*about, 14.0, DIM));
                    pips(c, art, progress.perks.ranks[i], RANKS, 26.0, OURS);
                });
                match price {
                    Some(n) => {
                        b.spawn(art.picture("star", 20.0, if can { GOLD } else { FAINT }));
                        b.spawn(art.strong(n.to_string(), 20.0, if can { GOLD } else { FAINT }));
                    }
                    None => {
                        b.spawn(art.picture("tick", 24.0, OURS));
                    }
                }
            });
        }
    });
    let spent = progress.perks.spent();
    wide(p, art, Act::Refund, if spent > 0 { Kind::Plain } else { Kind::Off }, &format!("TAKE BACK {spent} STARS"));
}
