"""Renders the game's icon: a great ember crystal that burns in a hexagon of steel.

flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/icon.py

Writes both layers of Android's icon, 432 pixels for 108 dp. Launchers cut away everything outside
the middle two thirds, in a shape of their own.
"""
import math
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector, noise

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "android/app/src/main/res/drawable-nodpi"
OUT.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def stuff(name, colour, metallic=0.0, rough=0.5, glow=None, strength=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*colour, 1)
    b.inputs["Metallic"].default_value = metallic
    b.inputs["Roughness"].default_value = rough
    if glow:
        b.inputs["Emission Color"].default_value = (*glow, 1)
        b.inputs["Emission Strength"].default_value = strength
    return m


def put(bm, material, bevel=0.0):
    mesh = bpy.data.meshes.new("part")
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()
    o = bpy.data.objects.new("part", mesh)
    scene.collection.objects.link(o)
    mesh.materials.append(material)
    if bevel:
        m = o.modifiers.new("bevel", "BEVEL")
        m.width, m.segments, m.limit_method = bevel, 3, "ANGLE"
    return o


def rings(sections, sides=6, turn=0.0):
    """Sections of (height, radius), one above the other, closed at both ends."""
    bm = bmesh.new()
    loops = [[bm.verts.new((r * math.cos(turn + 2 * math.pi * i / sides), r * math.sin(turn + 2 * math.pi * i / sides), z)) for i in range(sides)] for z, r in sections]
    for a, b in zip(loops, loops[1:]):
        for i in range(sides):
            bm.faces.new((a[i], a[(i + 1) % sides], b[(i + 1) % sides], b[i]))
    bm.faces.new(loops[0][::-1])
    bm.faces.new(loops[-1])
    return bm


def frame(outer, inner, low, high):
    """A hexagon with a hexagon cut out."""
    bm = bmesh.new()
    turn = math.pi / 6
    loops = [[bm.verts.new((r * math.cos(turn + math.pi * i / 3), r * math.sin(turn + math.pi * i / 3), z)) for i in range(6)] for r, z in ((outer, low), (outer, high), (inner, high), (inner, low))]
    for a, b in zip(loops, loops[1:] + loops[:1]):
        for i in range(6):
            bm.faces.new((a[i], a[(i + 1) % 6], b[(i + 1) % 6], b[i]))
    return bm


def crystal(at, way, long, thick, turn, material):
    way = Vector(way).normalized()
    bm = rings([(-thick, thick * 0.55), (long * 0.12, thick * 0.92), (long * 0.60, thick), (long, thick * 0.03)], 6, turn)
    # no two sides alike
    for v in bm.verts:
        v.co += noise.noise_vector(v.co * 3.1 + Vector((turn, 0, 0))) * thick * 0.16
    bm.transform(Matrix.Translation(at) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4())
    return put(bm, material, thick * 0.045)


steel = stuff("steel", (0.085, 0.10, 0.17), 0.75, 0.34)
dark = stuff("dark", (0.012, 0.012, 0.028), 0.3, 0.6)
cyan = stuff("cyan", (0.0, 0.4, 0.9), glow=(0.02, 0.60, 1.0), strength=2.2)
lava = stuff("lava", (0.9, 0.2, 0.02), glow=(1.0, 0.17, 0.01), strength=2.4)
# the crystal is brightest at its foot, where the fire is
ember = stuff("ember", (0.85, 0.16, 0.012), 0.0, 0.16, (1.0, 0.25, 0.02), 1.0)
nodes, links = ember.node_tree.nodes, ember.node_tree.links
place = nodes.new("ShaderNodeNewGeometry")
split = nodes.new("ShaderNodeSeparateXYZ")
ramp = nodes.new("ShaderNodeValToRGB")
scale = nodes.new("ShaderNodeMapRange")
links.new(place.outputs["Position"], split.inputs[0])
links.new(split.outputs["Z"], scale.inputs["Value"])
scale.inputs["From Min"].default_value, scale.inputs["From Max"].default_value = 0.0, 1.55
links.new(scale.outputs["Result"], ramp.inputs[0])
ramp.color_ramp.elements[0].color = (1.0, 0.50, 0.06, 1)
ramp.color_ramp.elements[1].color = (0.62, 0.030, 0.004, 1)
middle = ramp.color_ramp.elements.new(0.45)
middle.color = (1.0, 0.15, 0.006, 1)
bsdf = nodes["Principled BSDF"]
links.new(ramp.outputs[0], bsdf.inputs["Emission Color"])
bsdf.inputs["Emission Strength"].default_value = 0.80

front = [
    put(frame(1.12, 0.86, -0.22, 0.10), steel, 0.035),
    put(frame(0.90, 0.80, -0.20, 0.145), cyan, 0.012),
    put(frame(0.81, 0.70, -0.30, 0.05), steel, 0.02),
    put(rings([(-0.35, 0.80), (-0.12, 0.76)], 6, math.pi / 6), lava),
]
for i in range(6):  # bolts at the corners
    a = math.pi / 6 + math.pi * i / 3
    front.append(put(rings([(0.08, 0.075), (0.15, 0.065)], 6, a), dark, 0.01))
for at, way, long, thick, turn in (
    ((0, 0.02, -0.10), (0.03, 0.02, 1), 1.72, 0.36, 0.35),
    ((-0.34, -0.10, -0.12), (-0.42, -0.10, 1), 1.05, 0.215, 1.0),
    ((0.35, -0.08, -0.12), (0.46, -0.06, 1), 0.92, 0.205, 0.2),
    ((0.12, -0.36, -0.12), (0.12, -0.50, 1), 0.66, 0.165, 0.7),
    ((-0.20, -0.38, -0.12), (-0.24, -0.62, 1), 0.46, 0.120, 1.4),
    ((0.22, 0.34, -0.12), (0.30, 0.40, 1), 0.95, 0.16, 1.9),
):
    front.append(crystal(Vector(at), way, long, thick, turn, ember))

# the glow in the air round it: a plate behind it that faces the camera
haze = bpy.data.materials.new("haze")
haze.use_nodes = True
n, k = haze.node_tree.nodes, haze.node_tree.links
n.clear()
out, mix, clear, shine = n.new("ShaderNodeOutputMaterial"), n.new("ShaderNodeMixShader"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeEmission")
where, round_, soft = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeTexGradient"), n.new("ShaderNodeMath")
round_.gradient_type = "SPHERICAL"
soft.operation, soft.inputs[1].default_value = "POWER", 2.5
shine.inputs[0].default_value = (1.0, 0.20, 0.015, 1)
k.new(where.outputs["Object"], round_.inputs[0])
k.new(round_.outputs[1], soft.inputs[0])
k.new(soft.outputs[0], mix.inputs[0])
k.new(clear.outputs[0], mix.inputs[1])
k.new(shine.outputs[0], mix.inputs[2])
k.new(mix.outputs[0], out.inputs[0])
bpy.ops.mesh.primitive_circle_add(vertices=64, radius=1, fill_type="NGON")
plate = bpy.context.object
plate.data.materials.append(haze)
plate.scale = (1.85, 1.85, 1)
plate.rotation_euler = (math.radians(40), 0, 0)
plate.location = (0, 1.29, -0.98)
plate.visible_diffuse = plate.visible_glossy = False
front.append(plate)

# behind it all, the field
back = []
ground = stuff("ground", (0.022, 0.012, 0.050), 0.1, 0.62)
for col in range(-5, 6):
    for row in range(-5, 6):
        x, y = (col + (row % 2) / 2) * 1.0, row * 0.866
        up = noise.cell(Vector((col * 3.3, row * 7.1, 1))) * 0.16
        o = put(rings([(-2.2, 0.55), (-1.05 + up, 0.55)], 6, math.pi / 6), ground, 0.03)
        o.location = (x * 1.5, y * 1.5, 0)
        o.scale = (1.42, 1.42, 1)
        back.append(o)

for name, kind, at, energy, size, colour in (
    ("key", "AREA", (-2.6, -2.2, 4.6), 260, 2.0, (1.0, 0.95, 0.92)),
    ("rim", "AREA", (2.8, 2.6, 2.6), 240, 1.5, (0.35, 0.65, 1.0)),
    ("fire", "POINT", (0, -0.2, 0.55), 55, 0.5, (1.0, 0.33, 0.05)),
):
    data = bpy.data.lights.new(name, kind)
    data.energy, data.color = energy, colour
    if kind == "AREA":
        data.size = size
    lamp = bpy.data.objects.new(name, data)
    scene.collection.objects.link(lamp)
    lamp.location = at
    lamp.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()
scene.world = bpy.data.worlds.new("world")
scene.world.use_nodes = True
scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.10, 0.09, 0.20, 1)

camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
scene.collection.objects.link(camera)
scene.camera = camera
camera.data.type, camera.data.ortho_scale = "ORTHO", 3.95
aim = Vector((0, 0, 0.40))
camera.location = aim + Vector((0, -math.cos(math.radians(50)), math.sin(math.radians(50)))) * 9
camera.rotation_euler = (aim - camera.location).to_track_quat("-Z", "Y").to_euler()
scene.render.engine = "CYCLES"
scene.cycles.samples = 256
scene.cycles.use_denoising = True
scene.render.resolution_x = scene.render.resolution_y = 432
scene.view_settings.view_transform = "Standard"
for name, seen, hidden, clear in (("icon_front", front, back, True), ("icon_back", back, front, False)):
    for o in seen:
        o.hide_render = False
    for o in hidden:
        o.hide_render = True
    scene.render.film_transparent = clear
    scene.render.image_settings.color_mode = "RGBA" if clear else "RGB"
    scene.render.filepath = str(OUT / f"{name}.png")
    bpy.ops.render.render(write_still=True)
