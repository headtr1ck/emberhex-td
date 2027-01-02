//! What is said when something was made better: a line of its own for each step of each tower, subject and power. Read one
//! after the other, the steps of each are a small story.
//!
//! How they speak: Reyes in short, dry sentences, about the work and never about feelings for long. Nwosu kindly and
//! exactly, and never glad about what it is for. Tally counts, and never shortens a word ("I do not"). Any of it can be
//! bought early or late, so nothing here may give away or contradict what the story (`story.rs`) tells in between.

use game3_sim::kinds::{TOWERS, Tower};
use game3_sim::perks::{MASTERY, RANKS, RESEARCH};
use game3_sim::powers::{POWER_RANKS, POWERS, Power};

/// From so many levels on it is known what ember is ("What ember is" in `story.rs`).
const KNOWN: usize = 18;

/// Reyes, after a step of mastery. The third brings a new form, which is called by its name.
pub fn mastered(t: Tower, rank: u8) -> &'static str {
    const SAID: [[&str; MASTERY as usize]; TOWERS.len()] = [
        // Pulse Gun
        [
            "Hear that? That's how a bearing should sound.",
            "New springs. I took them out of my bunk. The gun needed them more than I did.",
            "Found room for a third barrel. Took me two nights and most of my coffee. I call it the Trident.",
            "I tried it on a bucket, from across the lab. There's no bucket any more. I'm not sure there ever was.",
            "That's it. I couldn't make it any better if you gave me another moon.",
        ],
        // Mortar
        [
            "Smoother tube. You could drop an egg down it now. Don't. I did, and I'm still cleaning.",
            "It used to cough before each shot. I've fixed that. I sort of miss it.",
            "Fill the shell with what the reactor spits out, and it leaves a lake behind. Magma Shell. Stand well back.",
            "I've put my grandmother's spirit level on it. She hung pictures with that. Now it hangs craters.",
            "It'll hit a dinner plate two valleys away. I sent one down for the test. We're one plate short.",
        ],
        // Cryo Emitter
        [
            "I've put in a pump from the sleepers' deck. A spare one. I checked twice that it was a spare one.",
            "I dropped a wrench in front of it. The wrench took its time coming down. That's when I knew.",
            "Opened the valve all the way, just to see. Now we've got weather in here. That's your Blizzard, Keeper.",
            "My coffee froze while I was pouring it. I've kept it. It's the best thing I ever made.",
            "Any colder and time would stop, and I've still got things to do. So that's where I leave it.",
        ],
        // Flamethrower
        [
            "Cleaned the nozzle. You don't want to know what was in there. Neither did I.",
            "Burns steadier now. I made toast with it. One side's perfect. The other side's gone.",
            "Longer hose, wider mouth, no sense of proportion. There's your Inferno. We had a curtain here this morning.",
            "It's warm next to it, so they all drop by to see how it's going. I charge a biscuit.",
            "Lights first time, every time, in any wind. I wish I could say that of every burner I've looked after.",
        ],
        // Flak Battery
        [
            "All four barrels fire in order now. One, two, three, four. Before, it was more of an opinion.",
            "I had it upside down on the bench, and it still found the ceiling. It's not clever. But it's very loyal.",
            "I cut the fuse short and had a word with it. Now it looks down as well. Low Fuse, that one's called.",
            "Varga heard the test from the bridge and asked who was knocking. I said: nobody, any more.",
            "Nothing with wings gets past that. I've hung a note on it, so that it leaves my crates alone.",
        ],
        // Railgun
        [
            "Straightened the rails. They were off by a hair. Over a whole canyon, a hair's a lot.",
            "I've put a handle on it, for carrying. It weighs four tons. It's more of a gesture.",
            "New bolt. It cracks whoever it goes through, and then everything else hurts more. Breaker. Does what it says.",
            "It held this ship to a dock for years and never complained. But I think it likes letting go better.",
            "I fired it once, at nothing. Tally says the bolt's still going. Somebody'll get a fright one day.",
        ],
        // Tesla Coil
        [
            "Fresh copper all round. My hair stands up when I walk past it. Varga says it suits me.",
            "Touched it with the metal hand. I know. I know. I sat on the floor for a bit and thought about that.",
            "Turned it up until it ate the paint off the wall. Does the same to armour. Ion Storm. I'm not repainting.",
            "It plays a tune if you tease it. Three notes. I can't get it to learn a fourth.",
            "Every spark goes where it should. Tidy lightning. My old teacher swore there's no such thing.",
        ],
        // Rocket Battery
        [
            "New fins, no more wobble. One came back once, to ask the way.",
            "I read them the map before I pack them. It's a joke, Keeper. Mostly.",
            "Put some jelly in the nose, and it all goes up like a haystack. Firestorm. Never seen a haystack, mind.",
            "They've stopped chasing each other. That took me longer than all the rest together.",
            "They've got so clever that I've stopped writing rude words on them. Didn't seem right any more.",
        ],
        // Minelayer
        [
            "Oiled the gears. It used to squeak, and that sort of gives the game away.",
            "It lays them in rows now, straight as my mother's beans. She'd have been proud. Well. Of the beans.",
            "Filled one from the cold store. Took me an hour to get from there to the door. Cryo Mines, Keeper.",
            "I lost one in here on Monday. Bruno found it on Tuesday. We're all fine. Bruno needs a new thumb.",
            "They know my step by now, and keep quiet. Better manners than most guns. I still walk round them.",
        ],
        // Laser
        [
            "Polished the lens with a sock. Clean sock. It's the best cloth on this ship.",
            "It used to blink. Now it stares. I've turned it to the wall, it was getting on my nerves.",
            "This one doesn't waste a crumb. Whatever it melts leaves twice the ember. Reclaimer. It's housekeeping, really.",
            "I've signed my name with it, on the hull. Very small. If the captain asks, that's a scratch.",
            "That beam's so straight, I checked the walls of the lab with it. The walls aren't. We don't talk about it.",
        ],
        // Relay
        [
            "Tightened everything. It hums in tune with its neighbours now. A bit lower than the Pulse Gun.",
            "I asked myself what it does all day. Turns out it keeps everybody else going. I know the feeling.",
            "Put a pan under it, and there's ember in it after every wave. Condenser. I'm as surprised as you are.",
            "Nobody ever thanks a relay. So I did. Felt silly. It did get brighter, though.",
            "Take this one away, and the rest are just guns. That's the best I can say of anybody.",
        ],
        // Toxin Sprayer
        [
            "New seals. The old ones were fine. But I sleep next door.",
            "The doctor sent over a better mix, with a note on it: Sorry. I don't think that was meant for me.",
            "There's a mix that makes them forget what legs are for. Nerve Gas. I read the label from across the room.",
            "It doesn't drip any more. The floor and I are having a very good week.",
            "Tight as a drum. I'd drink tea next to it. Not out of it. Next to it.",
        ],
        // Drone Pad
        [
            "Pim can land without falling over now. The others clapped. Well, they rattled.",
            "Better batteries. Until last week, some of them came home on foot.",
            "I gave them something to drop. They were so proud, they dropped it right here. Bombers. Bring a broom.",
            "They've begun to wait for the slowest one. That isn't in the program. I've looked.",
            "When the lab's dark they all point their lamps at the door until I'm back. Best crew I ever had.",
        ],
    ];
    SAID[t as usize][step(rank, MASTERY)]
}

/// Dr. Nwosu, after a step of research. What the last one says is only understood once it is known what ember is.
pub fn studied(research: usize, rank: u8, won: usize) -> &'static str {
    const SAID: [[&str; RANKS as usize]; RESEARCH.len()] = [
        // Ballistics, from the crawler
        [
            "Good. I'll write it down, and then we both know something nobody knew this morning.",
            "It leans to the left when it hurries. I've watched forty of them, and they all do. Reyes has moved the sights.",
            "I've drawn it from all sides now. It's a good drawing. I'm sorry about what it's for.",
            "Between two steps it stands still, for a twentieth of a second. I wish I had been timing something nicer.",
            "It knew every stone on its way, and somebody had known them before it. Somebody will again. I'm sending it home.",
        ],
        // Explosives, from the shellback
        [
            "I knocked on it, and it rang for eleven seconds. What rings that long can be made to ring harder.",
            "The layers of the shell don't quite touch. A blast gets in between, and doesn't find its way out again.",
            "I've broken two saws on this one. Reyes lent me a third, and made me sign for it.",
            "Under the shell it's as soft as bread. I don't know why that surprised me. We're all built like that.",
            "So many years in one shell. Somebody will have to carry them all now. I wrote 'heavy' on the crate.",
        ],
        // Energy, from the mender
        [
            "I touched two nerves with a wire, and it lit up like a window in the evening. I let go rather quickly.",
            "Its light and our lasers are cousins, you know. It took the one road, and we took the other.",
            "There's a place where all the nerves meet. One spark, and it's quiet. I had hoped it would be harder to find.",
            "I cut my thumb, and held it under what is left of its lamp. It's better already. I felt rather ashamed.",
            "It mended others all its life, and we learned the opposite from it. It should at least be remembered.",
        ],
        // Chemistry, from the spore
        [
            "One breath of it in the air, and the skin went grey at once. I wanted to open a window. One can't, up here.",
            "Tea makes the skin curl up. I found out by spilling some. That was a whole leaf of this month's nine.",
            "The gas in it burns with a blue flame, a very pretty one. I'm afraid the ceiling is no longer quite white.",
            "Three drops in a bucket are enough. I've locked the bottle away, and then I locked away the key.",
            "It was on its way to somewhere, I can read that much. I've asked Tally to let it go on a windy day.",
        ],
        // Optics, from the manta
        [
            "I ground a lens after one of its eyes. Through it I can count the antennas on your station, from up here.",
            "They see warmth as a colour. I have no word for it. Tally suggests a number.",
            "Reyes has built eight thousand tiny mirrors for this, and complained about each of them by name.",
            "I looked at the planet through it last night, for an hour. That wasn't research. It went well all the same.",
            "The last thing it saw is still in here. A very wide view. I'd have liked to keep it, but it isn't mine.",
        ],
        // Cryogenics, from the skitterer
        [
            "Its heart must have beaten four hundred times a minute. Cold blood is thick. No heart can push it that fast.",
            "I left the door of the cold store open, and learned more in a night than in a week. I also lost a fern.",
            "No fat on it anywhere. Nobody ever told it to rest. I know somebody like that. They build your guns.",
            "When the legs thaw, they twitch first, and the head comes last. I'm much the same before my tea.",
            "It had news for somebody, and never got there. I'll have it put where the others pass. Better late.",
        ],
        // Reserves, from the swarmling
        [
            "It's so small that I hold my breath while I work. The grain in it is smaller still, and quite perfect.",
            "It doesn't use the grain up. It saves it for a bad day. I've told Tally to put something by for you as well.",
            "I keep the grain under glass, on my desk. In the morning it's warm before the lamp is on.",
            "A little more for you to begin with. It isn't much. To this one it would have been a fortune.",
            "One day old, and there's already a whole morning in it. I won't open another of these. We know enough.",
        ],
        // Plating, from the magmite
        [
            "I tried its breath on a cracked cup, and the crack is gone. Your reactor is only a larger cup.",
            "The seam is stronger than the stone beside it. I wish that were true of everything that was broken once.",
            "It does its best work at nine hundred degrees. I do mine in two pullovers. We had to meet in between.",
            "I showed Reyes the mended cup. There was a long silence, and then a request to borrow it.",
            "Nothing in here but work, Keeper, seam after seam. I think it was content. The others should have that.",
        ],
        // Recovery, from the brood
        [
            "There was a crumb of ember behind the knee. I only looked there because I had dropped my tweezers.",
            "I can get it out without a cut now. It's slower. I would rather be slow.",
            "I've taught your collectors to be gentle. It takes them four seconds longer. Tally has agreed not to count them.",
            "There are six hollows on her back, all padded. She did that herself. Put it in the report as well, please.",
            "That was the last crumb, and we're not burning this one. It goes home with her, for the young ones.",
        ],
        // Fabrication, from the burrower
        [
            "Gravel, spit and patience, that's all it takes. We have the gravel. Reyes is working on the patience.",
            "It never makes a plate thicker than it has to be. I've sent that sentence to Reyes, without comment.",
            "Forty metres of it, and my table is two. I'm learning it the way one learns a coast, bay after bay.",
            "It builds with the stone it digs out, and nothing is left over. I've looked at my own bin differently since.",
            "All the tunnels it ever dug are in here, like the lines in a hand. They'll want those back. Tonight, I think.",
        ],
    ];
    if rank >= RANKS && won < KNOWN {
        return "That's all I can find out about it. I'll leave the label on the drawer. It has been very patient with me.";
    }
    SAID[research][step(rank, RANKS)]
}

/// Tally, after a power was raised to this rank. (The first comes with it.)
pub fn raised(p: Power, rank: u8) -> &'static str {
    const SAID: [[&str; POWER_RANKS as usize - 1]; POWERS.len()] = [
        // Orbital Lance
        [
            "Improved. I have informed the ship. The ship said: noted. We are both very excited.",
            "It strikes harder now, and wider. I say excuse me in advance. So far nobody has had the time to answer.",
            "Maximum. What it leaves can be seen from the ship. I have entered it in the map as a lake. There is no water in it yet.",
        ],
        // Stasis Field
        [
            "It holds for longer now. I have tested it on the clock in here. The clock says that nothing happened.",
            "In a field like this one afternoon can last nine thousand days. I have added a little. I hope it was a nice one.",
            "Maximum. If I turned it up any further, I would still be saying this sentence.",
        ],
        // Ember Surge
        [
            "Done. The curve on my screen went up, and I watched it twice.",
            "The lights in here went out, and every gun outside ran very fast. I did not mind the dark. I counted it.",
            "Maximum. It lets go of everything, and afterwards it is calm. I would like to be able to do that.",
        ],
        // Aegis
        [
            "Two seconds more. I have listened to it from the inside. It is like rain on a roof. I have read about roofs.",
            "Done. I have also moved your chair one metre closer to the middle. There is no technical reason.",
            "Maximum. Inside of it are one reactor, one computer and one Keeper. I have checked the list. It is complete.",
        ],
    ];
    SAID[p as usize][step(rank - 1, POWER_RANKS - 1)]
}

/// Which of so many steps a rank is.
fn step(rank: u8, of: u8) -> usize {
    usize::from(rank.clamp(1, of)) - 1
}
