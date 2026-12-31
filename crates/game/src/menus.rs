//! All screens outside the field.

use bevy::prelude::*;
use game3_sim::hex::Hex;
use game3_sim::kinds::{ENEMIES, Enemy, TOP, TOWERS, Tower};
use game3_sim::levels::{LEVELS, Level, PER_SECTOR, SECTORS, unlocked};
use game3_sim::map::{COLS, Cell, ROWS};
use game3_sim::maps;
use game3_sim::perks::{RANKS, RESEARCH};
use game3_sim::strengths::ADVISED;

use crate::battle::{Battle, Begin, demo_level};
use crate::board::BIOMES;
use crate::hud::{self, Hud, against, facts, traits, wide};
use crate::models::Models;
use crate::save::Progress;
use crate::sound::Sounds;
use crate::ui::*;

#[derive(Resource)]
pub struct Nav {
    pub screen: Screen,
    pub sector: usize,
    pub level: usize,
    towers: bool,
    detail: Option<Detail>,
    /// Drawn anew when set.
    pub dirty: bool,
    drawn: Option<Screen>,
    /// Seconds in which a new look has to prove that it works.
    trial: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Tower(Tower),
    Enemy(Enemy),
}

impl Default for Nav {
    fn default() -> Self {
        Self { screen: Screen::Loading, sector: 0, level: 0, towers: true, detail: None, dirty: true, drawn: None, trial: 0.0 }
    }
}

#[derive(Component)]
struct Root;

#[derive(Component)]
struct LoadBar;

pub const LOADOUT: usize = 6;

pub fn sector_colour(sector: usize) -> Color {
    [
        Color::srgb(0.72, 0.58, 1.0),
        Color::srgb(0.50, 0.86, 1.0),
        Color::srgb(0.56, 0.95, 0.42),
        Color::srgb(1.0, 0.55, 0.26),
        Color::srgb(1.0, 0.42, 0.68),
    ][sector]
}

fn loaded(
    models: Res<Models>,
    mut nav: ResMut<Nav>,
    mut bar: Query<&mut Node, With<LoadBar>>,
    mut commands: Commands,
    begin: Option<Res<Begin>>,
    mut progress: ResMut<Progress>,
) {
    for mut node in &mut bar {
        node.width = percent(100.0 * models.part);
    }
    if models.done && nav.screen == Screen::Loading {
        nav.screen = Screen::Menu;
        nav.dirty = true;
        if !progress.settings.proven {
            progress.settings.trying = true;
            progress.save();
            nav.trial = 4.0;
        }
        if begin.is_none() {
            commands.insert_resource(demo(0));
        }
    }
}

/// Something to look at behind the menu.
fn demo(n: usize) -> Begin {
    let level = demo_level([6, 23, 12, 33, 44][n % 5]);
    let loadout = ADVISED[level].iter().filter_map(|id| Tower::from_id(id)).collect();
    Begin { level, loadout, demo: true, endless: false }
}

fn fill_loadout(progress: &mut Progress, level: usize, anew: bool) {
    let have = progress.towers();
    let mut six: Vec<Tower> = if anew { vec![] } else { progress.loadout.iter().copied().filter(|t| have.contains(t)).collect() };
    let advised = ADVISED[level].iter().filter_map(|id| Tower::from_id(id));
    for t in advised.chain(have.iter().copied()) {
        if six.len() < LOADOUT.min(have.len()) && have.contains(&t) && !six.contains(&t) && (anew || six.len() < LOADOUT) {
            six.push(t);
        }
    }
    six.sort_by_key(|t| *t as usize);
    progress.loadout = six;
}

fn act(
    mut commands: Commands,
    mut acts: ResMut<Acts>,
    mut nav: ResMut<Nav>,
    mut progress: ResMut<Progress>,
    mut battle: Option<ResMut<Battle>>,
    mut sounds: ResMut<Sounds>,
    keys: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    time: Res<Time<Real>>,
) {
    if nav.trial > 0.0 {
        nav.trial -= time.delta_secs();
        if nav.trial <= 0.0 {
            progress.settings.trying = false;
            progress.settings.proven = true;
            progress.save();
        }
    }
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::BrowserBack]) {
        let back = match nav.screen {
            _ if nav.detail.is_some() => Some(Act::Close),
            Screen::Loading => None,
            Screen::Menu => {
                exit.write(AppExit::Success);
                None
            }
            Screen::Levels | Screen::Settings | Screen::Research | Screen::Codex => Some(Act::Go(Screen::Menu)),
            Screen::Briefing => Some(Act::Go(Screen::Levels)),
            Screen::Battle => Some(if battle.as_ref().is_some_and(|b| b.over > 0.0) { Act::Leave } else { Act::Pause }),
        };
        acts.0.extend(back);
    }
    for act in std::mem::take(&mut acts.0) {
        sounds.play("tap");
        nav.dirty = true;
        match act {
            Act::Go(screen) => {
                nav.screen = screen;
                nav.detail = None;
            }
            Act::Continue => {
                nav.level = progress.won().min(LEVELS.len() - 1);
                nav.sector = Level::sector(nav.level);
                fill_loadout(&mut progress, nav.level, false);
                nav.screen = Screen::Briefing;
            }
            Act::Sector(n) => nav.sector = n,
            Act::Level(n) if progress.open(n) => {
                nav.level = n;
                fill_loadout(&mut progress, n, false);
                nav.screen = Screen::Briefing;
            }
            Act::Level(_) => sounds.play("refuse"),
            Act::Pick(t) => {
                if let Some(i) = progress.loadout.iter().position(|x| *x == t) {
                    progress.loadout.remove(i);
                } else if progress.loadout.len() < LOADOUT {
                    progress.loadout.push(t);
                    progress.loadout.sort_by_key(|t| *t as usize);
                } else {
                    sounds.play("refuse");
                }
            }
            Act::Advised => fill_loadout(&mut progress, nav.level, true),
            Act::Start | Act::Endless => {
                if progress.loadout.is_empty() {
                    sounds.play("refuse");
                    continue;
                }
                progress.save();
                let endless = act == Act::Endless;
                commands.insert_resource(Begin { level: nav.level, loadout: progress.loadout.clone(), demo: false, endless });
                nav.screen = Screen::Battle;
            }
            Act::Buy(i) => match progress.perks.price(i) {
                Some(p) if p <= progress.free_stars() => {
                    progress.perks.0[i] += 1;
                    progress.save();
                    sounds.play("upgrade");
                }
                _ => sounds.play("refuse"),
            },
            Act::Refund => {
                progress.perks = default();
                progress.save();
                sounds.play("sell");
            }
            Act::Set(what, by) => {
                let s = &mut progress.settings;
                let step = |v: u8| v.saturating_add_signed(by).min(10);
                match what {
                    Setting::Music => s.music = step(s.music),
                    Setting::Sound => s.sound = step(s.sound),
                    Setting::Glow => s.glow = !s.glow,
                    Setting::Shadows => s.shadows = !s.shadows,
                    Setting::Smooth => s.smooth = !s.smooth,
                    Setting::Shake => s.shake = !s.shake,
                    Setting::Fps => s.fps = !s.fps,
                }
                if matches!(what, Setting::Glow | Setting::Shadows | Setting::Smooth) {
                    progress.settings.trying = true;
                    nav.trial = 4.0;
                }
                progress.save();
            }
            Act::Towers(yes) => nav.towers = yes,
            Act::ShowTower(t) => nav.detail = Some(Detail::Tower(t)),
            Act::ShowEnemy(e) => nav.detail = Some(Detail::Enemy(e)),
            Act::Close => nav.detail = None,
            Act::Call => {
                if let Some(b) = &mut battle {
                    if b.sim.can_call() { b.sim.call_wave() } else { sounds.play("refuse") }
                }
            }
            Act::Speed => {
                if let Some(b) = &mut battle {
                    b.speed = b.speed % 3 + 1;
                }
            }
            Act::Pause => {
                if let Some(b) = &mut battle {
                    b.paused = !b.paused;
                }
            }
            Act::Again => {
                if let Some(b) = &battle {
                    commands.insert_resource(Begin {
                        level: b.level,
                        loadout: b.loadout.clone(),
                        demo: false,
                        endless: b.record.is_some(),
                    });
                }
            }
            Act::Next => {
                nav.level = (nav.level + 1).min(LEVELS.len() - 1);
                nav.sector = Level::sector(nav.level);
                fill_loadout(&mut progress, nav.level, false);
                nav.screen = Screen::Briefing;
                commands.insert_resource(demo(nav.sector));
            }
            Act::Leave => {
                nav.sector = Level::sector(nav.level);
                nav.screen = Screen::Levels;
                commands.insert_resource(demo(nav.sector));
            }
        }
    }
}

fn tune(nav: Res<Nav>, battle: Option<Res<Battle>>, mut sounds: ResMut<Sounds>) {
    sounds.music = match (nav.screen, battle) {
        (Screen::Loading, _) => "",
        (Screen::Battle, Some(b)) if b.demo.is_none() => {
            let boss = b.sim.creatures.iter().any(|c| c.spec().boss);
            if boss {
                "boss_music"
            } else if b.sector() % 2 == 0 {
                "field"
            } else {
                "deep"
            }
        }
        _ => "menu",
    };
}

fn draw(
    mut commands: Commands,
    mut nav: ResMut<Nav>,
    progress: Res<Progress>,
    roots: Query<Entity, Or<(With<Root>, With<Hud>)>>,
    lists: Query<&ScrollPosition, With<Scrolls>>,
    art: Res<Art>,
) {
    if !nav.dirty {
        return;
    }
    nav.dirty = false;
    let same = nav.drawn == Some(nav.screen);
    if same && nav.screen == Screen::Battle {
        return;
    }
    let at = if same { lists.iter().next().map_or(Vec2::ZERO, |s| s.0) } else { Vec2::ZERO };
    nav.drawn = Some(nav.screen);
    roots.iter().for_each(|e| commands.entity(e).try_despawn());
    if nav.screen == Screen::Battle {
        hud::spawn(&mut commands, &art);
        return;
    }
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        ..column(0.0)
    };
    let veil = match nav.screen {
        Screen::Menu => Color::srgba(0.02, 0.015, 0.05, 0.18),
        Screen::Loading => NIGHT,
        _ => Color::srgba(0.025, 0.02, 0.06, 0.86),
    };
    commands.spawn((Root, whole, BackgroundColor(veil))).with_children(|root| {
        let page = Node {
            width: percent(100),
            max_width: px(470),
            height: percent(100),
            padding: UiRect { top: px(46), bottom: px(26), left: px(16), right: px(16) },
            ..column(12.0)
        };
        root.spawn((page, Pickable::IGNORE)).with_children(|p| match nav.screen {
            Screen::Loading => loading(p, &art),
            Screen::Menu => menu(p, &art, &progress),
            Screen::Levels => levels(p, &art, &progress, &nav),
            Screen::Briefing => briefing(p, &art, &progress, &nav, at),
            Screen::Research => research(p, &art, &progress, at),
            Screen::Codex => codex(p, &art, &progress, &nav, at),
            Screen::Settings => settings(p, &art, &progress, at),
            Screen::Battle => {}
        });
        if let Some(d) = nav.detail {
            detail(root, &art, d);
        }
    });
}

fn title(p: &mut ChildSpawnerCommands, art: &Art, back: Screen, text: &str, stars: Option<String>) {
    p.spawn((Node { height: px(48), ..row(12.0) }, Pickable::IGNORE)).with_children(|r| {
        r.spawn(button(Act::Go(back), Kind::Plain, middle(Node { width: px(48), height: px(44), ..default() }))).with_children(|b| {
            b.spawn(art.picture("back", 24.0, INK));
        });
        r.spawn((art.strong(text, 24.0, INK), Node { flex_grow: 1.0, ..default() }));
        if let Some(s) = stars {
            r.spawn((row(5.0), Pickable::IGNORE)).with_children(|r| {
                r.spawn(art.picture("star", 22.0, GOLD));
                r.spawn(art.strong(s, 19.0, GOLD));
            });
        }
    });
}

fn list<'a>(p: &'a mut ChildSpawnerCommands, at: Vec2, gap: f32) -> EntityCommands<'a> {
    let node = Node { overflow: Overflow::scroll_y(), flex_grow: 1.0, flex_basis: px(0), min_height: px(0), ..column(gap) };
    p.spawn((node, Scrolls, ScrollPosition(at)))
}

fn fixed(node: Node) -> Node {
    Node { flex_shrink: 0.0, ..node }
}

fn loading(p: &mut ChildSpawnerCommands, art: &Art) {
    p.spawn((middle(Node { flex_grow: 1.0, ..column(22.0) }), Pickable::IGNORE)).with_children(|c| {
        c.spawn(art.strong(crate::NAME, 46.0, INK));
        c.spawn((Node { width: px(220), height: px(6), ..default() }, BackgroundColor(RAISED))).with_children(|b| {
            b.spawn((LoadBar, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(OURS)));
        });
    });
}

fn menu(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress) {
    p.spawn((Node { align_items: AlignItems::Center, margin: UiRect::top(px(34)), ..column(0.0) }, Pickable::IGNORE)).with_children(|t| {
        t.spawn((art.strong(crate::NAME, 58.0, INK), TextShadow { offset: Vec2::new(0.0, 4.0), color: Color::srgba(0.0, 0.0, 0.0, 0.7) }));
        t.spawn((
            art.text("They carry the ember. We need it.", 17.0, THEIRS),
            TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::BLACK },
        ));
    });
    p.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
    let won = progress.won();
    let next = won.min(LEVELS.len() - 1);
    p.spawn(button(Act::Continue, Kind::Main, middle(Node { height: px(76), ..column(1.0) }))).with_children(|b| {
        b.spawn(art.strong(if won == 0 { "BEGIN" } else { "CONTINUE" }, 25.0, INK));
        b.spawn(art.text(format!("Level {}: {}", next + 1, LEVELS[next].name), 15.0, OURS));
    });
    let pair = |p: &mut ChildSpawnerCommands, items: [(Act, &str, Option<String>); 2]| {
        p.spawn((row(10.0), Pickable::IGNORE)).with_children(|r| {
            for (act, text, note) in items {
                r.spawn(button(
                    act,
                    Kind::Plain,
                    Node { height: px(58), flex_grow: 1.0, flex_basis: px(0), justify_content: JustifyContent::Center, ..row(8.0) },
                ))
                .with_children(|b| {
                    b.spawn(art.strong(text, 18.0, INK));
                    if let Some(n) = note {
                        b.spawn(art.picture("star", 17.0, GOLD));
                        b.spawn(art.strong(n, 16.0, GOLD));
                    }
                });
            }
        });
    };
    let free = progress.free_stars();
    pair(p, [(Act::Go(Screen::Levels), "SECTORS", None), (Act::Go(Screen::Research), "RESEARCH", (free > 0).then(|| free.to_string()))]);
    pair(p, [(Act::Go(Screen::Codex), "CODEX", None), (Act::Go(Screen::Settings), "SETTINGS", None)]);
}

fn levels(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, nav: &Nav) {
    title(p, art, Screen::Menu, "SECTORS", Some(format!("{}/150", progress.all_stars())));
    p.spawn((row(6.0), Pickable::IGNORE)).with_children(|r| {
        for s in 0..SECTORS.len() {
            let open = progress.open(s * PER_SECTOR);
            let here = s == nav.sector;
            let colour = if open { sector_colour(s) } else { FAINT };
            let node = Node { height: px(46), flex_grow: 1.0, flex_basis: px(0), ..default() };
            r.spawn((button(Act::Sector(s), if here { Kind::Main } else { Kind::Plain }, middle(node)),))
                .insert(BorderColor::all(if here { colour } else { EDGE }))
                .with_children(|b| {
                    if open {
                        b.spawn(art.strong(["I", "II", "III", "IV", "V"][s], 19.0, colour));
                    } else {
                        b.spawn(art.picture("lock", 18.0, FAINT));
                    }
                });
        }
    });
    let (name, about) = SECTORS[nav.sector];
    let colour = sector_colour(nav.sector);
    p.spawn((column(0.0), Pickable::IGNORE)).with_children(|c| {
        c.spawn(art.strong(name, 27.0, colour));
        c.spawn(art.text(about, 16.0, DIM));
    });
    // a trail of hexes, from the bottom up
    p.spawn((middle(Node { flex_grow: 1.0, ..default() }), Pickable::IGNORE)).with_children(|m| {
        let (w, h) = (360.0, 560.0);
        m.spawn((Node { width: px(w), height: px(h), ..default() }, Pickable::IGNORE)).with_children(|field| {
            const SPOTS: [(f32, f32); 10] =
                [(0.0, 5.0), (1.0, 5.0), (2.0, 5.0), (2.5, 4.0), (1.5, 4.0), (0.5, 3.0), (1.5, 2.6), (2.5, 2.0), (1.5, 1.2), (0.5, 0.6)];
            let place = |i: usize| {
                let (x, y) = SPOTS[i];
                Vec2::new(56.0 + x * 98.0, 48.0 + y * 91.0)
            };
            for i in 0..PER_SECTOR - 1 {
                let (a, b) = (place(i), place(i + 1));
                let open = progress.open(nav.sector * PER_SECTOR + i + 1);
                for k in 1..8 {
                    let at = a.lerp(b, k as f32 / 8.0);
                    let node = Node {
                        position_type: PositionType::Absolute,
                        left: px(at.x - 2.0),
                        top: px(at.y - 2.0),
                        width: px(4),
                        height: px(4),
                        ..default()
                    };
                    field.spawn((
                        node,
                        BackgroundColor(if open { colour.with_alpha(0.8) } else { FAINT.with_alpha(0.5) }),
                        Pickable::IGNORE,
                    ));
                }
            }
            for i in 0..PER_SECTOR {
                let level = nav.sector * PER_SECTOR + i;
                let (open, stars) = (progress.open(level), progress.stars(level));
                let next = level == progress.won();
                let at = place(i);
                let size = if i == 9 { 118.0 } else { 100.0 };
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x - size / 2.0),
                    top: px(at.y - size / 2.0),
                    width: px(size),
                    height: px(size),
                    ..column(0.0)
                };
                field.spawn((Act::Level(level), middle(node))).with_children(|b| {
                    let whole = || Node { position_type: PositionType::Absolute, width: px(size), height: px(size), ..default() };
                    let fill = if next {
                        NIGHT.mix(&colour, 0.45)
                    } else if open {
                        NIGHT.mix(&colour, 0.16)
                    } else {
                        NIGHT
                    };
                    let line = if next {
                        INK
                    } else if open {
                        colour
                    } else {
                        FAINT.with_alpha(0.6)
                    };
                    b.spawn((ImageNode::new(art.image("hex")).with_color(fill), whole(), Pickable::IGNORE));
                    b.spawn((ImageNode::new(art.image("hex_line")).with_color(line), whole(), Pickable::IGNORE));
                    if open {
                        b.spawn(art.strong((level + 1).to_string(), 25.0, INK));
                        b.spawn((row(1.0), Pickable::IGNORE)).with_children(|r| {
                            for s in 0..3 {
                                r.spawn(art.picture("star", 14.0, if s < stars { GOLD } else { FAINT.with_alpha(0.6) }));
                            }
                        });
                    } else {
                        b.spawn(art.picture("lock", 24.0, FAINT));
                    }
                    if i == 9 {
                        b.spawn(art.strong("BOSS", 12.0, if open { BAD } else { FAINT }));
                    }
                });
            }
        });
    });
}

fn briefing(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, nav: &Nav, at: Vec2) {
    let level = &LEVELS[nav.level];
    title(p, art, Screen::Levels, &format!("LEVEL {}", nav.level + 1), None);
    list(p, at, 12.0).with_children(|p| {
        p.spawn((fixed(Node { align_items: AlignItems::FlexStart, ..row(14.0) }), Pickable::IGNORE)).with_children(|r| {
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(6.0) }, Pickable::IGNORE)).with_children(|c| {
                c.spawn(art.strong(level.name, 26.0, sector_colour(Level::sector(nav.level))));
                c.spawn(art.text(level.briefing, 16.0, INK));
                c.spawn((row(3.0), Pickable::IGNORE)).with_children(|r| {
                    for s in 0..3 {
                        r.spawn(art.picture("star", 20.0, if s < progress.stars(nav.level) { GOLD } else { FAINT.with_alpha(0.6) }));
                    }
                });
                let open = maps::load(level.map).is_open();
                c.spawn(art.text(format!("{}, {} waves", level.map_name(), level.waves), 14.0, DIM));
                c.spawn(art.text(if open { "Open ground: towers are walls" } else { "Canyon: they keep to the path" }, 14.0, DIM));
            });
            map(r, level.map, Level::sector(nav.level));
        });
        p.spawn(art.strong("WHO IS COMING", 15.0, DIM));
        p.spawn((fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(8), ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            for e in level.enemies() {
                let edge = if e.spec().boss { BAD } else { EDGE };
                r.spawn(button(Act::ShowEnemy(e), Kind::Plain, middle(Node { width: px(68), height: px(68), ..default() })))
                    .insert(BorderColor::all(edge))
                    .with_children(|b| {
                        b.spawn(art.portrait(e.spec().id, 60.0, Color::WHITE));
                    });
            }
        });
        let have = progress.towers();
        let few = have.len() <= LOADOUT;
        p.spawn((fixed(Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            r.spawn(art.strong(format!("YOUR TOWERS  {}/{}", progress.loadout.len(), LOADOUT.min(have.len())), 15.0, DIM));
            if !few {
                r.spawn(button(Act::Advised, Kind::Plain, Node { height: px(36), padding: UiRect::horizontal(px(14)), ..row(0.0) }))
                    .with_children(|b| {
                        b.spawn(art.strong("Advise me", 15.0, OURS));
                    });
            }
        });
        p.spawn((fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(8), ..row(8.0) }), Pickable::IGNORE)).with_children(|r| {
            for t in &have {
                let taken = progress.loadout.contains(t);
                let node = Node { width: px(88), height: px(104), ..column(0.0) };
                r.spawn(button(Act::Pick(*t), if taken { Kind::Main } else { Kind::Off }, middle(node))).with_children(|b| {
                    b.spawn(art.portrait(t.spec().id, 64.0, if taken { Color::WHITE } else { Color::srgba(0.6, 0.6, 0.7, 0.7) }));
                    b.spawn((art.text(t.spec().name, 12.0, if taken { INK } else { DIM }), TextLayout::justify(Justify::Center)));
                });
            }
        });
    });
    let ready = |kind| if progress.loadout.is_empty() { Kind::Off } else { kind };
    if progress.stars(nav.level) == 0 {
        wide(p, art, Act::Start, ready(Kind::Main), "DEFEND");
        return;
    }
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        let half = || middle(Node { height: px(58), flex_grow: 1.0, flex_basis: px(0), ..column(0.0) });
        r.spawn(button(Act::Endless, ready(Kind::Plain), half())).with_children(|b| {
            b.spawn(art.strong("ENDLESS", 19.0, INK));
            let held = progress.held(nav.level);
            b.spawn(art.text(if held > 0 { format!("Best: {held} waves") } else { "How long can you hold?".into() }, 13.0, GOLD));
        });
        r.spawn(button(Act::Start, ready(Kind::Main), half())).with_children(|b| {
            b.spawn(art.strong("DEFEND", 19.0, INK));
        });
    });
}

/// The map in small.
fn map(p: &mut ChildSpawnerCommands, which: usize, sector: usize) {
    let map = maps::load(which);
    let biome = &BIOMES[sector];
    let size = 13.0;
    let c = |v: Vec3, more: f32| Color::linear_rgb(v.x * more, v.y * more, v.z * more);
    let (w, h) = ((COLS as f32 + 0.5) * size, (ROWS as f32 - 1.0) * size * 0.866 + size);
    p.spawn((Node { width: px(w), height: px(h), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|m| {
        for row in 0..ROWS {
            for col in 0..COLS {
                let hex = Hex::new(col, row);
                let colour = match map.cell(hex) {
                    Some(Cell::Ground) => c(biome.ground, 3.4),
                    Some(Cell::Path) => THEIRS.with_alpha(0.55),
                    Some(Cell::Plateau) => c(biome.plateau, 3.6),
                    Some(Cell::Rock) | None => c(biome.rock, 1.0),
                    Some(Cell::Crystal) => Color::LinearRgba(biome.crystal),
                    Some(Cell::Entrance) => BAD,
                    Some(Cell::Reactor) => OURS,
                };
                let at = hex.centre();
                let node = Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x * size),
                    top: px(at.y * size),
                    width: px(size - 1.5),
                    height: px(size - 1.5),
                    border_radius: BorderRadius::all(px(4.5)),
                    ..default()
                };
                m.spawn((node, BackgroundColor(colour), Pickable::IGNORE));
            }
        }
    });
}

fn research(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    title(p, art, Screen::Menu, "RESEARCH", Some(progress.free_stars().to_string()));
    p.spawn(art.text("Stars buy lasting improvements. You can take them all back at any time.", 15.0, DIM));
    list(p, at, 8.0).with_children(|l| {
        for (i, (name, about)) in RESEARCH.iter().enumerate() {
            let rank = progress.perks.0[i];
            let price = progress.perks.price(i);
            let can = price.is_some_and(|p| p <= progress.free_stars());
            let node =
                Node { padding: UiRect { left: px(14), right: px(12), top: px(10), bottom: px(10) }, min_height: px(78), ..row(10.0) };
            l.spawn(button(Act::Buy(i), if can { Kind::Plain } else { Kind::Off }, fixed(node))).with_children(|b| {
                b.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(4.0) }, Pickable::IGNORE)).with_children(|c| {
                    c.spawn(art.strong(*name, 18.0, INK));
                    c.spawn(art.text(*about, 14.0, DIM));
                    c.spawn((row(4.0), Pickable::IGNORE)).with_children(|r| {
                        for k in 0..RANKS {
                            r.spawn((
                                Node { width: px(26), height: px(5), ..default() },
                                BackgroundColor(if k < rank { OURS } else { FAINT.with_alpha(0.5) }),
                                Pickable::IGNORE,
                            ));
                        }
                    });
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

fn codex(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, nav: &Nav, at: Vec2) {
    title(p, art, Screen::Menu, "CODEX", None);
    p.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
        for (yes, text) in [(true, "TOWERS"), (false, "CREATURES")] {
            let node = Node { height: px(48), flex_grow: 1.0, flex_basis: px(0), ..default() };
            r.spawn(button(Act::Towers(yes), if nav.towers == yes { Kind::Main } else { Kind::Plain }, middle(node))).with_children(|b| {
                b.spawn(art.strong(text, 17.0, INK));
            });
        }
    });
    list(p, at, 0.0).with_children(|l| {
        l.spawn((
            fixed(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(10), justify_content: JustifyContent::Center, ..row(10.0) }),
            Pickable::IGNORE,
        ))
        .with_children(|g| {
            let mut card = |act: Act, id: &str, name: &str, known: bool| {
                let node = Node { width: px(116), height: px(134), ..column(2.0) };
                g.spawn(button(act, Kind::Plain, middle(node))).with_children(|b| {
                    b.spawn(art.portrait(id, 88.0, if known { Color::WHITE } else { Color::srgba(0.0, 0.0, 0.0, 0.95) }));
                    b.spawn((
                        art.strong(if known { name } else { "?" }, 14.0, if known { INK } else { FAINT }),
                        TextLayout::justify(Justify::Center),
                    ));
                });
            };
            if nav.towers {
                for t in TOWERS {
                    card(Act::ShowTower(t), t.spec().id, t.spec().name, unlocked(t, progress.won()));
                }
            } else {
                // known is whoever came in a level that is open
                for e in ENEMIES {
                    let known = LEVELS[..=progress.won().min(LEVELS.len() - 1)].iter().any(|l| l.enemies().contains(&e));
                    card(Act::ShowEnemy(e), e.spec().id, e.spec().name, known);
                }
            }
        });
    });
}

fn detail(root: &mut ChildSpawnerCommands, art: &Art, what: Detail) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    root.spawn((Act::Close, middle(whole), BackgroundColor(Color::srgba(0.01, 0.008, 0.03, 0.75)), GlobalZIndex(10))).with_children(|r| {
        r.spawn((solid(Node { width: px(350), padding: UiRect::all(px(18)), ..column(10.0) }), Pickable::IGNORE)).with_children(|p| {
            let head = |p: &mut ChildSpawnerCommands, id: &str, name: &str, about: &str| {
                p.spawn((row(12.0), Pickable::IGNORE)).with_children(|r| {
                    r.spawn(art.portrait(id, 116.0, Color::WHITE));
                    r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(4.0) }, Pickable::IGNORE)).with_children(|c| {
                        c.spawn(art.strong(name, 22.0, INK));
                        c.spawn(art.text(about, 15.0, DIM));
                    });
                });
            };
            let line = |p: &mut ChildSpawnerCommands, name: String, value: String| {
                p.spawn((Node { justify_content: JustifyContent::SpaceBetween, ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
                    r.spawn(art.text(name, 15.0, DIM));
                    r.spawn(art.strong(value, 15.0, INK));
                });
            };
            match what {
                Detail::Tower(t) => {
                    let s = t.spec();
                    head(p, s.id, s.name, s.about);
                    line(p, against(t).into(), format!("{} ember", s.cost));
                    let (low, high) = (facts(t, &t.stats(1, 0)), facts(t, &t.stats(3, 0)));
                    for ((name, a), (_, b)) in low.into_iter().zip(high) {
                        line(p, name.into(), if a == b { a } else { format!("{a} > {b}") });
                    }
                    p.spawn(art.strong(format!("AT LEVEL {TOP}, ONE OF"), 14.0, OURS));
                    for (name, about) in s.forms {
                        p.spawn((column(0.0), Pickable::IGNORE)).with_children(|c| {
                            c.spawn(art.strong(name, 17.0, INK));
                            c.spawn(art.text(about, 14.0, DIM));
                        });
                    }
                }
                Detail::Enemy(e) => {
                    let s = e.spec();
                    head(p, s.id, s.name, s.about);
                    line(p, "Health".into(), format!("{:.0}", s.health));
                    line(p, "Speed".into(), format!("{:.1} hexes/s", s.speed));
                    line(p, "Ember".into(), s.ember.to_string());
                    line(p, "Costs the reactor".into(), s.bite.to_string());
                    p.spawn((Node { flex_wrap: FlexWrap::Wrap, row_gap: px(6), ..row(6.0) }, Pickable::IGNORE)).with_children(|r| {
                        for (text, colour) in traits(e) {
                            let node = Node {
                                padding: UiRect::axes(px(9), px(3)),
                                border: UiRect::all(px(1)),
                                border_radius: cut(7.0),
                                ..default()
                            };
                            r.spawn((node, BorderColor::all(colour), Pickable::IGNORE)).with_children(|c| {
                                c.spawn(art.text(text, 14.0, colour));
                            });
                        }
                    });
                }
            }
            p.spawn((art.text("Touch to close", 13.0, FAINT), TextLayout::justify(Justify::Center)));
        });
    });
}

fn settings(p: &mut ChildSpawnerCommands, art: &Art, progress: &Progress, at: Vec2) {
    title(p, art, Screen::Menu, "SETTINGS", None);
    let s = &progress.settings;
    list(p, at, 10.0).with_children(|l| {
        for (what, name, value) in [(Setting::Music, "Music", s.music), (Setting::Sound, "Sounds", s.sound)] {
            l.spawn((panel(fixed(Node { height: px(66), padding: UiRect::horizontal(px(14)), ..row(8.0) })), Pickable::IGNORE))
                .with_children(|r| {
                    r.spawn((art.strong(name, 18.0, INK), Node { flex_grow: 1.0, ..default() }));
                    for (by, text) in [(-1, "-"), (1, "+")] {
                        if by == 1 {
                            r.spawn((
                                art.strong(value.to_string(), 19.0, OURS),
                                Node { width: px(28), ..default() },
                                TextLayout::justify(Justify::Center),
                            ));
                        }
                        r.spawn(button(Act::Set(what, by), Kind::Plain, middle(Node { width: px(54), height: px(48), ..default() })))
                            .with_children(|b| {
                                b.spawn(art.strong(text, 24.0, INK));
                            });
                    }
                });
        }
        for (what, name, about, on) in [
            (Setting::Glow, "Glow", "Light that shines around bright things", s.glow),
            (Setting::Shadows, "Shadows", "Costs some speed", s.shadows),
            (Setting::Smooth, "Smooth edges", "Costs some speed", s.smooth),
            (Setting::Shake, "Shaking", "The view shakes with heavy blows", s.shake),
            (Setting::Fps, "FPS counter", "Shows how fast the game runs, in the corner", s.fps),
        ] {
            l.spawn(button(
                Act::Set(what, 0),
                Kind::Plain,
                fixed(Node { height: px(66), padding: UiRect::horizontal(px(14)), ..row(8.0) }),
            ))
            .with_children(|r| {
                r.spawn((Node { flex_grow: 1.0, ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
                    c.spawn(art.strong(name, 18.0, INK));
                    c.spawn(art.text(about, 13.0, DIM));
                });
                r.spawn(art.strong(if on { "ON" } else { "OFF" }, 18.0, if on { OURS } else { FAINT }));
            });
        }
        let build = option_env!("GAME3_BUILD").unwrap_or("local");
        l.spawn(art.text(
            format!("{}, build {build}. Free and open source under the MIT license: github.com/headtr1ck/game3", crate::NAME),
            13.0,
            DIM,
        ));
        l.spawn(art.text("Made with Bevy and Blender. Letters: Chakra Petch by Cadson Demak, SIL Open Font License.", 13.0, DIM));
    });
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Nav>().add_systems(Update, (loaded, act, tune, draw).chain().before(crate::battle::Advance));
}
