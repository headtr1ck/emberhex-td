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
