# Design

*Draft, to be agreed on before the game is built. All numbers are starting points for playtesting.*

## The game

A classic tower defense game with a science fiction setting, for Android phones. You run a small
mining colony on an alien moon. What you mine is *ember*, and you are not the first to want it: the
creatures of the moon feed on it, which is what makes them glow. Your drill has cut into their
feeding grounds, and your reactor burns refined ember, so they come for it in waves.

- Held upright, played with one hand, 5 to 8 minutes a mission
- Offline, free, no ads and no purchases
- The whole map fits on the screen, without scrolling

## The map

A grid of hexagons, about 8 across and 15 down. A hex is one of these:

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
| **Pulse turret** | Cheap, fast, hits air and ground | Minigun, or long-range railgun |
| **Mortar** | Slow, splash damage, ground only | One huge shell, or cluster bombs |
| **Cryo emitter** | Slows enemies | Freezes solid, or makes them take more damage |
| **Laser** | Ignores armour, burns hotter the longer it holds a target | Splits between targets, or one beam that melts bosses |
| **Relay** | Doesn't attack, boosts the six hexes around it | More range, or faster fire |

A tower has three levels, then one of its two final forms. Selling gives back 70% of what was
spent, so rebuilding a maze has a price.

## Enemies

| Enemy | What it asks of you |
|---|---|
| **Crawler** | Nothing special |
| **Skitterer** | Fast: slow it down, or make its way longer |
| **Shellback** | Armoured: small hits hardly hurt it |
| **Swarm** | Many at once: splash damage |
| **Spore** | Flies: a maze doesn't help |
| **Mender** | Heals those around it: kill it first |
| **Burrower** | The boss |

## A mission

1. You see the map, the enemies' way and what the first wave is made of, and build in your own time.
2. 10 to 15 waves. Your collectors recover the ember from every creature killed, and the fabricator
   builds towers from it: ember is the money, and larger creatures hold more. Calling a wave early
   earns extra.
3. Every enemy that gets through costs reactor integrity. At zero the mission is lost.
4. The integrity left at the end gives one to three stars.

You can build while paused, and play at normal or double speed.

## The campaign

Stars buy small, permanent upgrades. Each mission has its own reason to play differently:

| # | Kind | What makes it different |
|---|---|---|
| 1 | Canyon | Learning to build |
| 2 | Canyon | A long bend: one good spot covers the path twice |
| 3 | Open field | Learning to build a maze |
| 4 | Open field | First flyers: the maze isn't enough |
| 5 | Canyon | Shellbacks, and few places to build |
| 6 | Mixed | A canyon that opens into a field |
| 7 | Open field | Two entrances |
| 8 | Canyon | Two paths that cross |
| 9 | Open field | Lots of rock, little ember |
| 10 | Mixed | The Burrower |

An endless mode comes later.

## Touch

- Tap a hex to see the towers you can put there. Pick one to see its range and the enemies' new
  way, and tap again to confirm.
- Tap a tower to upgrade or sell it.
- A wrong tap never costs anything.

## The look

Simple 3D seen from a fixed, tilted camera. Dark violet rock. Cyan for everything of yours, orange
for everything hostile, so a glance tells you what is a threat.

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
- Missions are data files: the map, the waves, the starting money, the towers allowed.

## Steps

1. **Bevy on the phone.** The touch test runs well on a Pixel 9 Pro.
2. **First playable.** Two small maps, one canyon and one open field. Pulse turret, mortar and
   cryo emitter with three levels each; crawler, skitterer and spore; ten waves. Plain shapes, no
   sound. *Is it fun?* If not, change it before adding more.
3. **The full set.** All towers with their final forms, all enemies, sound and effects.
4. **The campaign.** Ten missions, stars, upgrades, saved games.
5. **Endless mode.**

## Still open

- The name
- Whether towers need power from the reactor, so that not everything can run at once. Left out
  until the basics have been played.
