"""The tech lab: the room in which Reyes works on the turrets, lit by Cycles and baked.

    flatpak run org.blender.Blender --background --python tools/models/room_tech.py -- [draft] [quick] [look]

Without a word it builds the room, bakes it into two pictures, writes `assets/models/room_tech.glb` and takes
pictures of that file as the game shows it. `draft` only renders the room as it is built, to try something out;
`quick` bakes with few samples; `look` only takes the pictures of the file that is there.

The room is in metres. Reyes stands at the origin and looks to -y, over the bench, at the camera. What hangs on the
walls comes out of the towers' own files, so those have to be there. The light is worked out with a dummy where he
stands and another on the turntable, so that both have their shade; neither gets into the file.

Which faces are seen from where the camera can be is found by rays. Only those get a place in the pictures, the
nearer the larger, and only those are written.
"""
import json
import math
import random
import struct
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kit
from kit import ROOT, between, bolt, box, cable, dome, lathe, profile, rings

OUT = ROOT / "assets/models/room_tech.glb"
WORK = ROOT / "target/scratch/tech"
SIZE = 2048
LOOP = 12  # seconds of the animation
FPS = 24
TOP = 0.97  # of the bench
TABLE = Vector((0.0, -0.61, TOP + 0.135))  # the middle of the turntable
SCALE = 0.39  # of a tower on it
CAMERA = (Vector((0.42, -3.27, 1.82)), Vector((0.0, -0.02, 0.905)))
NEAR = (Vector((0.30, -1.62, 1.70)), Vector((0.0, 0.0, 1.335)))
chance = random.Random(7)


def asked(what):
    return kit.wanted(what)


# ── what things are made of ──

STUFF = {
    # name: colour, its other tone, worn edges, metallic, roughness, grain, relief
    "wall": ((0.075, 0.085, 0.105), (0.045, 0.052, 0.068), (0.30, 0.30, 0.30), 0.35, 0.50, 5, 0.12),
    "rib": ((0.040, 0.045, 0.058), (0.022, 0.026, 0.035), (0.26, 0.25, 0.24), 0.5, 0.45, 9, 0.12),
    "orange": ((0.62, 0.17, 0.025), (0.42, 0.10, 0.016), (0.34, 0.30, 0.27), 0.1, 0.42, 8, 0.10),
    "cream": ((0.55, 0.50, 0.40), (0.42, 0.37, 0.28), (0.20, 0.17, 0.14), 0.0, 0.38, 9, 0.05),
    "steel": ((0.42, 0.42, 0.43), (0.27, 0.27, 0.29), (0.72, 0.71, 0.68), 0.95, 0.34, 16, 0.05),
    "iron": ((0.085, 0.085, 0.090), (0.045, 0.045, 0.050), (0.42, 0.41, 0.39), 0.85, 0.42, 16, 0.12),
    "brass": ((0.74, 0.47, 0.16), (0.50, 0.28, 0.08), (0.95, 0.75, 0.40), 1.0, 0.28, 14, 0.05),
    "copper": ((0.78, 0.33, 0.14), (0.45, 0.17, 0.08), None, 1.0, 0.32, 20, 0.05),
    "rubber": ((0.018, 0.018, 0.020), (0.030, 0.029, 0.030), None, 0.0, 0.62, 20, 0.10),
    "wood": ((0.270, 0.135, 0.058), (0.120, 0.055, 0.024), (0.40, 0.23, 0.11), 0.0, 0.48, 3, 0.25),
    "floor": ((0.050, 0.052, 0.060), (0.028, 0.029, 0.035), (0.20, 0.20, 0.20), 0.6, 0.42, 4, 0.20),
    "red": ((0.42, 0.030, 0.018), (0.28, 0.018, 0.012), (0.25, 0.22, 0.2), 0.0, 0.34, 9, 0.05),
    "blue": ((0.025, 0.11, 0.24), (0.018, 0.07, 0.16), (0.25, 0.25, 0.25), 0.0, 0.4, 9, 0.05),
    "yellow": ((0.66, 0.36, 0.03), (0.42, 0.21, 0.02), (0.15, 0.14, 0.13), 0.0, 0.42, 9, 0.05),
    "leaf": ((0.055, 0.20, 0.035), (0.10, 0.30, 0.05), None, 0.0, 0.45, 25, 0.1),
    "soil": ((0.030, 0.018, 0.010), (0.015, 0.009, 0.006), None, 0.0, 0.9, 60, 0.8),
    "paper": ((0.60, 0.55, 0.44), (0.50, 0.44, 0.33), None, 0.0, 0.8, 9, 0.05),
    "coffee": ((0.030, 0.012, 0.005), (0.030, 0.012, 0.005), None, 0.0, 0.08, 9, 0),
    "skin": ((0.30, 0.30, 0.31), (0.28, 0.28, 0.29), None, 0.0, 0.7, 3, 0),
}
GLOWS = {  # colour and strength
    "bulb": ((1.0, 0.66, 0.34), 26),
    "tube": ((1.0, 0.72, 0.42), 9),
    "cyan": ((0.10, 0.75, 1.0), 2.6),
    "pale": ((0.45, 0.80, 1.0), 5),
    "fire": ((1.0, 0.17, 0.012), 1.15),
    "hot": ((1.0, 0.38, 0.06), 3),
    "amber": ((1.0, 0.42, 0.05), 4),
    "green": ((0.12, 1.0, 0.30), 2.5),
    "alarm": ((1.0, 0.06, 0.02), 3),
}


def stuff(name):
    """A material with two tones, dirt in its corners, bare edges and a grain, all by where it is in the room."""
    colour, other, worn, metallic, roughness, grain, relief = STUFF[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]
    where = nodes.new("ShaderNodeNewGeometry").outputs["Position"]

    def new(kind, *inputs, out=0, **more):
        t = nodes.new(kind)
        for k, v in more.items():
            setattr(t, k, v)
        for i, x in enumerate(inputs):
            if x is None:
                continue
            if isinstance(x, bpy.types.NodeSocket):
                links.new(x, t.inputs[i])
            else:
                t.inputs[i].default_value = x
        return t.outputs[out]

    def noise(scale, detail=6, at=where):
        t = nodes.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = scale, detail
        links.new(at, t.inputs["Vector"])
        return t.outputs["Fac"]

    def remap(value, a, b, c, d):
        return new("ShaderNodeMapRange", value, a, b, c, d)

    def mix(fac, a, b, how="MIX"):
        t = nodes.new("ShaderNodeMix")
        t.data_type, t.blend_type = "RGBA", how
        for x, socket in ((fac, t.inputs[0]), (a, t.inputs[6]), (b, t.inputs[7])):
            if isinstance(x, bpy.types.NodeSocket):
                links.new(x, socket)
            else:
                socket.default_value = (*x, 1) if isinstance(x, tuple) else x
        return t.outputs[2]

    fine = where
    if name == "wood":  # planks along x: the grain is drawn out, and each has its own tone
        fine = new("ShaderNodeVectorMath", where, (1.0, 16.0, 16.0), operation="MULTIPLY")
    elif name == "steel":
        fine = new("ShaderNodeVectorMath", where, (1.0, 5.0, 1.0), operation="MULTIPLY")
    tone = mix(remap(noise(grain, at=fine), 0.36, 0.64, 0, 1), colour, other)
    rough = remap(noise(grain * 2.3, at=fine), 0.3, 0.7, roughness - 0.12, roughness + 0.16)
    # dust and grease: large, soft patches, and more in the corners
    tone = mix(remap(noise(1.7, 3), 0.40, 0.68, 0, 0.45), tone, tuple(c * 0.42 for c in other))
    corner = nodes.new("ShaderNodeAmbientOcclusion")
    corner.samples = 6
    corner.inputs["Distance"].default_value = 0.05
    tone = mix(remap(corner.outputs["AO"], 0.35, 0.95, 0.7, 0), tone, (0.012, 0.009, 0.007))
    soft = nodes.new("ShaderNodeBevel")
    soft.samples = 6
    soft.inputs["Radius"].default_value = 0.005
    normal = soft.outputs[0]
    if worn:
        dot = new("ShaderNodeVectorMath", soft.outputs[0], nodes.new("ShaderNodeNewGeometry").outputs["Normal"], out=1, operation="DOT_PRODUCT")
        edge = remap(dot, 0.985, 0.86, 0, 1)
        tone = mix(new("ShaderNodeMath", edge, remap(noise(30), 0.42, 0.60, 0.05, 1), operation="MULTIPLY"), tone, worn)
        chips = new("ShaderNodeMath", remap(noise(26, 9), 0.665, 0.69, 0, 1), remap(noise(3.0), 0.45, 0.6, 0, 1), operation="MULTIPLY")
        tone = mix(chips, tone, worn)
    links.new(tone, shader.inputs["Base Color"])
    links.new(rough, shader.inputs["Roughness"])
    shader.inputs["Metallic"].default_value = metallic
    if relief:
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = relief, 0.004
        links.new(noise(grain * 4, at=fine), bump.inputs["Height"])
        links.new(normal, bump.inputs["Normal"])
        normal = bump.outputs[0]
    links.new(normal, shader.inputs["Normal"])
    return m


def glow(name, colour, strength):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    shader = m.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (0.02, 0.02, 0.02, 1)
    shader.inputs["Emission Color"].default_value = (*colour, 1)
    shader.inputs["Emission Strength"].default_value = strength
    return m


def flames(name, middle, reach):
    """What burns behind the fan: white-yellow in the middle, deep red at the rim, uneven."""
    m = glow(name, (1, 1, 1), 1.0)
    nodes, links = m.node_tree.nodes, m.node_tree.links
    where = nodes.new("ShaderNodeNewGeometry").outputs["Position"]
    far = nodes.new("ShaderNodeVectorMath")
    far.operation = "DISTANCE"
    links.new(where, far.inputs[0])
    far.inputs[1].default_value = middle
    wild = nodes.new("ShaderNodeTexNoise")
    wild.inputs["Scale"].default_value, wild.inputs["Detail"].default_value, wild.inputs["Distortion"].default_value = 2.2, 5, 1.2
    links.new(where, wild.inputs["Vector"])
    add = nodes.new("ShaderNodeMath")
    add.operation = "MULTIPLY_ADD"
    links.new(wild.outputs["Fac"], add.inputs[0])
    add.inputs[1].default_value = -1.3 * reach
    links.new(far.outputs["Value"], add.inputs[2])
    ramp = nodes.new("ShaderNodeValToRGB")
    span = nodes.new("ShaderNodeMapRange")
    span.inputs[1].default_value, span.inputs[2].default_value = -0.75 * reach, 0.42 * reach
    links.new(add.outputs[0], span.inputs[0])
    links.new(span.outputs[0], ramp.inputs[0])
    e = ramp.color_ramp.elements
    e[0].position, e[0].color = 0.0, (3.2, 1.9, 0.65, 1)
    e[1].position, e[1].color = 1.0, (0.16, 0.012, 0.002, 1)
    for at_, colour in ((0.30, (2.2, 0.85, 0.12, 1)), (0.60, (1.05, 0.23, 0.016, 1))):
        n = e.new(at_)
        n.color = colour
    links.new(ramp.outputs[0], nodes["Principled BSDF"].inputs["Emission Color"])
    return m


def pictured(name, image, shine=0.0, roughness=0.7):
    """A sheet or a screen with a picture on it."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    t = nodes.new("ShaderNodeTexImage")
    t.image = image
    at = nodes.new("ShaderNodeUVMap")
    at.uv_map = "UVMap"
    links.new(at.outputs[0], t.inputs[0])
    shader = nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = roughness
    if shine:
        shader.inputs["Base Color"].default_value = (0.01, 0.01, 0.012, 1)
        links.new(t.outputs[0], shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = shine
    else:
        links.new(t.outputs[0], shader.inputs["Base Color"])
    return m


# ── how things get into the room ──

parts = {}  # what moves: name, its objects
hinges = {}  # name: (where it turns, what it hangs on)


def turn(x=0.0, y=0.0, z=0.0):
    return Euler((math.radians(x), math.radians(y), math.radians(z))).to_matrix().to_4x4()


def at(x, y, z):
    return Matrix.Translation((x, y, z))


def put(bm, material, where=None, smooth=False, part=None):
    if where is not None:
        bm.transform(where)
    if smooth != "as is":
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(material)
    if smooth:
        for f in bm.faces:
            f.smooth = True
        for e in bm.edges:
            e.smooth = len(e.link_faces) == 2 and e.calc_face_angle() < 0.7
    bm.to_mesh(mesh)
    bm.free()
    if not mesh.uv_layers:
        mesh.uv_layers.new(name="UVMap")
    mesh.materials.append(bpy.data.materials[material])
    o = bpy.data.objects.new(part or material, mesh)
    bpy.context.collection.objects.link(o)
    if part:
        parts.setdefault(part, []).append(o)
    return o


def crate(size, where, material, part=None, **more):
    bm = box(size, **more)
    # what is large is cut up, as only parts of it are seen, and it has to find room in the pictures
    for axis in range(3):
        n = math.ceil(size[axis] / 0.62)
        for i in range(1, n):
            across = [0.0, 0.0, 0.0]
            across[axis] = 1.0
            cut = bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=[c * (i / n - 0.5) * size[axis] for c in across], plane_no=across)
            bmesh.ops.split_edges(bm, edges=[e for e in cut["geom_cut"] if isinstance(e, bmesh.types.BMEdge)])
    return put(bm, material, where if isinstance(where, Matrix) else at(*where), smooth="as is", part=part)


def rod(a, b, r, material, sides=10, part=None, r2=None):
    return put(between(a, b, r, r if r2 is None else r2, sides), material, smooth=True, part=part)


def round_(sections, where, material, sides=20, part=None, bare=False):
    """`bare` leaves out the two flat ends, where something else covers them."""
    bm = rings(sections, sides)
    if bare:
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if len(f.verts) > 4], context="FACES_ONLY")
    return put(bm, material, where if isinstance(where, Matrix) else at(*where), smooth=True, part=part)


def hose(points, r, material, sides=6, steps=5):
    return put(cable(points, r, sides, steps), material, smooth=True)


def ring(where, big, small, material, sides=28, tube=6, part=None):
    bm = bmesh.new()
    loops = []
    for i in range(sides):
        a = 2 * math.pi * i / sides
        loops.append([
            bm.verts.new(((big + small * math.cos(b)) * math.cos(a), (big + small * math.cos(b)) * math.sin(a), small * math.sin(b)))
            for b in (2 * math.pi * k / tube for k in range(tube))
        ])
    for i in range(sides):
        for k in range(tube):
            bm.faces.new((loops[i][k], loops[(i + 1) % sides][k], loops[(i + 1) % sides][(k + 1) % tube], loops[i][(k + 1) % tube]))
    return put(bm, material, where if isinstance(where, Matrix) else at(*where), smooth=True, part=part)


def sheet(width, height, where, material, cells=(1, 1), curl=None, part=None):
    """An upright sheet facing -y, with its picture the right way round; `curl(u, v)` moves it along y."""
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new("UVMap")
    n, k = cells
    grid = [[bm.verts.new(((i / n - 0.5) * width, curl(i / n, j / k) if curl else 0, (j / k - 0.5) * height)) for i in range(n + 1)] for j in range(k + 1)]
    for j in range(k):
        for i in range(n):
            f = bm.faces.new((grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]))
            for loop, (a, b) in zip(f.loops, ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))):
                loop[uv].uv = (a / n, b / k)
    return put(bm, material, where if isinstance(where, Matrix) else at(*where), smooth="as is", part=part)


stock = {}  # the models of the game, as they come out of their files


def model(name):
    if name not in stock:
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
        new = [o for o in bpy.data.objects if o not in before]
        bpy.context.view_layer.update()
        stock[name] = {o.name.split(".")[0].removesuffix("_mesh"): (o.data, o.matrix_world.copy()) for o in new if o.type == "MESH"}
        for o in new:
            bpy.data.objects.remove(o)
    return stock[name]


def piece(name, which, where, scale=1.0, middle="centre", part=None, turned=None):
    """Parts of a tower, as one: put with their middle (or the middle of their foot) on the origin, then moved."""
    found = []
    for each in which:
        mesh, world = model(name)[each]
        for m in mesh.materials:  # (they were made to shine on a sunlit field)
            m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 0.85
        mesh = mesh.copy()
        mesh.transform(world)
        found.append(mesh)
    if turned is not None:
        for mesh in found:
            mesh.transform(turned)
    corners = np.array([v.co for mesh in found for v in mesh.vertices])
    low, high = corners.min(0), corners.max(0)
    mid = Vector((low + high) / 2)
    if middle == "foot":
        mid.z = low[2]
    objects = []
    for mesh in found:
        mesh.transform(where @ Matrix.Scale(scale, 4) @ Matrix.Translation(-mid))
        for layer in list(mesh.uv_layers)[1:]:
            mesh.uv_layers.remove(layer)
        mesh.uv_layers[0].name = "UVMap"
        o = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(o)
        objects.append(o)
        if part:
            parts.setdefault(part, []).append(o)
    return objects


# ── drawings: sheets of the towers, and what is on the screens ──


def edges(name, which, view, longest=0.035):
    """The edges of a tower's parts, seen from one side: pairs of points in the plane."""
    out = []
    for each in which:
        mesh, world = model(name)[each]
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.0008)
        for e in bm.edges:
            if e.calc_length() > longest and (len(e.link_faces) != 2 or e.calc_face_angle() > 0.5):
                a, b = (view @ (world @ v.co) for v in e.verts)
                out.append(((a.x, a.z), (b.x, b.z)))
        bm.free()
    return out


def drawing(name, size, ground, strokes, words, grid=None):
    """Draws lines and words into a picture. Strokes: (points a, b, width, colour); words: (text, at, height, colour, by hand)."""
    scene = bpy.data.scenes.new("drawing")
    w, h = size
    scene.world = bpy.data.worlds.new("paper")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (*ground, 1)
    inks = {}

    def ink(colour):
        if colour not in inks:
            m = bpy.data.materials.new("ink")
            m.use_nodes = True
            m.node_tree.nodes.clear()
            e = m.node_tree.nodes.new("ShaderNodeEmission")
            e.inputs[0].default_value = (*colour, 1)
            m.node_tree.links.new(e.outputs[0], m.node_tree.nodes.new("ShaderNodeOutputMaterial").inputs[0])
            inks[colour] = m
        return inks[colour]

    if grid:
        step, colour = grid
        strokes = [((x * step, 0), (x * step, h / w), 0.0012, colour) for x in range(int(1 / step) + 1)] + [
            ((0, y * step), (1, y * step), 0.0012, colour) for y in range(int(h / w / step) + 1)
        ] + strokes
    by = {}
    for a, b, width, colour in strokes:
        by.setdefault(colour, []).append((Vector(a), Vector(b), width))
    height = 0
    for colour, lines in by.items():
        bm = bmesh.new()
        height += 0.001
        for a, b, width in lines:
            d = b - a
            if d.length < 1e-6:
                continue
            d = d.normalized() * width / 2
            n = Vector((-d.y, d.x))
            bm.faces.new([bm.verts.new((*p, height)) for p in (a - d - n, b + d - n, b + d + n, a - d + n)])
        mesh = bpy.data.meshes.new("strokes")
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(ink(colour))
        scene.collection.objects.link(bpy.data.objects.new("strokes", mesh))
    font = bpy.data.fonts.load(str(ROOT / "assets/fonts/ChakraPetch-Medium.ttf"), check_existing=True)
    for text, (x, y), high, colour, hand in words:
        letters = [text] if not hand else list(text)
        for c in letters:
            t = bpy.data.curves.new("word", "FONT")
            t.body, t.size, t.font = c, high, font
            t.materials.append(ink(colour))
            o = bpy.data.objects.new("word", t)
            o.location = (x, y + (chance.uniform(-0.06, 0.06) * high if hand else 0), 0.05)
            o.rotation_euler.z = chance.uniform(-0.12, 0.16) if hand else 0
            if hand:
                t.shear = 0.25
            scene.collection.objects.link(o)
            x += high * (0.26 if c in " !it" else 0.47)
    camera = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    camera.data.type, camera.data.ortho_scale = "ORTHO", max(1, h / w)
    camera.location = (0.5, h / w / 2, 1)
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.engine = "CYCLES"
    scene.cycles.samples, scene.cycles.use_denoising = 12, False
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = w, h
    scene.render.filepath = str(WORK / f"{name}.png")
    bpy.ops.render.render(write_still=True, scene=scene.name)
    for o in list(scene.collection.objects):
        bpy.data.objects.remove(o)
    bpy.data.scenes.remove(scene)
    return bpy.data.images.load(str(WORK / f"{name}.png"))


def fitted(lines, x, y, w, h, width, colour):
    points = np.array([p for l in lines for p in l])
    low, high = points.min(0), points.max(0)
    k = min(w / (high[0] - low[0]), h / (high[1] - low[1]))
    off = np.array([x + w / 2, y + h / 2]) - k * (low + high) / 2
    return [(tuple(k * np.array(a) + off), tuple(k * np.array(b) + off), width, colour) for a, b in lines]


def drawings():
    chalk, faint, ochre = (0.62, 0.72, 0.80), (0.055, 0.13, 0.24), (0.95, 0.62, 0.20)
    ground = (0.012, 0.050, 0.120)
    side = turn(z=90)
    front = Matrix.Identity(4)

    def arrow(a, b, colour, width=0.005):
        a, b = Vector(a), Vector(b)
        d = (b - a).normalized() * 0.035
        n = Vector((-d.y, d.x)) * 0.5
        return [(tuple(a), tuple(b), width, colour), (tuple(b), tuple(b - d + n), width, colour), (tuple(b), tuple(b - d - n), width, colour)]

    def loop(x, y, a, b, colour, width=0.006):
        p = [(x + a * math.cos(t / 20 * math.tau) * (1 + 0.004 * t), y + b * math.sin(t / 20 * math.tau)) for t in range(23)]
        return [(q, r, width, colour) for q, r in zip(p, p[1:])]

    def frame(h):
        m = 0.025
        c = [(m, m), (1 - m, m), (1 - m, h - m), (m, h - m)]
        return [(p, q, 0.004, chalk) for p, q in zip(c, c[1:] + c[:1])] + [((0.60, 0.11), (1 - m, 0.11), 0.003, chalk), ((0.60, m), (0.60, 0.11), 0.003, chalk)]

    rail = edges("railgun", ["barrels_until_4_level_3", "head", "level_3", "railgun"], side)
    drawing_a = fitted(rail, 0.08, 0.20, 0.84, 0.34, 0.0032, chalk)
    sheets = {
        "sheet_a": drawing("sheet_a", (900, 640), ground, frame(0.71) + drawing_a + loop(0.70, 0.45, 0.13, 0.07, ochre) + arrow((0.56, 0.62), (0.66, 0.53), ochre), [
            ("RAILGUN Mk 3", (0.62, 0.055), 0.042, chalk, False), ("too hot!", (0.30, 0.60), 0.075, ochre, True), ("+ 2 mm", (0.10, 0.10), 0.06, chalk, True)], (0.05, faint)),
        "sheet_b": drawing("sheet_b", (640, 900), ground, frame(1.4) + fitted(edges("tesla", ["until_4_level_3", "tesla"], front, 0.03), 0.12, 0.45, 0.76, 0.70, 0.0040, chalk)
            + arrow((0.30, 0.34), (0.42, 0.52), ochre, 0.008) + loop(0.5, 0.98, 0.17, 0.13, ochre, 0.008), [
            ("TESLA", (0.64, 0.05), 0.07, chalk, False), ("more turns", (0.10, 0.27), 0.10, ochre, True), ("ask Tally", (0.12, 0.13), 0.075, chalk, True)], (0.07, faint)),
        "sheet_c": drawing("sheet_c", (640, 800), (0.42, 0.37, 0.27), frame(1.25)[4:] + fitted(edges("pulse", ["barrels_until_4_level_3", "head", "pulse", "level_3"], front, 0.03), 0.15, 0.40, 0.7, 0.6, 0.0042, (0.03, 0.03, 0.05))
            + loop(0.5, 0.93, 0.13, 0.09, (0.45, 0.03, 0.01), 0.010), [("why does", (0.07, 1.10), 0.10, (0.45, 0.03, 0.01), True), ("it hum?", (0.14, 0.24), 0.10, (0.45, 0.03, 0.01), True)]),
    }
    cyan, dim, warm = (0.10, 0.72, 0.95), (0.012, 0.10, 0.15), (1.0, 0.40, 0.05)
    wave = [(0.05 + 0.9 * i / 60, 0.62 + 0.10 * math.sin(i * 0.55) * math.exp(-((i - 28) / 16) ** 2) + 0.02 * math.sin(i * 1.9)) for i in range(61)]
    load = [(0.05 + 0.9 * i / 12, 0.38 + 0.05 * math.sin(i * 0.9) + 0.008 * i) for i in range(13)]
    bars = [((0.08 + 0.05 * i, 0.06), (0.08 + 0.05 * i, 0.09 + 0.14 * abs(math.sin(i * 1.7 + 1))), 0.028, cyan if i % 5 else warm) for i in range(9)]
    screen = [(a, b, 0.008, cyan) for a, b in zip(wave, wave[1:])] + [(a, b, 0.007, warm) for a, b in zip(load, load[1:])] + bars
    screen += [((0.03, 0.80), (0.97, 0.80), 0.005, cyan)]
    sheets["screen_a"] = drawing("screen_a", (800, 700), (0.002, 0.018, 0.028), screen, [
        ("COIL 3", (0.05, 0.815), 0.05, cyan, False), ("98%", (0.80, 0.815), 0.05, warm, False), ("412 kA", (0.62, 0.17), 0.075, cyan, False), ("HOLD", (0.62, 0.08), 0.065, warm, False)], (0.1, dim))
    lines = [((0.06, 0.9 - 0.07 * i), (0.06 + chance.uniform(0.2, 0.75), 0.9 - 0.07 * i), 0.022, cyan if i not in (3, 8) else warm) for i in range(12)]
    sheets["screen_b"] = drawing("screen_b", (400, 400), (0.002, 0.018, 0.028), lines, [])
    return sheets


# ── the room ──


def plates(x0, x1, z0, z1, y, across, up, material="wall", out=-1, gap=0.012, hole=None):
    """A wall of fitted plates, whose visible side is at `y`."""
    n, k = max(1, round((x1 - x0) / across)), max(1, round((z1 - z0) / up))
    w, h = (x1 - x0) / n, (z1 - z0) / k
    for i in range(n):
        for j in range(k):
            x, z = x0 + (i + 0.5) * w, z0 + (j + 0.5) * h
            deep = 0.03 + 0.012 * ((i * 7 + j * 3) % 3 == 0)
            crate((w - gap, deep, h - gap), (x, y + deep / 2 - 0.0 - (0.012 if deep > 0.03 else 0), z), material)
            for a in (-1, 1):
                for b in (-1, 1):
                    if x > -0.7 and abs(y - 1.9) < 0.1:
                        put(bolt((x + a * (w / 2 - 0.035), y - (0.012 if deep > 0.03 else 0), z + b * (h / 2 - 0.035)), (0, -1, 0), 0.010, 0.006), "steel")


def shell():
    """Walls, floor, ceiling, the door and the hall behind it."""
    # behind the plates everything is closed
    for size, where in (
        ((3.2, 0.1, 3.4), (1.1, 2.03, 1.6)), ((3.2, 0.1, 3.4), (-3.1, 2.03, 1.6)), ((1.4, 0.1, 1.2), (-0.98, 2.03, 2.85)),
        ((0.1, 6.6, 3.4), (2.45, -1.2, 1.6)), ((0.1, 6.6, 3.4), (-2.45, -1.2, 1.6)), ((5.0, 0.1, 3.4), (0, -4.4, 1.6)),
    ):
        crate(size, where, "rib")
    plates(-0.46, 2.40, 0.0, 3.05, 1.92, 0.58, 0.62)
    plates(-2.40, -1.50, 0.0, 3.05, 1.92, 0.45, 0.62)
    plates(-1.50, -0.46, 2.32, 3.05, 1.92, 0.52, 0.62)
    for x in (-2.38, 2.38):
        for i in range(8):
            for j in range(4):
                crate((0.04, 0.74, 0.74), (x, -3.9 + i * 0.76, 0.40 + j * 0.76), "wall")
    # the floor: a grid of plates; the ceiling with beams and pipes
    for i in range(8):
        for j in range(10):
            crate((0.60, 0.60, 0.04), (-2.13 + i * 0.61, -4.0 + j * 0.61, -0.02), "floor")
    crate((5.0, 6.6, 0.1), (0, -1.2, 3.12), "rib")
    for y in (-2.6, -1.2, 0.2, 1.3):
        crate((4.9, 0.16, 0.20), (0, y, 2.97), "rib")
    for x, r, m in ((-0.25, 0.05, "copper"), (-0.12, 0.035, "iron"), (0.85, 0.07, "rib"), (1.05, 0.04, "orange")):
        rod((x, -4.2, 2.80), (x, 1.95, 2.80), r, m, 12)
    # the door: a heavy frame with cut corners, light in its edge
    x0, x1, z1 = -1.46, -0.50, 2.26
    for outer, inner, y0, y1, material in ((0.10, 0.0, 1.80, 2.16, "rib"), (0.135, 0.075, 1.77, 1.86, "orange")):
        bm = bmesh.new()

        def outline(grow):
            c = 0.20
            return [(x0 - grow, 0), (x0 - grow, z1 - c + grow * 0.4), (x0 + c - grow * 0.4, z1 + grow), (x1 - c + grow * 0.4, z1 + grow), (x1 + grow, z1 - c + grow * 0.4), (x1 + grow, 0)]

        big, small = outline(outer), outline(inner)
        rows = [[bm.verts.new((x, y, z)) for x, z in line] for line, y in ((big, y0), (small, y0), (small, y1), (big, y1))]
        for a, b in zip(rows, rows[1:] + rows[:1]):
            for i in range(5):
                bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
        put(bm, material)
    for x in (x0 - 0.02, x1 + 0.02):
        crate((0.012, 0.016, 1.50), (x + (0.045 if x > -1 else -0.045), 1.795, 1.10), "cyan")
    for i in range(9):  # yellow and black at the sides of the way through
        for x in (x0 + 0.004, x1 - 0.004):
            bm = box((0.008, 0.16, 0.055))
            bm.transform(turn(x=35))
            put(bm, "yellow", at(x, 1.98, 0.2 + i * 0.16))
    hall()


def hall():
    """What is seen through the door: a hangar with a tower at its true size, and the furnace with its fan."""
    crate((9.0, 10.0, 0.1), (-3.2, 7.0, -0.05), "floor")
    crate((9.0, 10.0, 0.1), (-3.2, 7.0, 4.05), "rib")
    crate((0.1, 10.0, 4.2), (0.35, 7.0, 2.0), "rib")
    crate((0.1, 10.0, 4.2), (-7.2, 7.0, 2.0), "rib")
    # the far wall has a round hole with fire behind it
    for size, where in (((3.6, 0.2, 4.2), (-5.55, 11.0, 2.0)), ((2.6, 0.2, 4.2), (-0.75, 11.0, 2.0)), ((1.7, 0.2, 0.75), (-2.9, 11.0, 0.32)), ((1.7, 0.2, 1.7), (-2.9, 11.0, 3.2))):
        crate(size, where, "wall")
    middle = at(-2.9, 10.88, 1.50) @ turn(x=90)
    ring(middle, 0.86, 0.13, "iron", 28, 8)
    ring(middle @ at(0, 0, 0.12), 0.80, 0.03, "orange", 28, 6)
    put(rings([(0, 0.95), (0.02, 0.95)], 28), "flames", at(-2.9, 11.5, 1.50) @ turn(x=90))
    for i in range(-3, 4):  # a grating before it
        z = i * 0.23
        half = math.sqrt(0.86**2 - z * z)
        rod((-2.9 - half, 11.32, 1.5 + z), (-2.9 + half, 11.32, 1.5 + z), 0.014, "iron", 6)
    hub = at(-2.9, 11.0, 1.50) @ turn(x=90)
    put(rings([(-0.06, 0.17), (0.10, 0.15), (0.14, 0.08)], 14), "iron", hub.copy(), smooth=True, part="fan")
    for i in range(5):
        bm = bmesh.new()
        a = [bm.verts.new(v) for v in ((-0.07, 0.12, 0.03), (0.07, 0.12, -0.03), (0.27, 0.77, -0.06), (-0.10, 0.80, 0.06))]
        bm.faces.new(a)
        bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=0.012)
        put(bm, "iron", hub @ turn(z=72 * i), part="fan")
    hinges["fan"] = (hub.translation.copy(), None)
    # columns, a gallery, lamps in the ceiling
    for y in (4.2, 6.6, 9.0):
        for x in (-4.6, -0.55):
            crate((0.22, 0.26, 4.0), (x, y, 2.0), "rib")
            crate((0.05, 0.02, 1.7), (x + (0.0), y - 0.14, 1.5), "cyan" if y != 6.6 else "amber")
        crate((8.6, 0.22, 0.26), (-3.2, y, 3.55), "rib")
        for x in (-3.4, -1.7):
            crate((0.9, 0.10, 0.05), (x, y - 0.3, 3.38), "pale")
    for z in (2.62, 2.42, 2.22):
        rod((-6.9, 9.6, z), (0.2, 9.6, z), 0.022, "yellow" if z > 2.6 else "iron", 6)
    crate((7.4, 1.1, 0.10), (-3.3, 10.2, 2.12), "iron")
    # the tower on a low stand, and what it takes to build one
    round_([(0, 0.95), (0.16, 0.95), (0.20, 0.88)], (-1.72, 5.2, 0), "iron", 24)
    ring((-1.72, 5.2, 0.17), 0.93, 0.02, "yellow", 24, 4)
    piece("railgun", ["railgun", "head", "level_2", "level_3", "barrels_until_4_level_3"], at(-1.72, 5.2, 0.20) @ turn(z=-140), 1.45, "foot")
    for x, y, z, s in ((-2.9, 6.6, 0.3, 0.6), (-3.05, 6.5, 0.75, 0.32), (-2.55, 7.4, 0.25, 0.5), (-1.0, 6.9, 0.35, 0.7)):
        crate((s, s, s if z > 0.6 else z * 2), at(x, y, z) @ turn(z=12 * x), "orange" if s < 0.55 else "rib")


def wall():
    """The wall behind him: guns on rails, a shelf, drawings, the fuse box."""
    y = 1.90
    # rails with hooks
    for z in (2.54, 2.24, 1.96):
        crate((2.24, 0.035, 0.045), (1.27, y - 0.02, z), "steel")
        crate((2.20, 0.02, 0.018), (1.27, y - 0.036, z), "rubber")

    def hook(x, z):
        rod((x, y - 0.02, z), (x, y - 0.13, z - 0.005), 0.008, "orange", 6)
        rod((x, y - 0.13, z - 0.005), (x, y - 0.14, z + 0.03), 0.008, "orange", 6)

    flat, back = turn(z=-90), turn(z=90)  # what points along +y now points to +x, or to -x
    piece("railgun", ["barrels_until_4_level_3"], at(0.42, y - 0.13, 2.17) @ back, 1.0)
    piece("railgun", ["barrels_until_2"], at(0.62, y - 0.12, 2.47) @ back, 0.80)
    piece("pulse", ["form_0_spin"], at(0.50, y - 0.13, 1.89) @ flat, 0.86)
    piece("laser", ["barrels_form_2"], at(1.10, y - 0.16, 1.90) @ flat @ turn(y=20), 0.55)
    for x, z in ((0.40, 2.42), (0.84, 2.42), (0.22, 2.10), (0.74, 2.10), (0.38, 1.82), (0.63, 1.82)):
        hook(x, z)
    # the shelf with the coil's head, a radio and a plant in a shell case
    s = 1.30
    crate((1.75, 0.30, 0.03), (1.08, y - 0.15, s), "iron")
    crate((1.75, 0.012, 0.05), (1.08, y - 0.305, s + 0.005), "orange")
    for x in (0.24, 0.98, 1.86):
        put(profile([(0, 0), (-0.26, 0), (0, -0.2)], 0.02), "iron", at(x, y, s - 0.015))
    piece("tesla", ["until_2"], at(0.42, y - 0.17, s + 0.015), 0.62, "foot")
    plant((0.66, y - 0.16, s + 0.015))
    radio((0.93, y - 0.16, s + 0.015))
    piece("cryo", ["spin_until_2"], at(1.22, y - 0.14, s + 0.12) @ turn(x=70), 0.6)
    for i in range(3):
        piece("mortar", ["barrels_until_2"], at(1.42 + 0.14 * i, y - 0.15, s + 0.015) @ turn(x=90), 0.4, "foot")
    # under it the rockets stand in their rack, and the cable
    for z in (0.84, 1.02):
        crate((0.62, 0.17, 0.02), (0.52, y - 0.12, z), "orange")
    crate((0.62, 0.18, 0.03), (0.52, y - 0.12, 0.68), "iron")
    for i in range(5):
        piece("rockets", ["tube_0"], at(0.28 + 0.12 * i, y - 0.12, 0.70) @ turn(x=90), 1.15, "foot")
    for x, m, z in ((1.05, "orange", 0.98), (1.36, "copper", 0.98), (1.05, "blue", 0.62), (1.36, "rubber", 0.62)):
        spool((x, y - 0.14, z), m)
    rod((0.92, y - 0.14, 0.98), (1.52, y - 0.14, 0.98), 0.012, "steel")
    rod((0.92, y - 0.14, 0.62), (1.52, y - 0.14, 0.62), 0.012, "steel")
    # drawings: with tape, a little curled
    def curl(u, v):
        return -0.016 * (2 * v - 1) ** 4 * (1 if v < 0.5 else 0.3) - 0.008 * (2 * u - 1) ** 4

    sheet(0.50, 0.355, at(-0.10, y - 0.022, 2.44) @ turn(y=2), "sheet_a", (5, 4), curl)
    sheet(0.25, 0.35, at(0.115, y - 0.026, 1.80) @ turn(y=-3), "sheet_b", (4, 5), curl)
    sheet(0.18, 0.225, at(-0.095, y - 0.030, 1.86) @ turn(y=4), "sheet_c", (4, 4), curl)
    for x, z in ((-0.33, 2.62), (0.13, 2.61), (0.02, 1.965), (0.225, 1.975), (-0.095, 1.970)):
        crate((0.05, 0.004, 0.022), at(x, y - 0.045, z) @ turn(y=chance.uniform(-20, 20)), "yellow")
    # the fuse box, open
    fx, fz = -0.315, 2.02
    crate((0.26, 0.09, 0.36), (fx, y - 0.045, fz), "rib")
    crate((0.22, 0.02, 0.32), (fx, y - 0.088, fz), "cream")
    for j in range(3):
        crate((0.19, 0.012, 0.012), (fx, y - 0.100, fz + 0.10 - 0.085 * j), "steel")
        for i in range(5):
            crate((0.026, 0.03, 0.05), (fx - 0.076 + 0.038 * i, y - 0.110, fz + 0.10 - 0.085 * j), "rubber" if (i * 3 + j) % 4 else "red")
            crate((0.012, 0.012, 0.012), (fx - 0.076 + 0.038 * i, y - 0.128, fz + 0.112 - 0.085 * j), "green" if (i + 2 * j) % 5 else "amber")
    crate((0.24, 0.012, 0.35), at(fx - 0.13, y - 0.10, fz) @ turn(z=-112) @ at(-0.12, 0, 0), "orange")
    for i, m in enumerate(("red", "rubber", "yellow", "blue")):
        x = fx - 0.07 + 0.045 * i
        hose([(x, y - 0.11, fz - 0.12), (x + 0.01, y - 0.15, fz - 0.20 - 0.02 * i), (x + 0.05, y - 0.09, fz - 0.32), (x + 0.02 + 0.03 * i, y - 0.03, fz - 0.55), (x + 0.03 * i, y - 0.03, fz - 0.95)], 0.007, m)
    # pipes and cables along the wall
    for i, (x, r, m) in enumerate(((-0.455, 0.018, "copper"), (0.262, 0.014, "rib"))):
        rod((x, y - 0.03, 0.0), (x, y - 0.03, 2.9 if i == 0 else 1.7), r, m, 10)
        for z in (0.9, 1.85, 2.6):
            if i == 0 or z < 1.7:
                crate((r * 3.2, 0.04, 0.03), (x, y - 0.025, z), "steel")
    # further to the right, for wider screens: tools on their board
    tools(1.55, 1.98, y)
    # and to the left of the door
    crate((0.52, 0.10, 0.42), (-1.92, y - 0.08, 1.62), "rib")
    sheet(0.46, 0.36, (-1.92, y - 0.135, 1.62), "screen_a")
    crate((0.50, 0.30, 0.9), (-1.95, y - 0.15, 0.45), "orange")
    for j in range(4):
        crate((0.44, 0.02, 0.19), (-1.95, y - 0.31, 0.14 + 0.21 * j), "iron")
        crate((0.14, 0.03, 0.02), (-1.95, y - 0.33, 0.17 + 0.21 * j), "steel")
    # the lamp over the rails
    crate((1.10, 0.10, 0.05), (0.72, y - 0.26, 2.74), "iron")
    crate((1.02, 0.05, 0.012), (0.72, y - 0.27, 2.712), "tube")


def plant(where):
    x, y, z = where
    w = at(x, y, z)
    round_([(0, 0.052), (0.008, 0.052), (0.014, 0.045), (0.018, 0.049), (0.115, 0.047), (0.118, 0.050), (0.124, 0.050)], w, "brass", 18)
    round_([(0.10, 0.046), (0.1255, 0.044)], w, "soil", 14)
    for i in range(15):
        a = i * 2.4
        long = 0.13 + 0.09 * chance.random()
        lean = 0.25 + 0.85 * (i / 15)
        bm = bmesh.new()
        rows = []
        for k in range(5):
            t = k / 4
            bend = lean * (0.5 + 0.9 * t)
            r, h = long * t * math.sin(bend), long * t * math.cos(bend)
            wide = 0.019 * math.sin(math.pi * min(1, 0.18 + 0.82 * t)) + 0.002
            rows.append([bm.verts.new((r, s * wide, h + abs(s) * 0.006)) for s in (-1, 0, 1)])
        for p, q in zip(rows, rows[1:]):
            for k in range(2):
                bm.faces.new((p[k], p[k + 1], q[k + 1], q[k]))
        put(bm, "leaf", w @ at(0, 0, 0.12) @ turn(z=math.degrees(a)) @ at(0.008, 0, 0), smooth=True)


def radio(where):
    w = at(*where)
    crate((0.24, 0.085, 0.14), w @ at(0, 0, 0.07), "red")
    crate((0.22, 0.01, 0.12), w @ at(0, -0.044, 0.07), "cream")
    round_([(0, 0.044), (0.008, 0.042)], w @ at(-0.055, -0.049, 0.065) @ turn(x=90), "rubber", 18)
    ring(w @ at(-0.055, -0.052, 0.065) @ turn(x=90), 0.044, 0.004, "steel", 18, 5)
    crate((0.085, 0.006, 0.028), w @ at(0.055, -0.050, 0.095), "amber")
    for i in (0, 1):
        round_([(0, 0.014), (0.012, 0.012)], w @ at(0.032 + 0.045 * i, -0.049, 0.040) @ turn(x=90), "steel", 10)
    rod((*(w @ Vector((0.10, 0.02, 0.14))),), (*(w @ Vector((0.17, 0.02, 0.36))),), 0.0022, "steel", 5)
    ring(w @ at(0, 0, 0.14) @ turn(x=90), 0.075, 0.005, "steel", 16, 5)


def spool(where, material):
    w = at(*where) @ turn(y=90)
    for z in (-0.065, 0.055):
        round_([(z, 0.125), (z + 0.010, 0.125)], w, "wood" if material != "blue" else "cream", 20)
    round_([(-0.056, 0.098), (-0.03, 0.104), (0.0, 0.100), (0.03, 0.105), (0.056, 0.098)], w, material, 20)


def wrench(where, long, material="steel"):
    bm = profile([(-0.010, 0), (0.010, 0), (0.012, long), (0.026, long + 0.02), (0.024, long + 0.05), (0.010, long + 0.055), (0.008, long + 0.030), (-0.008, long + 0.030), (-0.010, long + 0.055), (-0.024, long + 0.05), (-0.026, long + 0.02), (-0.012, long)], 0.010)
    put(bm, material, where @ turn(z=90))


def driver(where, long, material):
    round_([(0, 0.010), (0.01, 0.014), (0.07, 0.013), (0.085, 0.008)], where, material, 10)
    round_([(0.085, 0.0035), (0.085 + long, 0.003)], where, "steel", 6)


def hammer(where):
    rod(where @ Vector((0, 0, 0)), where @ Vector((0, 0, 0.24)), 0.011, "wood", 8)
    rod(where @ Vector((-0.05, 0, 0.25)), where @ Vector((0.05, 0, 0.25)), 0.019, "iron", 10)


def tools(x, z, y):
    crate((0.80, 0.025, 0.66), (x + 0.38, y - 0.013, z), "wood")
    for i in range(4):
        wrench(at(x + 0.10 + 0.07 * i, y - 0.035, z + 0.02 - 0.012 * i), 0.13 + 0.02 * i)
    hammer(at(x + 0.46, y - 0.045, z))
    for i, m in enumerate(("red", "yellow", "blue", "orange")):
        driver(at(x + 0.56 + 0.05 * i, y - 0.04, z + 0.24) @ turn(x=180), 0.08 + 0.02 * i, m)
    for i in range(3):
        ring(at(x + 0.18 + 0.18 * i, y - 0.04, z - 0.18) @ turn(x=90), 0.06, 0.012, ("orange", "rubber", "blue")[i], 18, 6)


def bench():
    w, d = 2.5, 0.78
    y0 = -0.66
    for i in range(6):  # the top: planks with an iron edge
        crate((w, d / 6 - 0.003, 0.055), (0, y0 - d / 2 + (i + 0.5) * d / 6, TOP - 0.0275), "wood")
    for y in (y0 - d / 2 - 0.006, y0 + d / 2 + 0.006):
        crate((w + 0.02, 0.012, 0.075), (0, y, TOP - 0.036), "iron")
    for x in (-1.12, -0.42, 0.42, 1.12):
        for y in (y0 - 0.30, y0 + 0.30):
            crate((0.09, 0.09, 0.90), (x, y, 0.45), "rib")
    crate((2.3, 0.05, 0.10), (0, y0 - 0.30, 0.20), "rib")
    for x in (-0.77, 0.77):  # drawers
        crate((0.60, 0.62, 0.52), (x, y0, 0.64), "orange")
        for j in range(3):
            crate((0.56, 0.02, 0.15), (x, y0 - 0.315, 0.46 + 0.165 * j), "iron")
            rod((x - 0.1, y0 - 0.35, 0.48 + 0.165 * j), (x + 0.1, y0 - 0.35, 0.48 + 0.165 * j), 0.008, "steel", 6)
    crate((0.62, 0.03, 0.34), (0, y0 - 0.28, 0.74), "rib")
    crate((0.5, 0.02, 0.05), (0, y0 - 0.298, 0.86), "yellow")

    # the turntable: a foot, a drum with holes, brass with marks, a steel plate, light between them
    x, y, z = TABLE
    z -= 0.075
    round_([(-0.060, 0.285), (-0.046, 0.285), (-0.036, 0.215), (0.012, 0.205), (0.022, 0.230), (0.030, 0.230)], (x, y, z), "iron", 40, bare=True)
    for i in range(12):
        crate((0.014, 0.030, 0.046), at(x, y, z - 0.012) @ turn(z=30 * i + 15) @ at(0, 0.218, 0), "orange" if i % 3 == 0 else "iron")
    for i in range(12):
        put(bolt(Vector((x + 0.268 * math.cos(i * math.tau / 12), y + 0.268 * math.sin(i * math.tau / 12), z - 0.045)), (0, 0, 1), 0.008, 0.007), "steel")
    round_([(0.030, 0.228), (0.036, 0.228)], (x, y, z), "cyan", 40, bare=True)
    table = at(x, y, z)
    round_([(0.036, 0.232), (0.040, 0.262), (0.062, 0.262), (0.068, 0.255), (0.068, 0.222)], table, "brass", 48, "turntable", bare=True)
    round_([(0.060, 0.226), (0.072, 0.222), (0.075, 0.216)], table, "steel", 48, "turntable")
    for i in range(48):
        long = 0.022 if i % 4 == 0 else 0.012
        crate((0.0028, long, 0.0016), table @ turn(z=i * 7.5) @ at(0, 0.247 - long / 2 + 0.006, 0.0684), "rubber", "turntable")
    for i in range(24):
        crate((0.012, 0.004, 0.010), table @ turn(z=i * 15) @ at(0, 0.262, 0.051), "rubber", "turntable")
    for r in (0.085, 0.150):
        ring(table @ at(0, 0, 0.0745), r, 0.0022, "rubber", 36, 4, "turntable")
    for i in range(3):  # clamps: a slide, a jaw with a screw
        c = table @ turn(z=60 + 120 * i)
        crate((0.052, 0.085, 0.016), c @ at(0, 0.232, 0.080), "iron", "turntable")
        put(profile([(0.030, 0), (-0.018, 0), (-0.026, 0.040), (-0.012, 0.050), (0.012, 0.032), (0.030, 0.012)], 0.034), "orange", c @ at(0, 0.232, 0.087), part="turntable")
        rod(c @ Vector((0, 0.250, 0.105)), c @ Vector((0, 0.300, 0.112)), 0.006, "steel", 8, "turntable")
        rod(c @ Vector((-0.022, 0.300, 0.112)), c @ Vector((0.022, 0.300, 0.112)), 0.004, "steel", 6, "turntable")
    hinges["turntable"] = (Vector(TABLE), None)

    # what lies about
    mug((-0.30, -0.93, TOP))
    for i, (m, a, s) in enumerate((("blue", 8, (0.20, 0.27)), ("cream", -5, (0.19, 0.26)), ("red", 14, (0.17, 0.24)))):
        crate((s[0], s[1], 0.022), at(-0.60, -0.50, TOP + 0.012 + 0.024 * i) @ turn(z=a), m)
        crate((s[0] - 0.008, s[1] - 0.008, 0.017), at(-0.603, -0.503, TOP + 0.012 + 0.024 * i) @ turn(z=a), "paper")
    wrench(at(0.18, -0.98, TOP + 0.006) @ turn(x=90, z=70) , 0.17)
    driver(at(-0.10, -0.99, TOP + 0.014) @ turn(x=90, z=105), 0.10, "red")
    for i in range(3):
        piece("rockets", ["tube_0"], at(0.66 + 0.09 * i, -0.86, TOP + 0.055) @ turn(z=8 - 6 * i), 0.75)
    piece("pulse", ["form_0_spin"], at(0.36, -0.86, TOP + 0.075) @ turn(z=125), 0.52)
    for i in range(9):
        put(bolt((0.02 + 0.03 * chance.random() * i - 0.2, -0.99 + 0.06 * chance.random(), TOP + 0.006), (0, 0, 1), 0.010, 0.008), "brass")
    # the holograph: a disc with a ring of light
    hx, hy = HOLO
    round_([(0, 0.088), (0.020, 0.088), (0.028, 0.074), (0.030, 0.060)], (hx, hy, TOP), "iron", 28)
    round_([(0.030, 0.056), (0.033, 0.050)], (hx, hy, TOP), "cyan", 28)
    round_([(0.030, 0.040), (0.036, 0.030)], (hx, hy, TOP), "rubber", 20)
    hose([(hx - 0.06, hy + 0.05, TOP + 0.01), (hx - 0.16, hy + 0.12, TOP + 0.008), (hx - 0.20, hy + 0.26, TOP + 0.01), (hx - 0.18, hy + 0.36, TOP - 0.05), (hx - 0.18, hy + 0.37, TOP - 0.4)], 0.006, "rubber")


HOLO = (-0.345, -0.50)


def mug(where):
    w = at(*where)
    round_([(0, 0.034), (0.004, 0.038), (0.092, 0.040), (0.096, 0.040), (0.096, 0.035), (0.080, 0.035)], w, "cream", 20)
    round_([(0.079, 0.0352), (0.080, 0.0350)], w, "coffee", 16)
    put(cable([(0.038, 0, 0.078), (0.062, 0, 0.076), (0.070, 0, 0.052), (0.058, 0, 0.026), (0.037, 0, 0.022)], 0.006, 6, 4), "cream", w @ turn(z=-160), smooth=True)
    round_([(0.030, 0.0405), (0.050, 0.0408)], w, "orange", 20)


def arm():
    """The robot arm: its foot on the bench, then two limbs and a hand, each turning on the one before."""
    foot = Vector((0.47, -0.40, TOP))
    shoulder = foot + Vector((0, 0, 0.17))
    elbow = Vector((0.52, -0.43, 1.50))
    wrist = Vector((0.29, -0.55, 1.475))
    tip = Vector((0.205, -0.60, 1.345))
    round_([(0, 0.095), (0.014, 0.095), (0.020, 0.080), (0.055, 0.074), (0.060, 0.080), (0.070, 0.080)], foot, "iron", 24)
    round_([(0.055, 0.0755), (0.059, 0.0755)], foot, "amber", 24)
    for i in range(6):
        put(bolt(foot + Vector((0.086 * math.cos(i * 1.05), 0.086 * math.sin(i * 1.05), 0.016)), (0, 0, 1), 0.008, 0.006), "steel")
    across = ((elbow - shoulder).normalized().cross((wrist - elbow).normalized())).normalized()

    def joint(p, r, wide, part, material="iron"):
        rod(p - across * wide, p + across * wide, r, material, 18, part)
        rod(p - across * (wide + 0.007), p + across * (wide + 0.007), r * 0.62, "steel", 14, part)

    def limb(a, b, r1, r2, part, material="orange"):
        d = (b - a).normalized()
        n = d.cross(across)
        bm = bmesh.new()
        rows = []
        for p, r in ((a + d * 0.01, r1), (a + d * 0.07, r1 * 1.05), (b - d * 0.09, r2), (b - d * 0.01, r2 * 1.05)):
            rows.append([bm.verts.new(p + n * r * u + across * r * 0.62 * v) for u, v in ((-1, -0.55), (-0.55, -1), (0.55, -1), (1, -0.55), (1, 0.55), (0.55, 1), (-0.55, 1), (-1, 0.55))])
        for p, q in zip(rows, rows[1:]):
            for i in range(8):
                bm.faces.new((p[i], p[(i + 1) % 8], q[(i + 1) % 8], q[i]))
        bm.faces.new(rows[0])
        bm.faces.new(rows[-1])
        put(bm, material, part=part)

    rod(foot + Vector((0, 0, 0.07)), shoulder + Vector((0, 0, -0.01)), 0.058, "yellow", 18, "arm_1", 0.050)
    joint(shoulder, 0.052, 0.050, "arm_1")
    limb(shoulder, elbow, 0.046, 0.034, "arm_1", "yellow")
    d = (elbow - shoulder).normalized()
    n = d.cross(across)
    rod(shoulder + d * 0.05 - n * 0.055, shoulder + d * 0.17 - n * 0.047, 0.013, "iron", 10, "arm_1")
    rod(shoulder + d * 0.17 - n * 0.047, shoulder + d * 0.27 - n * 0.040, 0.006, "steel", 8, "arm_1")
    joint(elbow, 0.041, 0.038, "arm_2")
    limb(elbow, wrist, 0.034, 0.022, "arm_2", "cream")
    for k in (0.45, 0.52):
        p = elbow.lerp(wrist, k)
        d2 = (wrist - elbow).normalized()
        put(rings([(0, 0.031), (0.012, 0.031)], 12), "rubber", at(*p) @ d2.to_track_quat("Z", "Y").to_matrix().to_4x4(), smooth=True, part="arm_2")
    joint(wrist, 0.026, 0.026, "arm_3")
    d3 = (tip - wrist).normalized()

    def along(k):
        return wrist + d3 * k

    rod(along(0.0), along(0.055), 0.019, "iron", 14, "arm_3")
    rod(along(0.055), along(0.075), 0.024, "brass", 14, "arm_3", 0.021)
    rod(along(0.075), along(0.115), 0.013, "copper", 12, "arm_3", 0.010)
    rod(along(0.115), along((tip - wrist).length), 0.007, "steel", 10, "arm_3", 0.003)
    rod(along((tip - wrist).length - 0.004), along((tip - wrist).length + 0.003), 0.0032, "hot", 6, "arm_3")
    ring(at(*along(0.072)) @ d3.to_track_quat("Z", "Y").to_matrix().to_4x4(), 0.0235, 0.003, "cyan", 16, 4, "arm_3")
    put(cable([shoulder + Vector((0.05, 0.05, 0)), shoulder.lerp(elbow, 0.45) + Vector((0.075, 0.05, 0)), elbow + Vector((0.055, 0.03, 0.0))], 0.007, 6, 5), "rubber", smooth=True, part="arm_1")
    put(cable([elbow + Vector((0.03, 0.03, 0.03)), elbow.lerp(wrist, 0.5) + Vector((0.0, 0.02, 0.075)), wrist + Vector((-0.01, 0.0, 0.035)), along(0.05) + Vector((-0.018, 0, 0.012))], 0.005, 6, 5), "red", smooth=True, part="arm_2")
    hinges["arm_1"] = (shoulder - Vector((0, 0, 0.10)), None)
    hinges["arm_2"] = (elbow, "arm_1")
    hinges["arm_3"] = (wrist, "arm_2")
    return tip


def drones():
    """Drone hulls hanging from a rail under the ceiling."""
    y, z = 0.95, 2.62
    crate((3.6, 0.05, 0.06), (0.2, y, z), "steel")
    crate((3.6, 0.09, 0.012), (0.2, y, z - 0.035), "iron")
    for x in (-1.2, 0.3, 1.6):
        rod((x, y, z), (x, y, 3.05), 0.012, "iron", 8)
    whole = ["drone", "barrels", "spin_0", "spin_1", "spin_2", "spin_3"]
    for i, (x, long, which, tip) in enumerate(((-0.76, 0.46, whole, (58, 0, 22)), (-0.36, 0.36, whole[:2], (68, 8, -20)), (0.98, 0.32, whole, (65, 0, 15)))):
        name = "hang" if i < 2 else None
        rod((x, y, z - 0.02), (x, y, z - long), 0.0035, "steel", 5, name)
        crate((0.05, 0.05, 0.05), (x, y, z - 0.055), "orange", name)
        piece("drone", which, at(x, y - 0.02, z - long - 0.10) @ turn(*tip), 1.0, part=name)
    hinges["hang"] = (Vector((-0.6, y, z)), None)


def lamp():
    """The work lamp over the bench."""
    where = at(*LAMP) @ turn(x=-6, y=10)
    round_([(0.0, 0.150), (0.012, 0.152), (0.075, 0.090), (0.120, 0.055), (0.165, 0.050), (0.175, 0.030)], where, "orange", 28)
    round_([(0.004, 0.140), (0.006, 0.05)], where, "cream", 28)
    put(dome((0.055, 0.055, 0.04), (0, 0, 0), -0.1, (14, 8)), "bulb", where @ at(0, 0, 0.01) @ turn(x=180), smooth=True)
    ring(where @ at(0, 0, 0.004), 0.150, 0.006, "steel", 28, 5)
    top = where @ Vector((0, 0, 0.17))
    rod(top, (top.x - 0.01, top.y, 3.05), 0.010, "iron", 8)
    hose([top + Vector((0.01, 0, 0)), top + Vector((0.05, 0.02, 0.15)), top + Vector((0.02, 0.01, 0.32)), top + Vector((0.03, 0.02, 0.9))], 0.005, "rubber")


LAMP = (0.36, -0.12, 2.12)


def light(kind, where, towards, energy, colour, size=0.1, wide=None):
    data = bpy.data.lights.new("light", kind)
    data.energy, data.color = energy, colour
    if kind == "AREA":
        data.size = size
        if wide:
            data.shape, data.size_y = "RECTANGLE", wide
    else:
        data.shadow_soft_size = size
    if kind == "SPOT":
        data.spot_size, data.spot_blend = math.radians(wide), 0.6
    o = bpy.data.objects.new("light", data)
    bpy.context.collection.objects.link(o)
    o.location = where
    o.rotation_euler = (Vector(towards) - Vector(where)).to_track_quat("-Z", "Y").to_euler()
    return o


def lights():
    warm, cool, ember = (1.0, 0.60, 0.29), (0.32, 0.66, 1.0), (1.0, 0.33, 0.07)
    x, y, z = LAMP
    light("SPOT", (x, y, z - 0.01), (0.02, -0.62, 1.0), 95, warm, 0.05, 105)
    light("AREA", (0.72, 1.63, 2.69), (0.62, 1.95, 1.4), 40, (1.0, 0.66, 0.36), 1.0, 0.06)  # along the rails
    light("SPOT", (-0.05, 1.25, 2.85), (-0.10, 1.95, 1.95), 60, warm, 0.05, 60)  # on the drawings
    light("AREA", (1.7, -2.4, 2.8), (0.1, 0.4, 1.0), 13, (1.0, 0.78, 0.58), 1.2)  # from the rest of the room
    light("POINT", (HOLO[0], HOLO[1], TOP + 0.16), (0, 0, 0), 1.6, (0.10, 0.70, 1.0), 0.09)
    light("AREA", (-0.98, 2.35, 2.2), (-0.6, 0.0, 0.6), 7, cool, 0.7, 0.3)  # comes through the door
    light("SPOT", (0.75, 0.55, 2.3), (0.50, 1.9, 1.25), 50, warm, 0.06, 62)  # on the shelf
    light("SPOT", (-0.1, -0.4, 2.75), (-0.62, 0.95, 2.1), 22, (1.0, 0.75, 0.5), 0.06, 34)  # on the drones
    light("AREA", (0.9, 0.9, 0.9), (0.6, 1.9, 0.9), 3, (0.2, 0.6, 1.0), 0.4)
    # the hall
    light("AREA", (-2.9, 10.7, 1.6), (-1.6, 3.0, 0.9), 300, ember, 1.4)
    for yy in (3.7, 6.2, 8.6):
        light("AREA", (-2.4, yy, 3.3), (-2.4, yy, 0), 38, cool, 2.6, 0.3)
    light("SPOT", (-3.2, 3.6, 3.2), (-1.72, 5.2, 0.8), 170, (0.55, 0.80, 1.0), 0.1, 50)
    world = bpy.data.worlds.new("world")
    bpy.context.scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.010, 0.010, 0.022, 1)


def dummy():
    """Something of his size where he stands. Returns its objects."""
    out = [
        put(dome((0.095, 0.115, 0.135), (0, -0.01, 1.61), -1, (20, 14)), "skin", smooth=True),
        put(dome((0.23, 0.14, 0.33), (0, 0.0, 1.17), -1, (20, 14)), "orange", smooth=True),
        put(dome((0.25, 0.11, 0.09), (0, 0.0, 1.40), -1, (20, 12)), "orange", smooth=True),
        rod((0, 0, 1.40), (0, -0.01, 1.55), 0.06, "skin", 12),
        put(rings([(0, 0.17), (0.5, 0.18), (0.95, 0.19)], 14), "orange", smooth=True),
    ]
    for s in (-1, 1):
        out.append(rod((s * 0.24, 0, 1.40), (s * 0.29, -0.06, 1.14), 0.055, "orange", 10))
        out.append(rod((s * 0.29, -0.06, 1.14), (s * 0.20, -0.33, 1.08), 0.045, "skin", 10))
    return out


def build():
    for name in STUFF:
        stuff(name)
    for name, (colour, strength) in GLOWS.items():
        glow(name, colour, strength)
    flames("flames", (-2.9, 11.5, 1.38), 0.85)
    for name, image in drawings().items():
        pictured(name, image, 2.2 if name.startswith("screen") else 0)
    shell()
    wall()
    bench()
    tip = arm()
    drones()
    lamp()
    lights()
    return tip


# ── the camera ──


def looking(name, where, towards):
    data = bpy.data.cameras.new(name)
    data.sensor_fit = "VERTICAL"
    data.angle = math.radians(45)
    data.clip_start = 0.05
    o = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(o)
    o.location = where
    o.rotation_euler = (towards - where).to_track_quat("-Z", "Y").to_euler()
    return o


def cycles(samples, bounces=8):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    print("on:", kit.use_graphics_card())
    c = scene.cycles
    c.samples, c.use_denoising, c.max_bounces = samples, True, bounces
    c.sample_clamp_indirect = 6
    c.use_adaptive_sampling = False
    c.caustics_reflective = c.caustics_refractive = False


def draft():
    dummy()
    piece("pulse", ["pulse", "head", "head_until_2", "barrels_until_2"], at(*TABLE) @ turn(z=150), SCALE, "foot")
    scene = bpy.context.scene
    cycles(160)
    scene.view_settings.view_transform = "AgX"
    scene.view_settings.look = "AgX - Medium High Contrast"
    scene.render.resolution_x, scene.render.resolution_y = 618, 1372
    for name, (a, b) in (("camera", CAMERA), ("near", NEAR)):
        scene.camera = looking(name, a, b)
        scene.render.filepath = str(WORK / f"draft_{name}.png")
        bpy.ops.render.render(write_still=True)


# ── what is only light: the holograph, haze, and what is out of focus before the camera ──


def painted(name, shape, part=None, ember=False):
    """A mesh of coloured glass without lighting. `shape` is a list of (points, colours with their opacity, faces)."""
    points, colours, faces = [], [], []
    for p, c, f in shape:
        faces += [tuple(len(points) + i for i in face) for face in f]
        points += [tuple(v) for v in p]
        colours += c
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points, [], faces)
    layer = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    layer.data.foreach_set("color", np.array(colours, np.float32).ravel())
    mesh.materials.append(bpy.data.materials["light"])
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    return o


def disc(centre, radius, colour, strength, facing, sides=20, power=2.0, squash=1.0):
    """A soft round shine, turned to a point."""
    m = Matrix.Translation(centre) @ (Vector(facing) - Vector(centre)).to_track_quat("Z", "Y").to_matrix().to_4x4()
    rows = 5
    points, colours, faces = [m @ Vector((0, 0, 0))], [(*colour, strength)], []
    for k in range(1, rows + 1):
        t = k / rows
        for i in range(sides):
            a = i / sides * math.tau
            points.append(m @ Vector((radius * t * math.cos(a), radius * squash * t * math.sin(a), 0)))
            colours.append((*colour, strength * (1 - t) ** power))
    for i in range(sides):
        j = (i + 1) % sides
        faces.append((0, 1 + i, 1 + j))
        for k in range(rows - 1):
            faces.append((1 + k * sides + i, 1 + (k + 1) * sides + i, 1 + (k + 1) * sides + j, 1 + k * sides + j))
    return points, colours, faces


def beam(top, bottom, wide, wider, colour, strength, facing):
    """The light of a lamp in dusty air: a flat cone, soft at its sides and fading downwards."""
    top, bottom = Vector(top), Vector(bottom)
    side = (bottom - top).cross(Vector(facing) - top).normalized()
    n, k = 12, 8
    points, colours, faces = [], [], []
    for j in range(k + 1):
        t = j / k
        for i in range(n + 1):
            u = 2 * i / n - 1
            points.append(top.lerp(bottom, t) + side * u * (wide * (1 - t) + wider * t))
            colours.append((*colour, strength * (1 - u * u) ** 1.6 * (1 - t) ** 1.3 * min(1, 0.4 + t * 5)))
    for j in range(k):
        for i in range(n):
            a = j * (n + 1) + i
            faces.append((a, a + 1, a + n + 2, a + n + 1))
    return points, colours, faces


def blurred(points, wide, colour, facing, opacity=0.97, steps=5, rim=None):
    """Something long and dark, out of focus: soft at both sides. `rim` is the colour of its lit side."""
    way = [v for v in cable_way(points, steps)]
    profile_ = [(-1.0, 0), (-0.55, 0.35), (-0.15, 1), (0.15, 1), (0.5, 0.45), (1.0, 0)]
    out, colours, faces = [], [], []
    n = len(profile_)
    for i, p in enumerate(way):
        along = way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)]
        side = along.cross(Vector(facing) - p).normalized()
        w = wide[0] + (wide[1] - wide[0]) * i / (len(way) - 1)
        for u, o in profile_:
            out.append(p + side * u * w)
            c = rim if rim and u == rim[3] else colour
            colours.append((*c[:3], o * opacity))
    for i in range(len(way) - 1):
        for k in range(n - 1):
            a = i * n + k
            faces.append((a, a + 1, a + n + 1, a + n))
    return out, colours, faces


def cable_way(points, steps):
    p = [Vector(q) for q in points]
    p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for i in range(steps):
            t = i / steps
            yield 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
    yield p[-2]


def wires(name, which, where, colour, strength, thick=0.0008, longest=0.05, fill=0.05):
    """A part of a tower as a drawing of light: its edges, and a breath of colour on its faces."""
    out = []
    for each in which:
        mesh, world = model(name)[each]
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bm.transform(where @ world)
        k = where.to_scale()[0]
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.0008 * k)
        for e in bm.edges:
            if e.calc_length() > longest * k and (len(e.link_faces) != 2 or e.calc_face_angle() > 0.45):
                a, b = (v.co.copy() for v in e.verts)
                q = (b - a).to_track_quat("Z", "Y")
                ring_ = [q @ Vector((thick * math.cos(t), thick * math.sin(t), 0)) for t in (0, 2.094, 4.189)]
                out.append(([a + r for r in ring_] + [b + r for r in ring_], [(*colour, strength)] * 6, [(i, (i + 1) % 3, 3 + (i + 1) % 3, 3 + i) for i in range(3)]))
        if fill:
            bmesh.ops.dissolve_limit(bm, angle_limit=0.2, verts=bm.verts, edges=bm.edges)
            bm.verts.index_update()
            out.append(([v.co.copy() for v in bm.verts], [(*colour, fill)] * len(bm.verts), [tuple(v.index for v in f.verts) for f in bm.faces]))
        bm.free()
    return out


def air():
    """Everything of light and haze. Returns the objects that move."""
    m = bpy.data.materials.new("light")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shade = nodes.new("ShaderNodeVertexColor")
    shade.layer_name = "Color"
    links.new(shade.outputs[0], nodes["Principled BSDF"].inputs["Base Color"])
    links.new(shade.outputs[1], nodes["Principled BSDF"].inputs["Alpha"])
    eye = CAMERA[0]
    warm, ember, cyan = (1.0, 0.62, 0.30), (1.0, 0.30, 0.05), (0.12, 0.78, 1.0)
    x, y, z = LAMP
    painted("haze", [
        disc((-2.85, 10.3, 1.55), 2.0, ember, 0.10, eye, 24, 1.6),
        disc((-1.75, 4.0, 1.9), 1.5, (0.12, 0.30, 0.55), 0.07, eye, 24, 1.4),
        disc((0.42, 1.60, 1.62), 0.34, (0.70, 0.40, 1.0), 0.07, eye, 20, 2.0),
        disc((0.70, 1.45, 2.45), 0.95, warm, 0.03, eye, 20, 1.5, 0.7),
    ])
    painted("beam", [
        beam((x, y, z), (x - 0.16, y - 0.42, 1.0), 0.15, 0.42, warm, 0.09, eye),
        disc((x, y - 0.17, z - 0.02), 0.26, warm, 0.13, eye, 20, 2.0),
    ])
    # the holograph: a tower taken apart, one piece above the other
    hx, hy = HOLO
    k = 0.21
    base = TOP + 0.09
    shape = []
    for which, up in ((["pulse"], 0.0), (["head"], 0.055), (["barrels_until_4_level_3", "head_until_4_level_3"], 0.14)):
        shape += wires("pulse", which, at(0, 0, up) @ Matrix.Scale(k, 4), cyan, 0.85)
    shape.append(([Vector((-0.0008, 0, 0.0)), Vector((0.0008, 0, 0)), Vector((0.0008, 0, 0.36)), Vector((-0.0008, 0, 0.36))], [(*cyan, 0.5)] * 4, [(0, 1, 2, 3)]))
    holo = painted("holo", shape)
    holo.location = (hx, hy, base)
    cone = []
    n = 24
    for r0, r1, h, a in ((0.050, 0.115, 0.10, 0.20), (0.050, 0.095, 0.34, 0.07)):
        p = [Vector((hx + r0 * math.cos(i / n * math.tau), hy + r0 * math.sin(i / n * math.tau), TOP + 0.034)) for i in range(n)]
        p += [Vector((hx + r1 * math.cos(i / n * math.tau), hy + r1 * math.sin(i / n * math.tau), TOP + 0.034 + h)) for i in range(n)]
        cone.append((p, [(*cyan, a)] * n + [(*cyan, 0.0)] * n, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]))
    cone.append(disc((hx, hy, TOP + 0.20), 0.24, cyan, 0.16, eye, 20, 1.8))
    painted("glow", cone)
    scan = []
    for r, w, a in ((0.108, 0.0022, 0.9), (0.100, 0.012, 0.20)):
        p = [Vector((q * math.cos(i / n * math.tau), q * math.sin(i / n * math.tau), 0)) for q in (r - w, r + w) for i in range(n)]
        scan.append((p, [(*cyan, a)] * (2 * n), [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]))
    ring_ = painted("scan", scan)
    ring_.location = (hx, hy, base)
    # dust in the light of the lamp
    motes = []
    for i in range(46):
        t = chance.random()
        p = Vector((x + chance.uniform(-0.42, 0.42), y + chance.uniform(-0.55, 0.5), 1.15 + 0.9 * t))
        r = chance.uniform(0.0015, 0.0042)
        q = (eye - p).to_track_quat("Z", "Y")
        motes.append(([p] + [p + q @ Vector((r * math.cos(a), r * math.sin(a), 0)) for a in (0, 1.047, 2.094, 3.142, 4.189, 5.236)], [(*warm, 0.55)] + [(*warm, 0.0)] * 6, [(0, 1 + j, 1 + (j + 1) % 6) for j in range(6)]))
    dust = painted("dust", motes)
    # close to the camera, dark: cables that hang down, and the edge of a hoist
    ahead = (CAMERA[1] - CAMERA[0]).normalized()
    right = ahead.cross(Vector((0, 0, 1))).normalized()
    up = right.cross(ahead)

    def near(u, v, d):
        """A point on the picture: u from -1 (left) to 1 (right) on a phone, v from -1 to 1 up."""
        h = math.tan(math.radians(22.5)) * d
        return eye + ahead * d + right * u * h * 0.45 + up * v * h

    black = (0.004, 0.004, 0.007)
    painted("front", [
        blurred([near(-1.02, 1.5, 0.9), near(-0.99, 0.8, 0.9), near(-1.03, 0.2, 0.9), near(-1.12, -0.6, 0.9), near(-1.3, -1.3, 0.9)], (0.020, 0.024), black, eye, rim=(0.03, 0.014, 0.006, 0.5)),
        blurred([near(-2.0, 1.4, 0.8), near(-1.75, 0.5, 0.8), near(-1.72, -0.3, 0.8), near(-2.0, -1.3, 0.8)], (0.030, 0.036), black, eye),
        blurred([near(0.45, 1.6, 0.85), near(0.86, 1.02, 0.85), near(1.08, 0.55, 0.85), near(1.4, 0.25, 0.85), near(2.2, 0.35, 0.85)], (0.013, 0.013), black, eye, rim=(0.03, 0.014, 0.006, -0.55)),
        blurred([near(2.1, 1.5, 0.75), near(1.85, 0.5, 0.75), near(1.84, -0.5, 0.75), near(2.0, -1.5, 0.75)], (0.045, 0.055), black, eye, rim=(0.01, 0.025, 0.035, -0.55)),
    ])
    return {"holo": holo, "scan": ring_, "dust": dust}


# ── from the room to two pictures ──


def seen(objects, still):
    """How closely each face of the objects is looked at, and 0 for those nobody sees."""
    eyes = []
    for (where, towards), reach in ((CAMERA, 0.22), (NEAR, 0.12)):
        for dx, dz in ((0, 0), (-1, 0), (1, 0), (0, 0.8), (0, -0.8)):
            eyes.append((where + Vector((dx * reach, 0, dz * reach)), towards, reach > 0.2))
    eyes.append(((CAMERA[0] + NEAR[0]) / 2, (CAMERA[1] + NEAR[1]) / 2, False))
    points, faces = [], []
    for o in still:
        n = len(points)
        points += [v.co.copy() for v in o.data.vertices]
        faces += [tuple(n + i for i in p.vertices) for p in o.data.polygons]
    tree = BVHTree.FromPolygons(points, faces)
    half = math.tan(math.radians(22.5))
    out = {}
    for o in objects:
        moves = o.get("moves", False)
        if o.data.materials[0].name == "leaf":  # thin: only the side that is looked at
            bm = bmesh.new()
            bm.from_mesh(o.data)
            bmesh.ops.reverse_faces(bm, faces=[f for f in bm.faces if f.normal.dot(CAMERA[0] - f.calc_center_median()) < 0])
            bm.to_mesh(o.data)
            bm.free()
        k0 = 1.7 if o.data.materials[0].name.startswith(("sheet", "screen")) else 1.0  # (what can be read)
        close = np.zeros(len(o.data.polygons), np.float32)
        verts = o.data.vertices
        for p in o.data.polygons:
            middle = p.center
            spots = [middle] + [middle.lerp(verts[i].co, 0.92) for i in p.vertices]
            best = 0.0
            for eye, towards, far in eyes:
                ahead = (towards - eye).normalized()
                right = ahead.cross(Vector((0, 0, 1))).normalized()
                up = right.cross(ahead)
                for s in spots:
                    way = s - eye
                    dist = way.length
                    facing = -way.dot(p.normal) / dist
                    if facing <= 0.01 and not moves:
                        break
                    deep = way.dot(ahead)
                    if deep < 0.05:
                        continue
                    u, v = abs(way.dot(right)) / deep / half, way.dot(up) / deep / half
                    if u > 0.86 or abs(v) > 1.25:
                        continue
                    if not moves and tree.ray_cast(s + p.normal * 0.0004 - way / dist * 0.0006, -way / dist, dist - 0.01)[0] is not None:
                        continue
                    k = k0 if u < 0.50 else 0.55 * k0
                    if v < (-0.24 if far else -0.30):  # (where the game has its panel)
                        k *= 0.35 if far else 0.6
                    if v > 1.0:
                        k *= 0.7
                    best = max(best, k * max(facing, 0.12) ** 0.3 / dist * (1.0 if far else 0.55))
                    break
            close[p.index] = best
        out[o] = close
    return out


def number(o, name, kind, values):
    layer = o.data.attributes.new(name, kind, "FACE")
    layer.data.foreach_set("value", values)


def unfold(o):
    """Gives each piece of the surface that is seen a place in the picture, as large as it is looked at closely."""
    mesh = o.data
    uv = mesh.uv_layers.new(name="bake")
    mesh.uv_layers.active = uv
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    close = np.empty(len(mesh.polygons), np.float32)
    mesh.attributes["close"].data.foreach_get("value", close)

    def choose():
        bpy.ops.object.mode_set(mode="OBJECT")
        for layer in (".select_vert", ".select_edge", ".select_poly"):
            if layer in mesh.attributes:
                mesh.attributes.remove(mesh.attributes[layer])
        mesh.polygons.foreach_set("select", close > 0)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.context.tool_settings.mesh_select_mode = (False, False, True)

    choose()
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0, area_weight=0.6, correct_aspect=False, scale_to_bounds=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    loops = np.empty(len(mesh.loops) * 2, np.float32)
    uv = mesh.uv_layers["bake"]
    uv.uv.foreach_get("vector", loops)
    loops = loops.reshape(-1, 2)
    # which faces hang together in the plane
    above = list(range(len(mesh.polygons)))

    def root(i):
        while above[i] != i:
            above[i] = above[above[i]]
            i = above[i]
        return i

    shared = {}
    for p in mesh.polygons:
        if close[p.index] <= 0:
            continue
        for i in p.loop_indices:
            key = (mesh.loops[i].vertex_index, round(float(loops[i][0]), 5), round(float(loops[i][1]), 5))
            if key in shared:
                above[root(p.index)] = root(shared[key])
            else:
                shared[key] = p.index
    islands = {}
    for p in mesh.polygons:
        if close[p.index] > 0:
            islands.setdefault(root(p.index), []).append(p.index)
    for faces in islands.values():
        flat = area = weight = 0
        ids = []
        for f in faces:
            p = mesh.polygons[f]
            ids += list(p.loop_indices)
            q = loops[list(p.loop_indices)]
            a, b = q[:, 0], q[:, 1]
            flat += abs(np.dot(a, np.roll(b, -1)) - np.dot(b, np.roll(a, -1))) / 2
            area += p.area
            weight += p.area * close[f]
        k = (weight / max(area, 1e-12)) * math.sqrt(max(area, 1e-12) / max(flat, 1e-12)) * 0.1
        loops[ids] = (loops[ids] - loops[ids].mean(0)) * min(k, 1e4) + 0.5
    hidden = np.repeat(close <= 0, [len(p.vertices) for p in mesh.polygons])
    loops[hidden] = -3
    uv.uv.foreach_set("vector", loops.ravel())
    choose()
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method="FRACTION", margin=0.0011, shape_method="CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")
    uv = mesh.uv_layers["bake"]
    uv.uv.foreach_get("vector", loops.reshape(-1))
    full = 0
    for p in mesh.polygons:
        if close[p.index] > 0:
            q = loops[list(p.loop_indices)]
            full += abs(np.dot(q[:, 0], np.roll(q[:, 1], -1)) - np.dot(q[:, 1], np.roll(q[:, 0], -1))) / 2
    print(f"{o.name}: {len(islands)} islands, {full:.0%} of the picture used")


def finished(light):
    """From light to what is shown: a film's soft shoulder for each colour by itself, so that fire turns yellow, not pink."""
    x = np.maximum(light, 0) * EXPOSURE
    grey = x @ np.array([0.2126, 0.7152, 0.0722], np.float32)
    x = x * 0.90 + grey[:, None] * 0.10
    y = (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)
    y = np.clip(y, 0, 1)
    y = np.where(y <= 0.0031308, y * 12.92, 1.055 * np.maximum(y, 1e-6) ** (1 / 2.4) - 0.055)
    # the deepest shade is a dark blue, not nothing
    return y * (1 - np.array([0.018, 0.020, 0.032], np.float32)) + np.array([0.018, 0.020, 0.032], np.float32)


EXPOSURE = 0.80


def picture(name, values, folder=WORK):
    """Writes values as they are (0 to 1) into a file and gives it back."""
    side = int(math.sqrt(len(values)))
    i = bpy.data.images.new(name, side, side, is_data=False)
    i.pixels.foreach_set(np.hstack([values, np.ones((len(values), 1), np.float32)]).astype(np.float32).ravel())
    i.filepath_raw = str(folder / f"{name}.jpg")
    i.file_format = "JPEG"
    i.save(quality=QUALITY)
    bpy.data.images.remove(i)
    return bpy.data.images.load(str(folder / f"{name}.jpg"))


QUALITY = 88


def baked(o, name, samples):
    """The light on a joined piece of the room, as a picture; its faces that nobody sees are gone afterwards."""
    scene = bpy.context.scene
    size = SIZE // 2 if asked("quick") else SIZE
    image = bpy.data.images.new(name, size, size, float_buffer=True, is_data=True)
    for m in o.data.materials:
        slot = m.node_tree.nodes.get("target") or m.node_tree.nodes.new("ShaderNodeTexImage")
        slot.name, slot.image = "target", image
        for n in m.node_tree.nodes:
            n.select = n == slot
        m.node_tree.nodes.active = slot
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    scene.cycles.samples = samples
    scene.render.bake.view_from = "ACTIVE_CAMERA"
    bpy.ops.object.bake(type="COMBINED", margin=6, margin_type="EXTEND")
    values = np.empty(size * size * 4, np.float32)
    image.pixels.foreach_get(values)
    np.save(WORK / f"{name}.npy", values.reshape(-1, 4)[:, :3].astype(np.float16))
    shown = picture(name, finished(values.reshape(-1, 4)[:, :3]))
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree.nodes.new("ShaderNodeTexImage")
    t.image = shown
    m.node_tree.links.new(t.outputs[0], m.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
    mesh = o.data
    bm = bmesh.new()
    bm.from_mesh(mesh)
    layer = bm.faces.layers.float["close"]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] <= 0], context="FACES")
    for f in bm.faces:
        f.smooth, f.material_index = True, 0
    for e in bm.edges:
        e.smooth = True
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.clear()
    mesh.materials.append(m)
    for layer in [l.name for l in mesh.uv_layers if l.name != "bake"]:
        mesh.uv_layers.remove(mesh.uv_layers[layer])
    if "custom_normal" in mesh.attributes:
        mesh.attributes.remove(mesh.attributes["custom_normal"])


def bake(samples):
    """Bakes everything that is built and returns it: what stands still in two pieces, and what moves."""
    everything = [o for o in bpy.data.objects if o.type == "MESH"]
    doubles = dummy()
    stand_in = rings([(0, 0.42), (0.35, 0.36), (0.55, 0.16)], 16)
    doubles.append(put(stand_in, "skin", at(*TABLE) @ Matrix.Scale(SCALE, 4)))
    names = list(parts)
    of = {o: names.index(part) + 1 for part, objects in parts.items() for o in objects}
    for o in everything:
        o["moves"] = o in of
    close = seen(everything, [o for o in everything if o not in of])
    wants = {}
    for o in everything:
        area = np.empty(len(o.data.polygons), np.float32)
        o.data.polygons.foreach_get("area", area)
        wants[o] = float((area * close[o] ** 2).sum())
        number(o, "close", "FLOAT", close[o])
        number(o, "part", "INT", np.full(len(o.data.polygons), of.get(o, 0), np.int32))
    # half of what is wanted goes into each picture
    groups, full = ([], []), [0.0, 0.0]
    for o in sorted(everything, key=lambda o: (o not in of, -wants[o])):
        g = 0 if o in of else int(full[1] < full[0])
        groups[g].append(o)
        full[g] += wants[o]
    print("wanted:", [round(f, 3) for f in full], "faces seen:", sum(int((c > 0).sum()) for c in close.values()), "of", sum(len(c) for c in close.values()))
    rooms = []
    for name, group in zip(("room_a", "room_b"), groups):
        with bpy.context.temp_override(active_object=group[0], object=group[0], selected_editable_objects=group, selected_objects=group):
            bpy.ops.object.join()
        group[0].name = name
        unfold(group[0])
        rooms.append(group[0])
    cycles(samples)
    bpy.context.scene.camera = looking("eye", *CAMERA)
    for o in rooms:
        baked(o, o.name, samples)
    for o in doubles:
        bpy.data.objects.remove(o)
    # what moves is taken out again
    moving = {}
    for i, part in enumerate(names, 1):
        bm = bmesh.new()
        bm.from_mesh(rooms[0].data)
        layer = bm.faces.layers.int["part"]
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] != i], context="FACES")
        where = hinges[part][0]
        bm.transform(Matrix.Translation(-where))
        mesh = rooms[0].data.copy()
        bm.to_mesh(mesh)
        bm.free()
        o = bpy.data.objects.new(part, mesh)
        bpy.context.collection.objects.link(o)
        o.location = where
        moving[part] = o
    for part, o in moving.items():
        if hinges[part][1]:
            o.parent = moving[hinges[part][1]]
            o.location = hinges[part][0] - hinges[hinges[part][1]][0]
    bm = bmesh.new()
    bm.from_mesh(rooms[0].data)
    layer = bm.faces.layers.int["part"]
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] != 0], context="FACES")
    bm.to_mesh(rooms[0].data)
    bm.free()
    for o in rooms + list(moving.values()):
        for name in ("close", "part"):
            o.data.attributes.remove(o.data.attributes[name])
    return rooms, moving


# ── movement ──


def animate(moving):
    scene = bpy.context.scene
    scene.render.fps = FPS
    end = LOOP * FPS
    scene.frame_start, scene.frame_end = 0, end

    def keys(o, path, index, values, how="BEZIER"):
        """`values`: (part of the loop, value)."""
        start = getattr(o, path)[index]
        for t, v in values:
            getattr(o, path)[index] = start + v
            o.keyframe_insert(path, index=index, frame=round(t * end))
        getattr(o, path)[index] = start
        action = o.animation_data.action
        for layer in action.layers:
            for strip in layer.strips:
                for bag in strip.channelbags:
                    for c in bag.fcurves:
                        if c.data_path == path and c.array_index == index:
                            for k in c.keyframe_points:
                                k.interpolation = how
                                if how == "BEZIER":
                                    k.handle_left_type = k.handle_right_type = "AUTO_CLAMPED"

    def swing(o, path, index, by, turns=1, late=0.0):
        keys(o, path, index, [(i / 24, by * (math.sin(math.tau * (turns * i / 24 + late)) - math.sin(math.tau * late))) for i in range(25)], "LINEAR")

    for o in moving.values():
        o.rotation_mode = "XYZ"
    # (in quarters, as a turn by half a circle has no direction)
    quarters = [(i / 8, i * math.tau / 4) for i in range(9)]
    keys(moving["fan"], "rotation_euler", 1, quarters, "LINEAR")
    keys(moving["holo"], "rotation_euler", 2, [(i / 4, i * math.tau / 4) for i in range(5)], "LINEAR")
    swing(moving["scan"], "location", 2, 0.155, 2, -0.25)
    r = math.radians
    keys(moving["arm_1"], "rotation_euler", 2, [(0, 0), (0.12, 0), (0.28, r(9)), (0.42, r(9)), (0.60, r(-3)), (0.78, r(-3)), (0.95, 0), (1, 0)])
    keys(moving["arm_2"], "rotation_euler", 1, [(0, 0), (0.10, 0), (0.26, r(-6)), (0.40, r(-6)), (0.50, r(-3.5)), (0.62, r(1)), (0.80, r(1)), (0.92, 0), (1, 0)])
    keys(moving["arm_3"], "rotation_euler", 1, [(0, 0), (0.14, 0), (0.30, r(14)), (0.36, r(8)), (0.42, r(14)), (0.60, r(-6)), (0.70, r(-3)), (0.80, r(-6)), (0.95, 0), (1, 0)])
    swing(moving["hang"], "rotation_euler", 0, r(1.1), 2)
    swing(moving["hang"], "rotation_euler", 1, r(0.5), 1, 0.2)
    for axis, by, turns in ((0, 0.030, 1), (1, 0.022, 1), (2, 0.045, 1)):
        swing(moving["dust"], "location", axis, by, turns, 0.3 * axis)


# ── the file ──


LAMPS = (  # for him and the thing on the bench: where, colour, watts
    ((0.80, -0.85, 2.15), (1.0, 0.70, 0.43), 30),
    ((-0.62, 0.42, 1.75), (0.35, 0.72, 1.0), 26),
    ((-0.42, -1.00, 1.28), (0.28, 0.75, 1.0), 4),
)


def points(tip):
    def point(name, matrix, **more):
        o = bpy.data.objects.new(name, None)
        bpy.context.scene.collection.objects.link(o)
        o.matrix_world = matrix
        for k, v in more.items():
            o[k] = v

    # a camera looks along its -z; an empty's +y becomes -z in the file
    for name, (a, b) in (("camera", CAMERA), ("camera_near", NEAR)):
        point(name, Matrix.Translation(a) @ (b - a).to_track_quat("-Z", "Y").to_matrix().to_4x4() @ turn(x=-90))
    point("stand", turn(z=180))
    point("bench", at(*TABLE) @ turn(z=150) @ Matrix.Scale(SCALE, 4))
    point("fx_0", at(*tip) @ turn(z=180))
    point("fx_1", at(-0.12, -0.80, TABLE.z + 0.05) @ turn(z=180))
    for i, (where, colour, power) in enumerate(LAMPS):
        point(f"lamp_{i}", at(*where), r=colour[0], g=colour[1], b=colour[2], power=float(power))


def export():
    for o in list(bpy.data.objects):
        if o.type in ("LIGHT", "CAMERA"):
            bpy.data.objects.remove(o)
    bpy.ops.export_scene.gltf(
        filepath=str(OUT), export_format="GLB", export_image_format="JPEG", export_image_quality=QUALITY, export_jpeg_quality=QUALITY, export_extras=True,
        export_animation_mode="ACTIVE_ACTIONS", export_nla_strips_merged_animation_name="room", export_optimize_animation_size=True, export_vertex_color="MATERIAL",
        export_tangents=False, export_cameras=False, export_lights=False,
    )
    # what the exporter can't be told: no lighting on anything
    data = OUT.read_bytes()
    n = struct.unpack("<I", data[12:16])[0]
    about = json.loads(data[20 : 20 + n])
    for m in about["materials"]:
        m["extensions"] = {"KHR_materials_unlit": {}}
        m.setdefault("pbrMetallicRoughness", {}).update(metallicFactor=0, roughnessFactor=0.9)
        m.pop("emissiveFactor", None)
        if m["name"] == "light":
            m["alphaMode"], m["doubleSided"] = "BLEND", True
        else:
            m["alphaMode"], m["doubleSided"] = "OPAQUE", False
            m.pop("alphaMode")
    about["extensionsUsed"] = sorted(set(about.get("extensionsUsed", [])) | {"KHR_materials_unlit"})
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    rest = data[20 + n :]
    OUT.write_bytes(struct.pack("<4sII", b"glTF", 2, 20 + len(text) + len(rest)) + struct.pack("<I4s", len(text), b"JSON") + text + rest)
    tell()


def tell():
    """What is in the file, in numbers."""
    data = OUT.read_bytes()
    about = json.loads(data[20 : 20 + struct.unpack("<I", data[12:16])[0]])
    use = about["accessors"]
    each = {m["name"]: sum(use[p["indices"]]["count"] // 3 for p in m["primitives"]) for m in about["meshes"]}
    draws = sum(len(m["primitives"]) for m in about["meshes"])
    print(f"{OUT.name}: {len(data) / 1e6:.2f} MB, {sum(each.values())} triangles, {len(about['materials'])} materials, {draws} draws, {each}")
    print("animations:", [(a["name"], max(use[s["input"]]["max"][0] for s in a["samplers"])) for a in about.get("animations", [])])
    print("pictures:", [about["bufferViews"][i["bufferView"]]["byteLength"] // 1024 for i in about["images"]], "KB")


# ── as the game shows it ──


def look():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stock.clear()
    scene = bpy.context.scene
    bpy.ops.import_scene.gltf(filepath=str(OUT))
    for name in ("skin", "orange"):
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.36, 0.25, 0.19, 1) if name == "skin" else (0.42, 0.13, 0.03, 1)
        m.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.7
    named = {o.name: o for o in bpy.data.objects if o.type == "EMPTY"}
    bpy.context.view_layer.update()
    for o in dummy():
        o.data.transform(named["stand"].matrix_world @ turn(z=180))
    for i in range(3):
        o = named[f"lamp_{i}"]
        light("POINT", o.matrix_world.translation, (0, 0, 0), o["power"], (o["r"], o["g"], o["b"]), 0.03)
    for name in ("camera", "camera_near"):
        m = named[name].matrix_world
        print(name, "is at", [round(v, 3) for v in m.translation], "and looks to", [round(v, 3) for v in m.to_3x3() @ Vector((0, 1, 0))])
    cycles(48, 2)
    scene.cycles.transparent_max_bounces = 32
    scene.view_settings.view_transform = "Standard"
    scene.world = bpy.data.worlds.new("none")
    scene.world.color = (0, 0, 0)
    towers = {
        "pulse": ["pulse", "head", "head_until_2", "barrels_until_2"],
        "tesla": ["tesla", "until_4_level_3"],
        "railgun": ["railgun", "head", "level_2", "level_3", "barrels_until_4_level_3"],
    }
    shots = [("camera", "pulse", 0, (824, 1830)), ("camera_near", "pulse", 30, (824, 1830)), ("camera", "tesla", 100, (412, 915)), ("camera", "railgun", 200, (1000, 1333))]
    if asked("one"):
        shots = shots[:2]
    shown = []
    for i, (view, tower, frame, size) in enumerate(shots):
        for o in shown:
            bpy.data.objects.remove(o)
        shown = piece(tower, towers[tower], named["bench"].matrix_world.normalized() @ Matrix.Identity(4), SCALE, "foot")
        for o in shown:
            for m in o.data.materials:
                m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 2.5
        scene.frame_set(frame)
        cam = bpy.data.cameras.new(view)
        cam.sensor_fit, cam.angle, cam.clip_start = "VERTICAL", math.radians(45), 0.05
        c = bpy.data.objects.new(view + "_c", cam)
        scene.collection.objects.link(c)
        c.matrix_world = named[view].matrix_world @ turn(x=90)
        scene.camera = c
        scene.render.resolution_x, scene.render.resolution_y = size
        scene.render.filepath = str(WORK / f"look_{i}.png")
        bpy.ops.render.render(write_still=True)


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    kit.level.low = False
    if asked("look"):
        look()
        return
    bpy.ops.wm.read_factory_settings(use_empty=True)
    tip = build()
    if asked("draft"):
        draft()
        return
    rooms, moving = bake(64 if asked("quick") else 128 if asked("half") else 400)
    moving.update(air())
    animate(moving)
    points(tip)
    export()
    look()


main()
