//! The one control of the game: touch a hex and it blooms.
//!
//! On an empty hex, the towers taken along open round it like petals. Slide onto one to see how far
//! it would reach and where the enemies would go, let go to build it, or slide back to leave it.
//! Letting go at once keeps the petals open for a second touch. Towers bloom the same way: better
//! it at the top, sell it or change its aim at the bottom.

use bevy::prelude::*;
use game3_sim::hex::{Hex, Pos};
use game3_sim::kinds::{LAST, Stats, TOP, Tower, ending, path};
use game3_sim::map::Cell;
use game3_sim::powers::Power;
use game3_sim::sim::{AIMS, Built, Phase, Refusal, boosted, relays};

use crate::battle::{Advance, Battle};
use crate::board::{BIOMES, height, on_map, world};
use crate::canvas::Canvas;
use crate::effects::{CYAN, EMBER, rgb};
use crate::save::Progress;
use crate::sound::Sounds;
use crate::ui::*;

/// How far petals are from the middle, and how large.
const FAR: f32 = 80.0;
const SIZE: f32 = 100.0;
/// The petals by angle, clockwise from the upper left.
const SPOTS: [f32; 6] = [-120.0, -60.0, 0.0, 60.0, 120.0, 180.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Build(Tower),
    Better(u8),
    Sell,
    Aim,
}

#[derive(Clone, Debug)]
pub struct Bloom {
    pub hex: Hex,
    pub tower: Option<u32>,
    /// Where the middle is, in units of the interface.
    at: Vec2,
    petals: Vec<(usize, Choice)>,
    pub chosen: Option<usize>,
    /// The finger that opened it is still down.
    first: bool,
    /// The chosen petal was touched once already: touched again, it is done.
    again: bool,
    age: f32,
}

impl Bloom {
    pub fn choice(&self) -> Option<Choice> {
        self.chosen.and_then(|i| self.petals.get(i)).map(|p| p.1)
    }

    /// Whether it lies in the lower half of a screen as high as that.
    pub fn low(&self, height: f32) -> bool {
        self.at.y > height * 0.52
    }

    /// What a second touch does, or why it can't.
    pub fn next(&self, b: &Battle) -> Option<Result<&'static str, &'static str>> {
        let choice = self.choice()?;
        if let Err(why) = price(b, self, choice) {
            return Some(Err(say(why)));
        }
        Some(Ok(match choice {
            _ if !self.picked() => return None,
            Choice::Build(_) => "Touch it again to build",
            Choice::Better(_) => "Touch it again to make it better",
            Choice::Sell => "Touch it again to sell",
            Choice::Aim => return None,
        }))
    }

    /// Whether one was picked with a touch, to be looked at before it is touched again.
    pub fn picked(&self) -> bool {
        !self.first && self.chosen.is_some()
    }

    /// Where the petal for something is, in units of the interface.
    #[cfg(test)]
    pub fn place(&self, what: Choice) -> Option<Vec2> {
        self.petals.iter().find(|p| p.1 == what).map(|p| spot(self.at, p.0))
    }
}

#[derive(Resource, Default)]
pub struct Control {
    pub bloom: Option<Bloom>,
    /// Why something can't be done, and for how long that is shown.
    pub message: Option<(&'static str, f32)>,
    /// Drawn anew when this changes.
    drawn: Option<(Hex, Option<u32>, usize, u8)>,
    /// The power that waits for a place, and the place the finger is on.
    pub aiming: Option<Power>,
    pub mark: Option<Pos>,
    came_down: Vec2,
    moved: bool,
}

/// Where the finger or the mouse is, in units of the interface.
#[derive(Resource, Default)]
pub struct Finger {
    pub at: Vec2,
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
}

/// When touches on the field are looked at.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Touch;

#[derive(Component)]
struct Root;

#[derive(Component)]
struct Petal(usize);

fn finger(
    mut finger: ResMut<Finger>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    scale: Res<UiScale>,
) {
    finger.pressed = false;
    finger.released = false;
    if let Some(t) = touches.iter().next() {
        finger.at = t.position() / scale.0;
        finger.pressed = touches.just_pressed(t.id());
        finger.down = true;
    } else if touches.iter_just_released().next().is_some() || touches.iter_just_canceled().next().is_some() {
        finger.released = true;
        finger.down = false;
    } else {
        if let Some(at) = window.cursor_position() {
            finger.at = at / scale.0;
        }
        finger.pressed = mouse.just_pressed(MouseButton::Left);
        finger.released = mouse.just_released(MouseButton::Left);
        finger.down = mouse.pressed(MouseButton::Left);
    }
}

fn say(why: Refusal) -> &'static str {
    match why {
        Refusal::NotHere => "Nothing can stand here",
        Refusal::Taken => "There is a tower already",
        Refusal::Creature => "Something is standing there",
        Refusal::ClosesTheWay => "That would close the last way in",
        Refusal::TooDear => "Not enough ember",
        Refusal::AtTheTop => "It can't get any better",
    }
}

fn aims(kind: Tower) -> bool {
    !matches!(kind, Tower::Cryo | Tower::Relay | Tower::Minelayer)
}

fn petals(b: &Battle, tower: Option<u32>) -> Vec<(usize, Choice)> {
    let Some(t) = tower.and_then(|id| b.sim.tower(id)) else {
        return b.loadout.iter().enumerate().map(|(i, t)| (i, Choice::Build(*t))).collect();
    };
    let mut all = match t.level {
        l if l >= t.kind.last() => vec![],
        l if l + 1 == LAST => {
            // the one or two its path can end in
            let ends = t.kind.spec().ends[path(t.form) as usize].len() as u8;
            (0..ends).map(|e| (if ends == 1 { 1 } else { usize::from(e) }, Choice::Better(e))).collect()
        }
        l if l + 1 == TOP => {
            // the third is there for those who have earned it
            let places = [0, 1, 2];
            (0..b.sim.setup.perks.forms(t.kind)).map(|f| (places[f as usize], Choice::Better(f))).collect()
        }
        _ => vec![(1, Choice::Better(0))],
    };
    all.push((4, Choice::Sell));
    if aims(t.kind) {
        all.push((3, Choice::Aim));
    }
    all
}

/// The level and form a tower would have after its next step.
pub fn then(t: &Built, which: u8) -> (u8, u8) {
    let level = (t.level + 1).min(t.kind.last());
    (level, if level == LAST { ending(path(t.form), which) } else { which })
}

/// What a choice costs, or why it can't be made.
pub fn price(b: &Battle, bloom: &Bloom, choice: Choice) -> Result<u32, Refusal> {
    let price = match choice {
        Choice::Build(kind) => {
            b.sim.room(bloom.hex)?;
            b.sim.price(kind, 1)
        }
        Choice::Better(_) => {
            let t = bloom.tower.and_then(|id| b.sim.tower(id)).ok_or(Refusal::NotHere)?;
            b.sim.price(t.kind, (t.level + 1).min(t.kind.last()))
        }
        Choice::Sell | Choice::Aim => 0,
    };
    if price > b.sim.ember { Err(Refusal::TooDear) } else { Ok(price) }
}

fn spot(at: Vec2, which: usize) -> Vec2 {
    let a = SPOTS[which].to_radians();
    at + Vec2::new(a.cos(), a.sin()) * FAR
}

fn touch(
    battle: Option<ResMut<Battle>>,
    mut control: ResMut<Control>,
    finger: Res<Finger>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    blockers: Query<(&ComputedNode, &UiGlobalTransform), Or<(With<Blocks>, With<Act>)>>,
    mut sounds: ResMut<Sounds>,
    mut progress: ResMut<Progress>,
    time: Res<Time>,
) {
    let control = &mut *control;
    if let Some((_, left)) = &mut control.message {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            control.message = None;
        }
    }
    let Some(mut b) = battle.filter(|b| b.demo.is_none() && matches!(b.sim.phase, Phase::Before | Phase::Fighting)) else {
        control.bloom = None;
        return;
    };
    if control.aiming.is_some() {
        control.bloom = None;
        return;
    }
    // what it was opened on may be gone
    if let Some(bloom) = &mut control.bloom {
        bloom.age += time.delta_secs();
        if bloom.tower.is_some_and(|id| b.sim.tower(id).is_none()) {
            control.bloom = None;
        }
    }
    let (camera, eye) = *camera;
    let screen = Vec2::new(window.width(), window.height()) / scale.0;
    let under = |b: &Battle, at: Vec2| -> Option<Hex> {
        let ray = camera.viewport_to_world(eye, at * scale.0).ok()?;
        let hit = ray.origin - *ray.direction * (ray.origin.y / ray.direction.y);
        let hex = Hex::at(on_map(hit));
        b.sim.setup.map.cell(hex).map(|_| hex)
    };
    let petal = |bloom: &Bloom, at: Vec2| {
        let near = |i: &usize| spot(bloom.at, bloom.petals[*i].0).distance(at);
        (0..bloom.petals.len()).filter(|i| near(i) < 47.0).min_by(|a, b| near(a).total_cmp(&near(b)))
    };

    if finger.pressed {
        control.came_down = finger.at;
        control.moved = false;
        let real = finger.at * window.scale_factor() * scale.0;
        if blockers.iter().any(|(n, t)| n.contains_point(*t, real)) {
            return;
        }
        if let Some(bloom) = &mut control.bloom {
            bloom.first = false;
            let was = bloom.chosen;
            bloom.chosen = petal(bloom, finger.at);
            bloom.again = was.is_some() && was == bloom.chosen;
            if bloom.chosen.is_some() {
                sounds.play("tap");
                return;
            }
        }
        let was = control.bloom.take().map(|b| b.hex);
        let Some(hex) = under(&b, finger.at).filter(|h| Some(*h) != was) else { return };
        let tower = b.sim.tower_at(hex).map(|t| t.id);
        if tower.is_none() && !b.sim.setup.map.cell(hex).is_some_and(Cell::buildable) {
            return;
        }
        let up = height(b.sim.setup.map.cell(hex));
        let at = camera.world_to_viewport(eye, world(hex.centre(), up)).map_or(finger.at, |p| p / scale.0);
        // the whole flower stays on the screen
        let (x, y) = (FAR + 40.0, FAR * 0.87 + 48.0);
        let at = Vec2::new(at.x.clamp(x, screen.x - x), at.y.clamp(96.0 + y, screen.y - 150.0 - y));
        control.bloom = Some(Bloom { hex, tower, at, petals: petals(&b, tower), chosen: None, first: true, again: false, age: 0.0 });
        sounds.play("open");
        return;
    }

    let Some(bloom) = &mut control.bloom else { return };
    if finger.down {
        control.moved |= finger.at.distance(control.came_down) > 14.0;
        if control.moved || !bloom.first {
            let now = petal(bloom, finger.at);
            if now != bloom.chosen {
                bloom.chosen = now;
                bloom.again = false;
                sounds.play("tap");
            }
        }
        return;
    }
    if !finger.released {
        return;
    }
    let Some(choice) = bloom.choice() else {
        // let go in the middle: it stays open; slid out and back: it closes
        if control.moved && bloom.first && finger.at.distance(bloom.at) > 30.0 {
            control.bloom = None;
        }
        return;
    };
    // slid onto from the hex, it is done at once; else the first touch only shows what it would be
    if !bloom.first && !bloom.again && choice != Choice::Aim {
        return;
    }
    bloom.chosen = None;
    let done = match choice {
        Choice::Build(kind) => b.sim.build(kind, bloom.hex).map(|_| "build"),
        Choice::Better(form) => b.sim.better(bloom.tower.unwrap_or(0), form).map(|()| "upgrade"),
        Choice::Sell => {
            b.sim.sell(bloom.tower.unwrap_or(0));
            Ok("sell")
        }
        Choice::Aim => {
            let id = bloom.tower.unwrap_or(0);
            if let Some(t) = b.sim.tower(id) {
                let i = AIMS.iter().position(|a| a.0 == t.aim).unwrap_or(0);
                b.sim.aim(id, AIMS[(i + 1) % AIMS.len()].0);
            }
            sounds.play("tap");
            bloom.first = false;
            return;
        }
    };
    match done {
        Ok(sound) => {
            sounds.play(sound);
            let step = match choice {
                Choice::Build(_) => 1,
                Choice::Better(_) => 2,
                _ => 0,
            };
            if progress.taught < step {
                progress.taught = step;
            }
            control.bloom = None;
        }
        Err(why) => {
            sounds.play("refuse");
            control.message = Some((say(why), 1.8));
            bloom.first = false;
        }
    }
}

/// The petals themselves.
fn show(
    mut commands: Commands,
    battle: Option<Res<Battle>>,
    mut control: ResMut<Control>,
    roots: Query<Entity, With<Root>>,
    art: Res<Art>,
) {
    let key = control.bloom.as_ref().zip(battle.as_ref()).map(|(bloom, b)| {
        let t = bloom.tower.and_then(|id| b.sim.tower(id));
        (bloom.hex, bloom.tower, t.map_or(0, |t| t.aim as usize), t.map_or(0, |t| t.level))
    });
    if key == control.drawn {
        return;
    }
    control.drawn = key;
    roots.iter().for_each(|e| commands.entity(e).try_despawn());
    let (Some(bloom), Some(b)) = (&control.bloom, battle) else { return };
    commands
        .spawn((
            Root,
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
            Pickable::IGNORE,
            GlobalZIndex(5),
        ))
        .with_children(|root| {
            for (i, (_, choice)) in bloom.petals.iter().enumerate() {
                let node = Node { position_type: PositionType::Absolute, width: px(SIZE), height: px(SIZE), ..default() };
                root.spawn((Petal(i), middle(node), UiTransform::default(), Pickable::IGNORE)).with_children(|p| {
                    let whole = || Node { position_type: PositionType::Absolute, width: px(SIZE), height: px(SIZE), ..default() };
                    p.spawn((ImageNode::new(art.image("hex")), whole(), Pickable::IGNORE));
                    p.spawn((ImageNode::new(art.image("hex_line")), whole(), Pickable::IGNORE));
                    p.spawn((
                        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
                        Pickable::IGNORE,
                    ))
                    .with_children(|c| {
                        let label = match choice {
                            Choice::Build(kind) => {
                                c.spawn(art.portrait(kind.spec().id, 46.0, Color::WHITE));
                                b.sim.price(*kind, 1).to_string()
                            }
                            Choice::Better(which) => {
                                let t = bloom.tower.and_then(|id| b.sim.tower(id));
                                let Some(t) = t else { return };
                                // what it would turn into
                                let spec = t.kind.spec();
                                let (level, form) = then(t, *which);
                                if let Some(e) = t.kind.ending(level, form) {
                                    c.spawn(art.portrait(&format!("{}_{}_{which}", spec.id, path(form)), 40.0, Color::WHITE));
                                    c.spawn(art.strong(e.told().0, 11.0, INK));
                                } else if level == TOP {
                                    c.spawn(art.portrait(&format!("{}_{form}", spec.id), 40.0, Color::WHITE));
                                    c.spawn(art.strong(spec.forms[form as usize].0, 11.0, INK));
                                } else {
                                    c.spawn(art.picture("up", 26.0, OURS));
                                }
                                b.sim.price(t.kind, level).to_string()
                            }
                            Choice::Sell => {
                                c.spawn(art.picture("sell", 26.0, THEIRS));
                                format!("+{}", b.sim.worth(bloom.tower.unwrap_or(0)))
                            }
                            Choice::Aim => {
                                c.spawn(art.picture("sight", 26.0, INK));
                                let aim = bloom.tower.and_then(|id| b.sim.tower(id)).map(|t| t.aim).unwrap_or_default();
                                AIMS.iter().find(|a| a.0 == aim).map_or("", |a| a.1).to_string()
                            }
                        };
                        c.spawn((Price, art.strong(label, 15.0, INK)));
                    });
                });
            }
        });
}

#[derive(Component)]
struct Price;

/// They open, light up under the finger, and pale when they can't be had.
fn move_petals(
    battle: Option<Res<Battle>>,
    control: Res<Control>,
    mut petals: Query<(&Petal, &mut Node, &mut UiTransform, &Children)>,
    mut images: Query<&mut ImageNode>,
    kids: Query<&Children>,
    mut prices: Query<&mut TextColor, With<Price>>,
) {
    let (Some(bloom), Some(b)) = (&control.bloom, battle) else { return };
    for (petal, mut node, mut form, children) in &mut petals {
        let Some((place, choice)) = bloom.petals.get(petal.0) else { continue };
        let t = ((bloom.age - 0.018 * petal.0 as f32) / 0.16).clamp(0.0, 1.0);
        let t = 1.0 + 2.4 * (t - 1.0).powi(3) + 1.4 * (t - 1.0).powi(2);
        let at = bloom.at.lerp(spot(bloom.at, *place), t) - SIZE / 2.0;
        (node.left, node.top) = (px(at.x), px(at.y));
        let chosen = bloom.chosen == Some(petal.0);
        form.scale = Vec2::splat((0.3 + 0.7 * t) * if chosen { 1.13 } else { 1.0 });
        // while one is looked at, the others make way for the view of the field
        let pale = match bloom.chosen {
            Some(_) if !chosen && bloom.picked() => 0.38,
            Some(_) if !chosen => 0.22,
            _ => 1.0,
        };
        let can = price(&b, bloom, *choice).is_ok();
        let accent = match choice {
            Choice::Sell => THEIRS,
            _ => OURS,
        };
        let (fill, line) = match (chosen, can) {
            (true, true) => (NIGHT.mix(&accent, 0.42), accent),
            (true, false) => (NIGHT.mix(&BAD, 0.35), BAD),
            (false, true) => (NIGHT.mix(&accent, 0.10).with_alpha(0.94), accent.with_alpha(0.75)),
            (false, false) => (NIGHT.with_alpha(0.90), FAINT),
        };
        for (n, colour) in [fill, line].into_iter().enumerate() {
            if let Some(mut i) = children.get(n).and_then(|c| images.get_mut(*c).ok()) {
                // (the frames of the others would only hide the ring)
                i.color = colour.with_alpha(colour.alpha() * if pale < 1.0 { 0.12 } else { 1.0 });
            }
        }
        for e in kids.iter_descendants(children[children.len() - 1]) {
            if let Ok(mut c) = prices.get_mut(e) {
                c.0 = if can { INK } else { BAD }.with_alpha(pale);
            }
            if let Ok(mut i) = images.get_mut(e) {
                i.color.set_alpha(pale);
            }
        }
    }
}

/// On the field: the hex, how far it reaches, and the way the enemies take or would take.
fn preview(battle: Option<Res<Battle>>, control: Res<Control>, mut canvas: ResMut<Canvas>, time: Res<Time>) {
    let Some(b) = battle.filter(|b| b.demo.is_none()) else { return };
    let map = &b.sim.setup.map;
    let now = time.elapsed_secs();
    let mut field = None;
    // from where and how far the tower looked at reaches
    let mut reach = None;
    // ice and pale sand swallow what is faint
    let clear = if BIOMES[b.sector()].ground.x > 0.1 { 2.2 } else { 1.0 };
    if let Some(bloom) = &control.bloom {
        let at = world(bloom.hex.centre(), height(map.cell(bloom.hex)) + 0.03);
        canvas.hex(true, at, 0.55, 0.12, CYAN * 1.6);
        let standing = bloom.tower.and_then(|id| b.sim.tower(id));
        let relays = relays(b.sim.towers.iter().map(|t| (t.kind, t.level, t.form, t.hex)), &b.sim.setup.perks);
        let stats = |kind, level, form| boosted(kind, level, form, bloom.hex, &relays, &b.sim.setup.perks);
        let shown = match (bloom.choice(), standing) {
            (Some(Choice::Build(kind)), _) => Some((kind, stats(kind, 1, 0))),
            (Some(Choice::Better(which)), Some(t)) => {
                let (level, form) = then(t, which);
                Some((t.kind, stats(t.kind, level, form)))
            }
            (_, Some(t)) => Some((t.kind, t.stats)),
            _ => None,
        };
        if let Some((kind, s)) = shown {
            let s = Stats { range: s.range.min(12.0), ..s };
            if kind != Tower::Relay {
                reach = Some((bloom.hex.centre(), s.least, s.range));
            }
            // a faint line is enough, and nothing of the field is hidden
            canvas.ring(false, at + Vec3::Y * 0.02, s.range, 0.05, LinearRgba::new(0.55, 0.92, 1.0, 0.32 * clear));
            if s.least > 0.0 {
                canvas.ring(false, at + Vec3::Y * 0.02, s.least, 0.05, LinearRgba::new(1.0, 0.45, 0.10, 0.32 * clear));
            }
            if kind == Tower::Relay {
                for n in bloom.hex.neighbours() {
                    if map.cell(n).is_some_and(Cell::buildable) {
                        canvas.hex(true, world(n.centre(), height(map.cell(n)) + 0.04), 0.5, 0.08, rgb(1.0, 0.65, 0.1));
                    }
                }
            }
        }
        if matches!(bloom.choice(), Some(Choice::Build(_))) && map.cell(bloom.hex) == Some(Cell::Ground) {
            match b.sim.room(bloom.hex) {
                Ok(()) => field = Some(b.sim.field_with(bloom.hex)),
                Err(_) => canvas.hex(true, at, 0.45, 0.2, rgb(1.6, 0.1, 0.06)),
            }
        }
    }
    // before the first wave the way is always shown, later only when it would change or be shot at
    if b.sim.phase != Phase::Before && field.is_none() && reach.is_none() {
        return;
    }
    let field = field.as_ref().unwrap_or(&b.sim.field);
    for e in &map.entrances {
        let way: Vec<Vec3> = field.way(*e).iter().map(|h| world(h.centre(), height(map.cell(*h)) + 0.05)).collect();
        // what of it lies in reach
        if let Some((from, least, most)) = reach {
            for h in field.way(*e).iter().filter(|h| (least..=most).contains(&h.centre().distance(from))) {
                let at = world(h.centre(), height(map.cell(*h)) + 0.04);
                canvas.pool(false, at, 0.62, LinearRgba::new(0.10, 0.62, 0.90, 0.36 * clear));
            }
        }
        for (i, w) in way.windows(2).enumerate() {
            canvas.strip(false, w[0], w[1], 0.12, rgb(0.75, 0.2, 0.03), rgb(0.75, 0.2, 0.03));
            canvas.strip(true, w[0], w[1], 0.10, EMBER * 0.35, EMBER * 0.35);
            // sparks run along it: where one leaves a stretch the one behind it comes in, so each seems to go all the way
            let t = (now * 1.6).rem_euclid(1.0);
            let there = if i == 0 { t } else { 1.0 } * if i + 2 == way.len() { 1.0 - t } else { 1.0 };
            canvas.pool(true, w[0].lerp(w[1], t), 0.15, EMBER * 2.4 * there);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Control>()
        .init_resource::<Finger>()
        .add_systems(PreUpdate, finger.after(bevy::input::InputSystems))
        .add_systems(Update, (touch.in_set(Touch), show, move_petals, preview).chain().after(Advance));
}
