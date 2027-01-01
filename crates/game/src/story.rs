//! What happens between the fights: talk over the radio, and what is known about the creatures.

use bevy::prelude::*;
use game3_sim::kinds::Enemy;
use game3_sim::sim::Breed;

use crate::save::Progress;
use crate::sound::Sounds;
use crate::station::Station;
use crate::ui::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Varga,
    Reyes,
    Nwosu,
    Tally,
    Hive,
    Hollow,
}

use Who::*;

impl Who {
    /// Name, what they do, their picture and their colour.
    pub fn is(self) -> (&'static str, &'static str, &'static str, Color) {
        match self {
            Varga => ("Varga", "captain of the Long Patience", "who_captain", GOLD),
            Reyes => ("Reyes", "ship's engineer", "who_engineer", THEIRS),
            Nwosu => ("Nwosu", "biologist", "who_biologist", GOOD),
            Tally => ("Tally", "your station's computer", "who_tally", OURS),
            Hive => ("The Hive", "through Tally's speakers", "who_hive", Color::srgb(1.0, 0.45, 0.12)),
            Hollow => ("?", "on every channel", "who_hollow", Color::srgb(1.0, 0.42, 0.68)),
        }
    }
}

pub struct Note {
    /// It is heard before this level (from 1).
    pub before: usize,
    pub title: &'static str,
    pub lines: &'static [(Who, &'static str)],
}

pub const NOTES: [Note; 31] = [
    Note {
        before: 1,
        title: "Down",
        lines: &[
            (
                Varga,
                "Keeper, this is the Long Patience. The station is down, the drill is down, and nothing is burning. That's better than we planned.",
            ),
            (Reyes, "Up here it's less good. Our reactor is cold. Four thousand people asleep, all of them on batteries."),
            (Reyes, "There's ember under your feet. One good load of it and I can light this ship again."),
            (Tally, "I am Tally. I run your station, and I count things. Guns: three kinds. Drills: one. Visitors: none."),
            (Tally, "Correction. Visitors: one. It is coming up the canyon."),
        ],
    },
    Note {
        before: 2,
        title: "What was in it",
        lines: &[
            (Reyes, "Say that again, Tally?"),
            (Tally, "The dead ones hold refined ember. It is cleaner than anything the drill brings up. I had the collectors pick it out."),
            (Varga, "So the ore walks to us."),
            (Tally, "In a manner of speaking, Captain. It walks at us."),
        ],
    },
    Note {
        before: 4,
        title: "A first look",
        lines: &[
            (
                Nwosu,
                "I have one on the table. No stomach to speak of. It doesn't digest the ember. It just carries it, right next to the nerves.",
            ),
            (Reyes, "Like a battery."),
            (Nwosu, "Like a brain. Never mind. I need another one, preferably with its head still on."),
        ],
    },
    Note {
        before: 7,
        title: "Ninety days",
        lines: &[
            (Varga, "You should know the figure, Keeper. The batteries last ninety days. Then we start choosing who stays cold."),
            (Reyes, "At this rate you'll have us lit in sixty. I ran it twice."),
            (Tally, "I ran it nine times. Sixty-one."),
        ],
    },
    Note {
        before: 10,
        title: "Something under us",
        lines: &[(Tally, "The ground has a heartbeat. It is getting faster."), (Nwosu, "That is not the ground.")],
    },
    Note {
        before: 11,
        title: "North",
        lines: &[
            (Varga, "The canyon is worked out. There's a richer vein below the ice, so we're moving the station."),
            (Nwosu, "One thing about that big one. Its shell had been broken and had healed. Many times. By something that wasn't us."),
            (Tally, "Noted. Filed under: Things to worry about later."),
        ],
    },
    Note {
        before: 14,
        title: "They don't sleep",
        lines: &[
            (
                Nwosu,
                "I left some ember on the bench over night, next to the scanner. It has a pattern in it. The same pattern, over and over.",
            ),
            (Reyes, "Crystals have patterns."),
            (Nwosu, "This one was the way up the canyon. Seen from about ten centimetres above the ground."),
        ],
    },
    Note {
        before: 18,
        title: "What ember is",
        lines: &[
            (
                Nwosu,
                "I'm sure now. Each of them writes down what it lives through, in ember. When it dies, another eats the ember and remembers.",
            ),
            (Varga, "You are telling me we are burning their memories."),
            (Nwosu, "I am telling you they are coming to get their dead back."),
            (Varga, "I have four thousand people, Doctor. Keep the guns warm, Keeper. I'm sorry."),
        ],
    },
    Note {
        before: 21,
        title: "The marsh",
        lines: &[
            (Tally, "New site. Warm, wet, poisonous. The drill likes it. I do not."),
            (Reyes, "Second tank is full. The lights on deck four came back on. People cried."),
            (Reyes, "I thought you'd want to know what it's for."),
        ],
    },
    Note {
        before: 25,
        title: "A voice",
        lines: &[
            (Tally, "I have been playing their ember patterns back to them over the speakers. Dr. Nwosu's idea. They stop and listen."),
            (Tally, "Then they attack. But they stop and listen first."),
        ],
    },
    Note {
        before: 30,
        title: "Her",
        lines: &[
            (Nwosu, "One of the patterns comes up in all of them. A shape with wings. I think it's their word for mother."),
            (Tally, "It is also what I have on the radar."),
        ],
    },
    Note {
        before: 31,
        title: "First words",
        lines: &[
            (Tally, "I can now say eleven things in their language. I said: Why do you come."),
            (Hive, "You dig. Do not dig."),
            (Varga, "It talks. Good God, it talks. Tell it we only need a little."),
            (Hive, "Below the little is the lid."),
        ],
    },
    Note {
        before: 35,
        title: "The lid",
        lines: &[
            (Reyes, "I went over the survey again. The ember isn't lying about at random. It's in layers. Like bricks."),
            (
                Nwosu,
                "Generations of them, carried down and laid on top of each other. They didn't store their dead there. They sealed something with them.",
            ),
            (Varga, "How thick is it still?"),
            (Reyes, "Thinner than when we came."),
        ],
    },
    Note {
        before: 40,
        title: "Fifty-eight days",
        lines: &[
            (Varga, "We're at two thirds, Keeper. If you stop now, thirteen hundred people never wake up. I won't order you to stop."),
            (Varga, "I won't order you to go on, either. I just thought somebody ought to say it out loud."),
        ],
    },
    Note {
        before: 41,
        title: "Into the hive",
        lines: &[
            (Tally, "The last vein runs through the place they live in. The walls are warm. I would call it a city, if I were asked."),
            (Hive, "Turn round. It hears you."),
            (Nwosu, "It said it hears you. Not we."),
        ],
    },
    Note {
        before: 45,
        title: "Counting",
        lines: &[
            (Tally, "I count things. It is what I am for. This morning I counted theirs."),
            (Tally, "There are fewer of them than there are people on the ship. I did not enjoy that count."),
        ],
    },
    Note {
        before: 50,
        title: "The one that holds the door",
        lines: &[
            (Nwosu, "The titan hasn't moved for ten thousand years. There's stone grown over its feet. It was standing on something."),
            (Reyes, "And now it's walking."),
            (Hive, "You took the lid. It comes to put itself there instead. You are in its way."),
            (Varga, "Keeper. It's coming through you either way."),
        ],
    },
    Note {
        before: 51,
        title: "What came out",
        lines: &[
            (Tally, "The titan is dead. The ship has its load. We should be packing."),
            (Tally, "I should mention that the crawlers you killed this morning are getting up."),
            (Nwosu, "There's nothing in them. No ember, no memory. It's just the shells, and something bright that looks out of them."),
            (Hollow, "MORE"),
        ],
    },
    Note {
        before: 53,
        title: "Older than the moon",
        lines: &[
            (Hive, "It had a sun. It ate it. It came here, dark and hungry, and we were small."),
            (Hive, "We could not kill it. We could be many. We lay down on it, and died, and lay down on it."),
            (Nwosu, "The whole moon is a grave, and it's holding the thing inside down with what they remember."),
            (Reyes, "And we burnt it for the heating."),
        ],
    },
    Note {
        before: 56,
        title: "Side by side",
        lines: &[
            (
                Tally,
                "The crawlers of the hive came past the guns this morning. I had nine of them in my sights. They did not look at us. They were running from what is behind them.",
            ),
            (
                Tally,
                "The ones that still attack are frightened. I can't make them out from the others at that speed. I am sorry about that.",
            ),
            (Varga, "Then let's be quick about it, and give them something to stop running from."),
        ],
    },
    Note {
        before: 58,
        title: "An offer",
        lines: &[
            (Varga, "We have enough. We could leave tonight, all four thousand of us. I put it to the ones who are awake."),
            (Varga, "It took them about a minute. We're staying. Reyes is bringing down what's left in the tanks."),
            (Reyes, "It's theirs. It'll do more good down there."),
        ],
    },
    Note {
        before: 60,
        title: "Its new coat",
        lines: &[(Nwosu, "It has got the titan up."), (Hive, "He held the door. Let him lie down.")],
    },
    Note {
        before: 61,
        title: "The way down",
        lines: &[
            (Hive, "We have opened the root. No one from outside has been here. Walk where we walk."),
            (Tally, "They have moved aside. All of them. There is a lane as wide as the station."),
            (Nwosu, "Look at the walls. That's writing. Keeper, that's all writing."),
        ],
    },
    Note {
        before: 63,
        title: "Empty veins",
        lines: &[
            (Reyes, "These channels should be full. It's been drinking for weeks."),
            (Hive, "Those were our first ones. We do not know their names now."),
        ],
    },
    Note {
        before: 65,
        title: "What it says",
        lines: &[
            (Hollow, "GIVE THE WARM ONES. FOUR THOUSAND. SMALL AND WARM"),
            (Varga, "It knows about the ship."),
            (Tally, "It read it in the ember we burnt. We have been telling it about ourselves the whole time."),
        ],
    },
    Note {
        before: 67,
        title: "A gift",
        lines: &[
            (Hive, "You need the light to fight. Take it. It is given."),
            (
                Tally,
                "They have put ember in front of our door. A great deal of it. Nobody died for this. Somebody will be forgotten for it.",
            ),
            (Nwosu, "They chose which memories to give us. They gave us the ones of this war."),
        ],
    },
    Note {
        before: 69,
        title: "The night before",
        lines: &[
            (Reyes, "Everything I could unscrew is on its way down to you. If a gun rattles, it used to be a kitchen."),
            (Varga, "Whatever happens tomorrow, Keeper: we came here to take, and you're the reason we'll have left something."),
            (Tally, "Guns: thirteen kinds. Friends: too many to count. That is a new entry."),
        ],
    },
    Note {
        before: 70,
        title: "The door",
        lines: &[
            (Hollow, "I WAS A SUN ONCE. I WILL BE AGAIN. OPEN"),
            (Hive, "No."),
            (Varga, "No."),
            (Tally, "I have put it to the vote, and it is unanimous."),
        ],
    },
    Note {
        before: 71,
        title: "Light",
        lines: &[
            (Tally, "It is quiet. I have listened on every channel, twice. It is only quiet."),
            (Nwosu, "It went out like a lamp. What was left in it was ember. More than we ever dug. All of it theirs."),
            (Hive, "It had kept them. All of our first ones. We have been reading for nine days."),
            (
                Varga,
                "They asked us what we would like for a lid, now that they don't need one. I said a town. They said there is room above the canyon.",
            ),
            (Reyes, "I'm waking the last deck tonight. Somebody's got to tell them who the neighbours are."),
            (Tally, "I count four thousand and twelve people, and one hive. I have stopped counting visitors."),
        ],
    },
    // not tied to a level: found when there is nothing left to win
    Note {
        before: 211,
        title: "Every star",
        lines: &[
            (Hive, "We have written you down."),
            (Hive, "It is a good one. It begins in a canyon, ten centimetres above the ground, looking up at a light."),
        ],
    },
    Note {
        before: 0,
        title: "Before all this",
        lines: &[
            (
                Varga,
                "Ship's log, day one. Four thousand asleep, twelve awake. The reactor sounds like a cat. We have named the ship for how we mean to travel.",
            ),
            (Varga, "Ship's log, day nine thousand and six. The cat has stopped."),
        ],
    },
];

/// What is heard before a level (from 0), or after the last.
pub fn before(level: usize) -> Option<usize> {
    NOTES.iter().position(|n| n.before == level + 1)
}

/// Whether it can be read in the archive.
pub fn known(note: usize, progress: &Progress) -> bool {
    let levels = game3_sim::levels::LEVELS.len();
    match NOTES[note].before {
        0 => progress.won() > 0,
        // (whoever had won levels before there was a story finds here what was missed)
        n if n <= levels + 1 => progress.heard.contains(&note) || progress.won() >= n,
        _ => progress.all_stars() as usize == levels * 3,
    }
}

/// How many of a kind must have been killed before the second part of what is known shows.
pub fn enough(enemy: Enemy) -> u32 {
    if enemy.spec().boss { 1 } else { 30 }
}

/// Dr. Nwosu's notes about each of them: what one sees, and what one finds out.
pub fn lore(enemy: Enemy) -> (&'static str, &'static str) {
    match enemy {
        Enemy::Crawler => (
            "Six legs, bad eyes, and no fear at all. It does the work of the hive: carrying, mostly.",
            "It takes the place of whoever walked before it. I have found the same limp in four of them, one after the other.",
        ),
        Enemy::Skitterer => (
            "A runner. The hive sends it when something has to be known quickly.",
            "It has hardly any memory of its own. It carries other people's news, and it burns itself up doing so.",
        ),
        Enemy::Swarmling => (
            "Hatched this morning. It knows nothing yet, and it goes where the others go.",
            "None has ever lived longer than a day out here. In the hive, they are what crawlers begin as.",
        ),
        Enemy::Shellback => (
            "Slow, patient, and covered with a shell as thick as my arm.",
            "The rings in the shell are years. The oldest I have measured had seen eight hundred.",
        ),
        Enemy::Spore => (
            "A bag of hot gas with something thinking in it. The wind takes it where it wants to go.",
            "They let go of the hive when it gets too full, and look for a place for a new one. They have not found any since we came.",
        ),
        Enemy::Manta => (
            "Wings like roof plates. It rides the heat above our own reactor.",
            "They circle for hours above a place where one of them fell. I had taken it for hunting.",
        ),
        Enemy::Mender => (
            "It closes wounds with light. We could learn a great deal from it, if it held still.",
            "It never once healed itself, though it could. I checked.",
        ),
        Enemy::Brood => (
            "She carries six young, and she walks into the guns with them.",
            "They were not being brought to the fight. She was bringing them past it, to the other side of the canyon.",
        ),
        Enemy::Wraith => (
            "Half of it isn't there. Beams go through, and so did my hand.",
            "It is what is left when the ember of a dead one isn't found in time. The others make way for it.",
        ),
        Enemy::Magmite => (
            "It bathes in lava and builds with it. Fire is what it is made of.",
            "They mended the lid. All the seams in the deep rock are their work, and all of them are neat.",
        ),
        Enemy::Burrower => (
            "Forty metres of it, and it swims through stone like a fish.",
            "It keeps the tunnels open. When the third one died, I felt half the hive go dark.",
        ),
        Enemy::Queen => (
            "All of them are her children, or her sisters' children.",
            "There were nine queens. Each of them knew the whole story, in case the others died. There are fewer now.",
        ),
        Enemy::Titan => {
            ("It stood in one place for ten thousand years, until we came.", "It wasn't guarding the hive from us. It was a cork.")
        }
        Enemy::Husk => (
            "A crawler's shell with nobody in it. Kill it, and it doesn't notice at first.",
            "Fire and blasts break the shell, and then there is nothing left to wear. It learns from that. It has begun to pick thicker ones.",
        ),
        Enemy::Shard => (
            "A splinter of the thing below. It wants to get to something warm.",
            "Put two in a box, and in the morning there is one, twice as large.",
        ),
        Enemy::Geode => {
            ("Chalk outside, glass inside. The splinters grow in there until it is full.", "The chalk is bone. I won't say whose.")
        }
        Enemy::Warden => (
            "It holds a ring of glass over the others, and what hits them hits the glass.",
            "The ring is a very small copy of something. Tally thinks: of an orbit. It remembers having planets.",
        ),
        Enemy::Siphon => ("It drinks current. The hive never had any, so it has only existed since we came.", "It made this one for us."),
        Enemy::Hulk => (
            "The titan's shell, with the light on. It walks like somebody who learned it from a drawing.",
            "When it finally fell, the hive came and covered it with stone. It took them all night. We held the lamps.",
        ),
        Enemy::Hollow => (
            "It was a star, or it ate one. It isn't clear that it sees a difference.",
            "There was no hatred in it. It was cold, and we were warm. That was all it ever was.",
        ),
    }
}

/// What she wrote about each sort of alpha.
pub fn leads(breed: Breed) -> &'static str {
    match breed {
        Breed::Leader => "The others fall in behind it. I have never seen it give an order. I think they feel safer there.",
        Breed::Plated => "It found what was left of our first drill, and grew it into its back. You can still read a serial number.",
        Breed::Drifter => "It is so full of gas that it can hardly steer. It doesn't mind. It has the best view of all of us.",
        Breed::Brooding => {
            "The young ride on its back, where it is warm. You can see them turn over in their sleep. Hurt it, and it lets them go."
        }
        Breed::Mending => {
            "What is shot off in the morning has leaves on it by noon. In fire the green goes out of its veins, and in poison too."
        }
    }
}

/// What is being said now, letter by letter. It is one voice: nobody talks into what another says.
#[derive(Resource, Default)]
pub struct Voice {
    text: String,
    shown: f32,
}

impl Voice {
    pub fn say(&mut self, text: impl Into<String>) {
        (self.text, self.shown) = (text.into(), 0.0);
    }
    pub fn speaks(&self) -> bool {
        self.shown < self.text.chars().count() as f32
    }
    /// The vowel that is heard now, or the next one; none where a pause comes first. Lips that made every letter would
    /// be a blur: nobody speaks as fast as one reads.
    pub fn vowel(&self) -> Option<char> {
        let ahead = self.text.chars().skip(self.shown as usize);
        ahead.take_while(|c| !".,?!:;".contains(*c)).find(|c| "aeiouyAEIOUY".contains(*c))
    }
}

/// Shows what the voice says, as far as it has got.
#[derive(Component)]
struct Typed;

/// What is said now. The rest is there already, but can't be seen: so nothing moves while it is typed.
pub fn spoken(p: &mut ChildSpawnerCommands, art: &Art, voice: &Voice, size: f32) {
    let at = voice.text.char_indices().nth(voice.shown as usize).map_or(voice.text.len(), |c| c.0);
    let (said, rest) = voice.text.split_at(at);
    p.spawn((art.text(said, size, INK), Typed)).with_children(|s| {
        let font = TextFont { font: art.medium.clone().into(), font_size: FontSize::Px(size), ..default() };
        s.spawn((TextSpan::new(rest), font, TextColor(Color::NONE)));
    });
}

/// A talk, as far as it has got.
pub fn draw(p: &mut ChildSpawnerCommands, art: &Art, voice: &Voice, note: usize, line: usize) {
    let n = &NOTES[note];
    let last = line + 1 >= n.lines.len();
    let when = match n.before {
        0 => "THE LOG".into(),
        b if b <= 70 => format!("BEFORE LEVEL {b}"),
        _ => "AFTERWARDS".into(),
    };
    let shadow = || TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.8) };
    p.spawn((Node { flex_shrink: 0.0, margin: UiRect::top(px(8)), ..column(0.0) }, Pickable::IGNORE)).with_children(|c| {
        c.spawn((art.strong(when, 14.0, DIM), shadow()));
        c.spawn((art.strong(n.title, 30.0, INK), shadow()));
    });
    // above is whoever speaks, below what was said
    p.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
    let talk = Node {
        max_height: percent(46),
        min_height: px(110),
        flex_shrink: 0.0,
        padding: UiRect::all(px(14)),
        border: UiRect::all(px(1)),
        border_radius: cut(14.0),
        justify_content: JustifyContent::FlexEnd,
        ..column(14.0)
    };
    let back = (BackgroundColor(PANEL), BorderColor::all(EDGE));
    p.spawn((Node { overflow: Overflow::clip(), ..talk }, back, Pickable::IGNORE)).with_children(|t| {
        // only what this one has said in one go: whoever spoke before is gone, and their words are in the archive
        let turn = n.lines[..=line].iter().rposition(|(who, _)| *who != n.lines[line].0).map_or(0, |i| i + 1);
        let mut before = None;
        for (i, (who, text)) in n.lines.iter().enumerate().take(line + 1).skip(turn) {
            let (name, does, icon, colour) = who.is();
            let now = i == line;
            let again = before == Some(*who);
            before = Some(*who);
            t.spawn((Node { align_items: AlignItems::FlexStart, flex_shrink: 0.0, ..row(12.0) }, Pickable::IGNORE)).with_children(|r| {
                let face = Node {
                    width: px(54),
                    height: px(if again { 1 } else { 54 }),
                    flex_shrink: 0.0,
                    border: UiRect::all(px(if again { 0 } else { 1 })),
                    border_radius: cut(12.0),
                    ..default()
                };
                let edge = if again { Color::NONE } else { colour.with_alpha(if now { 0.9 } else { 0.35 }) };
                r.spawn((
                    middle(face),
                    BackgroundColor(if again { Color::NONE } else { RAISED }),
                    BorderColor::all(edge),
                    Pickable::IGNORE,
                ))
                .with_children(|f| {
                    if !again {
                        // whoever has a face is seen as they are, the others have a sign
                        let face = !matches!(who, Hive | Hollow);
                        let (size, colour) = if face { (52.0, Color::WHITE) } else { (38.0, colour) };
                        let whole =
                            Node { width: px(size), height: px(size), border_radius: cut(if face { 11.0 } else { 0.0 }), ..default() };
                        f.spawn(art.picture(icon, size, colour.with_alpha(if now { 1.0 } else { 0.5 }))).insert(whole);
                    }
                });
                r.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..column(1.0) }, Pickable::IGNORE)).with_children(|c| {
                    if !again {
                        c.spawn((row(7.0), Pickable::IGNORE)).with_children(|r| {
                            r.spawn(art.strong(name, 16.0, colour.with_alpha(if now { 1.0 } else { 0.6 })));
                            r.spawn(art.text(does, 13.0, FAINT));
                        });
                    }
                    if now {
                        spoken(c, art, voice, 17.0);
                    } else {
                        c.spawn(art.text(*text, 17.0, DIM));
                    }
                });
            });
        }
    });
    p.spawn((Node { flex_shrink: 0.0, margin: UiRect::top(px(10)), ..row(8.0) }, Pickable::IGNORE)).with_children(|r| {
        if !last {
            let node = Node { width: px(96), height: px(54), ..default() };
            r.spawn(button(Act::Skip, Kind::Off, middle(node))).with_children(|b| {
                b.spawn(art.strong("SKIP", 16.0, DIM));
            });
        }
        r.spawn(button(Act::Hear, Kind::Main, middle(Node { height: px(54), flex_grow: 1.0, ..default() }))).with_children(|b| {
            b.spawn(art.strong(if last { "CLOSE" } else { "NEXT" }, 19.0, INK));
        });
    });
}

/// So many letters a second: slow enough to see lips move, fast enough not to wait for them.
const PACE: f32 = 44.0;

fn type_on(
    mut voice: ResMut<Voice>,
    mut texts: Query<(&mut Text, &Children), With<Typed>>,
    mut spans: Query<&mut TextSpan>,
    time: Res<Time<Real>>,
    mut sounds: ResMut<Sounds>,
    station: Res<Station>,
) {
    // (what nobody sees isn't said, and nobody speaks in the dark)
    if !voice.speaks() || texts.is_empty() || station.waits() {
        return;
    }
    let whole = voice.text.chars().count() as f32;
    voice.shown = (voice.shown + time.delta_secs() * PACE).min(whole);
    let at = voice.text.char_indices().nth(voice.shown as usize).map_or(voice.text.len(), |c| c.0);
    for (mut text, children) in &mut texts {
        text.0 = voice.text[..at].into();
        if let Some(mut rest) = children.first().and_then(|c| spans.get_mut(*c).ok()) {
            rest.0 = voice.text[at..].into();
        }
    }
    sounds.play("type");
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Voice>().add_systems(Update, type_on);
}
