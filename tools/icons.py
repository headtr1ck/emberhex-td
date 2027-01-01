"""Renders the portraits of all towers and creatures: small pictures for buttons and lists. Of a tower
also each path (<id>_0.png, at level 4) and each of its endings (<id>_0_1.png, at level 5); of a creature
also each sort of alpha there is of it (<id>_plated.png).

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/icons.py [-- id ...]
"""
import json
import math
import re
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
wanted = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
OUT = ROOT / "assets/icons"
OUT.mkdir(exist_ok=True)
SKIP = {"mine", "mine_shock", "mine_cryo", "nest", "cave", "rift", "drone", "alphas", "shells", "cores"}

sys.path.insert(0, str(ROOT / "tools/models"))
import alphas

TOWERS = {"pulse", "mortar", "cryo", "flamer", "flak", "railgun", "tesla", "rockets", "minelayer", "laser", "relay", "toxin", "dronepad"}
FORM, END = 4, 5  # the levels at which a tower takes a path, and one of its endings
ENDING = r"(?:^|_)end_(\d+)_(\d+)"


def there(name, level, path, end):
    """Whether a part is there at a level, in a path and an ending (as `Step` in the game's view.rs has it)."""
    ends = [(int(p), int(e)) for p, e in re.findall(ENDING, name)]
    tests = {"form": lambda n: level >= FORM and n == path, "path": lambda n: level == FORM and n == path, "level": lambda n: level >= n, "until": lambda n: level < n}
    return all(level >= END and each == (path, end) for each in ends) and all(tests[word](int(n)) for word, n in re.findall(r"(?:^|_)(form|path|level|until)_(\d+)", name))


def names(model):
    raw = model.read_bytes()
    return [n.get("name", "") for n in json.loads(raw[20 : 20 + int.from_bytes(raw[12:16], "little")])["nodes"]]


def dress(kind, breed):
    """Puts on it what it wears as an alpha. It has its pose already."""
    frame = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(DRESSES))
    alphas.stuffs()
    for o in set(bpy.data.objects) - before:
        words = o.name.split("/")
        if words[:2] != [kind, breed] or words[3].startswith(("torn", "wound")):
            bpy.data.objects.remove(o)
            continue
        bone = frame.pose.bones[words[2]]
        o.matrix_world = frame.matrix_world @ bone.matrix @ bone.bone.matrix_local.inverted() @ frame.matrix_world.inverted() @ o.matrix_world
        for slot in o.material_slots:
            stuff = slot.material.name.split(".")[0]
            slot.material = next(m for m in reversed(list(bpy.data.materials)) if m.name.split(".")[0] == stuff and "alpha" in m)


def steps(model):
    """What to show of a model, as (level, path, ending): of a tower as it is when just built, each of its
    paths, and each of their endings that it has parts for."""
    if model.stem not in TOWERS:
        return [(1, None, None)]
    ends = sorted({(int(p), int(e)) for n in names(model) for p, e in re.findall(ENDING, n)})
    return [(1, None, None)] + [(FORM, path, None) for path in (0, 1, 2)] + [(END, *each) for each in ends]


models = [p for p in sorted((ROOT / "assets/models").glob("*.glb")) if p.stem not in SKIP and (not wanted or p.stem in wanted)]
DRESSES = ROOT / "assets/models/alphas.glb"
worn = sorted({tuple(n.split("/")[:2]) for n in names(DRESSES)})
shown = [(m, *step, None) for m in models for step in steps(m)] + [(m, 1, None, None, breed) for m in models for kind, breed in worn if kind == m.stem]
if "alphas" in wanted:  # those only, of all kinds
    shown = [(ROOT / "assets/models" / f"{kind}.glb", 1, None, None, breed) for kind, breed in worn]
for model, level, path, end, breed in shown:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    bpy.ops.import_scene.gltf(filepath=str(model))
    creature = any(o.type == "ARMATURE" for o in scene.objects)
    for o in list(scene.objects):
        # (bone shapes that the importer adds are no part of it)
        up, seen = o, not o.name.startswith("Icosphere")
        while up:
            seen = seen and there(up.name, level, path, end)
            up = up.parent
        if not seen:
            o.hide_render = True
    if creature:
        for o in scene.objects:
            if o.type == "ARMATURE":
                walk = next((a for a in bpy.data.actions if a.name.startswith("walk")), None)
                if walk:
                    o.animation_data_create()
                    for track in o.animation_data.nla_tracks:
                        track.mute = True
                    o.animation_data.action = walk
                    if walk.slots:
                        o.animation_data.action_slot = walk.slots[0]
        scene.frame_set(4)
    if breed:
        dress(model.stem, breed)
    bpy.context.view_layer.update()
    deps = bpy.context.evaluated_depsgraph_get()
    points = []
    for o in scene.objects:
        if o.type == "MESH" and not o.hide_render:
            e = o.evaluated_get(deps)
            m = e.to_mesh()
            step = max(1, len(m.vertices) // 800)
            points += [e.matrix_world @ v.co for v in list(m.vertices)[::step]]
    turn, tilt = math.radians(35), math.radians(34 if not creature else 42)
    look = Vector((-math.sin(turn) * math.cos(tilt), -math.cos(turn) * math.cos(tilt), -math.sin(tilt)))
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    camera.rotation_euler = look.to_track_quat("-Z", "Y").to_euler()
    right = camera.rotation_euler.to_matrix() @ Vector((1, 0, 0))
    up = camera.rotation_euler.to_matrix() @ Vector((0, 1, 0))
    xs, ys = [p.dot(right) for p in points], [p.dot(up) for p in points]
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    camera.data.type = "ORTHO"
    camera.data.ortho_scale = max(max(xs) - min(xs), max(ys) - min(ys)) * 1.06
    mid = sum(points, Vector()) / len(points)
    camera.location = right * cx + up * cy + look * (mid.dot(look) - 10)
    scene.camera = camera
    for name, energy, way, colour in (("key", 4.5, (-0.5, -0.4, -1.0), (1, 0.96, 0.9)), ("fill", 1.8, (0.9, 0.3, -0.5), (0.6, 0.75, 1)), ("rim", 3.0, (0.1, -1.0, -0.4), (0.8, 0.7, 1))):
        lamp = bpy.data.objects.new(name, bpy.data.lights.new(name, "SUN"))
        lamp.data.energy, lamp.data.color = energy, colour
        lamp.rotation_euler = Vector(way).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(lamp)
    world = bpy.data.worlds.new("world")
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.25, 0.25, 0.4, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.7
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 48
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 144 if breed else 192
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(OUT / ("_".join([model.stem, *(str(n) for n in (path, end, breed) if n is not None)]) + ".png"))
    bpy.ops.render.render(write_still=True)
