//! What is written round the field: ember, waves, what comes next, and how it ended.

use bevy::prelude::*;
use game3_sim::cores::SUBJECTS;
use game3_sim::kinds::{EVERYWHERE, Ending, Enemy, HARMS, Reach, Stats, TOP, Tower, path};
use game3_sim::levels::{LEVELS, Level, reward};
use game3_sim::powers::POWERS;
use game3_sim::sim::{Breed, Phase, boosted, relays};

use crate::battle::Battle;
use crate::bloom::{Bloom, Choice, Control, then};
use crate::debug;
use crate::save::Progress;
use crate::ui::*;

#[derive(Component)]
pub struct Hud;

#[derive(Component, Clone, Copy, PartialEq)]
enum Shows {
    Ember,
    Integrity,
    Wave,
    /// How many towers may still be built for the third star.
    Few,
    /// Whether the reactor is unhurt, for the second.
    Whole,
    Call,
    Speed,
    Message,
    BossName,
    BossAbout,
}

#[derive(Component)]
struct Coming(Option<usize>);

#[derive(Component)]
struct Info {
    /// At the top, for flowers in the lower half.
    top: bool,
    shown: Option<String>,
}

#[derive(Component)]
struct CallButton;

#[derive(Component)]
struct BossBar;

#[derive(Component)]
struct PauseSheet;

#[derive(Component)]
struct EndSheet;

pub fn spawn(commands: &mut Commands, art: &Art, notch: &Notch, powers: &[u8; 4]) {
    let whole = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    };
    commands.spawn((Hud, whole, Pickable::IGNORE)).with_children(|hud| {
        hud.spawn((Below::Field(44.0), Node { padding: UiRect::horizontal(px(SIDE)), ..column(6.0) }, Pickable::IGNORE)).with_children(
            |top| {
                let slim = notch.gap.is_some();
                let chip = |bar: &mut ChildSpawnerCommands, icon: &str, colour: Color, what: Shows, name: &str, wide: f32| {
                    let node = if slim {
                        // as wide as there is room
                        Node { height: px(BOX), flex_grow: 1.0, padding: UiRect::horizontal(px(7)), ..row(5.0) }
                    } else {
                        Node { height: px(BOX), width: px(wide), padding: UiRect::horizontal(px(10)), ..row(7.0) }
                    };
                    bar.spawn((panel(node), Blocks)).with_children(|c| {
                        c.spawn(art.picture(icon, if slim { 17.0 } else { 20.0 }, colour));
                        c.spawn((column(-3.0), Pickable::IGNORE)).with_children(|c| {
                            c.spawn((what, art.strong("", 19.0, INK)));
                            let label = art.text(name, 11.0, DIM);
                            match what {
                                Shows::Wave => c.spawn((Shows::Few, label)),
                                Shows::Integrity => c.spawn((Shows::Whole, label)),
                                _ => c.spawn(label),
                            };
                        });
                    });
                };
                let ours = |bar: &mut ChildSpawnerCommands| {
                    chip(bar, "ember", THEIRS, Shows::Ember, "ember", 104.0);
                    chip(bar, "wave", DIM, Shows::Wave, "wave", 102.0);
                };
                let rest = |bar: &mut ChildSpawnerCommands| {
                    chip(bar, "shield", OURS, Shows::Integrity, "reactor", 90.0);
                    let node = Node { width: px(52), height: px(BOX), flex_shrink: 0.0, ..default() };
                    let mut pause = bar.spawn(button(Act::Pause, Kind::Plain, middle(node)));
                    pause.with_child(art.picture("pause", 22.0, INK));
                    if slim {
                        // (the corner of the screen is close)
                        pause.entry::<Node>().and_modify(|mut n| n.border_radius.top_right = px(12).into());
                    }
                };
                let line = Node { justify_content: JustifyContent::SpaceBetween, ..row(6.0) };
                let beside = UiRect::horizontal(px(notch.aside));
                top.spawn((Node { height: px(BOX), padding: beside, ..line.clone() }, Pickable::IGNORE)).with_children(|bar| {
                    let Some((from, to)) = notch.gap else {
                        ours(bar);
                        return rest(bar);
                    };
                    // two on each side of the camera
                    bar.spawn((Node { width: px(from - SIDE - notch.aside), flex_shrink: 0.0, ..line.clone() }, Pickable::IGNORE))
                        .with_children(ours);
                    let right = Node { flex_grow: 1.0, flex_basis: px(0), margin: UiRect::left(px(to - from - 6.0)), ..line };
                    bar.spawn((right, Pickable::IGNORE)).with_children(rest);
                });
                // what comes next, and beside it what there is to say (below it are the caves)
                top.spawn((row(8.0), Pickable::IGNORE)).with_children(|line| {
                    line.spawn((Coming(None), Node { height: px(34), flex_shrink: 0.0, ..row(6.0) }, Pickable::IGNORE));
                    line.spawn((
                        Node { flex_grow: 1.0, flex_shrink: 1.0, justify_content: JustifyContent::Center, ..default() },
                        Pickable::IGNORE,
                    ))
                    .with_children(|m| {
                        m.spawn((
                            Shows::Message,
                            art.strong("", 15.0, INK),
                            BackgroundColor(Color::srgba(0.03, 0.02, 0.06, 0.72)),
                            TextLayout::justify(Justify::Center),
                            Node { max_width: px(270), ..default() },
                        ));
                    });
                });
                top.spawn((Info { top: true, shown: None }, Node::default(), Pickable::IGNORE));
            },
        );
        // a boss announces itself across the middle
        let band = Node {
            position_type: PositionType::Absolute,
            top: percent(34),
            width: percent(100),
            padding: UiRect::vertical(px(16)),
            border: UiRect::vertical(px(2)),
            align_items: AlignItems::Center,
            ..column(2.0)
        };
        hud.spawn((
            BossBar,
            band,
            BackgroundColor(Color::srgba(0.16, 0.02, 0.02, 0.82)),
            BorderColor::all(BAD),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|b| {
            b.spawn((Shows::BossName, art.strong("", 30.0, BAD), TextLayout::justify(Justify::Center)));
            b.spawn((Shows::BossAbout, art.text("", 17.0, INK), TextLayout::justify(Justify::Center)));
        });
        hud.spawn((Node { padding: UiRect { left: px(10), right: px(10), bottom: px(26), top: px(0) }, ..column(8.0) }, Pickable::IGNORE))
            .with_children(|low| {
                low.spawn((Info { top: false, shown: None }, Node::default(), Pickable::IGNORE));
                crate::powers::buttons(low, art, powers);
                low.spawn((row(8.0), Pickable::IGNORE)).with_children(|r| {
                    r.spawn((
                        CallButton,
                        button(
                            Act::Call,
                            Kind::Main,
                            Node { height: px(56), flex_grow: 1.0, justify_content: JustifyContent::Center, ..row(10.0) },
                        ),
                    ))
                    .with_children(|b| {
                        b.spawn((Shows::Call, art.strong("", 19.0, INK)));
                    });
                    r.spawn(button(
                        Act::Speed,
                        Kind::Plain,
                        Node { height: px(56), width: px(84), justify_content: JustifyContent::Center, ..row(6.0) },
                    ))
                    .with_children(|b| {
                        b.spawn(art.picture("fast", 20.0, OURS));
                        b.spawn((Shows::Speed, art.strong("", 19.0, INK)));
                    });
                });
            });
    });
}

fn numbers(
    battle: Option<Res<Battle>>,
    control: Res<Control>,
    progress: Res<Progress>,
    word: Res<crate::cores::Word>,
    mut texts: Query<(&Shows, &mut Text, &mut TextColor)>,
) {
    let _part = crate::debug::part("interface");
    let Some(b) = battle else { return };
    let sim = &b.sim;
    for (what, mut text, mut colour) in &mut texts {
        let (now, tint) = match what {
            Shows::Ember => (sim.ember.to_string(), INK),
            Shows::Integrity => (sim.integrity.to_string(), if b.hurt > 0.0 || sim.integrity <= 5 { BAD } else { INK }),
            Shows::Wave if b.record.is_some() => (sim.wave.to_string(), INK),
            Shows::Wave => (format!("{}/{}", sim.wave, sim.setup.waves.len()), INK),
            // what the second and the third star ask for, as long as they can be had
            Shows::Whole => ("reactor".into(), if b.record.is_none() && sim.lost() == 0 { GOLD } else { DIM }),
            Shows::Few => {
                let had = sim.stood.max(sim.towers.len());
                if b.record.is_none() && sim.lost() == 0 && had <= sim.setup.few {
                    (format!("{} of {}", sim.towers.len(), sim.setup.few), GOLD)
                } else {
                    ("wave".into(), DIM)
                }
            }
            Shows::Call => {
                let left = sim.countdown.map(|c| c.ceil() as u32);
                match (sim.phase, left) {
                    (Phase::Before, _) => ("START".into(), INK),
                    _ if sim.wave == sim.setup.waves.len() => ("LAST WAVE".into(), DIM),
                    (_, Some(s)) => (format!("NEXT WAVE IN {s}"), INK),
                    _ if sim.can_call() => ("CALL THE NEXT WAVE".into(), INK),
                    _ => ("THEY ARE COMING".into(), DIM),
                }
            }
            Shows::Speed => (format!("{}x", b.speed), INK),
            Shows::Message => match control.message {
                Some((m, _)) => (plated(m), BAD),
                None if control.aiming.is_some() => (plated("Touch the spot to hit"), INK),
                None if word.0.is_some() => (word.0.as_ref().map_or(String::new(), |w| plated(&w.0)), CORE),
                None => (plated(hint(&b, &control, &progress)), OURS),
            },
            Shows::BossName => {
                let name = |(e, breed, _): (Enemy, Option<Breed>, f32)| {
                    let name = e.spec().name.to_uppercase();
                    breed.map_or(name.clone(), |b| format!("{}\n{name}", b.told().0.to_uppercase()))
                };
                (b.boss.map_or(String::new(), name), BAD)
            }
            Shows::BossAbout => {
                let about = |(kind, breed, _): (Enemy, Option<Breed>, f32)| match breed {
                    Some(breed) => format!("{}.", breed.told().1),
                    None if sim.creatures.iter().any(|c| c.kind == kind && c.core) => "is coming, with a core in it".into(),
                    None => "is coming".into(),
                };
                (b.boss.map_or(String::new(), about), INK)
            }
        };
        if text.0 != now {
            text.0 = now;
        }
        if colour.0 != tint {
            colour.0 = tint;
        }
    }
}

/// Words that lie on a dark plate, with a little room beside them.
fn plated(words: &str) -> String {
    if words.is_empty() { String::new() } else { format!("\u{a0}\u{a0}{words}\u{a0}\u{a0}") }
}

/// The few words it takes to learn the game, each until it was done once.
fn hint(b: &Battle, control: &Control, progress: &Progress) -> &'static str {
    if b.over > 0.0 {
        return "";
    }
    // (that is said where its values are)
    if control.bloom.as_ref().is_some_and(|bloom| bloom.choice().is_some()) {
        return "";
    }
    if b.level > 1 {
        let bare = b.sim.phase == Phase::Before && b.sim.towers.is_empty() && control.bloom.is_none();
        return if bare { "Touch a hex to build" } else { "" };
    }
    match (progress.taught, &control.bloom) {
        (0, None) => "Touch a raised hex to build",
        (0, Some(_)) => "Touch a tower to see how far it reaches",
        (1, _) if b.sim.phase == Phase::Before => "Build as you like, then press START",
        (1, None) if b.sim.ember >= 90 => "Touch a tower to make it better",
        _ => "",
    }
}

fn boss(battle: Option<Res<Battle>>, mut bar: Query<&mut Visibility, With<BossBar>>) {
    let on = battle.is_some_and(|b| b.boss.is_some());
    for mut v in &mut bar {
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
}

fn call_button(
    battle: Option<Res<Battle>>,
    mut button: Query<(&mut BorderColor, &mut BackgroundColor), With<CallButton>>,
    time: Res<Time>,
) {
    let Some(b) = battle else { return };
    let can = b.sim.can_call();
    let glow = 0.5 + 0.5 * (time.elapsed_secs() * 3.0).sin();
    for (mut edge, mut back) in &mut button {
        *edge = BorderColor::all(if can { OURS.mix(&INK, glow * 0.4) } else { EDGE });
        back.0 = if can { Color::srgba(0.05, 0.36, 0.50, 0.96) } else { Color::srgba(0.07, 0.06, 0.12, 0.85) };
    }
}

/// Who comes in the next wave.
fn coming(mut commands: Commands, battle: Option<Res<Battle>>, mut strips: Query<(Entity, &mut Coming)>, art: Res<Art>) {
    let Some(b) = battle else { return };
    for (e, mut coming) in &mut strips {
        if coming.0 == Some(b.sim.wave) {
            continue;
        }
        coming.0 = Some(b.sim.wave);
        let mut strip = commands.entity(e);
        strip.despawn_related::<Children>();
        let Some(wave) = b.sim.setup.waves.get(b.sim.wave) else { continue };
        let mut kinds: Vec<(Enemy, Option<Breed>)> = vec![];
        for g in &wave.0 {
            let kind = (g.enemy, (g.alpha > 1.0).then_some(g.breed));
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        // whoever leads them comes first
        kinds.sort_by_key(|(k, alpha)| !(alpha.is_some() || k.spec().boss));
        strip.with_children(|s| {
            s.spawn(art.text("Next", 14.0, DIM));
            for (k, alpha) in kinds {
                let edge = if alpha.is_some() || k.spec().boss { BAD } else { EDGE };
                let node = Node {
                    height: px(34),
                    padding: UiRect { left: px(3), right: px(9), ..default() },
                    border: UiRect::all(px(1)),
                    border_radius: cut(9.0),
                    ..row(3.0)
                };
                s.spawn((node, BackgroundColor(PANEL), BorderColor::all(edge), Pickable::IGNORE)).with_children(|c| {
                    c.spawn(art.portrait(&crate::dress::portrait(k, alpha), 30.0, Color::WHITE));
                    let alphas = wave.0.iter().filter(|g| g.enemy == k && g.alpha > 1.0).count() as u32;
                    let says = alpha.map_or_else(|| (wave.count(k) - alphas).to_string(), |b| b.told().0.to_uppercase());
                    c.spawn(art.strong(says, if alpha.is_some() { 13.0 } else { 16.0 }, if alpha.is_some() { BAD } else { INK }));
                    if k.spec().flies {
                        c.spawn(art.text("air", 12.0, OURS));
                    }
                });
            }
        });
    }
}

/// The numbers worth knowing of a tower, as they are and as they would be.
pub fn facts(kind: Tower, s: &Stats) -> Vec<(&'static str, String)> {
    let mut all = vec![];
    let round = |v: f32| if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
    let percent = |v: f32| format!("{:.0}%", v * 100.0);
    if s.damage > 0.0 {
        let each = matches!(kind, Tower::Laser | Tower::Flamer | Tower::Toxin);
        all.push((if each { "Damage/s" } else { "Damage" }, round(s.damage)));
    }
    if s.rate > 0.0 && !matches!(kind, Tower::Laser | Tower::Flamer | Tower::Cryo | Tower::Minelayer) {
        all.push(("Shots/s", format!("{:.1}", s.rate)));
    }
    if kind != Tower::Relay {
        all.push(("Range", if s.range >= EVERYWHERE { "the whole map".into() } else { format!("{:.1}", s.range) }));
    }
    if s.count > 1 && kind != Tower::Flamer {
        let name = match kind {
            Tower::Tesla => "Leaps",
            Tower::Minelayer => "Mines",
            Tower::Laser => "Beams",
            Tower::Dronepad => "Drones",
            Tower::Rockets => "Rockets",
            _ => "Shells",
        };
        all.push((name, s.count.to_string()));
    }
    if s.slow > 0.0 {
        all.push(("Slows", percent(s.slow)));
    }
    if s.stun > 0.0 {
        all.push(("Stuns", format!("{:.1} s", s.stun)));
    }
    if s.brittle > 0.0 {
        all.push(("Damage taken", format!("+{}", percent(s.brittle))));
    }
    if s.lasting > 0.0 {
        all.push(("After", format!("{}/s", round(s.lasting))));
    }
    if kind == Tower::Relay {
        for (name, v) in ["Damage", "Range", "Speed"].iter().zip(s.boost) {
            all.push((name, format!("+{}", percent(v))));
        }
    }
    all
}

pub fn against(kind: Tower) -> &'static str {
    match kind.spec().reach {
        Reach::Both => "Air and ground",
        Reach::Ground => "Ground only",
        Reach::Air => "Air only",
    }
}

/// What the chosen petal or the tower is and can do, where the flower doesn't cover it.
fn info(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    control: Res<Control>,
    mut infos: Query<(Entity, &mut Info)>,
    art: Res<Art>,
    window: Single<&Window>,
    scale: Res<UiScale>,
) {
    let Some(b) = battle else { return };
    let what = control.bloom.as_ref().and_then(|bloom| describe(&b, bloom));
    let next = control.bloom.as_ref().and_then(|bloom| bloom.next(&b));
    let low = control.bloom.as_ref().is_some_and(|bloom| bloom.low(window.height() / scale.0));
    for (e, mut info) in &mut infos {
        let what = what.as_ref().filter(|_| info.top == low);
        let key = what.map(|w| format!("{w:?} {next:?}"));
        if info.shown == key {
            continue;
        }
        info.shown = key;
        let mut root = commands.entity(e);
        root.despawn_related::<Children>();
        let Some((name, about, facts)) = &what else { continue };
        root.with_children(|r| {
            r.spawn((panel(Node { width: percent(100), padding: UiRect::axes(px(14), px(10)), ..column(5.0) }), Pickable::IGNORE))
                .with_children(|p| {
                    p.spawn(art.strong(name.clone(), 18.0, OURS));
                    p.spawn(art.text(about.clone(), 14.0, INK));
                    p.spawn((Node { flex_wrap: FlexWrap::Wrap, row_gap: px(3), ..row(14.0) }, Pickable::IGNORE)).with_children(|f| {
                        for (name, old, new) in facts {
                            f.spawn((row(5.0), Pickable::IGNORE)).with_children(|c| {
                                c.spawn(art.text(*name, 13.0, DIM));
                                c.spawn(art.strong(old.clone(), 14.0, INK));
                                if let Some(new) = new {
                                    c.spawn(art.strong(format!("> {new}"), 14.0, GOOD));
                                }
                            });
                        }
                    });
                    if let Some(next) = next {
                        let (words, colour) = next.map_or_else(|why| (why, BAD), |what| (what, OURS));
                        p.spawn(art.strong(words, 15.0, colour));
                    }
                });
        });
    }
}

type Told = (String, String, Vec<(&'static str, String, Option<String>)>);

fn describe(b: &Battle, bloom: &Bloom) -> Option<Told> {
    let relays = relays(b.sim.towers.iter().map(|t| (t.kind, t.level, t.form, t.hex)), &b.sim.setup.perks);
    let stats = |kind, level, form| boosted(kind, level, form, bloom.hex, &relays, &b.sim.setup.perks);
    let plain = |f: Vec<(&'static str, String)>| f.into_iter().map(|(n, v)| (n, v, None)).collect();
    if let Some(Choice::Build(kind)) = bloom.choice() {
        return Some((kind.spec().name.into(), kind.spec().about.into(), plain(facts(kind, &stats(kind, 1, 0)))));
    }
    let t = b.sim.tower(bloom.tower?)?;
    let spec = t.kind.spec();
    // what it is called with a path or an ending, and what is special about that
    let special = |level, form| t.kind.ending(level, form).map(Ending::told).or((level >= TOP).then(|| spec.forms[path(form) as usize]));
    let name =
        special(t.level, t.form).map_or_else(|| format!("{}, level {}", spec.name, t.level), |(name, _)| format!("{}: {name}", spec.name));
    let now = facts(t.kind, &t.stats);
    if let Some(Choice::Better(which)) = bloom.choice() {
        let (level, form) = then(t, which);
        let next = facts(t.kind, &stats(t.kind, level, form));
        let mut both: Vec<_> =
            now.iter().map(|(n, v)| (*n, v.clone(), next.iter().find(|x| x.0 == *n).map(|x| x.1.clone()).filter(|x| x != v))).collect();
        for (n, v) in &next {
            if !now.iter().any(|x| x.0 == *n) {
                both.push((n, String::new(), Some(v.clone())));
            }
        }
        let (name, about) = special(level, form).map_or_else(
            || (format!("{}, level {} > {level}", spec.name, t.level), spec.about.into()),
            |(name, about)| (format!("{}: {name}", spec.name), format!("{about}.")),
        );
        return Some((name, about, both));
    }
    let about = match bloom.choice() {
        Some(Choice::Sell) if t.fresh => "Sell it for all it cost: the next wave hasn't begun.".into(),
        Some(Choice::Sell) => "Sell it for 70% of what it cost.".into(),
        Some(Choice::Aim) => "Whom it shoots at first. Touch to change.".into(),
        _ if t.kind == Tower::Relay => spec.about.into(),
        _ => format!("{}. {} killed, {:.0} damage done.", against(t.kind), t.kills, t.dealt),
    };
    Some((name, about, plain(now)))
}

fn pause(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    sheets: Query<Entity, With<PauseSheet>>,
    huds: Query<Entity, With<Hud>>,
    progress: Res<Progress>,
    art: Res<Art>,
) {
    let Some(b) = battle else { return };
    let want = b.paused && b.demo.is_none() && !huds.is_empty();
    if !want {
        sheets.iter().for_each(|e| commands.entity(e).try_despawn());
        return;
    }
    if !sheets.is_empty() {
        return;
    }
    let level = &LEVELS[b.level];
    sheet(&mut commands, PauseSheet).with_children(|root| {
        root.spawn(solid(Node { width: px(300), padding: UiRect::all(px(20)), align_items: AlignItems::Stretch, ..column(12.0) }))
            .with_children(|p| {
                p.spawn(art.strong("PAUSED", 28.0, INK));
                p.spawn(art.text(format!("Level {}: {}", b.level + 1, level.name), 16.0, DIM));
                wide(p, &art, Act::Pause, Kind::Main, "RESUME");
                wide(p, &art, Act::Go(Screen::Settings), Kind::Plain, "SETTINGS");
                if progress.settings.debug {
                    let look = middle(Node { height: px(54), ..default() });
                    p.spawn(button(Act::Compare, Kind::Plain, look)).with_child((debug::Counts, art.strong("COMPARE SPEED", 19.0, INK)));
                }
                wide(p, &art, Act::Again, Kind::Plain, "START OVER");
                wide(p, &art, Act::Leave, Kind::Plain, "LEAVE");
            });
    });
}

fn sheet<'a>(commands: &'a mut Commands, mark: impl Component) -> EntityCommands<'a> {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((mark, Blocks, middle(whole), BackgroundColor(Color::srgba(0.01, 0.008, 0.03, 0.66)), GlobalZIndex(20)))
}

pub fn wide(p: &mut ChildSpawnerCommands, art: &Art, act: Act, kind: Kind, text: &str) {
    p.spawn(button(act, kind, middle(Node { height: px(54), ..default() }))).with_children(|b| {
        b.spawn(art.strong(text, 19.0, if kind == Kind::Off { FAINT } else { INK }));
    });
}

fn end(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    sheets: Query<Entity, With<EndSheet>>,
    huds: Query<Entity, With<Hud>>,
    progress: Res<Progress>,
    art: Res<Art>,
) {
    let Some(b) = battle else { return };
    let want = b.demo.is_none() && b.counted && b.over > 1.3 && !huds.is_empty();
    if !want {
        sheets.iter().for_each(|e| commands.entity(e).try_despawn());
        return;
    }
    if !sheets.is_empty() {
        return;
    }
    let won = b.sim.phase == Phase::Won;
    let stars = b.sim.stars();
    // only when this level had not been won before is there something new
    let first = won && progress.won() == b.level + 1;
    let new = reward(b.level).filter(|_| first);
    sheet(&mut commands, EndSheet).with_children(|root| {
        root.spawn(solid(Node { width: px(332), padding: UiRect::all(px(20)), align_items: AlignItems::Stretch, ..column(12.0) }))
            .with_children(|p| {
                let held = b.sim.held() as u32;
                let better = b.record.is_some_and(|r| held > r);
                let title = match (won, b.level + 1 == LEVELS.len()) {
                    _ if b.record.is_some() => {
                        if better {
                            "NEW RECORD"
                        } else {
                            "OVERRUN"
                        }
                    }
                    (true, true) => "IT IS QUIET",
                    (true, false) => "HELD",
                    _ => "REACTOR LOST",
                };
                p.spawn((
                    art.strong(
                        title,
                        30.0,
                        if better {
                            GOLD
                        } else if won {
                            OURS
                        } else {
                            BAD
                        },
                    ),
                    TextLayout::justify(Justify::Center),
                ));
                if b.record.is_some() {
                    p.spawn((
                        art.strong(format!("{held} waves"), 40.0, if better { GOLD } else { INK }),
                        TextLayout::justify(Justify::Center),
                    ));
                }
                if won {
                    p.spawn((Node { justify_content: JustifyContent::Center, ..row(10.0) }, Pickable::IGNORE)).with_children(|r| {
                        for i in 0..3 {
                            let mut star = r.spawn(art.picture("star", 50.0, if i < stars { GOLD } else { FAINT.with_alpha(0.4) }));
                            if i < stars {
                                star.insert((Earned(-0.35 - 0.35 * f32::from(i)), UiTransform::from_scale(Vec2::ZERO)));
                            }
                        }
                    });
                }
                let told = match (won, stars) {
                    _ if better => format!("{} killed. Nobody has held out here for so long.", b.sim.killed),
                    _ if b.record.is_some() => format!("{} killed. Your best here is {} waves.", b.sim.killed, progress.held(b.level)),
                    (true, 3) => format!("{} killed, nothing lost, and with only {} towers.", b.sim.killed, b.sim.stood),
                    (true, 2) => {
                        format!("Nothing lost, with {} towers. The third star asks for no more than {}.", b.sim.stood, b.sim.setup.few)
                    }
                    (true, _) => format!("{} killed. The other stars ask for a reactor that loses nothing.", b.sim.killed),
                    _ => format!("They broke through in wave {} of {}. Other towers may fare better.", b.sim.wave, b.sim.setup.waves.len()),
                };
                p.spawn((art.text(told, 16.0, INK), TextLayout::justify(Justify::Center)));
                if b.cinders > 0 {
                    p.spawn((Node { justify_content: JustifyContent::Center, ..row(6.0) }, Pickable::IGNORE)).with_children(|r| {
                        r.spawn(art.picture("cinder", 22.0, CINDER));
                        r.spawn(art.strong(format!("+{} cinders", b.cinders), 19.0, CINDER));
                    });
                }
                if !b.cores.is_empty() {
                    let what = if b.cores.len() == 1 { "A core found" } else { "Cores found" };
                    p.spawn((art.strong(what, 16.0, CORE), TextLayout::justify(Justify::Center)));
                    // each kind once, and how many of it
                    let wrap = Node { justify_content: JustifyContent::Center, flex_wrap: FlexWrap::Wrap, row_gap: px(6), ..row(8.0) };
                    p.spawn((wrap, Pickable::IGNORE)).with_children(|r| {
                        for who in SUBJECTS {
                            let n = b.cores.iter().filter(|c| **c == who).count();
                            if n == 0 {
                                continue;
                            }
                            let node = Node {
                                padding: UiRect { left: px(6), right: px(10), top: px(3), bottom: px(3) },
                                border: UiRect::all(px(1)),
                                border_radius: cut(9.0),
                                ..row(5.0)
                            };
                            r.spawn((node, BackgroundColor(RAISED), BorderColor::all(CORE.with_alpha(0.6)))).with_children(|c| {
                                c.spawn(art.portrait(who.spec().id, 36.0, Color::WHITE));
                                c.spawn(Coin::core(who).picture(&art, 28.0, true));
                                c.spawn(art.strong(format!("+{n}"), 17.0, CORE));
                            });
                        }
                    });
                }
                if let Some(s) = POWERS.into_iter().find(|s| first && s.spec().after == b.level + 1) {
                    let node = Node { padding: UiRect::all(px(10)), border: UiRect::all(px(1)), border_radius: cut(10.0), ..row(12.0) };
                    p.spawn((node, BackgroundColor(RAISED), BorderColor::all(GOLD))).with_children(|r| {
                        r.spawn(art.picture(s.spec().id, 56.0, crate::powers::colour(s)));
                        r.spawn(Node { flex_shrink: 1.0, ..column(2.0) }).with_children(|c| {
                            c.spawn(art.text("New power", 13.0, GOLD));
                            c.spawn(art.strong(s.spec().name, 19.0, INK));
                            c.spawn(art.text(s.spec().about, 13.0, DIM));
                        });
                    });
                }
                if let Some(t) = new {
                    let node = Node { padding: UiRect::all(px(10)), border: UiRect::all(px(1)), border_radius: cut(10.0), ..row(12.0) };
                    p.spawn((node, BackgroundColor(RAISED), BorderColor::all(GOLD))).with_children(|r| {
                        r.spawn(art.portrait(t.spec().id, 70.0, Color::WHITE));
                        r.spawn(Node { flex_shrink: 1.0, ..column(2.0) }).with_children(|c| {
                            c.spawn(art.text("New tower", 13.0, GOLD));
                            c.spawn(art.strong(t.spec().name, 19.0, INK));
                            c.spawn(art.text(t.spec().about, 13.0, DIM));
                        });
                    });
                }
                if won && b.level + 1 < LEVELS.len() {
                    if Level::sector(b.level + 1) != b.sector() {
                        p.spawn((art.text("The next sector is open.", 15.0, GOLD), TextLayout::justify(Justify::Center)));
                    }
                    wide(p, &art, Act::Next, Kind::Main, "NEXT LEVEL");
                }
                if won && b.level + 1 == LEVELS.len() {
                    wide(p, &art, Act::Next, Kind::Main, "AND THEN?");
                }
                wide(p, &art, Act::Again, if won { Kind::Plain } else { Kind::Main }, "PLAY AGAIN");
                wide(p, &art, Act::Leave, Kind::Plain, "BACK TO THE MAP");
            });
    });
}

/// A star that is still to come, and when: it falls into its place.
#[derive(Component)]
struct Earned(f32);

fn earned(mut stars: Query<(&mut Earned, &mut UiTransform)>, time: Res<Time<Real>>, mut sounds: ResMut<crate::sound::Sounds>) {
    for (mut star, mut place) in &mut stars {
        let before = star.0;
        if before > 1.0 {
            continue;
        }
        star.0 += time.delta_secs();
        if before < 0.0 && star.0 >= 0.0 {
            sounds.play("star");
        }
        let t = (star.0 / 0.35).clamp(0.0, 1.0);
        let size = if star.0 < 0.0 { 0.0 } else { 1.0 + 1.6 * (1.0 - t).powi(3) - 0.25 * (t * std::f32::consts::PI).sin() };
        place.scale = Vec2::splat(size);
        place.rotation = Rot2::radians(0.9 * (1.0 - t).powi(2));
    }
}

/// How much of a harm an enemy takes, in words, if it is out of the ordinary.
pub fn traits(enemy: Enemy) -> Vec<(String, Color)> {
    let s = enemy.spec();
    let mut all = vec![];
    if s.flies {
        all.push(("Flies".into(), OURS));
    }
    if s.armour > 0.0 {
        all.push((format!("Armour {:.0}, more each wave", s.armour), DIM));
    }
    if s.speed >= 1.3 {
        all.push(("Fast".into(), THEIRS));
    }
    for (harm, name) in HARMS.into_iter().zip(["shots", "blasts", "energy", "fire", "poison"]) {
        match enemy.takes(harm) {
            0.0 => all.push((format!("Immune to {name}"), BAD)),
            t if t < 0.5 => all.push((format!("Resists {name}"), THEIRS)),
            _ => {}
        }
    }
    if s.slowed == 0.0 {
        all.push(("Can't be slowed".into(), BAD));
    }
    if s.stunned == 0.0 {
        all.push(("Can't be stunned".into(), BAD));
    }
    all
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (numbers, boss, call_button, coming, info, pause, end, earned).after(crate::battle::Advance));
}
