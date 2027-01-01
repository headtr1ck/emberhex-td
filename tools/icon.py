"""Renders the game's icon: in a hexagon of ember a gun and a Titan, black before the crystals they fight for.

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/icon.py

Writes the layers of Android's icon, 432 pixels for 108 dp: what is behind, what is in front, and one of a single colour
for launchers that paint all icons alike. Launchers cut away everything outside the middle two thirds, in a shape of
their own, and some move the layers against each other: so all that belongs together is in front. All is flat and made of
light; what is black are the game's own models, seen from the side.
"""
import math
import re
from pathlib import Path

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "android/app/src/main/res/drawable-nodpi"
NIGHT, FRAME, FLASH = "120a2a", "ff962a", "fff6dc"
SKY = ("6a38b8", "4a2494", "2a1664")  # from the middle outwards
INSIDE = ("b050e0", "6a34b8", "3c1c86")  # the same in the hexagon
# the dark, the middle and the bright side of a crystal, and the parts of its point above them
SIDES, POINT = ("f0701c", "ff9c30", "ffc85c"), ("ff8a28", "ffb84a", "ffe08c")
# The middle of the picture is 0, and what every launcher shows goes from -1 to 1.
OUTER, INNER = 1.0, 0.905  # how large the hexagon is, and its opening
GROUND = -0.48
# where each crystal stands, half of how wide and how high it is, how much it leans, and how far behind it is
CRYSTALS = [(-0.33, 0.19, 1.02, -0.18, 7), (0.37, 0.19, 0.96, 0.20, 7), (0, 0.28, 1.34, 0, 6)]
GUN = ("pulse", -0.40, 1.06)  # the model, where its middle is, and how wide it is
TITAN = ("titan", 0.50, 0.84)

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def linear(colour):
    parts = [int(colour[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return (*(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in parts), 1)


def light(*colours, reach=1.0):
    """What only shines: in one colour, or from the first in its middle to the last so far out."""
    m = bpy.data.materials.new(colours[0])
    m.use_nodes = True
    n, k = m.node_tree.nodes, m.node_tree.links
    n.clear()
    shine, out = n.new("ShaderNodeEmission"), n.new("ShaderNodeOutputMaterial")
    k.new(shine.outputs[0], out.inputs[0])
    shine.inputs[0].default_value = linear(colours[0])
    if len(colours) > 1:
        where, far, ramp = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeVectorMath"), n.new("ShaderNodeValToRGB")
        far.operation = "LENGTH"
        ramp.color_ramp.interpolation = "EASE"
        ramp.color_ramp.elements[1].position = reach
        for i, c in enumerate(colours[1:-1]):
            ramp.color_ramp.elements.new(reach * (i + 1) / (len(colours) - 1)).color = linear(c)
        ramp.color_ramp.elements[0].color = linear(colours[0])
        ramp.color_ramp.elements[-1].color = linear(colours[-1])
        k.new(where.outputs["Object"], far.inputs[0])
        k.new(far.outputs["Value"], ramp.inputs[0])
        k.new(ramp.outputs[0], shine.inputs[0])
    return m


def flat(points, material, deep, at=(0, 0), faces=None):
    """A flat shape that faces the camera; the deeper, the further behind."""
    mesh = bpy.data.meshes.new("flat")
    mesh.from_pydata([(x, 0, y) for x, y in points], [], faces or [tuple(range(len(points)))])
    mesh.materials.append(material)
    o = bpy.data.objects.new("flat", mesh)
    scene.collection.objects.link(o)
    o.location = (at[0], deep, at[1])
    return o


def hexagon(r):
    return [(r * math.cos(math.pi * (i / 3 + 0.5)), r * math.sin(math.pi * (i / 3 + 0.5))) for i in range(6)]


def band(outer, inner, material, deep):
    """A hexagon with a hexagon cut out."""
    return flat(hexagon(outer) + hexagon(inner), material, deep, faces=[(i, (i + 1) % 6, 6 + (i + 1) % 6, 6 + i) for i in range(6)])


def nothing():
    """Where this is the picture is empty, whatever is behind it."""
    m = bpy.data.materials.new("nothing")
    m.use_nodes = True
    n = m.node_tree.nodes
    n.clear()
    m.node_tree.links.new(n.new("ShaderNodeHoldout").outputs[0], n.new("ShaderNodeOutputMaterial").inputs[0])
    return m


def star(r, n=6):
    """What comes out of a gun: a star, longer to the right."""
    points = []
    for i in range(2 * n):
        a, far = math.pi * i / n, r * (1 if i % 2 == 0 else 0.30) * (1.7 if i == 0 else 1)
        points.append((math.cos(a) * far, math.sin(a) * far))
    return points


def model(name, middle, wide, right, level=1, frame=4):
    """A model seen from the side, black, with its feet on the ground. It looks to the right, or to the left. A tower is as
    it is at its level, in its first form."""
    before, moves = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / f"assets/models/{name}.glb"))
    new = [o for o in bpy.data.objects if o not in before]
    tests = {"form": lambda n: level >= 4 and n == 0, "path": lambda n: level == 4 and n == 0, "level": lambda n: level >= n, "until": lambda n: level < n}
    for o in new:
        up, seen = o, not o.name.startswith("Icosphere")
        while up:
            steps = re.findall(r"(?:^|_)(form|path|level|until)_(\d+)", up.name)
            seen = seen and "end_" not in up.name and all(tests[word](int(n)) for word, n in steps)
            up = up.parent
        o.hide_render = not seen
        if o.type == "MESH":
            for slot in o.material_slots:
                slot.material = black
        walk = next((a for a in bpy.data.actions if a not in moves and a.name.startswith("walk")), None)
        if o.type == "ARMATURE" and walk:
            o.animation_data_create()
            for track in o.animation_data.nla_tracks:
                track.mute = True
            o.animation_data.action = walk
            if walk.slots:
                o.animation_data.action_slot = walk.slots[0]
    scene.frame_set(frame)
    hold = bpy.data.objects.new("hold", None)
    scene.collection.objects.link(hold)
    for o in new:
        if o.parent is None:
            o.parent = hold
    hold.rotation_euler = (0, 0, math.radians(-90 if right else 90))
    bpy.context.view_layer.update()
    deps = bpy.context.evaluated_depsgraph_get()
    points = [e.matrix_world @ v.co for o in new if o.type == "MESH" and not o.hide_render for e in [o.evaluated_get(deps)] for v in e.to_mesh().vertices]
    low, high = (Vector([f(p[i] for p in points) for i in range(3)]) for f in (min, max))
    size = wide / (high.x - low.x)
    hold.scale = (size,) * 3
    hold.location = (middle - (low.x + high.x) / 2 * size, 0, GROUND - low.z * size - 0.01)
    front = [p for p in points if p.x > high.x - 0.01]
    return [o for o in new if not o.hide_render], Vector((middle + wide / 2, 0, hold.location.z + sum(p.z for p in front) / len(front) * size))


def crystal(x, wide, high, lean, deep):
    """It has six sides, and three of them are seen."""
    at = lambda a, b: (x + a * wide + lean * b * high, GROUND - 0.05 + b * high)
    foot, edge, up = (-0.78, -0.30, 0.36, 0.80), (-1, -0.34, 0.42, 1), (0.60, 0.56, 0.52, 0.62)
    parts = []
    for i in range(3):
        parts.append(flat([at(foot[i], 0), at(foot[i + 1], 0), at(edge[i + 1], up[i + 1]), at(edge[i], up[i])], light(SIDES[i]), deep))
        parts.append(flat([at(edge[i], up[i]), at(edge[i + 1], up[i + 1]), at(0.05, 1)], light(POINT[i]), deep))
    return parts


black = light(NIGHT)
back = [flat([(-2, -2), (2, -2), (2, 2), (-2, 2)], light(*SKY, reach=1.8), 9)]
# the hexagon is a window: what is too large for it goes on behind its frame, and nothing of that is seen outside
window, frame = flat(hexagon(INNER), light(*INSIDE, reach=1.0), 8.6), band(OUTER, INNER, light(FRAME), -6)
outside = band(4, OUTER - 0.01, nothing(), -5)
crystals = [part for c in CRYSTALS for part in crystal(*c)]
ground = flat([(-2, -2), (2, -2), (2, GROUND), (-2, GROUND)], black, 0)
gun, muzzle = model(*GUN, True, level=4)
flash = flat(star(0.10), light(FLASH), -3, (muzzle.x + 0.03, muzzle.z))
titan, _ = model(*TITAN, False)
front = [frame, outside, window, *crystals, ground, *gun, *titan, flash]

camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
scene.collection.objects.link(camera)
scene.camera = camera
camera.data.type, camera.data.ortho_scale = "ORTHO", 3.0
camera.location, camera.rotation_euler = (0, -20, 0), (math.radians(90), 0, 0)
scene.render.engine = "CYCLES"
scene.cycles.samples = 128
scene.render.resolution_x = scene.render.resolution_y = 432
scene.view_settings.view_transform = "Standard"


def render(name, seen, clear):
    for o in front + back:
        o.hide_render = o not in seen
    scene.render.film_transparent = clear
    scene.render.image_settings.color_mode = "RGBA" if clear else "RGB"
    scene.render.filepath = str(OUT / f"{name}.png")
    bpy.ops.render.render(write_still=True)


render("icon_back", back, False)
render("icon_front", front, True)

# of the one in a single colour only counts how dense it is: the brighter a part is here, the denser
for objects, grey in (([frame, ground, *gun, *titan], "ffffff"), (crystals, "808080"), ([window, flash], "000000")):
    plain = light(grey)
    for o in objects:
        for slot in o.material_slots:
            slot.material = plain
render("icon_line", front, True)
picture = bpy.data.images.load(str(OUT / "icon_line.png"))
pixels = list(picture.pixels)
for i in range(0, len(pixels), 4):
    pixels[i : i + 4] = (1, 1, 1, pixels[i] * pixels[i + 3])
picture.pixels = pixels
picture.save()
