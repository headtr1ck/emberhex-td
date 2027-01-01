//! What is said in the rooms of the station: about what lies on the bench, about what is new, and about how things are.

use game3_sim::cores::SUBJECTS;
use game3_sim::kinds::{Enemy, Tower};
use game3_sim::levels::{LEVELS, PER_SECTOR, reward};
use game3_sim::perks::{MASTERY, RANKS, THIRD};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

use crate::save::Progress;
use crate::workshop::Bench;

/// How things are, as each of them sees it: in every sector, and when all is over.
const TIMES: [[&str; 3]; 8] = [
    [
        "Mind the cables, Keeper. This lamp runs on the same batteries as four thousand sleepers, so I'll be quick.",
        "Come in. Don't lean on that jar, please. He was somebody this morning.",
        "Welcome to the command deck. There is one chair, and it is yours. I had it cleaned.",
    ],
    [
        "No heating up here before the next load. Ice in the bearings, ice in the coffee. The guns like it better than I do.",
        "They came up here after us, across all that ice. Nobody walks that far for food.",
        "Outside: minus sixty. In here: nineteen. I keep it at nineteen because you once said it was nice.",
    ],
    [
        "What you send up from that marsh for repair, I have to empty first. Something waved at me from a mortar.",
        "Things grow down there that I have no names for. I've begun to number them. Tally is delighted.",
        "The marsh has eaten one antenna. I have counted the others. Twice.",
    ],
    [
        "Lights on deck four, and the lift's running again. I rode it twice this morning. No reason.",
        "It answers us, Keeper. I have waited all my life for something to answer, and it says: do not dig.",
        "I am learning their language. So far I can ask why, and I can say sorry. It covers most of what we need.",
    ],
    [
        "Your crates come up warm now, straight out of the hive. I dry my socks on them. Don't tell the doctor.",
        "I went down and walked through their streets, with a box for samples. I brought it back empty.",
        "I have a map of the hive now. It is mostly nurseries. I thought you should know that when you aim.",
    ],
    [
        "Glass in everything. I clean the barrels, and they sing.",
        "What gets up out there is not them. It wears them. I find that easier to shoot at, and I don't like that I do.",
        "New entry: something out there has no pattern at all. I have listened for hours. It is like listening to a hole.",
    ],
    [
        "Half of what's on this wall used to be the ship's galley. She won't be needing it where she is going to stand.",
        "All of this is writing, Keeper, down to the root. I read a little every night. It begins with a light.",
        "The hive has asked me to count with them. We count those who are still here. It takes longer than I had expected.",
    ],
    [
        "Quiet, isn't it? I'm building a kettle. A big one. For the town.",
        "This one died of old age, at home. They brought it to me themselves, and asked me to write it down properly.",
        "Threats: none. I have left the field in the form. One should not get careless.",
    ],
];

/// More of the kind, for whoever stays a while and asks: from how many levels on, and what.
const MORE: [&[(usize, &str)]; 3] = [
    &[
        (0, "That arm there is called Bruno. It drops things on Tuesdays."),
        (0, "I lost the real hand in the cold start of oh-six. This one's better with small screws. Worse with cards."),
        (2, "Every gun on this wall came back with bite marks. I number them. The bites, I mean."),
        (5, "Cinders are what the reactor leaves when it's done with the ember. Presses into the best barrels I ever made."),
        (12, "Varga asks every evening how much we've got. Never once asked how much is left to get. That's a captain for you."),
        (20, "The doctor says each piece of ember is somebody's day. I try not to think about that while I'm welding."),
        (33, "I weld a small hexagon into each gun, on the inside. Nobody sees it. It's for luck."),
        (52, "The hive sent me a bearing. No idea how they made it. It fits better than mine."),
        (61, "If a drawer in here is locked, it's cutlery. Four thousand people will want forks one day."),
    ],
    &[
        (0, "I say a few words to each of them before I begin. It costs nothing."),
        (1, "No gland, no gut, nothing for hunting. I keep looking for the part of it that is angry. I can't find one."),
        (4, "The tea is from the ship's garden. Nine leaves a month. I'm sharing, so it must be a good day."),
        (14, "Put your ear on the jar. It isn't humming, you say? Give it time."),
        (18, "I keep a box of ember back from every load. Reyes knows, and says nothing. They are not ours to burn, all of them."),
        (25, "When I play a pattern, the plants turn towards the speaker. I have checked it four times, because I don't believe it."),
        (34, "I was hired to look for lice in the grain. I would like that put on my grave, please. She came to look for lice."),
        (45, "I've asked it what it calls us. It said: the ones who dropped. I think it's quite kind, really."),
        (55, "I have stopped writing the species on the labels. I write what they did."),
    ],
    &[
        (0, "I have sorted the switches by how often you press them. The red one is last. Please leave it there."),
        (0, "The large thing in the window is a planet. It has eighty-one moons. This one has the drill in it."),
        (2, "The ship only lends us what we have earned. I show her your stars. She is strict, but she can count."),
        (3, "I say good night to all four thousand of them. It takes eleven minutes. Nobody has complained."),
        (8, "When you win I ring a small bell. It is not loud. It is in a compartment without air."),
        (16, "Reyes calls it a mood. I call it a rounding error that has lasted for three weeks."),
        (26, "I played them their own voices, and then a piece of music. They stayed for the music. Then they attacked."),
        (32, "Eleven words, and one of them is a smell. I do what I can."),
        (46, "I used to count what you hit. Now I count what gets past you as well, and I am not always sorry about it."),
        (62, "It speaks to me at night, the one below. It says it is cold. I tell it the temperature. I am not going to be polite."),
    ],
];

/// How many levels must be won for something to be worth a word as news: it isn't for long.
const NEWS: usize = 3;

/// What comes first when somebody enters: news if there are any, or how things are.
pub fn greeting(bench: Bench, progress: &Progress) -> String {
    let won = progress.won();
    let news = match bench {
        Bench::Towers => newest_tower(won).map(|t| format!("New on the bench: the {}. {}", t.spec().name, about_tower(t))),
        Bench::Powers => newest_power(won).map(|p| format!("There is something new on the table. {}", about_power(p))),
        Bench::Research => (progress.cores.found.iter().sum::<u32>() < 3).then(|| about_cores(won).into()),
    };
    news.unwrap_or_else(|| time(bench, won).into())
}

/// The tower found last, if that isn't long ago.
pub fn newest_tower(won: usize) -> Option<Tower> {
    (won.saturating_sub(NEWS)..won).rev().find_map(reward)
}

pub fn newest_power(won: usize) -> Option<Power> {
    POWERS.into_iter().rev().find(|p| (p.spec().after..p.spec().after + NEWS).contains(&won))
}

fn time(bench: Bench, won: usize) -> &'static str {
    TIMES[(won / PER_SECTOR).min(TIMES.len() - 1)][bench as usize]
}

/// The nth thing somebody says when asked, over and over in a circle.
pub fn remark(bench: Bench, progress: &Progress, n: usize) -> &'static str {
    let won = progress.won();
    let cores = (bench == Bench::Research).then(|| about_cores(won));
    let known: Vec<&str> = MORE[bench as usize].iter().filter(|m| m.0 <= won).map(|m| m.1).chain([time(bench, won)]).chain(cores).collect();
    known[n % known.len()]
}

pub fn about_tower(t: Tower) -> &'static str {
    match t {
        Tower::Pulse => "Two barrels, no manners. If I could only keep one gun, it'd be this one.",
        Tower::Mortar => "Slow, deaf and very sincere. Put it where they have to bunch up.",
        Tower::Cryo => "It hurts nobody much. It just makes sure that everybody's late.",
        Tower::Flamer => "Short arm, hot temper. Stand it right by the road.",
        Tower::Flak => "Four barrels, and all of them look up. Don't ask it about anything on the ground.",
        Tower::Railgun => "It used to be the docking clamp. One bolt, straight through the lot of them. Find it a long street.",
        Tower::Tesla => "It jumps from one to the next, and whoever it bites stands still for a bit. Wear rubber boots.",
        Tower::Rockets => "They find their own way. I only taught them what not to hit.",
        Tower::Minelayer => "It works while you sleep. Mind where you walk afterwards.",
        Tower::Laser => "The longer it looks at something, the hotter it gets. So give it something big to look at.",
        Tower::Relay => "It never fires a shot. The guns next to it swear by it, though.",
        Tower::Toxin => "The doctor mixed what's in the tank. I only built the tank, and I washed my hands.",
        Tower::Dronepad => "I've given them names. You'll lose a few. They come back, sort of. I build them again.",
    }
}

/// About one that isn't there yet.
pub const UNKNOWN: &str = "Only drawings so far. Win us some more ground, and I'll find the parts for it.";

/// After a step of mastery: what has changed on the bench.
pub fn mastered(rank: u8) -> &'static str {
    match rank {
        THIRD => "There. That's a whole new way to build it. It was hiding in the drawings all along.",
        MASTERY => "That's it. I couldn't make it any better if you gave me another moon.",
        1 => "Hear that? That's how a bearing should sound.",
        2 => "Better barrel, better mount. And I've got two screws left over, which is about right.",
        _ => "Look at that. If it could purr, it would.",
    }
}

/// About a creature nobody has met yet.
pub const UNMET: &str = "I have an empty drawer for that one, and a label without a name. Somebody will have to meet it first.";

/// What a core is, as far as anybody knows by then.
fn about_cores(won: usize) -> &'static str {
    match won {
        ..14 => {
            "Now and then one of them shimmers. It has a core in it: ember that has grown together into one clear piece. Bring me those, and I can tell you how its kind is made."
        }
        14..18 => {
            "The ones that shimmer have a core in them, and it hums, Keeper. It's the pattern I hear in all ember, only whole and very clear. With a few of each kind I begin to follow."
        }
        _ => {
            "Those that shimmer carry a core: a whole life in one piece, and nothing of it lost. I don't burn these. I read them, and after that I know their kind a little better."
        }
    }
}

pub fn about_research(research: usize) -> &'static str {
    [
        "There is a gap behind the third leg. A shot that goes in there doesn't come out again. I'm not proud of finding it.",
        "A shell keeps a blow out. It also keeps a blast in. That's all I will say about it at the table.",
        "Their nerves carry current, only a little. Give them more than a little, and they let go of everything at once.",
        "The skin breathes. So it takes in whatever is in the air, and I'm afraid I know now what it can't stand.",
        "Look at these eyes. Eight thousand small ones, and each sees a bit further than ours do. I've drawn them for Reyes.",
        "Thin blood, so that it can run. Thin blood also freezes sooner, and takes longer to thaw.",
        "Each of them hatches with a grain of ember already in it. Somebody gives it to them for the way. We should start like that too.",
        "It mends stone by breathing on it. I have a cupful of what it breathes. The reactor could do with that.",
        "There is always a little ember left in the joints. I know where to look now, and I look with care.",
        "It makes armour out of gravel and spit. Reyes has asked me for the recipe. For the gravel part, anyway.",
    ][research]
}

pub fn studied(rank: u8) -> &'static str {
    match rank {
        RANKS => "That is all it can teach us. I'll send it back down tonight, to where the others will find it.",
        1 => "Good. I'll write it down, and then we both know something nobody knew this morning.",
        2 => "Yes, that fits. It fits rather well. Look here, under the lens.",
        _ => "I thought so. I've sent it to Reyes, who will swear at first and then build it.",
    }
}

pub fn returned(bench: Bench) -> &'static str {
    match bench {
        Bench::Powers => "All stars are back in their places. You may change your mind as often as you like. I do it nine times a second.",
        _ => "All of it back in the drawer, then. No harm done. In here, changing your mind is called method.",
    }
}

pub fn about_power(p: Power) -> &'static str {
    match p {
        Power::Lance => "The orbital lance. The Long Patience fires one shot, from four hundred kilometres. I ask you to point carefully.",
        Power::Stasis => "The stasis field. We built it for people who did not want to wake up yet. It works on everybody.",
        Power::Surge => "The ember surge. The reactor lets go for a few seconds. I look away while it does that.",
        Power::Aegis => "The aegis. A shield round the reactor, and round me, since I live next to it. I am quite fond of this one.",
    }
}

/// Before it is there.
pub fn not_yet(p: Power) -> String {
    format!("This one is not ready. Ask me again when level {} is behind us. I will be here. I am always here.", p.spec().after)
}

pub fn raised(rank: u8) -> &'static str {
    match rank {
        POWER_RANKS => "Maximum. I have checked whether there is a number after that. There is not.",
        2 => "Improved. I have informed the ship. The ship said: noted. We are both very excited.",
        _ => "Done. The curve on my screen went up, and I watched it twice.",
    }
}

pub fn too_dear(bench: Bench, which: usize) -> &'static str {
    match bench {
        Bench::Towers => "Can't be done with what's in the drawer, Keeper. Bring me more cinders.",
        Bench::Research if SUBJECTS[which] == Enemy::Burrower => {
            "For that I need its core, and it has to grow for a while before there is one in it. You will not overlook it."
        }
        Bench::Research => "I can't read what I don't have. Look out for one of them that shimmers, and mind that it doesn't get past you.",
        Bench::Powers => "There are not enough stars for that. I have looked out of the window as well. Those do not count.",
    }
}

impl Progress {
    /// Whether this creature came in any level that is open.
    pub fn met(&self, e: Enemy) -> bool {
        LEVELS[..=self.won().min(LEVELS.len() - 1)].iter().any(|l| l.enemies().contains(&e))
    }
}
