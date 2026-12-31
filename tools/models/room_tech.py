"""The tech lab: the hangar in which Reyes works on the turrets, lit by Cycles and baked.

    flatpak run org.blender.Blender --background --python tools/models/room_tech.py -- [draft] [quick] [look]

Without a word it builds the room, bakes it into three pictures, writes `assets/models/room_tech.glb` and takes
pictures of that file as the game shows it. `draft` only renders the room as it is built, to try something out;
`quick` bakes smaller and with few samples; `look` only takes the pictures of the file that is there.

The room is in metres. Reyes stands at the origin and looks to -y, at the camera; behind him, to the right in the
picture, is the round platform with the tower that was chosen. The towers that stand and hang about come out of their
own files, so those have to be there. The light is worked out with a dummy where he stands and another on the
platform, so that both have their shade; neither gets into the file.

Which faces are seen from where the camera can be is found by rays. Only those get a place in the pictures, the
nearer the larger, and only those are written.
"""
import json
import math
import random
import re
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
PLACE = Vector((0.86, 6.30, 1.05))  # the middle of the platform
SCALE = 2.6  # of the tower on it
CAMERA = (Vector((0.20, -2.70, 1.25)), Vector((0.20, 0.0, 1.099)))
NEAR = (Vector((0.13, -1.12, 1.52)), Vector((0.10, 0.0, 1.385)))
FACING = 18  # degrees: how far he is turned from the camera towards the tower
chance = random.Random(7)


def asked(what):
    return kit.wanted(what)


# ── what things are made of ──

STUFF = {
    # name: colour, its other tone, worn edges, metallic, roughness, grain, relief
    "wall": ((0.100, 0.115, 0.150), (0.078, 0.091, 0.120), (0.30, 0.30, 0.30), 0.35, 0.50, 5, 0.12),
    "rib": ((0.058, 0.068, 0.092), (0.042, 0.050, 0.070), (0.26, 0.25, 0.24), 0.5, 0.45, 9, 0.12),
    "orange": ((0.80, 0.22, 0.022), (0.55, 0.13, 0.014), (0.34, 0.30, 0.27), 0.1, 0.42, 8, 0.10),
    "cream": ((0.55, 0.50, 0.40), (0.42, 0.37, 0.28), (0.20, 0.17, 0.14), 0.0, 0.38, 9, 0.05),
    "steel": ((0.42, 0.42, 0.43), (0.33, 0.33, 0.35), (0.72, 0.71, 0.68), 0.95, 0.34, 16, 0.05),
    "iron": ((0.085, 0.085, 0.090), (0.045, 0.045, 0.050), (0.42, 0.41, 0.39), 0.85, 0.42, 16, 0.12),
    "brass": ((0.74, 0.47, 0.16), (0.50, 0.28, 0.08), (0.95, 0.75, 0.40), 1.0, 0.28, 14, 0.05),
    "copper": ((0.78, 0.33, 0.14), (0.45, 0.17, 0.08), None, 1.0, 0.32, 20, 0.05),
    "rubber": ((0.018, 0.018, 0.020), (0.030, 0.029, 0.030), None, 0.0, 0.62, 20, 0.10),
    "wood": ((0.270, 0.135, 0.058), (0.120, 0.055, 0.024), (0.40, 0.23, 0.11), 0.0, 0.48, 3, 0.25),
    "floor": ((0.085, 0.090, 0.105), (0.050, 0.053, 0.064), (0.20, 0.20, 0.20), 0.6, 0.42, 4, 0.20),
    "red": ((0.42, 0.030, 0.018), (0.28, 0.018, 0.012), (0.25, 0.22, 0.2), 0.0, 0.34, 9, 0.05),
    "blue": ((0.025, 0.11, 0.24), (0.018, 0.07, 0.16), (0.25, 0.25, 0.25), 0.0, 0.4, 9, 0.05),
    "yellow": ((0.66, 0.36, 0.03), (0.42, 0.21, 0.02), (0.15, 0.14, 0.13), 0.0, 0.42, 9, 0.05),
    "leaf": ((0.055, 0.20, 0.035), (0.10, 0.30, 0.05), None, 0.0, 0.45, 25, 0.1),
    "soil": ((0.030, 0.018, 0.010), (0.015, 0.009, 0.006), None, 0.0, 0.9, 60, 0.8),
    "paper": ((0.60, 0.55, 0.44), (0.50, 0.44, 0.33), None, 0.0, 0.8, 9, 0.05),
    "coffee": ((0.030, 0.012, 0.005), (0.030, 0.012, 0.005), None, 0.0, 0.08, 9, 0),
    "line": ((0.80, 0.42, 0.03), (0.45, 0.22, 0.03), None, 0.0, 0.6, 3, 0.05),
    "wooden": ((0.33, 0.19, 0.085), (0.20, 0.105, 0.045), (0.45, 0.30, 0.16), 0.0, 0.65, 3, 0.25),
    "skin": ((0.30, 0.30, 0.31), (0.28, 0.28, 0.29), None, 0.0, 0.7, 3, 0),
}
GLOWS = {  # colour and strength
    "lampy": ((1.0, 0.55, 0.12), 2.4),
    "tube": ((1.0, 0.72, 0.42), 9),
    "cyan": ((0.10, 0.75, 1.0), 2.6),
    "pale": ((0.45, 0.80, 1.0), 5),
    "fire": ((1.0, 0.17, 0.012), 1.15),
    "hot": ((1.0, 0.38, 0.06), 3),
    "amber": ((1.0, 0.42, 0.05), 4),
    "green": ((0.12, 1.0, 0.30), 2.5),
    "sky": ((0.62, 0.82, 1.0), 5),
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
    if name in ("wood", "wooden"):  # planks along x: the grain is drawn out, and each has its own tone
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


def crate(size, where, material, part=None, piece=0.62, **more):
    bm = box(size, **more)
    # what is large is cut up, as only parts of it are seen, and it has to find room in the pictures
    for axis in range(3):
        n = math.ceil(size[axis] / piece - 1e-6)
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
        stock[name] = {}
        for o in new:
            if o.type == "MESH":
                over, up = "", o
                while up:
                    over, up = over + " " + up.name.split(".")[0], up.parent
                stock[name][o.name.split(".")[0].removesuffix("_mesh")] = (o.data, o.matrix_world.copy(), over)
        for o in new:
            bpy.data.objects.remove(o)
    return stock[name]


def piece(name, which, where, scale=1.0, middle="centre", part=None, turned=None):
    """Parts of a tower, as one: put with their middle (or the middle of their foot) on the origin, then moved."""
    found = []
    for each in which:
        mesh, world, _ = model(name)[each]
        for m in mesh.materials:  # (they were made to shine on a sunlit field)
            m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 0.85
        mesh = mesh.copy()
        if not mesh.materials:  # (the shells of creatures: coloured at their corners)
            mesh.materials.append(bpy.data.materials["carapace"])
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
        if not mesh.uv_layers:
            mesh.uv_layers.new(name="UVMap")
        mesh.uv_layers[0].name = "UVMap"
        o = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(o)
        objects.append(o)
        if part:
            parts.setdefault(part, []).append(o)
    return objects


def built(name, level=1, path=0, ending=0):
    """The parts of a tower that the game shows at a level, by their names (see docs/models.md)."""
    out = []
    for each, (_, _, over) in model(name).items():
        wants = [level >= int(n) for n in re.findall(r"(?<!un)level_(\d)", over)] + [level < int(n) for n in re.findall(r"until_(\d)", over)]
        wants += [level >= 4 and path == int(n) for n in re.findall(r"form_(\d)", over)]
        wants += [level == 4 and path == int(n) for n in re.findall(r"path_(\d)", over)]
        wants += [level == 5 and (path, ending) == (int(a), int(b)) for a, b in re.findall(r"end_(\d)_(\d)", over)]
        if all(wants) and "fire" not in over:
            out.append(each)
    return out


# ── drawings: sheets of the towers, and what is on the screens ──


def edges(name, which, view, longest=0.035):
    """The edges of a tower's parts, seen from one side: pairs of points in the plane."""
    out = []
    for each in which:
        mesh, world, _ = model(name)[each]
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
    wave = [(0.05 + 0.45 * i / 60, 0.62 + 0.10 * math.sin(i * 0.55) * math.exp(-((i - 28) / 16) ** 2) + 0.02 * math.sin(i * 1.9)) for i in range(61)]
    load = [(0.05 + 0.45 * i / 12, 0.38 + 0.05 * math.sin(i * 0.9) + 0.008 * i) for i in range(13)]
    bars = [((0.08 + 0.05 * i, 0.06), (0.08 + 0.05 * i, 0.09 + 0.14 * abs(math.sin(i * 1.7 + 1))), 0.028, cyan if i % 5 else warm) for i in range(9)]
    screen = [(a, b, 0.008, cyan) for a, b in zip(wave, wave[1:])] + [(a, b, 0.007, warm) for a, b in zip(load, load[1:])] + bars
    screen += fitted(edges("mortar", built("mortar", 5, 0), turn(z=-25), 0.05), 0.55, 0.26, 0.40, 0.30, 0.0035, cyan)
    screen += [((0.03, 0.80), (0.97, 0.80), 0.005, cyan)]
    sheets["screen_a"] = drawing("screen_a", (800, 700), (0.002, 0.018, 0.028), screen, [
        ("COIL 3", (0.05, 0.815), 0.05, cyan, False), ("98%", (0.80, 0.815), 0.05, warm, False), ("412 kA", (0.62, 0.17), 0.075, cyan, False), ("HOLD", (0.62, 0.08), 0.065, warm, False)], (0.1, dim))
    lines = [((0.06, 0.78 - 0.06 * i), (0.06 + chance.uniform(0.2, 0.75) * (1 if i < 3 else 0.38), 0.78 - 0.06 * i), 0.018, cyan if i not in (3, 8) else warm) for i in range(12)]
    sheets["screen_b"] = drawing("screen_b", (500, 400), (0.002, 0.018, 0.028), lines + fitted(edges("flak", built("flak", 3), turn(z=-30), 0.05), 0.42, 0.10, 0.52, 0.46, 0.0045, cyan), [])
    return sheets


# ── the moon outside ──


def outside():
    """What is seen through the gate: a canyon of hexagons at dusk. A picture, made in a scene of its own."""
    file = WORK / "outside.png"
    scene = bpy.data.scenes.new("outside")
    luck = random.Random(11)

    def ground(name, colour, shine=None):
        """Rock that sinks into the violet haze the further away it is."""
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = (*colour, 1)
        shader.inputs["Roughness"].default_value = 0.85
        if shine:
            shader.inputs["Emission Color"].default_value = (*shine, 1)
            shader.inputs["Emission Strength"].default_value = 1.5
        hazy(m)
        return m

    def hazy(m):
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = nodes["Principled BSDF"]
        far = nodes.new("ShaderNodeCameraData")
        fog = nodes.new("ShaderNodeMapRange")
        fog.interpolation_type = "SMOOTHSTEP"
        for i, v in enumerate((15, 170, 0.0, 0.85)):
            fog.inputs[i + 1].default_value = v
        links.new(far.outputs["View Distance"], fog.inputs[0])
        haze = nodes.new("ShaderNodeEmission")
        haze.inputs[0].default_value, haze.inputs[1].default_value = (0.34, 0.12, 0.40, 1), 0.75
        mix = nodes.new("ShaderNodeMixShader")
        links.new(fog.outputs[0], mix.inputs[0])
        links.new(shader.outputs[0], mix.inputs[1])
        links.new(haze.outputs[0], mix.inputs[2])
        links.new(mix.outputs[0], next(n for n in nodes if n.type == "OUTPUT_MATERIAL").inputs[0])

    stone = [ground("stone", (0.080, 0.050, 0.105)), ground("stone", (0.055, 0.034, 0.075)), ground("ember", (0.02, 0.01, 0.01), (1.0, 0.22, 0.02))]
    lit, tops = [], []

    def column(x, y, top, size, material, taper=0.97):
        tops.append((x, y, top))
        bm = rings([(-30, size), (top - 0.12 * size, size * taper), (top, size * taper * 0.90)], 6, math.pi / 6)
        for f in bm.faces:
            f.smooth = False
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new("column")
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(material)
        o = bpy.data.objects.new("column", mesh)
        o.location = (x, y, 0)
        scene.collection.objects.link(o)

    hills = kit.noise.noise
    for j in range(0, 86):
        for i in range(-46, 47):
            x, y = (i + (j % 2) / 2) * 2.0, 8 + j * 1.74
            if abs(x) > 8 + y * 0.62:
                continue
            path = math.sin(y * 0.055) * 9 - 0.5
            off = abs(x - path)
            high = min(1, max(0, (off - 5) / 9))
            h = -15.5 + high * (6.5 + 5.0 * hills(Vector((x * 0.05, y * 0.05, 3)))) + 1.6 * hills(Vector((x * 0.21, y * 0.21, 0))) + luck.random() * 0.9
            if high > 0.9 and hills(Vector((x * 0.09, y * 0.09, 9))) > 0.30:
                h += 4 + 9 * (hills(Vector((x * 0.09, y * 0.09, 9))) - 0.30) * 3
            glows = high < 0.75 and luck.random() < 0.075
            column(x, y, h - (0.5 if glows else 0), 1.13, stone[2] if glows else luck.choice(stone[:2]))
            if glows and y < 90:
                lit.append((x, y, h + 1.2))
    for x, y, h, r_ in ((-19, 62, 15, 5.2), (-30, 78, 10, 7), (10.4, 60, 12.5, 4.4), (15.5, 66, 6, 4.0), (22, 72, 13, 5.5), (-3.5, 105, 9, 6), (31, 95, 17, 8), (-7, 120, 7, 8), (-52, 110, 18, 9), (-10.5, 44, -3, 3.6), (22, 45, 0, 5.0), (13, 118, 12, 7), (47, 120, 16, 9)):  # towers of rock
        size = 0.62 + 0.10 * r_
        n = int(r_ / size) + 1
        lean = luck.uniform(-0.5, 0.5)
        for j in range(-n, n + 1):
            for i in range(-n, n + 1):
                dx, dy = (i + (j % 2) / 2) * size * 1.73, j * size * 1.5
                far = math.hypot(dx * 0.85 - lean * r_ * 0.4, dy) / (r_ * 1.25)
                if far < 1:  # steep at the top, a skirt of rubble at the foot
                    fall = min(1, far * (1.0 + 0.5 * hills(Vector((dx * 0.35, dy * 0.35, x)))))
                    column(x + dx, y + dy, -13 + (h + 13) * (1 - fall) ** 1.55 + luck.uniform(-0.9, 0.9), size, luck.choice(stone[:2]), 0.95)
    for name, x, y, k, angle in (("nest", 4.6, 70, 7.5, 0), ("cave", -13.0, 60, 4.0, 180), ("nest", -4.5, 98, 7.0, 40)):  # as they are in the game
        z = max(top for a, b, top in tops if math.hypot(a - x, b - y) < 0.45 * k)  # on the highest column below it, the others are raised to it
        for a, b, top in list(tops):
            if name == "nest" and math.hypot(a - x, b - y) < 0.75 * k and top < z:
                column(a, b, z - 0.25 - 0.05 * math.hypot(a - x, b - y) - luck.random() * 0.5, 1.13, stone[0])
        for o in piece(name, [name], at(x, y, z - (0.3 if name == "nest" else 4.6)) @ turn(z=angle), k, "foot"):
            bpy.context.collection.objects.unlink(o)
            scene.collection.objects.link(o)
            for i, m in enumerate(o.data.materials):
                o.data.materials[i] = m.copy()
                hazy(o.data.materials[i])
        lit.insert(0, (x, y - 0.8 * k, z + 0.9 * k))
    for p in lit[:90]:
        data = bpy.data.lights.new("ember", "POINT")
        data.energy, data.color, data.shadow_soft_size = 260, (1.0, 0.25, 0.04), 0.5
        o = bpy.data.objects.new("ember", data)
        o.location = p
        scene.collection.objects.link(o)
    for colour, power, size, way in (((1.0, 0.36, 0.42), 3.4, 4, (0.75, 0.55, -0.22)), ((0.42, 0.40, 1.0), 0.8, 30, (-0.5, 0.35, -0.8))):
        data = bpy.data.lights.new("sun", "SUN")
        data.energy, data.color, data.angle = power, colour, math.radians(size)
        o = bpy.data.objects.new("sun", data)
        o.rotation_euler = Vector(way).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(o)
    # the sky: a band of rose at the horizon, violet above it, streaks of cloud, a few stars
    scene.world = bpy.data.worlds.new("dusk")
    scene.world.use_nodes = True
    nodes, links = scene.world.node_tree.nodes, scene.world.node_tree.links
    way = nodes.new("ShaderNodeTexCoord").outputs["Generated"]
    split = nodes.new("ShaderNodeSeparateXYZ")
    links.new(way, split.inputs[0])
    flat = nodes.new("ShaderNodeVectorMath")
    flat.operation = "MULTIPLY"
    flat.inputs[1].default_value = (1.6, 1.6, 9)
    links.new(way, flat.inputs[0])
    cloud = nodes.new("ShaderNodeTexNoise")
    cloud.inputs["Scale"].default_value, cloud.inputs["Detail"].default_value, cloud.inputs["Distortion"].default_value = 1.9, 8, 0.5
    links.new(flat.outputs[0], cloud.inputs["Vector"])
    bend = nodes.new("ShaderNodeMath")
    bend.operation = "MULTIPLY_ADD"
    bend.inputs[1].default_value = -0.38
    links.new(cloud.outputs["Fac"], bend.inputs[0])
    links.new(split.outputs[2], bend.inputs[2])
    ramp = nodes.new("ShaderNodeValToRGB")
    links.new(bend.outputs[0], ramp.inputs[0])
    span = ramp.color_ramp.elements
    span[0].position, span[0].color = 0.0, (0.80, 0.27, 0.42, 1)
    span[1].position, span[1].color = 0.42, (0.030, 0.018, 0.095, 1)
    for at_, colour in ((0.045, (0.52, 0.15, 0.46, 1)), (0.13, (0.24, 0.075, 0.38, 1)), (0.25, (0.095, 0.038, 0.22, 1))):
        span.new(at_).color = colour
    lift = nodes.new("ShaderNodeMath")
    lift.operation = "ADD"
    lift.inputs[1].default_value = 0.17
    links.new(bend.outputs[0], lift.inputs[0])
    links.new(lift.outputs[0], ramp.inputs[0])
    links.new(ramp.outputs[0], nodes["Background"].inputs[0])
    nodes["Background"].inputs[1].default_value = 0.85
    camera = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    camera.data.sensor_fit, camera.data.angle = "HORIZONTAL", math.radians(52)
    camera.rotation_euler = (math.radians(90 - 7), 0, 0)
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.engine = "CYCLES"
    scene.cycles.device = "GPU"
    scene.cycles.samples, scene.cycles.use_denoising = 96, True
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 1300, 1200
    scene.render.filepath = str(file)
    kit.use_graphics_card()
    bpy.ops.render.render(write_still=True, scene=scene.name)
    for o in list(scene.collection.objects):
        bpy.data.objects.remove(o)
    bpy.data.scenes.remove(scene)
    return bpy.data.images.load(str(file))


# ── the room ──

ROOF = 5.6
LEFT, RIGHT, BACK, FRONT = -7.4, 4.6, 15.8, -4.0
FAN = (1.75, 4.35)  # the middle of the furnace in the wall behind
GATE = (-6.0, -0.30, 4.90)  # its sides and its upper edge


def beam_(a, b, size, material, deep=None, up=(0, 0, 1)):
    """A straight bar with square corners from a to b."""
    a, b = Vector(a), Vector(b)
    q = (b - a).to_track_quat("Y", "Z").to_matrix().to_4x4()
    return crate((size, (b - a).length, deep or size), Matrix.Translation((a + b) / 2) @ q, material, piece=1.1)


def truss(a, b, high, wide, material, bar=0.07, bay=0.62):
    """A girder of bars: four long ones and what holds them together."""
    a, b = Vector(a), Vector(b)
    along = (b - a).normalized()
    side = along.cross(Vector((0, 0, 1))).normalized() * wide / 2
    up = Vector((0, 0, high))
    for s in (-1, 1):
        for h in (0, 1):
            beam_(a + side * s + up * h, b + side * s + up * h, bar * 1.5, material)
    n = max(2, round((b - a).length / bay))
    for i in range(n):
        p, q = a.lerp(b, i / n), a.lerp(b, (i + 1) / n)
        for s in (-1, 1):
            beam_(p + side * s + up * (i % 2), q + side * s + up * ((i + 1) % 2), bar, material)
        beam_(p - side, p + side, bar * 0.8, material)


def frame(points, y0, y1, wide, material, inner=None):
    """A strip along a line of (x, z) points, `wide` outwards from it, from y0 (front) to y1."""
    line = [Vector(p) for p in points]
    grown = []
    for i, p in enumerate(line):
        d = [(line[k + 1] - line[k]).normalized() for k in (i - 1, i) if 0 <= k < len(line) - 1]
        n = [Vector((-v.y, v.x)) for v in d]
        m = sum(n, Vector((0, 0))).normalized()
        grown.append(p + m * wide / m.dot(n[0]))
    bm = bmesh.new()
    rows = [[bm.verts.new((p.x, y, p.y)) for p in l] for l, y in ((grown, y0), (line, y0), (line, y1), (grown, y1))]
    for a, b in zip(rows, rows[1:] + rows[:1]):
        for i in range(len(line) - 1):
            bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    return put(bm, material)


def hall():
    """Floor, walls and roof, and the gate."""
    for i in range(12):
        for j in range(20):
            x, y = LEFT + (i + 0.5), FRONT + 0.5 + j * 1.02
            crate((0.985, 1.005, 0.04), (x, y, -0.02), "floor", piece=2)
    # painted lines: round the platform and along the way through
    ring_ = [(2.55 * math.cos(a), 2.55 * math.sin(a)) for a in (i / 40 * math.tau for i in range(40))]
    for i in range(40):
        a, b = Vector(ring_[i]), Vector(ring_[(i + 1) % 40])
        beam_((PLACE.x + a.x, PLACE.y + a.y, 0.001), (PLACE.x + b.x, PLACE.y + b.y, 0.001), 0.09, "line", 0.006)
    for x in (-2.35, -4.9):
        beam_((x, -2, 0.001), (x, 15.5, 0.001), 0.10, "line", 0.006)
    for i in range(18):
        beam_((-2.2 + 0.3 * i, 14.8, 0.001), (-2.0 + 0.3 * i, 15.15, 0.001), 0.10, "line", 0.006)
    # the side walls: plates between columns
    for x, s in ((LEFT, 1), (RIGHT, -1)):
        crate((0.1, 20.4, ROOF + 0.4), (x - s * 0.15, 6.1, ROOF / 2), "rib", piece=2.5)
        for i in range(14):
            for j in range(4):
                crate((0.07, 1.36, 1.24), (x - s * (0.03 if (i + j) % 3 else 0.06), FRONT + 0.7 + i * 1.44, 0.66 + j * 1.30), "wall", piece=1.5)
    # the wall behind: solid beside the gate and over it
    g0, g1, top = GATE
    y = BACK
    for x0, x1, z0, z1 in ((LEFT, g0 - 0.4, 0, ROOF), (g1 + 0.4, RIGHT, 0, ROOF), (g0 - 0.4, g1 + 0.4, top + 0.3, ROOF)):
        crate((x1 - x0, 0.2, z1 - z0), ((x0 + x1) / 2, y + 0.45, (z0 + z1) / 2), "rib", piece=2.5)
        n, k = max(1, round((x1 - x0) / 0.78)), max(1, round((z1 - z0) / 0.95))
        for i in range(n):
            for j in range(k):
                w, h = (x1 - x0) / n, (z1 - z0) / k
                deep = 0.05 * ((i * 5 + j * 3) % 4 == 0)
                crate((w - 0.03, 0.10, h - 0.03), (x0 + (i + 0.5) * w, y + 0.28 - deep, z0 + (j + 0.5) * h), "wall", piece=2)
    c = 0.95
    line = [(g0, 0), (g0, top - c), (g0 + c, top), (g1 - c, top), (g1, top - c), (g1, 0)]
    frame(line, y - 0.10, y + 0.75, 0.46, "rib")
    frame(line, y - 0.20, y - 0.02, 0.17, "wall")
    outer = [(p[0] + s * 0.30, p[1] + h * 0.30) for p, s, h in zip(line, (-1, -1, -0.45, 0.45, 1, 1), (0, 0.45, 1, 1, 0.45, 0))]
    frame(outer, y - 0.26, y, 0.16, "orange")
    for (xa, za), (xb, zb) in zip(line, line[1:]):  # bright lines in the frame, bolts and yellow lamps on it
        a, b = Vector((xa, y - 0.215, za)), Vector((xb, y - 0.215, zb))
        n = Vector((-(b - a).z, 0, (b - a).x)).normalized() * 0.085
        beam_(a.lerp(b, 0.12) + n, a.lerp(b, 0.88) + n, 0.035, "tube", 0.03)
    for x, z in ((g0 + 1.6, top + 0.12), ((g0 + g1) / 2, top + 0.12), (g1 - 1.4, top + 0.12)):
        crate((0.95, 0.16, 0.17), (x, y - 0.26, z), "iron")
        crate((0.85, 0.05, 0.09), (x, y - 0.35, z), "lampy")
    # the sill, with stripes, and a low wall outside
    crate((g1 - g0 + 0.8, 0.8, 0.12), ((g0 + g1) / 2, y + 0.35, 0.02), "iron", piece=2)
    for i in range(18):
        bm = box((0.16, 0.012, 0.11))
        put(bm, "yellow", at(g0 + 0.15 + i * 0.31, y - 0.055, 0.02))
    rail((g0, y + 0.6, 0.08), (g1, y + 0.6, 0.08), 0.85, 6)
    sheet(15.4, 14.2, at(-4.6, 31.0, 4.70), "outside", (8, 8))
    # the steel frames that carry the roof
    for y in (0.6, 4.4, 8.2, 12.0, 15.4):
        for x, s in ((LEFT + 0.35, 1), (RIGHT - 0.35, -1)):
            crate((0.42, 0.50, ROOF), (x, y, ROOF / 2), "rib", piece=1.4)
            crate((0.12, 0.62, ROOF - 0.2), (x + s * 0.20, y, ROOF / 2), "wall", piece=1.4)
            beam_((x, y, ROOF - 1.7), (x + s * 1.7, y, ROOF - 0.25), 0.30, "rib")
            crate((0.05, 0.05, 0.60), (x + s * 0.27, y - 0.26, 2.2), "tube")
        crate((RIGHT - LEFT, 0.42, 0.10), ((LEFT + RIGHT) / 2, y, ROOF - 0.42), "wall", piece=1.5)
        crate((RIGHT - LEFT, 0.12, 0.40), ((LEFT + RIGHT) / 2, y, ROOF - 0.20), "rib", piece=1.5)
    # the roof: closed bays with skylights between the frames
    for y0, y1 in ((-4.0, 0.6), (0.6, 4.4), (4.4, 8.2), (8.2, 12.0), (12.0, 16.2)):
        n = 6
        w = (RIGHT - LEFT) / n
        for i in range(n):
            x = LEFT + (i + 0.5) * w
            middle = (y0 + y1) / 2
            if i in (2, 4) and y1 - y0 > 3:  # glass, deep in its frame
                for dx in (-1, 1):
                    crate((0.10, y1 - y0 - 0.5, 0.55), (x + dx * (w / 2 - 0.10), middle, ROOF + 0.25), "rib", piece=2)
                    crate((0.05, y1 - y0 - 0.5, 0.05), (x, middle, ROOF + 0.30) if dx > 0 else (x - w / 4, middle, ROOF + 0.30), "rib", piece=2)
                for dy in (-1, 1):
                    crate((w - 0.1, 0.12, 0.55), (x, middle + dy * ((y1 - y0) / 2 - 0.27), ROOF + 0.25), "rib", piece=2)
                for k in range(1, 4):
                    crate((w - 0.2, 0.05, 0.06), (x, y0 + 0.3 + k * (y1 - y0 - 0.6) / 4, ROOF + 0.32), "rib", piece=2)
                crate((w - 0.1, y1 - y0 - 0.4, 0.04), (x, middle, ROOF + 0.50), "sky", piece=2)
            else:
                crate((w - 0.04, y1 - y0 - 0.1, 0.10), (x, middle, ROOF + 0.10), "wall", piece=2)
                crate((0.14, y1 - y0 - 0.1, 0.14), (x + w * 0.22, middle, ROOF), "rib", piece=2)
    crate((RIGHT - LEFT + 1, 20.6, 0.1), ((LEFT + RIGHT) / 2, 6.1, ROOF + 0.62), "rib", piece=5)
    for x, z, r_, m in ((-3.35, ROOF - 0.62, 0.13, "copper"), (-3.05, ROOF - 0.60, 0.08, "iron"), (2.05, ROOF - 0.60, 0.11, "wall"), (2.30, ROOF - 0.58, 0.06, "orange")):
        for y in (-4.0, -0.4, 3.2, 6.8, 10.4, 14.0):
            rod((x, y, z), (x, min(y + 3.6, 15.9), z), r_, m, 12)
            round_([(0, r_ * 1.35), (0.10, r_ * 1.35)], at(x, y, z) @ turn(x=-90), "iron", 12)


def rail(a, b, high, posts, material="yellow"):
    a, b = Vector(a), Vector(b)
    up = Vector((0, 0, high))
    for k in (0.55, 1.0):
        rod(a + up * k, b + up * k, 0.024, material, 6)
    for i in range(posts + 1):
        p = a.lerp(b, i / posts)
        rod(p, p + up, 0.020, material, 6)


def back_wall():
    """The right half of the wall behind, which is what the tower is seen before."""
    y = BACK + 0.12
    for x in (0.62, 2.88, 4.2):  # deep ribs with a lamp
        crate((0.34, 0.50, ROOF), (x, y - 0.12, ROOF / 2), "rib", piece=1.2)
        crate((0.16, 0.56, ROOF - 0.8), (x, y - 0.14, ROOF / 2 - 0.2), "wall", piece=1.2)
        crate((0.06, 0.05, 0.70), (x, y - 0.44, 3.55), "tube")
    # the furnace with its fan, high up
    middle = at(FAN[0], y - 0.02, FAN[1]) @ turn(x=90)
    ring(middle, 0.66, 0.11, "iron", 28, 8)
    ring(middle @ at(0, 0, 0.10), 0.62, 0.03, "orange", 28, 6)
    put(rings([(0, 0.64), (0.01, 0.64)], 28), "flames", at(FAN[0], y + 0.05, FAN[1]) @ turn(x=90))
    hub = at(FAN[0], y - 0.10, FAN[1]) @ turn(x=90)
    put(rings([(-0.05, 0.13), (0.07, 0.12), (0.10, 0.06)], 12), "iron", hub.copy(), smooth=True, part="fan")
    for i in range(5):
        bm = bmesh.new()
        bm.faces.new([bm.verts.new(v) for v in ((-0.05, 0.09, 0.02), (0.05, 0.09, -0.02), (0.20, 0.59, -0.045), (-0.08, 0.61, 0.045))])
        bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=0.012)
        put(bm, "iron", hub @ turn(z=72 * i), part="fan")
    hinges["fan"] = (hub.translation.copy(), None)
    # a gallery along the wall
    crate((4.6, 1.0, 0.10), (2.35, y - 0.75, 2.45), "iron", piece=1.6)
    crate((4.6, 0.05, 0.16), (2.35, y - 1.26, 2.45), "orange", piece=1.6)
    rail((0.1, y - 1.24, 2.5), (4.5, y - 1.24, 2.5), 0.85, 6)
    for x in (0.62, 2.88, 4.2):
        beam_((x, y - 0.2, 1.7), (x, y - 1.15, 2.40), 0.10, "rib")
    for i in range(4):  # what stands on it
        round_([(0, 0.13), (0.02, 0.15), (0.56, 0.15), (0.61, 0.08), (0.66, 0.05)], (3.35 + 0.35 * i, y - 0.55, 2.5), ("red", "cream", "blue", "red")[i], 14)
    crate((0.9, 0.05, 0.62), (3.55, y - 0.03, 4.3), "rib")
    sheet(0.84, 0.56, (3.55, y - 0.06, 4.3), "screen_a")


def crates():
    """What stands about: boxes, barrels, spools, cables on the floor."""
    def chest(x, y, z, size, angle, m, trim):
        w = at(x, y, z) @ turn(z=angle)
        a, b, c = size
        crate((a, b, c), w @ at(0, 0, c / 2), m, piece=2)
        for s in (-1, 1):
            crate((0.07, b + 0.03, c + 0.02), w @ at(s * (a / 2 - 0.09), 0, c / 2), trim, piece=2)
            for h in (0.05, c - 0.05):
                crate((a + 0.02, b + 0.025, 0.06), w @ at(0, 0, h), trim, piece=2)
        if m == "wooden":
            beam_(w @ Vector((-a / 2 + 0.12, -b / 2 - 0.008, 0.10)), w @ Vector((a / 2 - 0.12, -b / 2 - 0.008, c - 0.10)), 0.02, trim, 0.07)

    for each in (
        (-1.05, 10.9, 0, (1.0, 0.8, 0.8), 12, "wooden", "wood"), (-0.95, 10.95, 0.82, (0.7, 0.6, 0.55), -8, "orange", "iron"), (-1.95, 11.3, 0, (0.9, 0.9, 0.9), -5, "blue", "iron"),
        (-4.7, 9.4, 0, (1.3, 1.0, 1.0), 20, "wooden", "wood"), (-4.6, 9.4, 1.02, (0.9, 0.8, 0.7), 5, "wooden", "wood"), (-5.7, 8.2, 0, (1.1, 1.0, 1.1), -10, "rib", "orange"),
        (3.3, 4.4, 0, (1.0, 0.9, 0.9), 15, "wooden", "wood"), (3.35, 4.45, 0.92, (0.75, 0.7, 0.6), -12, "wooden", "wood"), (2.75, 3.2, 0, (0.8, 0.7, 0.7), -20, "orange", "iron"), (3.7, 6.4, 0, (1.1, 1.0, 1.5), 4, "rib", "yellow"),
        (-1.75, 5.2, 0, (0.95, 0.75, 0.75), 24, "wooden", "wood"), (-1.70, 5.2, 0.77, (0.62, 0.55, 0.45), 8, "rib", "orange"), (-2.7, 6.2, 0, (0.8, 0.8, 1.2), -14, "orange", "iron"),
    ):
        chest(*each)
    for x, y, m in ((-3.35, 10.7, "red"), (-3.0, 11.2, "yellow"), (-1.05, 5.9, "blue"), (2.2, 3.5, "red")):
        round_([(0, 0.27), (0.03, 0.29), (0.30, 0.285), (0.32, 0.295), (0.56, 0.285), (0.58, 0.295), (0.84, 0.285), (0.88, 0.27), (0.87, 0.24)], (x, y, 0), m, 20)
    hose([(-0.6, 5.0, 0.03), (-1.2, 4.2, 0.03), (-0.9, 3.0, 0.03), (0.1, 2.6, 0.03), (1.6, 2.7, 0.03), (2.6, 2.2, 0.03)], 0.035, "rubber")
    hose([(-0.9, 5.4, 0.03), (-1.6, 4.4, 0.03), (-1.5, 2.8, 0.03), (-0.3, 2.1, 0.03), (1.4, 2.2, 0.03), (2.4, 1.8, 0.03)], 0.028, "orange")


def scaffold(x0, y0, x1, y1, floors, high, ladder=True, planks="wooden", bars="yellow"):
    """A scaffold of tubes with floors of planks."""
    top = floors * high
    for x in (x0, x1):
        for y in (y0, y1):
            rod((x, y, 0), (x, y, top + 0.95), 0.030, bars, 8)
            round_([(0, 0.08), (0.02, 0.08), (0.03, 0.04)], (x, y, 0), "iron", 10)
    for k in range(1, floors + 1):
        z = k * high
        n = max(2, round((y1 - y0) / 0.24))
        for i in range(n):
            crate((x1 - x0 + 0.12, (y1 - y0) / n - 0.015, 0.045), ((x0 + x1) / 2, y0 + (i + 0.5) * (y1 - y0) / n, z), planks, piece=3)
        for y in (y0, y1):
            rod((x0, y, z - 0.05), (x1, y, z - 0.05), 0.025, bars, 6)
            for h in (0.5, 0.95):
                rod((x0, y, z + h), (x1, y, z + h), 0.020, bars, 6)
        for a, b in (((x0, y0), (x1, y0)), ((x0, y0), (x0, y1)), ((x1, y0), (x1, y1))):
            if k % 2:
                a, b = b, a
            rod((*a, z - high + 0.05), (*b, z - 0.05), 0.018, bars, 6)
        for x in (x0, x1):
            rod((x, y0, z + 0.95), (x, y1, z + 0.95), 0.020, bars, 6)
            rod((x, y0, z - 0.05), (x, y1, z - 0.05), 0.025, bars, 6)
    if ladder:
        x = x0 + 0.16
        for s in (-1, 1):
            rod((x + s * 0.15, y0 - 0.05, 0), (x + s * 0.15, y0 - 0.05, top + 0.8), 0.016, "steel", 6)
        for i in range(int(top / 0.28)):
            rod((x - 0.15, y0 - 0.05, 0.2 + i * 0.28), (x + 0.15, y0 - 0.05, 0.2 + i * 0.28), 0.011, "steel", 5)


def platform():
    """Where the chosen tower stands: a round stand with steps, light in it, and a ring that could turn."""
    x, y, z = PLACE
    low = z - 0.97
    w = at(x, y, low)
    z = 0.97
    round_([(-low, 2.05), (0.16, 2.05), (0.24, 1.96), (0.28, 1.86)], w, "iron", 48, bare=True)
    round_([(0.28, 1.86), (0.62, 1.78)], w, "wall", 48, bare=True)
    round_([(0.62, 1.80), (0.68, 1.80)], w, "cyan", 48, bare=True)
    round_([(0.68, 1.78), (0.70, 1.86), (0.88, 1.86), (0.93, 1.80), (0.93, 1.54)], w, "rib", 48, bare=True)
    round_([(0.93, 1.60), (0.96, 1.58), (z, 1.53), (z, 1.36)], w, "brass", 48, bare=True)
    round_([(z - 0.03, 1.38), (z - 0.004, 1.36)], w, "steel", 48)
    for i in range(48):
        long = 0.10 if i % 4 == 0 else 0.055
        crate((0.016, long, 0.006), w @ turn(z=i * 7.5) @ at(0, 1.52 - long / 2, z), "rubber")
    for i in range(12):
        a = w @ turn(z=30 * i + 15)
        crate((0.34, 0.10, 0.24), a @ at(0, 1.84, 0.43), "orange" if i % 2 else "rib")
        crate((0.20, 0.03, 0.08), a @ at(0, 1.90, 0.45), "cyan" if i % 2 else "iron")
        for s in (-1, 1):
            put(bolt(a @ Vector((s * 0.13, 1.70, 0.93)), (0, 0, 1), 0.030, 0.022), "steel")
    for i in range(36):  # yellow and black round its edge
        crate((0.155, 0.012, 0.10), w @ turn(z=i * 10) @ at(0, 1.862, 0.80), "yellow" if i % 2 else "rubber")
    for angle in (-28, 150):  # the steps
        a = w @ turn(z=angle)
        for k in range(4):
            crate((0.95, 0.26, 0.05), a @ at(0, -2.66 + 0.235 * k, 0.19 + 0.20 * k), "iron")
            crate((0.95, 0.03, 0.055), a @ at(0, -2.79 + 0.235 * k, 0.19 + 0.20 * k), "yellow")
        for s in (-1, 1):
            put(profile([(-2.86, 0), (-2.60, 0), (-1.80, 0.75), (-1.80, 0.95), (-1.95, 0.95), (-2.86, 0.20)], 0.07), "orange", a @ at(s * 0.51, 0, 0))
    for i in range(3):  # clamps
        c = w @ turn(z=30 + 120 * i)
        crate((0.30, 0.34, 0.09), c @ at(0, 1.60, z + 0.03), "iron")
        put(profile([(0.16, 0), (-0.09, 0), (-0.14, 0.18), (-0.05, 0.24), (0.06, 0.15), (0.16, 0.06)], 0.18), "orange", c @ at(0, 1.62, z + 0.07))
    # thick cables that feed it
    for i, m in enumerate(("rubber", "red", "rubber")):
        hose([(x + 1.6, y - 1.0 - 0.14 * i, 0.60), (x + 2.0, y - 1.3 - 0.14 * i, 0.40), (x + 2.3, y - 1.7 - 0.1 * i, 0.05), (x + 3.0, y - 1.7 - 0.12 * i, 0.05)], 0.045, m)


def arm(name, foot, shoulder, elbow, wrist, tip, k, hanging=False):
    """A robot arm: its foot, two limbs and a hand with a welding tip, each turning on the one before."""
    foot, shoulder, elbow, wrist, tip = (Vector(p) for p in (foot, shoulder, elbow, wrist, tip))
    one, two, three = (f"{name}_{i}" for i in (1, 2, 3))
    s = -1 if hanging else 1
    w = at(*foot) @ (turn(x=180) if hanging else Matrix.Identity(4))
    round_([(0, 0.095 * k), (0.014 * k, 0.095 * k), (0.020 * k, 0.080 * k), (0.055 * k, 0.074 * k), (0.060 * k, 0.080 * k), (0.070 * k, 0.080 * k)], w, "iron", 24)
    round_([(0.055 * k, 0.0755 * k), (0.059 * k, 0.0755 * k)], w, "amber", 24)
    across = ((elbow - shoulder).normalized().cross((wrist - elbow).normalized())).normalized()

    def joint(p, r_, wide, part):
        r_, wide = r_ * k, wide * k
        rod(p - across * wide, p + across * wide, r_, "iron", 18, part)
        rod(p - across * (wide + 0.007 * k), p + across * (wide + 0.007 * k), r_ * 0.68, "orange", 14, part)
        rod(p - across * (wide + 0.012 * k), p + across * (wide + 0.012 * k), r_ * 0.30, "steel", 8, part)

    def limb(a, b, r1, r2, part, material):
        d = (b - a).normalized()
        n = d.cross(across)
        bm = bmesh.new()
        rows = []
        for p, r_ in ((a + d * 0.01, r1), (a + d * 0.07 * k, r1 * 1.05), (b - d * 0.09 * k, r2), (b - d * 0.01, r2 * 1.05)):
            rows.append([bm.verts.new(p + n * r_ * k * u + across * r_ * k * 0.62 * v) for u, v in ((-1, -0.55), (-0.55, -1), (0.55, -1), (1, -0.55), (1, 0.55), (0.55, 1), (-0.55, 1), (-1, 0.55))])
        for p, q in zip(rows, rows[1:]):
            for i in range(8):
                bm.faces.new((p[i], p[(i + 1) % 8], q[(i + 1) % 8], q[i]))
        bm.faces.new(rows[0])
        bm.faces.new(rows[-1])
        put(bm, material, part=part)

    rod(foot + Vector((0, 0, s * 0.07 * k)), shoulder - Vector((0, 0, s * 0.01 * k)), 0.058 * k, "yellow", 18, one, 0.050 * k)
    joint(shoulder, 0.054, 0.050, one)
    limb(shoulder, elbow, 0.048, 0.036, one, "yellow")
    d = (elbow - shoulder).normalized()
    n = d.cross(across)
    long = (elbow - shoulder).length
    rod(shoulder + d * long * 0.15 - n * 0.056 * k, shoulder + d * long * 0.5 - n * 0.048 * k, 0.014 * k, "iron", 10, one)
    rod(shoulder + d * long * 0.5 - n * 0.048 * k, shoulder + d * long * 0.82 - n * 0.040 * k, 0.007 * k, "steel", 8, one)
    joint(elbow, 0.044, 0.038, two)
    limb(elbow, wrist, 0.036, 0.024, two, "yellow")
    joint(wrist, 0.030, 0.027, three)
    d3 = (tip - wrist).normalized()
    reach = (tip - wrist).length

    def along(v):
        return wrist + d3 * v * reach

    rod(along(0.0), along(0.38), 0.022 * k, "iron", 14, three)
    rod(along(0.38), along(0.52), 0.027 * k, "brass", 14, three, 0.023 * k)
    rod(along(0.52), along(0.78), 0.014 * k, "copper", 12, three, 0.010 * k)
    rod(along(0.78), along(1.0), 0.008 * k, "steel", 10, three, 0.0035 * k)
    rod(along(0.985), along(1.02), 0.0055 * k, "hot", 8, three)
    ring(at(*along(0.50)) @ d3.to_track_quat("Z", "Y").to_matrix().to_4x4(), 0.0255 * k, 0.0035 * k, "cyan", 16, 4, three)
    put(cable([shoulder + (across * 0.055 - n * 0.02) * k, shoulder.lerp(elbow, 0.45) + (across * 0.06 - n * 0.075) * k, elbow + (across * 0.045 - n * 0.035) * k], 0.008 * k, 6, 5), "rubber", smooth=True, part=one)
    put(cable([elbow + n * 0.04 * k, elbow.lerp(wrist, 0.5) + Vector((0, 0, 0.075 * k)), wrist + Vector((0, 0, 0.040 * k)), along(0.35) + Vector((0.0, 0, 0.026 * k))], 0.006 * k, 6, 5), "red", smooth=True, part=two)
    hinges[one] = (shoulder - Vector((0, 0, s * 0.10 * k)), None)
    hinges[two] = (elbow, one)
    hinges[three] = (wrist, two)
    return tip


ARMS = {
    # foot, shoulder, elbow, wrist, tip, size, whether it hangs
    "left": ((0.30, 7.95, 4.58), (0.30, 7.95, 4.24), (-0.14, 7.80, 3.86), (0.06, 7.55, 3.42), (0.27, 7.42, 3.16), 2.1, True),
    "right": ((1.40, 7.95, 4.58), (1.40, 7.95, 4.20), (1.90, 7.72, 3.80), (1.76, 7.46, 3.38), (1.52, 7.32, 3.10), 2.3, True),
}


def cranes():
    """Two orange girders under the roof: from one hangs a tower, from the other a robot arm."""
    y, z = 9.9, 4.80
    truss((LEFT + 0.5, y, z), (RIGHT - 0.5, y, z), 0.42, 0.42, "orange", 0.055, 0.55)
    y2 = 7.95
    truss((LEFT + 0.5, y2, 5.12), (RIGHT - 0.5, y2, 5.12), 0.36, 0.40, "orange", 0.055, 0.60)
    for x in (0.30, 1.40):
        crate((0.58, 0.60, 0.22), (x, y2, 5.02), "iron")
        crate((0.66, 0.30, 0.10), (x, y2, 5.12), "yellow")
        crate((0.26, 0.26, 0.36), (x, y2, 4.76), "rib")
        for s in (-1, 1):
            crate((0.05, 0.30, 0.34), (x + s * 0.12, y2, 4.77), "orange")
    # the trolley with its hook, and slings to the tower
    x = HANG.x
    crate((0.80, 0.60, 0.24), (x, y, z - 0.10), "iron")
    crate((0.62, 0.64, 0.12), (x, y, z - 0.08), "yellow")
    for s in (-1, 1):
        rod((x + s * 0.3, y - 0.31, z - 0.02), (x + s * 0.3, y + 0.31, z - 0.02), 0.09, "steel", 12)
        rod((x + s * 0.06, y, z - 0.2), (x + s * 0.05, y, z - 0.42), 0.010, "iron", 5, "hang")
    crate((0.26, 0.12, 0.20), (x, y, z - 0.46), "yellow", "hang")
    rod((x, y, z - 0.55), (x, y, z - 0.64), 0.035, "iron", 8, "hang")
    top = Vector((x, y, z - 0.66))
    for s, t in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        rod(top, HANG + Vector((s * 0.42, t * 0.34, 0.34)), 0.012, "rubber", 5, "hang")
    piece("flak", built("flak", 4, 0), at(*HANG) @ turn(z=-68), 1.18, "foot", part="hang")
    hinges["hang"] = (Vector((x, y, z - 0.2)), None)
    # cables that sag under the roof
    for a, b, low in (((-6, 11, 5.2), (4, 11.2, 5.2), 0.55), ((-5, 8.8, 5.2), (3.8, 9.2, 5.2), 0.35)):
        a, b = Vector(a), Vector(b)
        hose([a, a.lerp(b, 0.3) - Vector((0, 0, low * 0.8)), a.lerp(b, 0.55) - Vector((0, 0, low)), a.lerp(b, 0.8) - Vector((0, 0, low * 0.6)), b], 0.022, "rubber")


HANG = Vector((-1.62, 9.9, 3.16))  # the foot of the tower that hangs


def others():
    """The towers that stand further back."""
    def stand(x, y, z, r_):
        round_([(0, r_ * 1.12), (z * 0.45, r_ * 1.12), (z * 0.6, r_), (z, r_), (z, r_ * 0.9)], (x, y, 0), "rib", 28)
        round_([(z * 0.60, r_ * 1.01), (z * 0.72, r_ * 1.01)], (x, y, 0), "amber", 28, bare=True)

    stand(-2.10, 11.5, 1.15, 1.15)
    piece("tesla", built("tesla", 5, 1), at(-2.10, 11.5, 1.15), 2.15, "foot")
    stand(-4.6, 12.0, 0.4, 1.1)
    piece("cryo", built("cryo", 5, 0), at(-4.6, 12.0, 0.4), 2.2, "foot")
    # the rockets stand on a lift of steel beside the gate
    x, y, z = -0.02, 11.5, 2.50
    crate((1.75, 1.6, 0.14), (x, y, z - 0.07), "iron", piece=1)
    crate((1.79, 0.05, 0.18), (x, y - 0.82, z - 0.07), "yellow", piece=1)
    for sx in (-1, 1):
        for sy in (-1, 1):
            beam_((x + sx * 0.75, y + sy * 0.65, 0), (x + sx * 0.75, y + sy * 0.65, z - 0.14), 0.13, "orange")
        beam_((x + sx * 0.75, y - 0.65, 0.1), (x - sx * 0.75, y - 0.65, z - 0.2), 0.07, "orange")
    piece("rockets", built("rockets", 5, 0, 1), at(x, y, z) @ turn(z=162), 1.5, "foot")


def exhibits():
    """More of the game's own things: towers being worked on, a dish, drones, mines, and what creatures leave."""
    back = BACK - 0.62
    piece("relay", built("relay", 5, 1), at(2.95, back, 3.95) @ turn(z=165), 1.35, "foot")
    piece("drone", built("drone"), at(-0.72, 10.6, 4.05) @ turn(x=8, z=205), 2.3, part="drone")
    hinges["drone"] = (Vector((-0.72, 10.6, 4.05)), None)
    piece("drone", built("drone"), at(3.35, 4.45, 1.545) @ turn(z=160), 2.0, "foot")
    piece("drone", built("drone"), at(-1.75, 5.2, 1.235) @ turn(z=215), 1.8, "foot")
    # a laser and a mortar on low stands, a minelayer behind them
    for name, how, (x, y), k, z in (("laser", (5, 1), (-3.9, 9.6), 2.0, -150), ("mortar", (5, 0, 0), (3.45, 11.2), 2.1, 160), ("minelayer", (4, 1), (-5.9, 6.4), 1.9, -160)):
        round_([(0, 1.12), (0.22, 1.12), (0.30, 1.02), (0.34, 1.02)], (x, y, 0), "rib", 28)
        round_([(0.225, 1.125), (0.25, 1.09)], (x, y, 0), "amber", 28, bare=True)
        piece(name, built(name, *how), at(x, y, 0.34) @ turn(z=z), k, "foot")
    # on the scaffold beside the platform
    piece("flamer", built("flamer", 3), at(2.92, 8.85, 3.27) @ turn(z=150), 1.15, "foot")
    piece("toxin", built("toxin", 2), at(2.92, 8.85, 1.65) @ turn(z=165), 1.10, "foot")
    # an open box of mines beside the platform, rockets in a rack
    w = at(-1.10, 3.75, 0) @ turn(z=18)
    crate((0.95, 0.70, 0.42), w @ at(0, 0, 0.21), "orange", piece=2)
    crate((0.87, 0.62, 0.02), w @ at(0, 0, 0.425), "rubber", piece=2)
    for i in range(4):
        for j in range(3):
            piece("mine", ["mine"], w @ at(-0.31 + 0.205 * i, -0.19 + 0.19 * j, 0.435) @ turn(z=20 * (i + j)), 1.0, "foot")
    for i in range(3):
        crate((1.0, 0.36, 0.05), (2.75, 5.05 - 0.02 * i, 0.10 + 0.42 * i), "iron", piece=2)
    for i in range(5):
        piece("rockets", ["tube_0"], at(2.36 + 0.195 * i, 5.03, 0.13) @ turn(x=90), 2.3, "foot")
    piece("shells", ["shellback"], at(-4.6, 9.4, 1.72) @ turn(z=200), 1.0, "foot")


def workbench():
    """In front at the left: a bench with a board of tools, a laptop, and what belongs to him."""
    y = 1.35
    x1 = -0.52
    x0 = x1 - 2.1
    xm = (x0 + x1) / 2
    for i in range(3):
        crate((2.1, 0.23, 0.06), (xm, y - 0.62 + 0.235 * i, 0.93), "wood")
    crate((2.12, 0.02, 0.09), (xm, y - 0.75, 0.92), "iron")
    for i in range(3):
        crate((0.62, 0.60, 0.72), (x1 - 0.36 - 0.68 * i, y - 0.36, 0.45), "rib")
        for j in range(3):
            crate((0.56, 0.02, 0.19), (x1 - 0.36 - 0.68 * i, y - 0.67, 0.22 + 0.22 * j), "blue" if i % 2 else "wall")
            rod((x1 - 0.46 - 0.68 * i, y - 0.70, 0.25 + 0.22 * j), (x1 - 0.26 - 0.68 * i, y - 0.70, 0.25 + 0.22 * j), 0.009, "steel", 6)
    # the board
    crate((2.1, 0.05, 0.62), (xm, y + 0.02, 1.27), "rib")
    crate((2.0, 0.02, 0.52), (xm, y - 0.012, 1.27), "wall")
    for x in (x0 + 0.03, x1 - 0.03):
        crate((0.06, 0.09, 0.66), (x, y + 0.02, 1.26), "rib")
    f = y - 0.035
    for i in range(3):
        wrench(at(x1 - 0.13 - 0.085 * i, f, 1.30 - 0.012 * i) @ turn(y=2 * i - 2), 0.15 + 0.018 * i)
    hammer(at(x1 - 0.44, f - 0.01, 1.24))
    for i, m in enumerate(("red", "yellow", "blue", "orange", "red")):
        driver(at(x1 - 0.13 - 0.065 * i, f, 1.24) @ turn(x=180), 0.07 + 0.015 * i, m)
    ring(at(x1 - 0.62, f, 1.44) @ turn(x=90), 0.075, 0.014, "orange", 18, 6)
    ring(at(x1 - 0.80, f, 1.44) @ turn(x=90), 0.070, 0.013, "rubber", 18, 6)
    piece("pulse", ["form_0_spin"], at(x1 - 0.78, f - 0.10, 1.22) @ turn(z=-90), 0.45)
    piece("railgun", ["barrels_until_4_level_3"], at(x1 - 1.45, f - 0.08, 1.50) @ turn(z=90), 0.80)
    def curl(u, v):
        return -0.014 * (2 * v - 1) ** 4
    sheet(0.40, 0.285, at(x1 - 1.40, f + 0.012, 1.25) @ turn(y=2), "sheet_a", (4, 3), curl)
    sheet(0.22, 0.31, at(x1 - 1.76, f + 0.010, 1.25) @ turn(y=-4), "sheet_b", (3, 4), curl)
    # a lamp over it
    crate((1.3, 0.12, 0.05), (xm, y - 0.20, 1.66), "orange")
    crate((1.2, 0.06, 0.012), (xm, y - 0.20, 1.63), "tube")
    # the laptop, a mug, a radio, a plant in a shell case
    w = at(x1 - 0.28, y - 0.42, 0.965) @ turn(z=-16)
    crate((0.36, 0.25, 0.022), w, "rib")
    crate((0.31, 0.13, 0.006), w @ at(0, 0.03, 0.013), "rubber")
    lid = w @ at(0, 0.125, 0.012) @ turn(x=-14)
    crate((0.36, 0.014, 0.25), lid @ at(0, 0.008, 0.125), "rib")
    sheet(0.33, 0.22, lid @ at(0, -0.001, 0.127), "screen_b")
    mug((x1 - 0.05, y - 0.30, 0.96))
    radio((x1 - 0.92, y - 0.24, 0.96))
    plant((x1 - 1.45, y - 0.18, 1.045))
    piece("laser", ["head", "barrels_until_4_level_3"], at(x1 - 0.60, y - 0.33, 0.96) @ turn(z=-125), 0.34, "foot")
    piece("mine", ["mine"], at(x1 - 0.12, y - 0.60, 0.962), 0.55, "foot")
    piece("shells", ["crawler"], at(x1 - 1.78, y - 0.36, 0.96) @ turn(z=-150), 0.42, "foot")
    for i in range(3):
        piece("rockets", ["tube_0"], at(x1 - 1.12 - 0.075 * i, y - 0.10, 0.965) @ turn(x=82), 0.66, "foot")
    for i, m in enumerate(("blue", "cream", "red")):
        crate((0.20, 0.27, 0.026), at(x1 - 1.45, y - 0.40, 0.975 + 0.028 * i) @ turn(z=(8, -5, 14)[i]), m)


def console():
    """In front at the right: the edge of a desk of screens and keys."""
    w = at(0.90, -0.35, 0) @ turn(z=-24)
    put(profile([(-0.34, 0), (0.30, 0), (0.30, 0.94), (0.20, 0.96), (-0.34, 0.76)], 1.0), "wall", w)
    put(profile([(-0.36, 0.70), (-0.36, 0.775), (0.20, 0.980), (0.22, 0.90)], 1.04), "rib", w)
    slope = w @ at(0, -0.075, 0.879) @ turn(x=20.1)
    crate((0.42, 0.34, 0.016), slope @ at(-0.24, 0, 0.012), "rubber")
    sheet(0.38, 0.30, slope @ at(-0.24, 0, 0.0215) @ turn(x=-90), "screen_a")
    for i in range(6):
        for j in range(4):
            crate((0.040, 0.036, 0.014), slope @ at(0.09 + 0.055 * i, -0.10 + 0.052 * j, 0.014), ("cream", "orange", "blue", "rib")[(i * 5 + j * 3) % 7 % 4])
    for i in range(3):
        round_([(0, 0.016), (0.012, 0.015)], slope @ at(0.10 + 0.07 * i, 0.135, 0.008), ("green", "amber", "alarm")[i], 12)
    for i, m in enumerate(("red", "rubber", "yellow")):
        hose([w @ Vector((-0.30 + 0.1 * i, -0.35, 0.50)), w @ Vector((-0.32 + 0.1 * i, -0.50, 0.30)), w @ Vector((-0.45 + 0.1 * i, -0.55, 0.04)), w @ Vector((-0.9 + 0.1 * i, -0.45, 0.02))], 0.013, m)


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
    rod(w @ Vector((0.10, 0.02, 0.14)), w @ Vector((0.17, 0.02, 0.36)), 0.0022, "steel", 5)


def wrench(where, long, material="steel"):
    bm = profile([(-0.010, 0), (0.010, 0), (0.012, long), (0.026, long + 0.02), (0.024, long + 0.05), (0.010, long + 0.055), (0.008, long + 0.030), (-0.008, long + 0.030), (-0.010, long + 0.055), (-0.024, long + 0.05), (-0.026, long + 0.02), (-0.012, long)], 0.010)
    put(bm, material, where @ turn(z=90))


def driver(where, long, material):
    round_([(0, 0.010), (0.01, 0.014), (0.07, 0.013), (0.085, 0.008)], where, material, 10)
    round_([(0.085, 0.0035), (0.085 + long, 0.003)], where, "steel", 6)


def hammer(where):
    rod(where @ Vector((0, 0, 0)), where @ Vector((0, 0, 0.24)), 0.011, "wood", 8)
    rod(where @ Vector((-0.05, 0, 0.25)), where @ Vector((0.05, 0, 0.25)), 0.019, "iron", 10)


def mug(where):
    w = at(*where)
    round_([(0, 0.034), (0.004, 0.038), (0.092, 0.040), (0.096, 0.040), (0.096, 0.035), (0.080, 0.035)], w, "cream", 20)
    round_([(0.079, 0.0352), (0.080, 0.0350)], w, "coffee", 16)
    put(cable([(0.038, 0, 0.078), (0.062, 0, 0.076), (0.070, 0, 0.052), (0.058, 0, 0.026), (0.037, 0, 0.022)], 0.006, 6, 4), "cream", w @ turn(z=-160), smooth=True)
    round_([(0.030, 0.0405), (0.050, 0.0408)], w, "orange", 20)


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
    warm, cool, dusk, ember = (1.0, 0.58, 0.26), (0.55, 0.78, 1.0), (0.78, 0.30, 0.95), (1.0, 0.36, 0.08)
    # daylight through the glass
    for y, k in ((2.5, 0.3), (6.3, 0.6), (10.1, 0.8), (14.1, 0.4)):
        for x in (LEFT + 5.0, LEFT + 9.0):
            light("AREA", (x, y, ROOF + 0.40), (x, y, 0), 330 * k, cool, 1.7, 2.9)
    # dusk through the gate
    light("AREA", (-3.1, 16.9, 2.6), (-1.2, 7.0, 0.0), 430, dusk, 4.6, 3.8)
    light("AREA", (-3.1, 16.7, 0.6), (-2.5, 10.0, 1.5), 170, (1.0, 0.36, 0.34), 4.6, 0.8)
    # warm lamps: on the platform, on the wall, on the tower that hangs, on the bench
    light("SPOT", (3.6, 3.6, 4.9), (PLACE.x, PLACE.y, 1.0), 800, warm, 0.12, 62)
    light("AREA", (2.0, 13.6, 5.3), (2.0, 15.8, 2.0), 60, (0.30, 0.50, 1.0), 3.0, 0.4)
    light("SPOT", (-3.6, 6.6, 3.9), tuple(HANG + Vector((0, 0, 0.5))), 700, warm, 0.12, 48)
    light("SPOT", (0.9, 8.9, 4.9), (-0.02, 11.5, 3.1), 420, warm, 0.12, 48)
    light("AREA", (-1.57, 1.14, 1.62), (-1.57, 1.25, 1.1), 14, warm, 1.2, 0.07)
    light("AREA", (1.6, -2.6, 3.6), (0.2, 1.2, 0.8), 34, (1.0, 0.80, 0.62), 1.2)
    light("POINT", (FAN[0], BACK - 0.8, FAN[1]), (0, 0, 0), 70, ember, 0.4)
    for x, y, z in ((PLACE.x - 1.7, PLACE.y - 1.7, 0.65), (PLACE.x + 1.9, PLACE.y - 1.3, 0.65)):
        light("POINT", (x, y, z), (0, 0, 0), 14, (0.1, 0.7, 1.0), 0.25)
    light("POINT", (-2.10, 10.3, 2.8), (0, 0, 0), 60, (0.75, 0.25, 1.0), 0.4)
    for name in ARMS:  # where they weld
        p = Vector(ARMS[name][4])
        light("POINT", tuple(p), (0, 0, 0), 26, (1.0, 0.62, 0.30), 0.05)
    world = bpy.data.worlds.new("world")
    bpy.context.scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.012, 0.014, 0.030, 1)


def dummy(where=None):
    """Something of his size where he stands. Returns its objects."""
    out = [
        put(dome((0.085, 0.105, 0.125), (0, -0.01, 1.62), -1, (20, 14)), "skin", smooth=True),
        put(dome((0.23, 0.14, 0.33), (0, 0.0, 1.17), -1, (20, 14)), "orange", smooth=True),
        put(dome((0.25, 0.11, 0.09), (0, 0.0, 1.40), -1, (20, 12)), "orange", smooth=True),
        rod((0, 0, 1.40), (0, -0.01, 1.55), 0.06, "skin", 12),
        put(rings([(0, 0.17), (0.5, 0.18), (0.95, 0.19)], 14), "orange", smooth=True),
        rod((-0.24, 0, 1.40), (-0.31, -0.04, 1.14), 0.055, "orange", 10),
        rod((-0.31, -0.04, 1.14), (-0.16, -0.24, 1.04), 0.045, "skin", 10),
        rod((0.24, 0, 1.40), (0.34, -0.08, 1.17), 0.055, "orange", 10),
        rod((0.34, -0.08, 1.17), (0.46, -0.26, 1.30), 0.045, "skin", 10),
    ]
    for o in out:
        o.data.transform(where if where is not None else turn(z=FACING))
    return out


def build():
    for name in STUFF:
        stuff(name)
    for name, (colour, strength) in GLOWS.items():
        glow(name, colour, strength)
    shell = glow("carapace", (0, 0, 0), 0)
    corner = shell.node_tree.nodes.new("ShaderNodeVertexColor")
    shell.node_tree.links.new(corner.outputs[0], shell.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
    flames("flames", (FAN[0], BACK + 0.17, FAN[1] - 0.10), 0.62)
    for name, image in drawings().items():
        pictured(name, image, 2.2 if name.startswith("screen") else 0)
    pictured("outside", outside(), 1.0)
    hall()
    back_wall()
    platform()
    scaffold(2.15, 8.4, 3.55, 9.3, 2, 1.62)
    scaffold(-3.75, 7.2, -2.75, 8.0, 1, 1.75, False)
    cranes()
    tips = [arm(name, *a) for name, a in ARMS.items()]
    others()
    crates()
    exhibits()
    workbench()
    console()
    lights()
    return tips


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
    piece("pulse", built("pulse", 5, 0, 0), at(*PLACE) @ turn(z=150), SCALE, "foot")
    scene = bpy.context.scene
    cycles(24)
    scene.view_settings.view_transform = "Raw"
    scene.render.image_settings.file_format = "OPEN_EXR"
    for name, (a, b), size in (("camera", CAMERA, (618, 1372)), ("near", NEAR, (618, 1372)), ("wide", CAMERA, (915, 1220))):
        if name != "camera" and asked("one"):
            continue
        scene.render.resolution_x, scene.render.resolution_y = size
        scene.camera = looking(name, a, b)
        scene.render.filepath = str(WORK / "draft.exr")
        bpy.ops.render.render(write_still=True)
        i = bpy.data.images.load(str(WORK / "draft.exr"))
        values = np.array(i.pixels[:], np.float32).reshape(-1, 4)[:, :3]
        bpy.data.images.remove(i)
        shown = bpy.data.images.new("draft", *size)
        shown.pixels.foreach_set(np.hstack([finished(values), np.ones((len(values), 1), np.float32)]).astype(np.float32).ravel())
        shown.filepath_raw, shown.file_format = str(WORK / f"draft_{name}.png"), "PNG"
        shown.save()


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


def wires(name, which, where, colour, strength, view, thick=0.0005, longest=0.055, fill=0.10):
    """A tower as a flat drawing of light: seen from -y after `view`, only what faces the viewer, then put `where`."""
    out = []
    for each in which:
        mesh, world, _ = model(name)[each]
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bm.transform(view @ world)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=0.0008)
        bmesh.ops.dissolve_limit(bm, angle_limit=0.12, verts=bm.verts, edges=bm.edges)
        bm.normal_update()
        for e in bm.edges:
            sharp = len(e.link_faces) != 2 or e.calc_face_angle() > 0.45 or (e.link_faces[0].normal.y < 0) != (e.link_faces[1].normal.y < 0)
            if e.calc_length() > longest and sharp and any(f.normal.y < -0.02 for f in e.link_faces):
                a, b = (where @ v.co for v in e.verts)
                n = (b - a).cross(Vector((0, 1, 0)))
                if n.length > 1e-7:
                    n = n.normalized() * thick
                    out.append(([a - n, b - n, b + n, a + n], [(*colour, strength)] * 4, [(0, 1, 2, 3)]))
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.normal.y > -0.02], context="FACES")
        bm.verts.index_update()
        points = [where @ v.co for v in bm.verts]
        out.append((points, [(*colour, fill)] * len(points), [tuple(v.index for v in f.verts) for f in bm.faces]))
        bm.free()
    return out


def spray(at_, count, long, colour, hot):
    """Sparks that fly from a point: thin, bright, falling."""
    out = []
    for i in range(count):
        a, b = chance.uniform(0, math.tau), chance.uniform(-0.5, 0.9)
        way = Vector((math.cos(a) * math.cos(b), math.sin(a) * math.cos(b), math.sin(b)))
        far = long * chance.uniform(0.35, 1.0)
        p0 = way * far * 0.15
        p1 = way * far + Vector((0, 0, -0.5 * far * far / long))
        side = (p1 - p0).cross(CAMERA[0] - Vector(at_)).normalized() * 0.0045
        middle = (p0 + p1) / 2 + Vector((0, 0, 0.10 * far))
        out.append(([p0 - side * 0.3, p0 + side * 0.3, middle - side, middle + side, p1], [(*hot, 0.9)] * 2 + [(*hot, 1.0)] * 2 + [(*colour, 0.2)], [(0, 1, 3, 2), (2, 3, 4)]))
    return out


def floating(name, where, wide, high, tower, parts_, view, boxes=3):
    """A screen of light in the air: a tower drawn in cyan, and notes in orange beside it."""
    cyan, amber, deep = (0.10, 0.80, 1.0), (1.0, 0.45, 0.06), (0.004, 0.085, 0.115)
    out = []

    def quad(x0, z0, x1, z1, y, colour, strength):
        out.append(([Vector((x0, y, z0)), Vector((x1, y, z0)), Vector((x1, y, z1)), Vector((x0, y, z1))], [(*colour, strength)] * 4, [(0, 1, 2, 3)]))

    def line(a, b, t, colour, strength, y=-0.003):
        a, b = Vector((a[0], y, a[1])), Vector((b[0], y, b[1]))
        n = (b - a).cross(Vector((0, 1, 0))).normalized() * t / 2
        out.append(([a - n, b - n, b + n, a + n], [(*colour, strength)] * 4, [(0, 1, 2, 3)]))

    w, h, c = wide / 2, high / 2, 0.012
    out.append(([Vector(p) for p in ((0, 0, 0), (-w + c, 0, -h), (w - c, 0, -h), (w, 0, -h + c), (w, 0, h - c), (w - c, 0, h), (-w + c, 0, h), (-w, 0, h - c), (-w, 0, -h + c))],
        [(*deep, 0.62)] + [(0.01, 0.16, 0.21, 0.74)] * 8, [(0, i, i % 8 + 1) for i in range(1, 9)]))
    rim = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
    for a, b in zip(rim, rim[1:] + rim[:1]):
        line(a, b, 0.0022, cyan, 0.95)
    line((-w + 0.012, h - 0.018), (w * 0.2, h - 0.018), 0.0030, cyan, 0.9)
    line((w * 0.75, h - 0.018), (w - 0.012, h - 0.018), 0.0030, amber, 0.95)
    for i in range(1, 7):
        line((-w + 0.004, -h + i * high / 7), (w - 0.004, -h + i * high / 7), 0.0006, cyan, 0.16, -0.001)
    for i in range(1, 9):
        line((-w + i * wide / 9, -h + 0.004), (-w + i * wide / 9, h - 0.004), 0.0006, cyan, 0.16, -0.001)
    k = high * 0.78
    out.extend(wires(tower, parts_, at(-w * (0.36 if boxes else 0.0), -0.004, -h * 0.72) @ Matrix.Diagonal((k, k * 0.004, k, 1)), cyan, 0.90, view))
    for i in range(boxes):  # notes, each with a line to what it is about
        z = h * (0.42 - 0.52 * i)
        x0, x1 = w * 0.40, w * 0.90
        for a, b in (((x0, z), (x1, z)), ((x0, z - h * 0.36), (x1, z - h * 0.36)), ((x0, z), (x0, z - h * 0.36)), ((x1, z), (x1, z - h * 0.36))):
            line(a, b, 0.0014, amber, 0.95)
        for j in range(3):
            line((x0 + 0.005, z - h * (0.08 + 0.10 * j)), (x0 + (x1 - x0) * (0.85 - 0.22 * ((i + j) % 3)), z - h * (0.08 + 0.10 * j)), 0.0020, amber, 0.75)
        line((x0, z - h * 0.18), (-w * (0.10 + 0.08 * i), h * (0.25 - 0.32 * i)), 0.0011, amber, 0.7)
    o = painted(name, out)
    o.matrix_world = Matrix.Translation(where) @ (Vector(where) - CAMERA[0]).to_track_quat("Y", "Z").to_matrix().to_4x4()
    return o


def picture_point(u, v, d):
    """A point seen by `camera` on a phone, u and v from 0 to 1 from the upper left corner, at a depth."""
    ahead = (CAMERA[1] - CAMERA[0]).normalized()
    right = ahead.cross(Vector((0, 0, 1))).normalized()
    up = right.cross(ahead)
    h = 2 * math.tan(math.radians(22.5)) * d
    return CAMERA[0] + ahead * d + right * (u - 0.5) * h * 0.45 + up * (0.5 - v) * h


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
    warm, ember, cool, dusk = (1.0, 0.60, 0.26), (1.0, 0.30, 0.05), (0.45, 0.72, 1.0), (0.55, 0.16, 0.60)
    g = (GATE[0] + GATE[1]) / 2
    painted("haze", [disc((g, BACK - 0.35, 1.7), 5.0, dusk, 0.13, eye, 28, 1.3, 0.75), disc((1.9, 13.6, 2.4), 4.2, (0.030, 0.075, 0.190), 0.62, eye, 28, 0.9)])
    painted("shafts", [beam((x, y, ROOF + 0.25), (x - 0.9, y - 0.5, 0.6), 0.85, 1.25, cool, k, eye) for x, y, k in ((LEFT + 9.0, 12.8, 0.08), (LEFT + 5.0, 10.4, 0.13), (LEFT + 5.0, 9.3, 0.08))])
    halos = [disc((FAN[0], BACK - 0.6, FAN[1]), 1.25, ember, 0.20, eye), disc((-2.10, 10.4, 2.75), 0.95, (0.70, 0.28, 1.0), 0.16, eye)]
    for x in (GATE[0] + 1.6, g, GATE[1] - 1.4):
        halos.append(disc((x, BACK - 0.42, GATE[2] + 0.12), 0.70, warm, 0.24, eye, 16, 2.2, 0.45))
    for x in (0.62, 2.88, 4.2):
        halos.append(disc((x, BACK - 0.6, 3.55), 0.50, warm, 0.24, eye, 16, 2.2))
    for a in (0.7, 2.0, 3.4, 4.6, 5.6):
        halos.append(disc((PLACE.x + 1.95 * math.cos(a), PLACE.y + 1.95 * math.sin(a), 0.73), 0.34, (0.1, 0.7, 1.0), 0.16, eye, 14, 2.0, 0.6))
    painted("halos", halos)
    moves = {}
    for name, a in ARMS.items():
        tip = Vector(a[4])
        o = painted(f"weld_{name}", [disc((0, 0, 0), 0.42, (1.0, 0.66, 0.30), 0.50, eye - tip, 18, 2.4), disc((0, 0, 0), 0.055, (1.0, 0.97, 0.85), 1.0, eye - tip, 12, 0.7)] + spray(tip, 34, 0.42, (1.0, 0.35, 0.03), (1.0, 0.80, 0.35)))
        o.location = tip
        moves[o.name] = o
    view = turn(x=14) @ turn(z=-38)
    moves["screen_left"] = floating("screen_left", picture_point(-0.20, 0.36, 3.3), 0.34, 0.23, "railgun", built("railgun", 3), turn(x=14) @ turn(z=-60))
    moves["screen_right"] = floating("screen_right", picture_point(0.795, 0.545, 2.0), 0.255, 0.165, "pulse", built("pulse", 3), view)
    motes = []
    for i in range(60):
        u, v, d = chance.uniform(-0.3, 1.3), chance.uniform(0.02, 0.55), chance.uniform(1.6, 9)
        p = picture_point(u, v, d)
        r_ = d * chance.uniform(0.0006, 0.0013)
        q = (eye - p).to_track_quat("Z", "Y")
        c = cool if i % 3 else warm
        motes.append(([p] + [p + q @ Vector((r_ * math.cos(a), r_ * math.sin(a), 0)) for a in (0, 1.047, 2.094, 3.142, 4.189, 5.236)], [(*c, 0.5)] + [(*c, 0.0)] * 6, [(0, 1 + j, 1 + (j + 1) % 6) for j in range(6)]))
    moves["dust"] = painted("dust", motes)
    return moves


# ── from the room to pictures ──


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
                    if facing <= (-0.25 if moves else 0.01):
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
    # (Blender packs for the shape of the picture that is active in the material: a square one, or everything is stretched)
    square = bpy.data.images.get("square") or bpy.data.images.new("square", 8, 8)
    nodes = []
    for m in {m for m in mesh.materials if m}:
        node = m.node_tree.nodes.new("ShaderNodeTexImage")
        node.image = square
        m.node_tree.nodes.active = node
        nodes.append((m.node_tree.nodes, node))
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method="FRACTION", margin=0.0011, shape_method="CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")
    for tree, node in nodes:
        tree.remove(node)
    mesh.uv_layers["bake"].uv.foreach_get("vector", loops.reshape(-1))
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
    doubles.append(put(stand_in, "skin", at(*PLACE) @ Matrix.Scale(SCALE, 4)))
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
    # a third of what is wanted goes into each picture
    groups, full = ([], [], []), [0.0, 0.0, 0.0]
    for o in sorted(everything, key=lambda o: (o not in of, -wants[o])):
        g = 0 if o in of else full.index(min(full))
        groups[g].append(o)
        full[g] += wants[o]
    print("wanted:", [round(f, 3) for f in full], "faces seen:", sum(int((c > 0).sum()) for c in close.values()), "of", sum(len(c) for c in close.values()))
    rooms = []
    for name, group in zip(("room_a", "room_b", "room_c"), groups):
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

    r = math.radians
    for o in moving.values():
        o.rotation_mode = "XYZ"
    keys(moving["fan"], "rotation_euler", 1, [(i / 8, i * math.tau / 4) for i in range(9)], "LINEAR")
    # the arms: they reach for the tower, weld, draw back, and look at it from the other side
    for name, s, late in (("left", 1, 0.0), ("right", -1, 0.5)):
        def when(*steps):
            """The steps, begun later in the loop: cut where the loop begins, where the arm rests."""
            if not late:
                return steps
            return ((0, 0), *((t + late, v) for t, v in steps if 0 < t < 0.5), (1, 0))
        keys(moving[f"{name}_1"], "rotation_euler", 2, when((0, 0), (0.08, 0), (0.16, r(-7 * s)), (0.24, r(-7 * s)), (0.33, r(4 * s)), (0.40, r(4 * s)), (0.47, 0), (1, 0)))
        keys(moving[f"{name}_2"], "rotation_euler", 1, when((0, 0), (0.07, 0), (0.15, r(-8)), (0.25, r(-8)), (0.34, r(3)), (0.41, r(3)), (0.48, 0), (1, 0)))
        keys(moving[f"{name}_3"], "rotation_euler", 1, when((0, 0), (0.09, 0), (0.17, r(16)), (0.20, r(9)), (0.24, r(15)), (0.34, r(-7)), (0.42, r(-7)), (0.48, 0), (1, 0)))
        # it welds while it rests at the tower: light that flickers, in a few short fits
        o = moving[f"weld_{name}"]
        begin = 0.56 if not late else 0.06
        fits = [(0, 0.001)]
        for start, count in ((begin, 7), (begin + 0.17, 5), (begin + 0.30, 8)):
            fits.append((start - 0.004, 0.001))
            for i in range(count):
                fits.append((start + i * 0.0075, chance.uniform(0.55, 1.15)))
            fits.append((start + count * 0.0075, 0.001))
        fits.append((1, 0.001))
        for axis in range(3):
            keys(o, "scale", axis, [(t, v - 1) for t, v in fits], "LINEAR")
    swing(moving["hang"], "rotation_euler", 0, r(0.9), 2)
    swing(moving["drone"], "location", 0, 0.22, 1)
    swing(moving["drone"], "location", 1, 0.12, 2, 0.2)
    swing(moving["drone"], "location", 2, 0.05, 3)
    swing(moving["drone"], "rotation_euler", 2, r(9), 1, 0.3)
    swing(moving["hang"], "rotation_euler", 1, r(0.6), 1, 0.2)
    for name, late in (("screen_left", 0.0), ("screen_right", 0.4)):
        swing(moving[name], "location", 2, 0.006, 2, late)
        swing(moving[name], "location", 0, 0.003, 1, late)
    for axis, by in ((0, 0.10), (1, 0.06), (2, 0.09)):
        swing(moving["dust"], "location", axis, by, 1, 0.3 * axis)


# ── the file ──


LAMPS = (  # for him, then the tower from the front and from behind, and an edge of violet on him: where, colour, watts
    ((0.95, -1.75, 2.30), (1.0, 0.78, 0.56), 95),
    ((4.10, 3.90, 4.60), (1.0, 0.77, 0.52), 2100),
    ((-0.90, 8.60, 4.20), (0.42, 0.48, 1.0), 1100),
    ((-1.00, 0.85, 1.85), (0.72, 0.42, 1.0), 20),
)


def points(tips):
    def point(name, matrix, **more):
        o = bpy.data.objects.new(name, None)
        bpy.context.scene.collection.objects.link(o)
        o.matrix_world = matrix
        for k, v in more.items():
            o[k] = v

    # a camera looks along its -z; an empty's +y becomes -z in the file
    for name, (a, b) in (("camera", CAMERA), ("camera_near", NEAR)):
        point(name, Matrix.Translation(a) @ (b - a).to_track_quat("-Z", "Y").to_matrix().to_4x4() @ turn(x=-90))
    point("stand", turn(z=180 + FACING))
    point("bench", at(*PLACE) @ turn(z=150) @ Matrix.Scale(SCALE, 4))
    for i, tip in enumerate(tips):
        point(f"fx_{i}", at(*tip) @ turn(z=180))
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
    people = [f for f in (ROOT / "assets/models/reyes.glb", ROOT.parent / "game3-people/assets/models/reyes.glb", ROOT.parent / "game3-people/assets/models/nwosu.glb") if f.exists()]
    if people:  # somebody real, if there is one yet
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(people[0]))
        for o in set(bpy.data.objects) - before:
            if not o.parent:
                o.matrix_world = named["stand"].matrix_world @ o.matrix_world
    else:
        dummy(named["stand"].matrix_world @ turn(z=180))
    for i in range(len(LAMPS)):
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
    towers = {"pulse": ("pulse", 1), "tesla": ("tesla", 5, 1), "railgun": ("railgun", 3)}
    shots = [("camera", "railgun", 0, (824, 1830)), ("camera_near", "pulse", 30, (824, 1830)), ("camera", "tesla", 162, (824, 1830)), ("camera", "pulse", 200, (1000, 1333))]
    if asked("one"):
        shots = shots[:2]
    shown = []
    for i, (view, tower, frame, size) in enumerate(shots):
        for o in shown:
            bpy.data.objects.remove(o)
        shown = piece(tower, built(*towers[tower]), named["bench"].matrix_world.normalized() @ Matrix.Identity(4), SCALE, "foot")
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
    if asked("outside"):
        outside()
        return
    tips = build()
    if asked("draft"):
        draft()
        return
    rooms, moving = bake(64 if asked("quick") else 128 if asked("half") else 192)
    moving.update(air())
    animate(moving)
    points(tips)
    export()
    look()


main()
