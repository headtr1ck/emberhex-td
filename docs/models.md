# What the game expects of a model

Files are `assets/models/<id>.glb`, made by `tools/models/<id>.py` (see `tools/models/kit.py`). In
Blender a model stands on z = 0, faces +y, and one hex of the map is 1 unit across its flats. Seen
in the game from above at about 55 degrees and only 100 to 200 pixels large, so **outline and
colour matter more than detail**. Yours is grey and cyan, hostile is dark and orange, the hollow ones chalk white and rose; a tower may
have a second accent colour of its own to be told apart by.

## Towers

Up to about 20,000 triangles to be seen at once, and as few pieces as will do. Fits in its hex (radius 0.5), up to 1.1 high.
Built with `make()`. Named points (`pivot()`), all optional except `head` for towers that aim:

| Name | What the game does with it |
|---|---|
| `head` | Turns it about the vertical to aim |
| `barrels` (child of `head`) | The gun, at its hinge: turns there up and down to aim, and is kicked back along its own forward when firing. All that belongs to the gun hangs below it |
| `rear`, `front` (children of `barrels`) | Where the gun turns instead when it points up, or down: the further from the hinge, the higher that lifts it. Give them (`hinges()` in `machines.py`, for each step that brings muzzles) if it would cut into its housing or its foot anywhere between 30 degrees down and 80 up |
| `arm_0`, `arm_1`, … | Barrels that aim on their own on the `barrels`, each at its hinge: where they lie side by side (so that both meet the target) or shoot at several at once |
| `spin` | Turns it steadily about its own vertical while working |
| `muzzle_0`, `muzzle_1`, … | Where shots come from. Its forward is where they go, so it points along its barrel (`muzzle()` in `machines.py`). The game turns the tower until the line from it meets the target |
| `tube_0`, `tube_1`, … | A rocket or a bomb that is really fired, lying along +y: see below |
| `load` | Where a new one waits: so far behind its tube (-y), so far below it (-z) |
| `level_2`, `level_3`, `level_4` | Hides everything below it until the tower has that level |
| `until_2`, `until_3`, `until_4` | Hides everything below it from that level on: something else takes its place |
| `form_0`, `form_1`, `form_2` | Shows what is below it from level 4 on, if the tower took that path |
| `path_0`, `path_1`, `path_2` | The same at level 4 only: for what the endings replace |
| `end_0_0`, `end_0_1`, … `end_2_0` | Shows what is below it only at level 5, in that path and that ending of it |

Level 5 is the last step: paths 0 and 1 have two endings each, path 2 has one.

These can also be `head_level_2`, `barrels_until_4`, `head_form_1` and so on, where they move with
those. A form or a level may bring its own muzzles, rotors and flames: `form_1_muzzle_0`,
`level_3_muzzle_0`, `form_2_spin`, `form_0_fire`, `end_0_1_muzzle_0`, `end_0_1_spin`. If it has muzzles, only those are used:
those of the ending before those of the form. A `rear` and a `front` hold for the muzzles of the same step (`form_1_rear`).

**What is seen in a tube is what flies.** A shot takes the next tube in turn: what hangs there is gone from the
model at that moment and is itself the shot, as large as it was and from where it was, and turns to its goal.
Then the next one comes from `load` and is in its place just before the tube's next turn. If that is behind the tube,
what is still further back than the tail of a loaded one isn't drawn (`breech.rs`): there the model needs something closed
with a dark mouth, at least 0.06 deep, that the rocket seems to come out of, and `load` as far back as the rocket is long. `tube_2` has its tip at `muzzle_2`, under the same parent (`loaded()` in `machines.py` makes
both, `feed()` the `load`), and as with muzzles a form or a level may bring its own: `form_0_tube_3`,
`end_0_1_load`. If it comes from below it must be hidden there, and an empty tube must look like one. All of
a kind share one mesh.

**Each step must change the outline**, as seen from the game's angle at 130 pixels a hex: level 2 and 3 are
clearly more of a weapon than the one before, and the three forms look like three different
machines of one family, told apart at a glance and saying what they do. The same goes for the endings: each
looks different from its form and from its sibling, and is the most impressive machine of its line. They are also
shown side by side when the player chooses, as portraits (`tools/icons.py`): `assets/icons/<id>_0.png` to `_2.png` for
the paths and `<id>_0_0.png` to `<id>_2_0.png` for the endings. Adding a plate or a stripe
isn't a step: replace the barrel, the roof, the silhouette.

Also known: `spin_level_N`; `spin_0`, `spin_1`, … for rotors; `fire` for flames shown only while firing; and
`drone_N` for parked drones, hidden while the real ones fly. The spin of `tesla` holds only its lightning,
which the game lets flicker.

| Id | What it is |
|---|---|
| `pulse` | Fast twin gun, the basic tower |
| `railgun` | One very long barrel; a shot that goes through everything in a line |
| `mortar` | Short, fat tube pointing up; shells that land in a round blast |
| `rockets` | Box launcher with visible rocket tips; homing, air and ground |
| `laser` | Lens or crystal emitter; a beam that burns hotter the longer it holds |
| `flamer` | Nozzle and fuel tanks; a short cone of fire |
| `tesla` | A coil with a ball or rings on top; lightning that jumps on and stuns |
| `cryo` | Cold emitter; slows everything round it |
| `minelayer` | Throws mines on the enemies' way |
| `dronepad` | Launch pad; its drones fly out and attack |
| `toxin` | Tanks of poison and a sprayer; clouds that poison |
| `flak` | Four quick barrels pointing up; air only |
| `relay` | Mast with dish or rings; boosts the towers next to it |

Also: `drone` (the pad's drone, up to 1,500 triangles, about 0.3 wide), `mine`, `mine_shock` and `mine_cryo`
(750, the frozen star 1,200, about 0.2 wide: each as it lies on its slip, and with an underside for when it tumbles),
and `reactor` (what is defended: 25,000, up to 1.4 wide and 1.5 high).

## Creatures

Up to 4,000 triangles, bosses up to 12,000. One skin on a skeleton of at most 24 bones (bosses 40),
with textures baked from a detailed version, 512 pixels for ordinary ones and 1024 for bosses.
Built with `make_creature()`. Two animations: `walk`, which repeats (for flyers: flying, with the
body at about z = 0.9), and `death`, under a second, which ends lying still. Textures are JPEG, so
Bevy needs its `jpeg` feature.

`walk` stays in one place. One cycle of it would carry the creature as far as **Stride** says, in
hexes: play it at `speed / stride * length of the walk`, with the speed in hexes a second, and the
feet don't slide. (Sizes count too: a creature shown at 1.2 times its size has 1.2 times the stride.)

| Id | What it is | Length | Stride | Walk, s | Death, s |
|---|---|---|---|---|---|
| `crawler` | The ordinary one | 0.7 | 0.42 | 0.667 | 0.833 |
| `skitterer` | Fast, light, long legs; amber, as it is small and has to be seen on dark ground | 0.5 | 0.62 | 0.417 | 0.750 |
| `swarmling` | Tiny, comes in crowds; rust red for the same reason | 0.3 | 0.26 | 0.417 | 0.583 |
| `shellback` | Slow, a huge domed armour shell | 0.9 | 0.24 | 1.250 | 0.917 |
| `spore` | Flies: a drifting gas bag with tendrils | 0.6 | – | 1.833 | 0.917 |
| `manta` | Flies fast: broad armoured wings | 0.9 | – | 0.667 | 0.917 |
| `mender` | Heals others: carries a glowing organ, pale green light | 0.6 | 0.22 | 0.750 | 0.833 |
| `brood` | Swollen with young: bursts into swarmlings when killed | 0.9 | 0.22 | 1.083 | 0.917 |
| `wraith` | Ghostly, pale violet light; energy weapons don't touch it | 0.7 | – | 1.500 | 0.917 |
| `magmite` | Body of cooling lava, a rocky hide; fire doesn't hurt it | 0.8 | 0.40 | 1.250 | 0.917 |
| `burrower` | Boss: a giant armoured worm that dives underground | 1.6 | 1.00 | 2.000 | 0.958 |
| `queen` | Boss: a giant flying mother that drops young | 1.7 | – | 1.167 | 0.958 |
| `titan` | Boss: a towering four-legged colossus | 2.0 | 0.72 | 2.500 | 0.958 |
| `husk` | A dead crawler grown through with crystal; `death` runs backwards when it gets up | 0.7 | 0.42 | 0.667 | 0.833 |
| `shard` | A crystal splinter on thin legs, comes in crowds | 0.3 | 0.30 | 0.333 | 0.583 |
| `geode` | A boulder cut open, crystals inside; bursts into shards | 0.7 | 0.24 | 1.167 | 0.917 |
| `warden` | Shields others: a turning crown of crystal above it | 0.8 | 0.36 | 1.333 | 0.917 |
| `siphon` | Flies: thin wings and a long sting, stops towers | 1.0 | – | 0.500 | 0.917 |
| `hulk` | Boss: a dead titan, half of it crystal | 2.0 | 0.72 | 2.500 | 0.958 |
| `hollow` | Last boss: a white spider round an empty, glowing middle | 1.9 | 0.60 | 2.333 | 0.958 |

The game shows most of them smaller than they were made, 0.55 to 1 times, so that they fit between the walls:
the tips of their legs stay within 0.36 of the middle of the way (alphas 0.42, the walking bosses 0.5). That
scale and the size of each body are in `Enemy::body` (`crates/sim/src/kinds.rs`), and `tools/models/measure.py`
measures a model over its whole walk. The size a body has for hits is another one, `size`, about as wide as its
trunk. After changing a model, measure it anew.

What has no stride touches no ground: play its `walk` at any speed. Flyers and the wraith need a
shadow on the ground below them, or nobody sees how high they are. A creature that has died should
stop glowing: turn down `emissive`, on a copy of its material, as all of a kind share one.

Only bosses and those that melt still play `death`. All others fall limp, and the names of their bones
say what hangs and how far it bends: see `bends` in `crates/game/src/corpses.rs`.

What is left of them is in `shells.glb`: a mesh of 240 to 1,100 triangles for each, named after it,
with the same bones in the same order and a colour for each corner instead of textures. **Run
`tools/models/shells.py` again whenever a creature has changed**; it makes them all from the finished files.

`wraith` has two materials, the blended one being its veil; its transparency is in the vertex colours.

## What alphas wear

An alpha is its kind at 1.75 times the size, with something on that says which of the five sorts it is.
All of that is in `alphas.glb`, made by `alphas.py`: about 2,000 to 4,600 triangles for each of 38 dresses,
without textures, with colours in the corners only.

| Sort | What it wears | What moves |
|---|---|---|
| `leader` | A crown of ivory horns wider than its body, a mane of spines that burn at their ends | |
| `plated` | Overlapping plates of dark iron with bright worn edges | Shots spray sparks from them |
| `drifter` | Three ribbed bladders over it, two wide sails | It bobs and leans, the sails beat slowly |
| `brooding` | Three rows of sacs, each with something dark curled up in it | They swell before they burst, a row at a time; torn skins stay |
| `mending` | Pale new skin and leaves, a net of veins, up to five wounds | Light runs along the veins while it heals, and the wounds close; in fire and poison the veins are black and the leaves brown |

A piece is called `kind/breed/bone/part` and lies where it sits on the standing creature. The game hangs
it on that bone (`crates/game/src/dress.rs`), so it goes wherever the body goes, also when that dies.
Parts with a meaning: `sac_ROW_N`, `young_ROW_N` (inside it), `torn_ROW_N` (what is left), `wound_N`,
`bladder_N`, `sail_N`; `veins` has a texture coordinate that runs along it.

The script measures the body by rays from all sides, so a changed creature only needs it to be run
again, and a new kind a line in its table `BODIES`. Then `tools/icons.py -- alphas` makes the portraits.
What the pieces are made of stands twice, in the script for the portraits and in `dress.rs` for the game.

## Cores

`cores.glb`, made by `cores.py`, holds ten jewels, a mesh for each creature that research is about, named like it. They
stand upright, are seen from the front, and reach about 0.5 from their middle. Each is cut as its creature is built (a
shield in steps, a drill, wings, a large one with six small ones round it), so that they differ without their colour. The
file holds neither colours nor textures: each facet has a normal of its own, and `pearl.wesl` gives it its tone by that.
The same script makes their pictures, `assets/ui/core_ID.png`. The colour of each heart stands twice, in the script and in
`crates/game/src/cores.rs`.

## The station

The workshop and the talks of the story take place in three rooms, 1 unit = 1 metre. Everything in them is as a
model names it, `station.rs` only puts it together. There is no tone mapping in the rooms: a texture appears as it is
stored.

**Rooms** (`room_tech`, `room_bio`, `room_command`): lit in Blender, their light baked into textures of unlit
materials. Phone held upright: the upper half is seen, a box with what is said covers 50 to 60% of the height,
panels all below. Up to 60,000 triangles, 12 materials, two textures of 2048. The animation `room` repeats.

| Named point | What the game does with it |
|---|---|
| `camera`, `camera_near` | The whole room, and whoever speaks from close by. Forward is their own -z, up +y, in the exported file; 45 degrees from top to bottom |
| `stand` | Somebody stands here and looks where it points. `tally` instead for the one who hangs from the ceiling |
| `bench` | What is worked on: a tower in its own size, a creature 1 long, both times the scale of this point |
| `lamp_0`, … | A live lamp for them and what lies there, with `r`, `g`, `b` and `power` (watts, as in Blender) |
| `fx_0`, `fx_1` | Sparks come from here when something was made better |
| `holo_lance`, … | The picture of a power, shown while it is chosen |
| `only_station`, `only_ship` | Seen only where Tally is, or only on the bridge of the ship, which is the same room with Captain Varga in it |

**People** (`reyes`, `nwosu`, `varga`, and `tally`, who is a machine): up to 25,000 triangles and 60 bones, lit by the
lamps. They stand on z = 0 and face +y. Animations `idle`, `talk`, `work` (repeating) and `glad` (once), which go over into
each other. The game moves their faces by the shape keys `open`, `wide`, `round` (the lips follow the letters that
are typed), `smile`, `blink` and `brows`.

## People

Those who live on the station, seen from close by: `reyes`, `nwosu` and `varga`. Each is made by its own script in
`tools/models`; what they share is in `people.py` (bodies, cloth, hair, baking) and `moves.py` (how they move). One unit
is 1 m, they stand on z = 0 between their feet and face +y. At most 25,000 triangles, 60 bones in one skin, two JPEGs and
3 MB each.

    flatpak run org.blender.Blender --background --factory-startup --python "$PWD/tools/models/nwosu.py"

fetches what it needs into `target/scratch/mh`, writes `assets/models/nwosu.glb`, loads it again and leaves pictures of it in
`target/scratch` (`look_nwosu.png`, `moves_nwosu.png`). With `-- draft` it is quicker, coarser, and stays in
`target/scratch`; with `-- moves` only the animations are made anew. Cloth that has fallen once is kept there too.

`fit.py`, called in the same way with the names after `--`, measures the finished files picture by picture: whether a hand
goes into the other, into an arm or the body, also while the game goes over from one animation into another; whether the
finger of Reyes is on the glass of his display; and whether a collar stays with the chest and the neck in the collar.

| Animation | What it is for |
|---|---|
| `idle` | Loop: stands there, breathes, looks round |
| `talk` | Loop: speaks to the player with head and hands, not with the mouth |
| `work` | Loop: is busy, and looks up now and then |
| `glad` | Once, about 2 s |

All begin and end in about the same pose, with the hands beside each other: hands that lie on each other there would pass
through each other when the game goes over from one to the next (Varga, who folds her arms, does it for a moment). What is
worn goes with the chest, also round the neck (`worn` in `people.py`); only hair, goggles and headset go with the head.

None of the animations touches the face. That is the game's part, with the shape keys of the mesh `<id>_face`: `open`,
`wide` and `round` for the mouth while speaking, `smile`, `blink` and `brows`. The bones `eye_l` and `eye_r` turn the
eyes, and the lids go along a little.

Bodies, expressions, skins and teeth come from [MakeHuman](https://static.makehumancommunity.org) and are CC0: the base mesh, its
targets and weights as they lie in [MPFB](https://github.com/makehumancommunity/mpfb2) (only its data; its code is GPL and not used here), the
`makehuman_system_assets` and the `faceunits01` pack. Not every pack there is CC0, so look before you take another. Clothes, hair
and gear are made by the scripts.

## Places

Also where they come from, still things, baked, up to 8,000 triangles:

- `cave` and `rift` (from the sixth sector on) are shafts that go 2 deep. Both are made from `shaft.py`.
  Their origin is on the edge of the field, which lies towards +y; they take up the three hexes before
  it, and the game leaves out the ground there and levels the land around.
- `nest`, the mound of the Hive, stands on its three hexes at 1.75 times its size.

The `reactor` stands on three hexes as well: its origin is the one in front, the two others are at -y.

## The bridge and Tally

`room_command.glb` (`room_command.py`) is the bridge, of the station and of the ship *Long Patience*: baked, about 40,000
triangles, two pictures. What only one of the two has hangs below `only_station` (Tally's projector, a plant, a mug) or
`only_ship` (the bell, a flask). `holo_lance`, `holo_stasis`, `holo_surge` and `holo_aegis` stand on the table, and the
game shows one of them (`command_holo.py`). The view through the window is painted by `command_view.py`, from a real
scene of the game's own models and its ground; the script says where each stands. `-- quick` bakes roughly, `-- view`
paints the view anew: **do that when a turret, a creature or the ground has changed.**

| Points | |
|---|---|
| `camera`, `camera_near` | From where one looks, along their -z in the file |
| `stand`, `tally` | On the floor, where a person stands and where Tally's origin belongs |
| `bench`, `fx_0`, `fx_1` | The middle of the table, and where sparks come from |
| `lamp_0..2` | Lights for whoever stands there: `r g b power` |

`tally.glb` (`tally.py`) is all of one material, `voice`: greys in the red channel of its picture and of its corners'
colours, which the game draws as a hologram. The light comes from the same side for everything, so eyes, beads and lines
have normals that face it, and the floor of the face plate has normals that look away: it hides what is behind it and is
dark. Its shape keys are the usual ones and `sad`. The eyes are the beads on the second wire, the mouth those on the
fourth, and on the two others it counts, with a bone for each bead. After an animation every ring has gone round by
thirds, which looks as at first. All of it is made by the script.

## The tech lab

`room_tech.glb`, made by `tools/models/room_tech.py` in metres, is the hangar in which Reyes works. All its light is baked
into three pictures on materials without lighting; the game shows them as they are, without tone mapping. What is of the
game comes from its own files (towers, drones, mines, a shell, the nests and the cave outside), so run the script again when
those have changed; all else it makes itself. `-- quick` bakes small, `-- look` only takes pictures of the finished file
(`target/scratch/tech`).

| Name | What it is |
|---|---|
| `camera`, `camera_near` | Where the camera is, looking along its -z in the file; vertical field of view 45 degrees |
| `stand` | Where he stands, a little turned towards the platform |
| `bench` | The middle of the platform, with the scale of the tower on it |
| `fx_0`, `fx_1` | The tips of the two robot arms, when they rest |
| `lamp_0` … `lamp_3` | Lights (`r g b`, `power` in watts): for him, for the tower from the front, for it from behind, and an edge of violet on him that can be left out |

The animation `room` repeats after 12 s: the fan, the arms and their welding, the tower on its hook, a
drone, the drawings of light, dust.

## The bio lab

`room_bio.glb`, made by `room_bio.py`: a hall of the ship like the one of the tech lab. She stands in front on the
right; behind her on the left one of the dead lies on a heavy table. 1 unit is 1 metre. All that is solid is lit by
Cycles once, as seen from `camera`, and shows two sheets of 2048 points as they are (`KHR_materials_unlit`); all one
can see through is on a third, `effects`, coloured by the corners. What neither of the two cameras can see, from
where they are and half a metre around, is left out: elsewhere there are holes.

Points: `camera` and `camera_near` (they look along their own -z, y up), `stand`, `bench`, `fx_0`, `fx_1`, and
`lamp_0` to `lamp_2` (`r g b power`, watts as in Blender). The animation `room` repeats after 20 seconds.

What lies on `bench` is at the end of its `death`, made 1 long. Most of them have died on their backs or sideways: the
table `LIES` in the script says for each how to turn it, where to put it and how large, so that it lies on its belly on
the steel. What is folded under it then goes down into the table, where nobody sees it.

`cut` is a thing of its own, not a part of `room`: an opening with soft folds that glows, to be laid on the back of what
lies there. `CUTS` says how. It lies on the crawler as the file is; for those that are not in the table (such as manta,
magmite and swarmling) it has to be hidden.

`-- look` makes a picture of the scene without baking, `-- show` some of the finished file (with Dr. Nwosu, if
`nwosu.glb` is there, and six of the dead), `-- draft` bakes quickly. They are in `target/scratch`. The view through
the gate is kept there as `dusk.png`; `-- dusk` makes it anew.

Creatures, their pieces, the turret and the nests are the game's own models: `shellback` as a `leader` with what it
wears in `alphas` hangs from the crane, beside it two legs of `titan` and a small `crawler`; `geode`, `siphon`,
`swarmling`, `spore` and `shard` float in the tanks, a `skitterer` in the glass at the table's edge; on the tables lie
shell of `shellback`, rings of `burrower`, the gland of a `mender`, the hind part of a `husk`, sacks (`sac_*`, `torn_*`)
of `alphas`; `pulse` keeps watch at the gate, and outside are three of `nest`. The screens show `magmite`, `manta` and
`burrower`. All else is made by the script; the letters on the screens are the game's font. Nothing comes from
elsewhere.
