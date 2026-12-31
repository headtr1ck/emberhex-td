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

## Towers

| Tower | Job | Final forms (pick one) |
|---|---|---|
| **Pulse Gun** | Cheap, fast, air and ground, weak against armour | Gatling, or Ember Rounds that burn |
| **Mortar** | Round blasts from far away, ground only | Siege Shell, or Cluster |
| **Cryo Emitter** | Slows everything around it | Deep Freeze, or Brittle Cold (more harm from everything) |
| **Flamethrower** | A short cone through any armour, ground only | Inferno, or Napalm that stays on the ground |
| **Flak Battery** | Bursts among flyers, air only | Shrapnel, or Wingbreaker that slows |
| **Railgun** | One shot through everything in a line | Lance across the whole map, or Twin Rails |
| **Tesla Coil** | Lightning that leaps on and stuns | Storm, or Overload |
| **Rocket Battery** | Rockets that follow, air and ground | Salvo of six, or one Warhead |
| **Minelayer** | Mines on the enemies' way | Heavy Mines, or Shock Mines |
| **Laser** | Burns hotter the longer it holds, ignores armour | Prism (three beams), or Focus for bosses |
| **Relay** | Doesn't fight, boosts the six hexes around it | Overcharge, or Far Sight |
| **Toxin Sprayer** | Clouds of poison, ground only | Corrosion of armour, or Plague that spreads |
| **Drone Pad** | Drones that hunt over a wide area | Swarm of five, or two Hunters |

A tower has three levels, then one of its two final forms. Selling gives back 70% of what was
spent, or all of it until the next wave begins, so that a mistake costs nothing.

You start with three towers and win the others along the campaign. Six go along on a mission.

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
2. 6 to 20 waves. Your collectors recover the ember from every creature killed, and the fabricator
   builds towers from it: ember is the money, and larger creatures hold more. Calling a wave early
   earns extra.
3. Every enemy that gets through costs reactor integrity. At zero the mission is lost.
4. Lose no more than 2 of 20 integrity for three stars, no more than 10 for two.

You can build while paused, and play at one, two or three times the speed.

## The campaign

Seventy levels in seven sectors of ten, on twenty-one maps, three to a sector: the Violet Canyons,
the Ice Shelf, the Poison Marsh, the Ember Fields, the Hive, the Glass Desert and the Root. Nearly every level brings something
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
`crates/game/src/story.rs`.

**Powers** are what the player does with their own hand, each with a time to charge: the *orbital
lance* (level 3), the *stasis field* (8), the *ember surge* (14) and the *aegis* round the reactor
(21). The first two are aimed: touch the button and then the place, or slide from one to the other;
time runs at a third of its pace meanwhile. The scripted player that sets the difficulty doesn't use
them, so they are the reserve of a player in trouble.

**Cinders** are what the reactor leaves of the ember. Every fight brings some for each wave held,
lost and endless ones too, and twice as many when a level is won for the first time. In the workshop
they buy *mastery* of a tower (five steps of +4% damage and +1% range; from the third step on it has a
third final form) and further ranks of the powers. All of it comes to about 14,000 cinders.

Stars buy research: ten small improvements in five steps each, which can be taken back and spent
anew at any time. Every level can be won without any.

## Balance

It is measured, not guessed:

- `bench` puts each tower alone against each enemy and prints the harm it does for its price. Each
  should be the best at something, and none at everything.
- A scripted player that knows all numbers (`crates/sim/src/bot.rs`) plays each level with many
  loadouts. `balance` finds how strong the creatures may be before it loses, and sets the level to
  a part of that: 45% in the first, rising to over 80% in the last.
- A careless player that builds anything anywhere should win the first levels mostly, and the later
  ones hardly ever.
- A test plays all seventy levels with the scripted player and no research, and fails if one is lost.

## Touch

One control for everything, the **bloom**:

- Touch a hex and it blooms: your six towers open round it like petals, each with its price.
- Slide onto a petal to see how far that tower reaches, and the way the enemies would take. Let go
  to build it. Slide back to the middle and let go, and nothing has happened.
- Whoever would rather tap: let go at once and the petals stay open. Touch one to build.
- A tower blooms the same way: upgrade at the top (the two final forms side by side), sell and aim
  at the bottom.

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

## How it is built

- `crates/sim`: the rules, without Bevy. Fixed time steps and the same result every time, so waves
  and balance can be tested without a screen, and scripted players can check that a mission can be
  won but isn't trivial.
- `crates/game`: what you see and touch, with Bevy.
- All that glows, burns or hovers is drawn into two meshes made anew each frame
  (`crates/game/src/canvas.rs`): however much happens, that is two things to draw.
- Sounds, music, icons and interface pictures come from scripts in `tools`, like the models. What
  hits, breaks or screams is layered from CC0 recordings (`tools/samples`) and tones; the six pieces of
  music are computed, share one tune, and change with the sector and with bosses. What is heard often
  exists in up to five versions, and all are brought to the same loudness; how loud each is among the
  others stands in `crates/game/src/sound.rs`.
- On Android, meshes are prepared without compute shaders (`crates/game/src/device.rs`): the driver
  of the Mali chips in Pixel phones is known to crash on one of those the engine compiles.
- After a crash, `MainActivity` shows what Android recorded about it before it starts the game.
- The workflow `launch.yml` runs the game on an emulator, which has another graphics driver than
  phones: it finds mistakes in the app, not in the driver.

## Still open

- How it runs on the phone: so far it has only been measured on a desktop computer (300 creatures
  at 250 frames a second). Shadows and smooth edges therefore start switched off on Android.
- Whether the difficulty that suits the scripted player also suits people.
