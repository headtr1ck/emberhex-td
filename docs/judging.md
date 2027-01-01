# How the models were judged

## Machines

Each round was a fresh agent that got neutrally named pictures only: the tower at the size it has in
the game, the same view large, the same with its parts moved, and one from the front. It was told
that these are the player's machines in a tower defense game and how many triangles they have, and
nothing else. The two numbers are how sure it was from the small picture alone, and from all of them.
Unless it says otherwise the pictures showed level 4.

| Model | Round | What the judge took it for | Sure | What was changed afterwards |
|---|---|---|---|---|
| `pulse` | 1 | Six-barrel pulse turret, rapid bolts at one target | 65 / 75 | Nothing |
| `mortar` | 1 | Mortar, shells on groups on the ground | 90 / 95 | Black mouth: the glowing one looked like an energy weapon |
| | 2 | The same | 85 / 94 | Nothing |
| `railgun` | 1 | Railgun, slow, long range, one target | 70 / 85 | Fewer hoops (it looked like a ladder), capacitors wired up |
| | 2, level 1 | Railgun, perhaps through a whole line | 75 / 88 | |
| | 3 | Railgun, probably through a whole line | 75 / 85 | Open gap between the rails, glow only on their insides |
| | 4 | Railgun, one target or a whole line | 75 / 85 | Nothing |
| `tesla` | 1 | Tesla coil, lightning that jumps on | 92 / 95 | Thinner lightning, three prongs instead of six |
| | 2 | The same | 95 / 95 | Nothing |
| `flamer` | 1 | Flamethrower, a short cone | 95 / 98 | No more chimneys, fire at the nozzles that can be seen from above |
| | 2 | The same | 93 / 97 | Shorter fire, apart from the nozzles so that the game can hide it (not judged again) |
| `rockets` | 1 | Missile launcher, bursts on groups | 90 / 92 | Large rockets moved apart, so that the middle box shows |
| | 2 | The same, homing, probably air and ground | 92 / 97 | Nothing |
| `laser` | 1 | Energy cannon or laser, a beam at one target; at first also "a parked spaceship" | 60 / 70 | Four legs instead of three, larger tip |
| | 2 | Crystal laser, a lasting beam at one target | 75 / 80 | |
| | 2, level 1 | The same | 60 / 72 | Round foot (it had the railgun's), glow only where it matters, large crystal |
| | 3 | Crystal laser or plasma beam, one target | 60 / 80 | No glow at the back |
| | 3, level 1 | Laser, a lasting beam that perhaps grows stronger | 65 / 80 | Sharp cut crystal: the round one made an unfortunate outline |
| | 4 | Laser through a crystal, probably a lasting beam | 60 / 75 | Nothing |
| `cryo` | 1 | Ice tower that slows everything round it | 93 / 93 | Bluer snowflake on a darker machine: it was all one white |
| | 2 | The same | 93 / 88 | Nothing |
| `flak` | 1 | Flak, air only, bursts | 75 / 85 | Yellow muzzles, larger dish |
| | 2 | The same | 80 / 88 | Smaller dish that turns by itself (not judged again) |
| | 2, level 1 | The same | 80 / 90 | |
| `reactor` | 1 | Reactor that supplies power, doesn't attack | 88 / 90 | Thicker rings round the core |
| | 2 | The player's reactor, to be defended | 85 / 93 | Nothing |
| `minelayer` | 1 | Slings mines on the path | 88 / 93 | New mines |
| | 1, level 1 | The same | 77 / 90 | |
| | 2 | The same | 75 / 90 | Nothing |
| `dronepad` | 1 | Drone carrier, its drones fly out and shoot | 80 / 88 | Fewer lamps, lower walls |
| | 2 | The same | 85 / 85 | Four small drones instead of five, and larger |
| | 3 | The same | 85 / 80 | Nothing |
| `toxin` | 1 | Sprayer of poison clouds, harm over time | 90 / 90 | Larger nozzles, 4,000 triangles fewer |
| | 2 | The same | 85 / 85 | Darker tanks, no more solid bubbles |
| | 3 | The same | 80 / 85 | Nothing |
| `relay` | 1 | **Slowing tower** from the small picture, relay for its neighbours from all | 45 (wrong) / 82 | |
| | 1, level 1 | Radar that boosts its neighbours; "a fly on a snowflake" | 60 / 82 | Gold instead of ice blue, one large dish instead of two, larger arrows |
| | 2 | Mast that boosts neighbouring towers | 50 / 80 | Flat lamps instead of what looked like candles |
| | 2, level 1 | The same | 80 / 80 | |
| | 3 | The same | 65 / 75 | Nothing |
| `mine` | 1 | Mine, one blast on the ground | 80 / 95 | Glowing blue cap, thicker horns |
| | 2 | Mine, but "ice, or something to collect" at first glance | 65 / 92 | Red cap again with a small blue light (not judged again by itself) |
| `drone` | 1 | Armed quadcopter, one target | 75 / 80 | Longer gun that shows from above (not judged again by itself) |
| `rocket` | 1 | Homing missile in flight | 85 / 88 | A flame |
| | 2 | The same | 90 / 85 | Nothing |

### After the first release

`relay` and `laser` were rebuilt, as judges had been least sure of them, and others that had been
touched up without being judged again got their turn. Each row is one judge; from round 4 on they also
saw two frames from the running game, last. The numbers are how sure they were from the small picture,
from all pictures of the model, and from the game.

| Model | Round | What the judge took it for | Sure | What was changed afterwards |
|---|---|---|---|---|
| `relay` | 1 | Beacon that boosts the six towers round it | 85 / 95 | |
| | 1, level 1 | The same; from the small picture also "pushes one way" | 40 / 80 | Two arrows on top instead of one, which looked like a direction |
| | 2 | Boosts its neighbours | 72 / 88 | |
| | 2, level 1 | The same | 78 / 92 | In the game: light runs out along the arms, and arrows rise over each tower that is boosted |
| | 3 | Lasting bonus for the towers on the six tiles that touch it, "more, better" | 85 / 92 / 97 | Less glow: it was one yellow blot in the game |
| | 4 | Boosts the towers right next to it. "For recognisability alone: nothing, it is done" | 82 / 92 / 97 | Nothing |
| `laser` | 1 | Laser of several beams that join, one target | 75 / 95 | |
| | 1, level 1 | Laser, lasting; from the small picture a plasma cannon | 50 / 65 | Rings that get smaller instead of growing discs, a pointed mouth |
| | 2 | Beam laser, one target; from the small picture perhaps a railgun or a rocket | 60 / 88 | |
| | 2, level 1 | Laser; from the small picture a **coil gun** | 80 (wrong) / 80 | Bare crystal, a prism across the mouth |
| | 3 | Laser, perhaps **spread into a fan**; "a hammer" | 45 / 75 | |
| | 3, level 1 | The same | 50 / 65 | The prism was a mistake. Angular body with a slit, a small framed lens |
| | 4 | Laser, a lasting beam at one target | 55 / 92 / 98 | |
| | 4, level 1 | The same | 50 / 80 / 97 | The beam is pink like the tower (it was white and blue) |
| `mine` | 1 | Mine that goes off when touched | 65 / 97, 50 / 93 | Large blue light and ring: red and yellow were too near the enemies' orange |
| | 2 | The same | 55 / 95, 82 / 90 | Nothing |
| `drone` | 1 | Armed drone sent out by another machine | 93 / 95, 97 / 88 | Two pale guns instead of a dark one nobody saw from above |
| | 2 | The same | 95 / 97, 88 / 97 | Nothing |
| `flak` | 1 | Flak against flyers | 75 / 93, 85 / 90 | Dish larger, higher, with a glowing rim |
| | 2 | The same | 72 / 90, 78 / 92 | Nothing |
| `flamer` | 1 | Flamethrower, a short cone | 95 / 99, 93 / 97 | Nothing. Both disliked flames that burn while idle; the game hides them then |
| `dronepad` | 1 | Base of armed drones | 92 / 96, 85 / 96 | Nothing |
| `minelayer` | 1 | Throws mines on the path | 87 / 95, 78 / 93 | The giant mine in the middle is as small as the others |
| | 2 | The same | 70 / 92, 70 / 93 | No mines on the corners |
| | 3 | The same | 65 / 95, 62 / 93 | No lamps on the corners either: they looked like mines |
| | 4 | The same | 66 / 93 / 90 | Grey rails, no mine in the middle, armour on the feet |
| | 5 | The same | 80 / 96 / 95 | Nothing |

What the judges kept saying, and is still true:

- **Laser and railgun** are both one long barrel pointing the same way. Pink against blue, and a
  round foot against four legs, tell them apart; for someone who can't see the colours it is only
  the foot. Standing still and small, the laser is an energy cannon and not surely a beam; once it
  has been seen firing nobody doubts it.
- **The relay** says "makes its neighbours better", but not that it means damage, range and rate of
  fire at once.
- **Drone pad and minelayer** are crowded at level 4. Level 1 is clearer.
- **Rockets, flamer and mines** look more like a cartoon than the rest. That is what makes them
  readable, so it stayed.
- Nothing can be told about motion from two still pictures. What they expect: lightning and fire
  that flicker or are gone while idle, arrows and rings on the relay that run outwards, steam from
  the reactor's towers.

## Creatures

Each round was a fresh agent with three to five creatures under neutral names: from the front, from
the game's angle, both again as small as in the game, and six pictures each of `walk` and `death`
from both sides. It was told that these are enemies in a top-down tower defense game on phones, that
one hexagon is a tile, and how many triangles they have, and nothing else. The number is how sure it
was. Every model was judged in the state it has now.

| Model | Round | What the judge took it for | Sure | What was changed afterwards |
|---|---|---|---|---|
| `crawler` | 1 | Basic walker without a special trait | 65 | Eyes on top of the head, longer and paler jaws, darker behind (the front couldn't be told from above), fewer triangles |
| | 2 | Standard grunt, no trait | 60 | Nothing |
| `skitterer` | 1 | Fast runner | 75 | Tail bristles shortened (they looked like feelers), larger eyes and jaws, more bounce, fewer triangles |
| | 2 | Fast runner, little health | 80 | Nothing |
| `swarmling` | 1 | Swarm fodder | 70 | Much larger, paler jaws, darker tail (it promised a sting) |
| | 2 | Swarmling, tiny and numerous | 80 | Nothing |
| `shellback` | 1 | Slow armoured tank | 88 | Its plates slide over one another, head further out |
| | 2 | The same | 85 | Narrower gaps ("they say weak spot"), fewer cracks, a jointed belly |
| | 3 | The same | 90 | Nothing |
| `spore` | 1 | Floating gas bag, flies over the maze | 90 | Livelier breathing, fewer triangles |
| | 2 | Slow, drifting flyer; from above too much like the brood | 65 | Dark cap over the bag, longer trailing tendrils |
| | 3 | Gas bag, ordinary flyer | 85 | Nothing |
| `manta` | 1 | Flyer | 95 | Fewer triangles |
| | 2 | Fast flyer | 85 | Nothing |
| `mender` | 1 | Healer; or poison | 75 | Darker gaps in the organ, stronger pulse |
| | 2 | Healer; or acid, 30 | 55 | The organ is a green cross in a dark cup now |
| | 3 | Healer | 90 | Nothing |
| `brood` | 1 | Carries young, bursts into them | 80 | |
| | 2 | The same | 75 | The sack ends as an empty rag instead of a smaller ball |
| | 3 | The same | 85 | Nothing |
| `wraith` | 1 | Phantom: phasing, dodges shots | 70 | More contrast in the veil |
| | 2 | Phasing or cloaked wraith | 80 | Nothing |
| `magmite` | 1 | Magma brute, immune to fire | 65 | A head with eyes and teeth, fewer cracks |
| | 2 | Molten brute, resists fire | 65 | Nothing |
| `burrower` | 1 | Boss (85), burrowing worm (60) | 60 | Blades open wider |
| | 2 | Armoured worm that tunnels | 75 | Larger, paler digging claws |
| | 3 | Burrowing worm, elite or boss | 80 | Nothing |
| `queen` | 1 | Flying boss; perhaps drops young, 10 | 85 | Darker wings, larger head |
| | 2 | Flying boss, possibly a carrier | 80 | Smaller eyes ("goggles"), longer jaws, fewer cracks |
| | 3 | Flying boss (90), queen of a brood (60) | 75 | Nothing |
| `titan` | 1 | Ground boss | 88 | Head further out |
| | 2 | Ground boss, slow, massively armoured | 90 | Fewer cracks |
| | 3 | The same | 90 | Nothing |
| `nest` | 1 | Nest that spawns enemies | 92 | Larger mouth, fewer eggs |
| | 2 | The same | 90 | Nothing |

### After the first release

`relay` and `laser` were rebuilt, as judges had been least sure of them, and four others had been
touched up without being judged again. Two judges looked at each, neither knowing of the other; the
numbers are the first one's and the second one's.

| Model | What the judges took it for | Sure, small | Sure, all | What was changed afterwards |
|---|---|---|---|---|
| `relay`, level 4 | Beacon that boosts the six towers round it | 85 | 95 | |
| `relay`, level 1 | The same from all pictures; from the small one "boosts, or pushes one way" | 40 | 80 | Two arrows instead of one, which looked like a direction |
| `laser`, level 4 | Laser of several beams that join, one target | 75 | 95 | Rings that get smaller instead of growing discs, a pointed mouth instead of a stick of light, brackets |
| `laser`, level 1 | Laser, a lasting beam at one target; from the small picture a plasma cannon | 50 | 65 | The same |
| `mine` | Mine that goes off when touched | 65 / 50 | 97 / 93 | Large blue light and ring: the red and yellow were too near the enemies' orange |
| `drone` | Armed drone sent out by another machine | 93 / 97 | 95 / 88 | Two pale guns instead of a dark one that nobody saw from above |
| `flak` | Flak against flyers | 75 / 85 | 93 / 90 | Dish larger, higher and with a glowing rim |
| `flamer` | Flamethrower, a short cone | 95 / 93 | 99 / 97 | Nothing. Both disliked flames that burn while idle; the game hides them then |

What the judges kept saying, and is still true:

- **The dead go on glowing**, so they look alive. The glow is in the textures; the game has to turn
  it down while `death` plays.
- **Flyers need a clear shadow** right below them. It was asked for in every round.
- **Triangles:** they want 1,000 to 1,500 for what comes by the hundred, and a lighter model for
  far away. All are below the agreed limit, but nobody has measured it on a phone.
- **From above** the best parts of the burrower (its mouth) and the titan (its back) hardly show, and
  the legs of crawler and shellback move little.
- **The titan** is called a stock lava demon each time, frightening but not very alien, and the
  magmite a stock golem. The wraith's violet stands out little against violet ground.
- Black and orange everywhere means that only the outline tells the creatures apart. No two were
  seriously mixed up in the end; shellback and magmite, and burrower and titan, come closest.

## Deaths and explosions (31 December)

Film strips of eight moments each, neutral names, one judge who knew nothing.

| What it is | What the judge saw | Sure | Marks |
|---|---|---|---|
| Lightning | electric or arcane beam | 60% | 5 |
| Cold | ice weapon, shattered | 90% | 7 |
| Fire | flamethrower, burns to char | 80% | 5 |
| Blast | bomb, rocket or cannon | 70% | 6 |
| Poison | poison or acid, melts | 92% | 6 |
| Shot | a plain hit, falls dead | 60% | 4 |
| A boss | blows up from the inside | 85% | 8 |

All seven were named rightly. Changed afterwards: the frozen stand for a moment as ice before they
break; flames go from white to red instead of mustard; lightning is jagged and has twigs; a blast
shows a flash and a ring where it began; rings and light are no longer cut off by raised hexes; rays
come to a point; the puddle is round; ember has a dark edge, so it is seen before fire too.

## The hollow ones (31 December)

Seven creatures under neutral names, two rounds, a new judge each time. "Sure" is after all pictures.

| Model | Round | What the judge took it for | Sure | What was changed afterwards |
|---|---|---|---|---|
| `husk` | 1 | Crystal spider or beetle | 55 | Larger crystals instead of many small ones |
| | 2 | Mineral husk with crystals grown on it | 70 | Nothing in the model |
| `shard` | 1 | Fast runner | 50 | Larger eyes, crystals on the thighs, its light in front, so that it is plain which way it goes |
| | 2 | Living crystal shard, fast runner | 65 | Nothing in the model |
| `geode` | 1 | Armoured tank | 70 | A head with brow, eyes and tusks, as it had no face; plates down the back |
| | 2 | Armoured brute, perhaps throws harm back | 70 | Nothing |
| `warden` | 1 | Aura or shield for others | 65 | Thicker body and head, a crest, legs that lift higher, a ring that turns |
| | 2 | Heals or shields those near it | 75 | Nothing |
| `siphon` | 1 | Flier with a sting | 80 | Wings like blades, notched behind |
| | 2 | The same | 90 | Nothing |
| `hulk` | 1 | Heavy brute, boss | 65 | One ridge of great blades and two horns instead of lumps all over |
| | 2 | The same | 80 | Nothing |
| `hollow` | 1 | Spider boss that spawns | 60 | Legs that lift higher, a heart that beats harder |
| | 2 | The same | 70 | Nothing |

The second judge guessed the story from the pictures alone: a crystal growth that takes over its hosts.
What it still held against them:

- Deaths should shatter instead of falling over. The game now throws splinters of glass, which the
  judge's pictures don't show; no judge has seen that yet.
- `husk` and `hollow` are both pale spiders and differ mostly in size.
- The husk's walk is weak (better since, see below), the geode looks softer than the others, and the siphon is the one most
  like an insect from Earth.

## Screens, powers and abilities (31 December)

Two rounds of thirteen screens and of film strips of six moments each, again with new judges who knew
nothing.

**Screens.** Round 1 gave 5 to 8 of 10 for clarity, round 2 much the same (4 to 8), by a judge who asked for
other things. What was changed:

- After round 1: the counters in a fight say what they count, the next level pulses and says NEXT, locked
  sectors say what opens them, creatures have names in the briefing, steps are shown as "2/5", settings
  have switches and bars, the bonus for calling early says that it is ember.
- After round 2: "Touch a hex to build" as long as nothing stands, names under the powers, every small
  grey text brighter, the workshop says where stars and cinders come from, a legend for the path.
- Not followed: hiding the display behind the result, and a currency tutorial.

No judge has seen the screens since.

| What it is | Round 1 | Round 2 | What was changed afterwards |
|---|---|---|---|
| Orbital lance | Orbital strike, 85% | – | Nothing |
| Stasis field | Slows or stops, 60% | Slows or freezes, 45% | Whoever is held turns to ice, and the edge stays as long as it holds |
| Ember surge | Overdrive of towers, 30% | Overcharge of all towers, 75% | (After round 1) Yellow instead of their orange, and a bolt from the reactor to each tower |
| Aegis | Dome over the base, 55% | The same, 60% | Nothing |
| Husk gets up | Attacks a tower, 40% (wrong) | Heals or shields, 35% (wrong) | A ring that closes and a column of light; still not understood |
| Warden | Shield or healing aura, 55% | Aura or shield, 40% | Bolder pulses and rings |
| Siphon | Boss that absorbs, 35% (wrong) | Fliers that jam a tower, 65% | (After round 1) The tower goes dark with a ring round it for as long as it is off |
| Geode | Splits into runners, 40% | Bursts into shards, 40% | More and larger pieces, a flash |

The stasis field, the warden and the geode were changed once more after the last judge had seen them.

**Models.** `crawler` and `husk` got a wider and higher step, as judges kept calling the walk weak: 6 of 10
now, against 4 for the husk before. `rift` was taken for a crystal vent, "spawn portal" among the
guesses, 85% sure, and put with the hollow ones. One judge called crawler and husk the same creature in
two skins, which is what the story says they are.

## Forms, caves and the reactor on three hexes (31 December)

New judges who knew nothing, with pictures from the game itself.

**Places.** Marks are for depth and look, of 10.

| Model | What the judge took it for | Sure | Marks | What was changed afterwards |
|---|---|---|---|---|
| `cave` | A cave enemies come out of | 90% | 6, 6 | The glow fades to black towards the bottom instead of being flat; the words that hid it moved |
| `rift` | The same | 88% | 5, 4 | The same, and darker chalk |
| `nest` | The same | 88% | 4, 7 | Its mouths are dark in the middle and glow at the edge; the one in front is gone, as it looked like an eye |
| `reactor` | The player's base | 90% | –, 7 | The land around is level: it cut off the lower edge |

**Towers.** One judge saw all thirteen in every step and form. It named each kind rightly, 75 to 98%
sure. How different the steps look got 6 to 9 of 10, the three final forms 7 to 10.

- Weakest were the steps of `railgun` (6), the third of `relay` (6), and the first two forms of `cryo`
  (7). All three were made anew. **They were not judged again.**
- Not followed yet: the mines of Shock Mines look like lamps, the Reclaimer like a "lava beetle", the
  first flamethrower has a thin barrel, and the Bombers of the drone pad look like silos.

## Play-testers (31 December)

Three agents played the game in words (`examples/play.rs`), each its own part of the campaign. They saw
no pictures, and one of them knew the pulse trick by its last levels, so their first tries flatter.

| | Levels | Verdict |
|---|---|---|
| A | 1–5, 7–9, 12 | Too easy: every first try won. Only bosses decide, and ordinary waves die at 20 to 40% of the way. 400 to 1,100 ember left over |
| B | 13, 19, 20, 25, 30, 33, 40 | Upside down: 13, 19, 20 and 33 far too easy, 25 and 40 good, 30 a wall from its fourth wave (about 17 tries). 400 to 1,400 ember left |
| C | 41, 47, 50, 52, 60, 66, 70 | Three stars on all seven. Long quiet stretches with 3,800 to 6,800 ember on 50, 52 and 66. 70 is the best level, then 47 |

All three said the same of the number of towers for the third star (far too generous), of ember late in a
level (too much), and of the waves after the middle (they don't grow enough).

**Where they disagreed.**

- *Gatling.* A wanted 25% more damage. B measured 3.4 times the damage of the level before for 149 ember,
  and won nearly everywhere with one pulse gun brought to the top. B had numbers, so it was cut.
- *Wall of Fire.* A wanted it weaker, as one tower held four levels; B 20% stronger, as the Ring did more in
  both swaps. It got a little weaker, and so did the flamethrower's second and third level.

**What was changed.**

| What | From | To |
|---|---|---|
| Gatling, damage of a shot | 40 | 28 |
| Ember Rounds, damage and fire | 66, 50 | 54, 38 |
| Trident, damage | 29 | 23 |
| Lance, Twin Rails, Breaker | 370, 205, 260 | 315, 175, 225 |
| Flamethrower, levels 2 and 3 | 36, 60 | 34, 53 |
| Wall of Fire, damage and ground | 520, 150 | 470, 140 |
| Salvo, damage of a rocket | 66 | 58 |
| Focus | 105 | 145 |
| Reclaimer, ember of a kill | 1.5 times | twice |
| Long Winter, slows by | 26% | 32% |
| Every fifth wave is larger by | 35% | 15% |
| Alphas, share of a wave's worth | 50% | 40%, and never faster than 1.05 hexes a second |
| Ember in later waves | all | 3% less each from the eighth on, down to 60% |
| Aegis against a real boss | stops it | stops half |
| Level 30 | Mantas from wave 4, Wraiths from 5 | from 5 and 7 |

How strong the waves are and how many towers the third star allows are measured in a new way, see
*Balance* in `design.md`.

Not followed: stronger rockets and flak early on, a warning before the siphons of level 60, and showing
which entrance a boss will use. Nobody has played the game again since these changes.

## A look at every level and screen

A tester who only had the game and its pictures went through all 70 levels, all towers and all screens.
What was changed after it:

| Seen | Changed |
|---|---|
| Side caves cut off by the edge of the screen (62, 65, 68, a little in 9 and 49) | The camera shows every cave and the reactor whole, and centres on what is there |
| Caves under the buttons of the powers, or two caves grown into one lump | Room is left for the buttons; neighbours turn away from each other |
| Petals over the values of a tower, or over the hint | The values are at the top when the flower is low; the hint stands with them, or why it can't be built |
| The circle of the reach lost among six petals | The frames of the other petals nearly vanish. The circle itself is a faint line |
| An alpha hard to tell from its kind, health bars across bosses | A red light under whoever leads, the bar above the head |
| Nothing to be seen of what Breaker does | A mark on whoever takes more damage |
| Sector IV too dark to see where one can build | Brighter ground |

Best liked: Deep Freeze, and how the creatures climb out of their caves.

## Ten judges of the difficulty (31 December)

The player had said that nothing is left to do once a few towers stand, and that waves after the fourth
or fifth are too easy. The last step of the first four towers was made then, and the waves were made
about twice as strong. Ten agents who weren't told so played 30 levels in words, each its own.

| Levels | Difficulty (1 wins itself, 6 is right, 10 hopeless) |
|---|---|
| 1 to 3 | 1, 2, 4 |
| 4 to 6 | 4, 7, 8 |
| 7 to 9 | 4, 5, 6 |
| 10 to 12 | 5, 6, 6 to 7 |
| 13, 15, 16, 18, 19, 20 | 4, 6, 5, 5, 5, 8 |
| 24, 25, 28 | 9, 7, 5 |
| 30, 33, 36 | 5, 4 to 5, 8 |
| 41, 45, 50 | 8 to 9, 9, 10 |
| 55, 62, 66, 70 (with some research) | 2, 6, 9, 4 |

What nearly all of them said:

- **The boss decides the stars, and nothing else does.** In 9 of 10 wins on levels 10 to 12, and 7 of 10
  games on 7 to 9, only the last alpha or boss got through, after waves that never passed half the way.
- **The first dearest step ends the tension.** One or two pulse guns at their last step (300 ember)
  held the middle of a level: 87% of all harm on level 16.
- **Ember lies about** in the last third, 300 to 1,900 of it. The mortar's and the rockets' last steps
  (550 and 700) came too late to matter.
- **Eighteen flying spores at once,** in wave 5 or 6, ended the first try of four judges.
- Few strong towers beat many. Neighbouring levels on the same map open the same way.

| What was changed | From | To |
|---|---|---|
| Alphas and bosses | as strong as their wave | a strength of their own, found after that of the waves |
| Reactor lost to a Burrower, Queen, Titan, Hollowed | 10, 10, 20, 20 | 6, 8, 12, 12 |
| Reactor lost to a siphon | 2 | 1 |
| Last step of pulse, mortar, flamethrower, rockets | 300, 550, 450, 700 | 390, 475, 415, 575 |
| Ricochet, damage | 44, three quarters of it with each jump | 36, seven tenths |
| Powder Keg | 70 and 20% of the victim's health | 55 and 12% |
| White Heat, damage and fire | 115, 110 | 125, 130 |
| Alphas in a level | two | three from the seventh level on, of different sorts |
| A new kind's own wave | full | 80%, flyers 65% |
| Third star on open ground | 4 towers | at least 7 |

Not followed: ember for calling waves early (haste is not to be rewarded).

## Five sorts of alphas (31 December)

A fresh agent got two sheets from the game's camera at the size they have on a phone: each sort in a row of
its own, on four kinds of body (the drifter on its two), first unhurt and then one second after losing almost
half their health. It was told that a row is one sort of leader, and nothing else. How sure it was of the
trait, from the first sheet and from both:

| Sort | What the judge took it for | Sure | What was changed afterwards |
|---|---|---|---|
| Plated | Armour that shrugs off small hits: use heavy single shots | 92 / 92 | Nothing |
| Mending | Heals itself: don't let it get away half dead. Told by the crosses, the green end of the bar and the brighter veins | 80 / 95 | Veins bend and fork (they looked like a plastic grid), wounds darker and ragged (they looked like chillies) |
| Drifter | Flies over everything: anti-air | 80 / 82 | A wider shadow, for the ring seemed out of place |
| Brooding | First: sacs that burst and do harm. Then: young come out as it is wounded, have splash ready | 65 / 93 | Sacs yellower, to stand out from orange bodies |
| Leader | Charges, or has thorns; it could not tell | 45 / 45 | Nothing: it is large and tough, and there is no trick to find |

It also said that the health bars hid the backs of six of them: the bar of an alpha is higher now. Hardest to
make out is a small body: the sacs of a skitterer, the crown of a shard. That sacs hold young is only sure
once the first row has burst; that the young move in them can't be seen in a still picture. Nobody has judged
them again since these changes, and none of the pictures showed a mending one in fire.

## Three judges in the laboratory (31 December)

One agent measured the towers, one the creatures (`examples/arena.rs`), and one played nine levels turn by turn in
words (`examples/play.rs`), knowing neither the solutions nor each other. The player won four levels, one of them with
three stars, and lost five twice. What all three or the measurements of one showed was changed, and all levels were
tuned anew:

| What | Seen | Before | Now |
|---|---|---|---|
| Hellfire, burning ground | seven fires on one place did 840 a second | 120 for 2.5 s | 60 for 1.8 s |
| Eruption, lava | three lakes overlap; three times as good as its sibling | 170 | 85 |
| Wall of Fire, damage and fire | best answer wherever all pass one place | 470, 140 | 380, 110 |
| Ring of Fire | 0.6 of the wall everywhere | 88 | 100 |
| Gatling | behind Ember Rounds in all waves | 28 | 35 |
| Ricochet | behind Bullet Storm even against crowds | 36 | 46 |
| Hornets | behind Barrage | 66 | 80 |
| Storm (tesla) | behind Overload in a defence | 92 | 108 |
| Long Winter | worth little more than the step before | 0.32 | 0.44 |
| Far Sight | behind Overcharge | 50%, 38% | 58%, 45% |
| Plague; Nerve Gas | too weak; 3.4 times Corrosion | 48; 62 | 65; 48 |
| Siphon, health and time between drinks | three times as dangerous as walkers of the same worth | 100, 3.5 s | 80, 4.5 s |
| Manta, health | twice as dangerous | 125 | 105 |
| Geode, health and bite; how much poison does to it | something always got through; it and its shards cost 8 | 250, 3; 20% | 215, 2; 40% |
| Brood mother, bite | it and its young cost 9 | 3 | 2 |
| Plated alpha, speed | easier than the plain one | 0.55 | 0.65 |
| Alphas among shards | no defence held them | yes | no |

Found on the way: a new fire took over the heat of an old one that had long gone out. Waves ran
into each other, since the next one came 15 seconds after the last creature had come *out*; whoever was behind got
even more at once, and their bonus later. Now it waits until three are left, and no alpha or boss, and the waves are
a little stronger for it. Not changed yet: the fifth wave is a cliff in some levels.

## The firing styles

One judge who knew neither the makers nor the code saw a sheet of slow pictures for each of the thirteen towers, and what
the player had asked for: no boring blue lines, nothing that leaves at the wrong place, a style for each tower.

| Tower | Unique | Exciting | Flow | Readable | Muzzle |
|---|---|---|---|---|---|
| Cryo | 9 | 7 | 8 | 7 | 9 |
| Drone pad | 6 | 6 | 7 | 5 | 7 |
| Flak | 6 | 7 | 7 | 8 | 7 |
| Flamethrower | 8 | 8 | 6 | 5 | 6 |
| Laser | 8 | 7 | 8 | 9 | 6 |
| Minelayer | 7 | 6 | 7 | 8 | 8 |
| Mortar | 5 | 7 | 7 | 5 | 8 |
| Pulse gun | 7 | 6 | 7 | 8 | 6 |
| Railgun | 8 | 9 | 7 | 7 | 7 |
| Relay | 7 | 4 | 6 | 9 | 7 |
| Rockets | 7 | 8 | 8 | 6 | 7 |
| Tesla coil | 8 | 7 | 6 | 8 | 7 |
| Toxin | 9 | 6 | 4 | 7 | 3 |

The blue lines are gone. The sheets of toxin, flamethrower, cryo and relay were taken before barrels could tilt, so part of
their low marks for the muzzle is old. Best: Headhunter, Wingbreaker, Twin Rails. Weakest: Corrosion, Wall of Fire, Blue
Flame, Eruption with Magma Shell (the same small flame dozens of times), and the pulse gun's first levels, which are seen most
often of all.

## The deaths

Another judge saw 24 rows of eight pictures, each the death of one creature by one weapon, without being told which.

| Death | Mark | | Death | Mark |
|---|---|---|---|---|
| Cataclysm: a shadow burnt into the ground | 9 | | Mortar | 4 |
| Cold: freezes and shatters | 9 | | Ricochet | 4 |
| Laser: cut in two | 8 | | Lance (railgun) | 4 |
| Tesla coil: the bones shine through | 8 | | Drones | 3 |
| Headhunter: carried off | 8 | | Blue Flame | 3 |
| Orbital Lance, Earthshaker, White Heat | 7 | | Pulse gun on a frozen one | 3 |
| Pulse gun, railgun, rockets, mine, flak, toxin | 6 | | Flamethrower, Bunker Buster | 5 |

The greatest fault: dark bodies on dark ground, so that many rows are over by the fifth picture. White Heat and Blue Flame
are one and the same death, and so nearly are all those with a fireball. A boss does not yet die like a boss: the blasts
hide it, and it never breaks. In a crowd the game stays readable, the single death does not. Nothing is too gruesome, but
stains should not be red, and what burns should not run for long.

## The firing styles, second look

After two rounds of repairs another judge saw ten of the thirteen towers, again with only the player's words.

| Tower | Unique | Exciting | Flow | Readable | Muzzle |
|---|---|---|---|---|---|
| Pulse gun | 6 | 6 | 7 | 8 | 7 |
| Rockets | 8 | 8 | 8 | 6 | 7 |
| Laser | 9 | 7 | 9 | 8 | 9 |
| Railgun | 8 | 9 | 7 | 7 | 9 |
| Flamethrower | 8 | 8 | 7 | 5 | 5 |
| Tesla coil | 7 | 7 | 8 | 8 | 8 |
| Toxin | 8 | 5 | 8 | 7 | 9 |
| Mortar | 7 | 8 | 7 | 7 | not seen |
| Minelayer | 8 | 7 | 6 | 7 | 7 |
| Drone pad | 6 | 5 | 6 | 6 | 6 |

"Is the request met? No, not fully": laser and railgun are varied, and most endings exciting, but Wildfire shows three
directions at each nozzle, the Blue Flame is again a thin blue line, and the first levels of pulse gun and drones, which
a player sees first, are plain. A third round is on its way.

## The deaths, second look

Another judge saw the second round: bodies as black silhouettes before the fire, a grey skin and a cool rim, a death of
its own for the Blue Flame, bosses that lose limb after limb.

| Death | First | Second | | Death | First | Second |
|---|---|---|---|---|---|---|
| Laser | 8 | 9 | | Railgun; Lance | 6; 4 | 7; 7 |
| Tesla coil | 8 | 8 | | Rockets; Hellfire's kind of blast | 6 | 7; 6 |
| Cold | 9 | 8 | | Toxin | 6 | 7 |
| Flamethrower | 5 | 8 | | Pulse gun; mortar | 6; 4 | 6; 6 |
| Cataclysm; Headhunter | 9; 8 | 8; 8 | | Bunker Buster; Earthshaker | 5; 7 | 6; 5 |
| Blue Flame; White Heat | 3; 7 | 7; 7 | | Flak | 6 | 4 |
| Frozen, then shot | 3 | 7 | | Drones; Ricochet | 3; 4 | 4; 4 |

The Queen 8 ("worthy"), the Titan 7: "both share the same script". Nothing is too gruesome.

## The firing styles, third look

All thirteen towers after the third round, again with only the player's words. "Is the request met? Yes, but not
finished."

| Tower | Unique | Exciting | Flow | Readable | Muzzle |
|---|---|---|---|---|---|
| Cryo emitter | 8 | 6 | 7 | 5 | right |
| Drone pad | 6 | 6 | 6 | 6 | trail stays behind |
| Flak | 4 | 3 | 4 | 4 | right |
| Flamethrower | 9 | 8 | 7 | 7 | right, but Twin Walls |
| Laser | 8 | 7 | 9 | 8 | right |
| Minelayer | 8 | 6 | 7 | 6 | right |
| Mortar | 8 | 9 | 9 | 8 | right |
| Pulse gun | 8 | 8 | 7 | 8 | wrong at level 3 |
| Railgun | 8 | 8 | 8 | 8 | right |
| Relay | 5 | 3 | 4 | 3 | right |
| Rockets | 8 | 9 | 8 | 6 | right |
| Tesla coil | 8 | 8 | 8 | 7 | right |
| Toxin | 7 | 6 | 7 | 6 | right |

Best: the Siege Shell, the Prism, the Hydra. To repair before the release: the gap in the shot of pulse gun 3, flak
and relay as a whole, flames that shoot past those close by, mines without an underside, trails of drones.

After those repairs another judge saw the towers that had been found wanting. Earthshaker 10 for unique, Pulse gun 3
"exemplary", flak from 4 to 6, and frost, drones, Salvo and Blue Flame without a fault that matters. "Is the request met? No, but it
is close": Twin Walls poured fire over the tower itself. Since then a ring of nozzles round its foot feeds the second wall,
on whichever side it stands. (Hellfire's rockets, named as well, do leave their own tubes, one after the other.)

## The rooms and those who are in them

A judge who knew the player's wishes and the three pictures the player gave as a guide saw nine pictures of the running game.

| Picture | Mark | | Person | Likeable | Well made |
|---|---|---|---|---|---|
| Hangar; when something works | 7; 8 | | Reyes | 7 smiling, 4 at rest | 6 |
| Bio lab; another subject | 7; 7.5 | | Dr. Nwosu | 7.5 | 7 |
| Bridge; another power | 7.5; 7.5 | | Captain Varga | 4.5 | 4.5 |
| Talks: Varga; Reyes; Tally | 5; 4.5; 6.5 | | Tally | 8.5 | 8 |

"Tally is no longer creepy or too human. Keep this design." Done after it: the camera of the talks stands further
away, only whoever speaks is read, panels are denser, and shots that were painted into the view of the bridge are gone.
Varga and the faces at rest are made anew.
