# Design

*What the game is and why. The numbers live in `crates/sim/src/kinds.rs`; the balance is measured, see below.*

## The game

A classic tower defense game with a science fiction setting, for Android phones. You run a small
mining colony on an alien moon. What you mine is *ember*, and you are not the first to want it: the
creatures of the moon feed on it, which is what makes them glow. Your drill has cut into their
feeding grounds, and your reactor burns refined ember, so they come for it in waves.

- Held upright, played with one hand, 5 to 8 minutes a mission
- Offline, free, no ads and no purchases
- The whole map fits on the screen, without scrolling

## The map

A grid of hexagons, 9 across and 17 down. A hex is one of these:

| Hex | Build on it? | Do walkers cross it? |
|---|---|---|
| Open ground | Yes | Yes, until there is a tower on it |
| Canyon floor | No | Yes |
| Plateau | Yes | No |
| Rock or crystal | No | No |

Every mission also has one or more entrances, and the reactor.

These four are enough for both kinds of mission, and for mixing them:

- **Canyon missions:** enemies follow a set path along the canyon floor, and you build on the
  plateaus beside it. What matters is which tower goes where.
- **Open field missions:** enemies cross open ground, and your towers are walls. What matters is
  the maze as well as the towers.

## The enemies' way

- Walkers take the shortest way to the reactor that is open. A glowing line shows it, and changes
  before you confirm a tower, so you see what the tower would do.
- The last way through can't be closed. The game refuses that hex and shows why.
- If you build while enemies are on the field, they find a new way from where they are. A hex with
  an enemy on it can't be built on.
- Flyers ignore all this and head straight for the reactor.
- They have bodies. Each keeps so far from the walls and towers as it is wide, so large ones hug the middle
  of the way. Whoever catches up with another steps aside in time, and so does the other; on open ground
  there is room for that beside the way as well. Where there is none, small and fast ones climb over the
  large and slow, or slip between the legs of a giant, and those of a kind queue: the one behind waits a
  little and the one before hurries as much (at most 15%). Nobody ever stops for another, so nothing jams,
  and a crowd arrives when it would have if they could walk through each other. How large their bodies are
  is in `Enemy::body`; `size` is only for hits. The example `crowd` measures all this.
- The reactor stands on three hexes and is attacked at the one they reach first.
- They climb out of caves of three hexes just outside the field (nothing reaches them in there): shafts in the first sectors, the
  mounds they have built in the Hive, and rifts full of glass where the hollow ones come up.

## Towers

| Tower | Job | Paths (pick one) |
|---|---|---|
| **Pulse Gun** | Cheap, fast, air and ground, weak against armour | Gatling, or Ember Rounds that burn |
| **Mortar** | Round blasts from far away, ground only | Siege Shell, or Cluster |
| **Cryo Emitter** | Slows everything around it | Deep Freeze (stronger, with a short stun), or Long Winter (everything on the map is slower) |
| **Flamethrower** | A short cone through any armour, ground only | a Ring of Fire all around it, or a Wall of Fire that always burns across their way |
| **Flak Battery** | Bursts among flyers, air only | Shrapnel, or Wingbreaker that slows |
| **Railgun** | One shot through everything in a line | Lance across the whole map, or Twin Rails |
| **Tesla Coil** | Lightning that leaps on and stuns | Storm, or Overload |
| **Rocket Battery** | Rockets that follow, air and ground | Salvo of six, or one Warhead |
| **Minelayer** | Mines on the enemies' way | Heavy Mines, or Shock Mines |
| **Laser** | Burns hotter the longer it holds, ignores armour | Prism (three beams), or Focus for bosses |
| **Relay** | Doesn't fight, boosts the six hexes around it | Overcharge, or Far Sight |
| **Toxin Sprayer** | Clouds of poison, ground only | Corrosion of armour, or Plague that spreads |
| **Drone Pad** | Drones that hunt over a wide area | Swarm of five, or two Hunters |

A tower has three levels, then takes one of its paths: the two above, or a third for those who have
mastered it. A fifth and last step ends the path in one of two ways: the first makes it stronger, the
second adds a trick. It is the dearest of all, and there is ember for two or three of them in a level.
The first four towers have it so far:

| Tower | Path | Ends in |
|---|---|---|
| **Pulse Gun** | Gatling | *Bullet Storm*, ever faster the longer it shoots, or *Ricochet*, shots that jump on to two more |
| | Ember Rounds | *White Heat*, which melts armour, or *Powder Keg*: whoever dies burning blows up |
| | Trident | *Hydra*, five targets at once |
| **Mortar** | Siege Shell | *Earthshaker*, which stuns, or *Bunker Buster* against armour and bosses |
| | Cluster | *Carpet*, ten bombs along their way, or *Sleepers* that stay as mines |
| | Magma Shell | *Eruption*, a lake of fire |
| **Flamethrower** | Ring of Fire | *Furnace*, hotter the more of them are in it, or *Wildfire* that jumps on |
| | Wall of Fire | *Twin Walls*, or *Blue Flame*, which melts armour |
| | Inferno | *Dragon*, which reaches far |
| **Rocket Battery** | Salvo | *Hornets*, twelve rockets with a target each, or *Barrage* on a single one |
| | Warhead | *Cataclysm*, rare and enormous, or *Headhunter* after alphas and bosses |
| | Firestorm | *Hellfire*, which sets the ground ablaze |

Selling gives back 70% of what was
spent, or all of it until the next wave begins, so that a mistake costs nothing.

You start with the Pulse Gun and the Mortar. The Flamethrower follows after the first level, the
Rocket Battery after the second, the Cryo Emitter only after the ninth, and the rest along the campaign. Six go along on a mission.

## Enemies

| Enemy | What it asks of you |
|---|---|
| **Crawler** | Nothing special |
| **Skitterer** | Fast: slow it down, or make its way longer |
| **Swarmling** | Many at once: blasts, fire and lightning |
| **Shellback** | Armour: small shots hardly hurt it |
| **Spore** | Flies: a maze doesn't help |
| **Manta** | Flies fast, and has armour |
| **Mender** | Heals those around it: kill it first |
| **Brood Mother** | Bursts into six swarmlings: mind where |
| **Wraith** | Immune to energy, can't be slowed |
| **Magmite** | Immune to fire, resists poison, has armour |
| **The Burrower** | Boss. Dives, and can't be hit below ground |
| **The Queen** | Boss. Flies, and drops spores all the way |
| **The Titan** | Boss. Its stamps knock out the towers near it |
| **Husk** | Dead already: gets up again once, unless fire or a blast finishes it |
| **Shard** | A splinter that runs: fast, and never alone |
| **Geode** | Hard shell, and five shards inside |
| **Warden** | Shields all others near it every few seconds; fire and poison pass through |
| **Siphon** | Flies to the towers and stops the nearest one for two seconds |
| **The Hollowed** | Boss. A dead titan; sheds shards with every quarter of its health |
| **The Hollow** | Last boss. Closes up again and again, hardly to be hurt then, and calls husks |

The last seven are the *hollow ones*, chalk and rose where the others are dark and orange. They come
from the sixth sector on.

Armour comes off every solid shot and half of it off a blast; energy, fire and poison ignore it.

## A mission

1. You see the map, the enemies' way and what the first wave is made of, and build in your own time.
2. 10 waves in the first level and 28 in the last, about 5 minutes there and up to 20 here. They come
   in squads, and each wave is harder than the one before. From the fifth on nobody comes alone:
   armoured ones walk along, and in every other wave runners, healers or wardens. Halfway, after three
   quarters and at the end of each level somebody leads them: an *alpha*, a giant of an ordinary kind, or
   at the end a real boss, in every other level from the second sector on. (The first three levels have
   an alpha at the end only, the next three none at three quarters.) Your
   collectors recover the ember from every creature killed, and the fabricator builds towers from it: ember is
   the money, and larger creatures hold more. Those of the first seven waves are full of it; after
   that each wave holds 3% less than the one before, down to 60%, so that there is something to decide
   to the end. An alpha is slower than its kind, and there are five sorts of them: the plain *leader*;
   the *plated* one, slow under thick armour; the *drifting* one, which flies and is slower still; the
   *brooding* one, which lets go of five young with every quarter of its health; and the *mending* one,
   which gets back 2% of its health a second unless it burns or is poisoned. They differ within a level.
   The next wave waits until no more than three of this one are left, and no alpha or boss; then it comes by
   itself after 15 seconds. It can be called as soon as all are out, but there is nothing to be had for hurrying.
3. Every enemy that gets through costs reactor integrity. At zero the mission is lost.
4. One star for surviving, a second if the reactor lost nothing, and a third if there were never more
   towers than the level's number as well. That asks for thought, not for haste: there is no clock.

You can build while paused, and play at one, two or three times the speed.

## The campaign

Seventy levels in seven sectors of ten, on thirty maps: three to a sector, three that turn up in
several, where the reactor stands in the middle and they come from both sides, and six more for the
first three sectors. In the first two no map comes back within three levels. Where two ways lead through
a canyon there, they wind round each other with a hex or two of plateau between them: `spots` counts the
places from which one tower serves both, and there should be at least eight. The sectors are the
Violet Canyons, the Ice Shelf, the Poison Marsh, the Ember Fields, the Hive, the Glass Desert and the Root. Nearly every level brings something
new or puts a known thing in a new place, and says so in one line before it begins. Every tenth is
a boss.

A level that was won can be played **endless**: it begins the same, but the waves go on, the kinds
it didn't have join in (the hollow ones only from the sixth sector on), bosses take turns, and each wave beyond the level's own is 10% tougher than
the growth of the level alone would make it. The most waves held are kept for each level.

The **story** is told in short talks before some of the levels, typed out line by line and skipped with
one touch. The captain, the engineer and the biologist speak from the ship, where four thousand people
sleep on batteries; Tally is the station's computer; later the Hive itself speaks, and what lies below
it. In short: ember is what the creatures' dead remember, laid down in layers as a lid over a thing
that once ate its sun. We burnt the lid. From the sixth sector on people and Hive fight side by side.
The *archive* keeps every talk that was heard, and what the biologist found out about each creature,
the second half of it only after enough of a kind were killed. All texts are in
`crates/game/src/story.rs`. It has a sheet for each tower as well (`archive.rs`): all it can become, as a tree and to leaf
through, with the numbers it has with the player's own mastery and research, what each was a step before, and what Reyes
said at each step of mastery so far. What a sheet is about turns above it on a plate far
beside the field (`turntable.rs`): the one camera goes there, as it does for the rooms. A creature walks or flies on the
spot. A tower is at work on a shooting range (`range.rs` in the rules): a small fight of its own, drawn by all that draws
any other, so each of them aims, fires and loads there exactly as it does on the field. What it fires at is not to be
seen: marks far outside of the picture. The fight behind the menus is put away meanwhile, and goes on afterwards.

**Powers** are what the player does with their own hand, each with a time to charge: the *orbital
lance* (level 3), the *stasis field* (8), the *ember surge* (14) and the *aegis* round the reactor
(21). The aegis keeps out everything but the real bosses, which still do half their harm: it is no
answer to the last wave. The first two powers are aimed: touch the button and then the place, or slide from one to the other;
time runs at a third of its pace meanwhile. The scripted player that sets the difficulty doesn't use
them, so they are the reserve of a player in trouble.

**Cinders** are what the reactor leaves of the ember. Every fight brings some for each wave held,
lost and endless ones too, and twice as many when a level is won for the first time. In the tech lab
they buy *mastery* of a tower (five steps of +4% damage and +1% range; from the third step on it has a
third final form). All of it comes to 10,400 cinders, and winning every level once brings 12,300.

**Stars** buy further ranks of the powers in the command cockpit, for 5, 10 and 20 each: 140 for all, of 210.

**Cores** buy research in the bio lab: ten small improvements in five steps each, for 1, 2, 3, 4 and 5 cores, or 150 in
all. Any core pays for any research, and all can be taken back at any time, so what to look into is the player's to
decide. (At first each subject took the cores of its own creature only. Then there was nothing to decide.) Each subject is
still about a creature, and is there once that one was met. A core is ember that has grown together into one piece in
somebody alive. Now and then a *shiny* comes that has one in it: one of ten kinds, with twice the health of its kind, in a
shell like mother-of-pearl. If it gets past the reactor, its core is missed, nothing else. Winning every level once brings
about 64 cores, enough for four subjects to their end; the rest is for those who play on, endless missions or levels
again. Every level can be won without any of it.

A choice should count, but not decide. Ten levels with 48 random teams each, in good places, and all cores so far spent in
one order or another: spread evenly they win 68 of 100 games, with guns, prices and ember first 71, with range first 77,
and with blasts first, whether they have mortars or not, 48.

Who has a core is settled before a mission begins (`crates/sim/src/cores.rs`), from the level, what the player has
found, and how many waves they held since each kind last had one; the rules only get to know it. A level has one mostly,
two at most, and none in one of four. The longer a kind had none, the likelier it is its turn, so that it isn't always the
same ones that shimmer. A mission begun again is the same again, and after a core
five waves have to be held before there is another, so nobody gains by starting over. The Burrower is a boss and no
shiny: it has to grow for 70 waves before there is a core in it again, or the twenty levels it comes in would bring more
than it is good for. The bots play without any cores, so levels are as hard as before. `income` plays the whole
campaign for a thousand players and prints what there is to earn beside what all costs.

The **workshop** is three rooms with somebody in each: Reyes' tech lab and Dr. Nwosu's bio lab on the ship, and the
command cockpit of the station, where Tally is. What is chosen lies before them: the tower as it looks at the level that
fits its mastery, one of the dead for each subject of research (none that nobody has met), a power as a picture of light. They say a word about
it, tell what is new when one comes in, and more when touched (`talk.rs`; nothing is said before its time in the story). Each
step of each tower, subject and power has a line of its own (`better.rs`), 127 of them; the steps of one thing, read one
after the other, are a small story. The talks between the levels show the same people from close by; the Hive and what lies
below speak through Tally. How rooms and people are made: `docs/models.md`.

## Balance

It is measured, not guessed:

- `bench` puts each tower alone against each enemy and prints the harm it does for its price. Each
  should be the best at something, and none at everything.
- A scripted player that knows all numbers (`crates/sim/src/bot.rs`) plays each level with many
  loadouts and six habits, from three towers bettered to the end to as many as it can pay; what counts
  is the best of them. It *bears* a level if it wins and the reactor has lost no more than 4 of its 20.
  (Asking for nothing at all made levels soft: one creature that slipped past this player kept all other
  waves weak.) `balance` finds how strong the first four waves may be for that and takes 55% of it. The
  fifth wave is where it gets serious: from there on the curve rises fast at first and then evenly, to
  93% of what could be borne in the last wave. The first levels ask for less: the first three at the
  start, the first four at the end.
- Alphas and bosses are left out of that, and their strength is found afterwards: 88% of what the same
  player can bear together with those waves. Before, they were walls: either everybody was held back or
  the boss walked through.
- **From level 6 on it takes strategy to lose nothing.** That is found out with many players (`trial.rs`): the scripted
  player with 24 random teams of six, with the upgrades people usually have by then, each once in good places and once
  in bad ones (it thinks of only 15 of a hundred hexes, and doesn't try twice). Measured is how strong the waves may be
  until such a player loses something, and until it loses the level. `balance` then makes all waves but the first four
  so strong that the best team, well placed, still has a tenth to spare, but that 6 of 10 random teams in good places
  win at all, and that the level can be won with half of the usual upgrades.
- Two teams are kept for each level: the *best* one, which loses nothing and proves that it can be done, and the
  *advised* one, which the game recommends. That one wins for sure and hardly ever without a loss: to find a better one
  is the game.
- The number of towers for the third star is the fewest with which the best team loses nothing, but at least 4, or 7 on
  open ground, where it takes some towers to make them walk at all. (Up to level 5 it is four fifths of the fewest it
  takes to bear the level.)
- `margins` prints that for every level, and how much each tower adds to a team over the whole campaign.
  `arena mixed` does the same for every path and ending: how much more a mixed defence holds of real waves when 1500
  ember are spent on it. In both no tower should stand out.
- As of 1 January 2027, levels 6 to 70, with 48 teams a level that they weren't tuned with: random teams in good places
  lose nothing in 16 of 100 games in canyons and 25 on open ground, and win 72 and 71; in bad places that is 7 and 4,
  and 48 and 32. Who builds anything anywhere never wins. Before, most random teams lost nothing in most levels. With
  one of the 13 towers in a team the waves may be 0.91 (tesla) to 1.13 times (relay, before 1.52) as strong as with
  the mean tower.
- `mazes` lets the scripted player plan a maze on open ground. The ways get twice as long and more, but hardly ever it
  holds more than with the next best tower in the next best place: the walls are missing elsewhere. So there is no
  trick that makes open ground easy.
- People and agents who play find what the scripted player can't: see the play-testers in `judging.md`.
- `pressure` prints how far the creatures of each wave get. It should rise towards the end. (It
  didn't until 31 December: with one strength for a whole level the first wave was the hardest.)
- `play` is the game in words, for playing it without a picture.
- A careless player that builds anything anywhere should win the first three levels mostly, and the
  later ones hardly ever.
- Tests play all seventy levels: the advised team has to win with half of the usual upgrades, the best one has to lose
  nothing and get the third star, and of 24 random teams in bad places no more than eight may be that lucky.

**Without a picture.** Two programs use the rules as they are, as fast as the processor can (a hundred
thousand times real time). In `examples/play.rs` somebody plays a level in words, builds while they come, and
has all the time in the world to think. `examples/arena.rs` is a laboratory: any tower against any creatures,
and tables of how strong a wave each tower holds for what it costs, and how dangerous each creature is.

## Touch

One control for everything, the **bloom**:

- Touch a hex and it blooms: your six towers open round it like petals, each with its price.
- Let go, and the petals stay open. The first touch on one picks it: you see how far that tower
  reaches, the part of the way it covers, the way the enemies would take, and what it can do. The
  second touch builds it. A touch on another petal looks at that one instead.
- In one move: slide from the hex onto a petal and let go, and it is built at once. Slide back to the
  middle and let go, and nothing has happened.
- A tower blooms the same way: upgrade at the top (paths and endings side by side, up to three), sell and
  aim at the bottom. Upgrading and selling take two touches as well, so nothing is sold by mistake and
  a form can be looked at before it is chosen. Aim changes with every touch.

The petals are larger than the hexes, so that a thumb can hit them, and always stay on the screen.

## The look

3D seen from a fixed, tilted camera. Dark rock, in the colour of its sector. Cyan for everything of yours, orange
for everything hostile, rose for the hollow ones, so a glance tells you what is a threat.

Towers and creatures are modelled by scripts in `tools/models`, run in Blender without a window.
Each writes a glTF file for the game and pictures to judge it by.

- **Towers:** at most about 20,000 triangles, since there are a few dozen at a time. The parts that
  move are separate, and the game moves them.
- **Creatures:** at most about 4,000 triangles, since there can be hundreds. One skin on a skeleton,
  with its animations in the file. The finer detail is baked into textures from a detailed version.

**How they fire** (`crates/game/src/fire`, a file for each tower): each has a shape and a rhythm of its own, and so has
each path and ending, so that they are told apart without their colour. The quick shots of the pulse gun and the flak are one
drawing each, from the muzzle to what lingers, made of a few dozen strips: turquoise slugs, dashes, arrows and serpents, and
coals, drops and kegs for those that burn; brass tracers for the flak, and its bursts in black puffs, splinters or a net.
The railgun and the tesla coil load where one sees it, in time with the rules, and what they leave behind (beads, cracks,
crackling) fades slowly; the laser is one lasting beam whose colour is its heat; a drone's darts are small and in pairs.

**What burns, freezes and boils** has a beginning and an end. A flamethrower builds up from the small flame at its
mouth and dies back to it; a cryo emitter breathes out every three seconds, and frost grows over the ground behind
the front of its breath; poison swells at the nozzle before it is shot. A flame is drawn anew from its mouth in each frame, so that nothing of it
stays behind when that turns, and is thinner where a creature stands behind it. Their forms differ in shape and movement
first and in colour second. A relay stays faint, since it only helps: a calm pulse runs over the
ground to whoever is better for it, and lights up their foot for a moment.

**What is thrown** goes from the tube to the crater without a gap: the bomb or rocket that hung there is the one that
flies, draws a ribbon behind it (`fire/smoke.rs`) and bursts as its tower was made, even if that is gone by then. What it
throws up is earth more than fire, and soon over, so that creatures and health bars stay in sight. Ground that burns is
one floor for all fires on it (`fire/ground.rs`): lava that crusts over as it cools, or a low carpet of flames, and only on
the way.

**Those that shimmer** have a core in them, and are to be seen at once among thirty others, also by people who can't
tell red from green: a shell of mother-of-pearl over their own skin (`pearl.wesl`), the brightest body on the field, in
which aqua, rose and white wander slowly; two soft lights that go round each other on the ground; three glints that
swell and fade within seconds. Nothing flickers. So it is neither frozen (ice blue and still), poisoned, burning, nor an
alpha (large, with a red ring). When one dies its core rises out of the body, opens in light, hangs there, and flies to
a counter that slides in with the picture of the creature, counts up, and slides out (`cores.rs`). Nobody has to touch
anything. A fight that is won waits until the last core is counted.

**The dead** die as the weapon kills that hit them last: the last beat of its shot, in its colours. From the
moment one lies still it is an empty shell, which fades within 45 seconds: it turns grey, then takes the colour
of the ground, sinks in and breaks up. The next wave sweeps away what is left; after the last wave all
stays as it is. They are matt, without glow or health bar, so nobody takes them for the living.

| Weapon | How they die | What is left |
|---|---|---|
| Pulse gun | A last burst shakes them and knocks them off their feet; the holes glow. Ricochet: a spike of light goes right through, for a blink they hang there, then they spin away along the line, the hole glowing | A shell on a stain |
| Railgun | Run through they hang there for a blink, then they are torn along the line | Two halves far apart, a streak |
| Laser | Cut through along the beam, whichever way that goes, and the halves slip off to both sides, their outline glowing | Two halves on a burnt line |
| Tesla coil | They jerk, their bones shine through, sparks jump to the ground | Black, with twigs burnt round it |
| Mortar | Thrown up, dark against the fire. Earthshaker: the ground throws them high up, and they land flat. Bunker Buster: driven into the ground head first | Turned-up earth; of the last one the rear sticks out |
| Rockets | Blown apart to both sides, the parts trail white smoke. Headhunter: carried off first | Two halves, soot |
| Cataclysm | White for a moment, then gone | Their shadow, burnt into the ground in pale ash |
| Minelayer | Flipped up from below | Most of them on their back |
| Flak | With a torn wing they spiral down, burning and smoking, away from the gun, and strike | A wreck with one wing less, which smokes for a moment |
| Drones | Each shot takes a leg or a wing, from another side each time; the last volley, from all sides, throws them over | Most of them on their back |
| Fire of any kind | A few hasty steps, and a puff | Black, with soot |
| White Heat | White-hot they run like metal | Slag |
| Blue Flame | They flake away into blue embers, from the side of the nozzle on | A pale spot |
| Cold | They freeze in their step and break. The frozen also break under what hits hard, more than half of the time: in two, and the larger piece flies on | Ice, and never a whole one |
| Poison | They swell, burst and run out | A flat green skin in a puddle |
| Orbital Lance | Lifted in the light, and gone upwards | Of the large ones something black |
| Bosses | Wings, tail and legs come off one after the other, then all is still, then the last blast and a fountain of ember. The Titan loses two legs, goes down on the other two, and its heart bursts straight up out of its back | Every piece of it, for minutes: no wave sweeps it away |

The dead must be seen on dark ground without being taken for the living: they are grey, never glow by
themselves, and as long as they fall a thin cool rim is drawn round them (a second, slightly larger mesh of which
only the far side is seen). Before a blast they are black with a warm rim, and drawn nearer than its fire. What runs
out of them is amber or violet, never red. Nobody is thrown further than about a hex.
In one place at most eight lie (`HEAPED` in `shells.rs`); of more the oldest go. A ball of fire has its middle where it
burns, and turns into smoke before it is gone.
What the dead wear is drawn once at the start of a fight, too small to be seen (`rehearse` in `shells.rs`), or the first of
them would be invisible until its shader is there.

A small creature or a common shot is over in well under a second. If many fall already (`MANY` in `deaths.rs`)
the next ones die in the simple way of the harm, and all fire there is smaller and shorter (`Effects::room`). The rules only say which tower dealt the last blow
(`Weapon` in `sim.rs`), also for what goes on without it: fire, poison, pools, mines, bombs in the air.
Otherwise only the look is concerned.

## How it is built

- `crates/sim`: the rules, without Bevy. Fixed time steps and the same result every time, so waves
  and balance can be tested without a screen, and scripted players can check that a mission can be
  won but isn't trivial.
- `crates/game`: what you see and touch, with Bevy.
- All that glows, burns or hovers is drawn into two meshes made anew each frame
  (`crates/game/src/canvas.rs`): however much happens, that is two things to draw.
- The dead (`crates/game/src/corpses.rs`) move by a small simulation of our own
  (`crates/game/src/ragdoll.rs`): the body is a box of eight points that keeps its shape, and each
  limb hangs from it by a point at its tip. The names of the bones say what goes limp. From their death
  on they have the few triangles of their shell, on the bones they had. What each weapon makes of them is in
  `crates/game/src/deaths.rs`. To be torn in two each shell also exists as two halves, and the bones are copied.
- Those shells (`crates/game/src/shells.rs`) are no entities and have no bones, textures or lights. Ten
  lie in one mesh, and the light that falls on them is worked out once and kept in the colours of its
  corners. That mesh is made anew ten times a second while they fade. Nothing is blended or cut out,
  which would be dear on a phone. At most 40 fall and lie there on a phone and 70 elsewhere; then the
  smallest and most faded go first.
- Sounds, music, icons and interface pictures come from scripts in `tools`, like the models. What
  hits, breaks or screams is layered from CC0 recordings (`tools/samples`) and tones; two of the
  six pieces of music are computed, and four were made with Gemini and cut by `tools/music.py` so that they
  go round without a seam. They change with the sector and with bosses. While a boss is there the piece of
  the place waits, and then goes on where it was. The notes of the horn and the waves are played in the
  key of whatever piece is on. What is heard often
  exists in up to five versions, and all are brought to the same loudness; how loud each is among the
  others stands in `crates/game/src/sound.rs`.
- On Android, meshes are prepared without compute shaders (`crates/game/src/device.rs`): the driver
  of the Mali chips in Pixel phones is known to crash on one of those the engine compiles.
- After a crash, `MainActivity` shows what Android recorded about it before it starts the game.
- The workflow `launch.yml` runs the game on an emulator, which has another graphics driver than
  phones: it finds mistakes in the app, not in the driver.

## Still open

- How it runs on the phone: 60 frames a second at rest and 40 in a fight with version 0.1.9. Since then
  a frame of a fight takes 6 ms of the processor instead of 16 on a desktop computer (`device.rs`: few
  threads, and systems one after the other), and the field is drawn at most 880 pixels wide and enlarged
  (`camera.rs`). The script command `fps` with `GAME3_FAST=1` measures it. Shadows and smooth edges therefore start switched off on Android.
  A Pixel 9 Pro in a fight waits for its graphics chip (0.3.3, everything switched on): 26.5 ms a picture, 24.6 of them
  on the chip, 18.8 for the field alone. The processor works 6 ms. To ask Android for a faster one (performance hints)
  brought it to its full speed and gained nothing but warmth, so that is gone again. The field therefore is drawn in one
  pass (`onepass.rs`) instead of the engine's two, which write everything to memory in between, and the ground has its own
  small material (`ground.wesl`). Here that is a fifth less for the field, a third less without smooth edges. Hard
  shadows would hardly save anything and look jagged. On the phone (0.3.4, everything on, a fight in its pause) a
  picture then takes 13.3 ms of the chip and comes 60 times a second. Without glow it is 2.7 ms less, without shadows 2.9,
  in the small picture 1.2, without smooth edges 1.0. (The chip changes its speed, so these are no exact numbers.) How
  many frames a moving fight makes has still to be read off. The debug overlay (`debug.rs`, in the settings under "Advanced") tells how long each part takes, and
  "compare speed" in the pause what each setting costs. (The engine measures its passes from within, which reads
  zero on a phone, so the overlay has spans of its own around them.)
- Parts of a tower's model that it doesn't wear sleep (`wear` in `view.rs`): of 2,500 things in a full field 1,100 are
  left for the engine to go through. All lamps are in one cluster, instead of sorting them into thousands.
- Whether the difficulty that suits the scripted player also suits people. Thirteen agents have played it
  and it was changed after them, but only one person has.
- Saved games of older versions: the form of the file may still change, and old ones are not converted.
