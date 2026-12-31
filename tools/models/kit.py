"""What every model is built from: shapes, materials, and how a model gets into the game.

Each model is built twice by the same script. The detailed one has every bolt and vein. The light
one, for the game, has the same outline with few triangles, and what it lacks is baked into its
textures from the detailed one: relief, colour, wear, shade, and the light that glowing parts throw
on what is next to them.

Models stand on z = 0 and face +y, which becomes Bevy's forward (-z) in the exported file. A hex
of the map is one unit across its flats.
"""
import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector, noise
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[2]
TEXTURE = 1024
GLOW = 2.5
MATERIALS = {
    # name: colour, its other tone, what shows where edges are worn (or None), metallic, roughness, size of its grain, relief, glow
    "hull": ((0.27, 0.32, 0.41), (0.17, 0.21, 0.29), (0.62, 0.64, 0.66), 0.55, 0.42, 9, 0.10, 0),
    "dark": ((0.050, 0.060, 0.085), (0.025, 0.030, 0.045), (0.26, 0.28, 0.31), 0.6, 0.48, 14, 0.12, 0),
    "cyan": ((0.0, 0.55, 1.0), (0.0, 0.40, 0.95), None, 0.0, 0.4, 30, 0, 1),
    "shell": ((0.085, 0.034, 0.075), (0.030, 0.012, 0.034), (0.25, 0.12, 0.17), 0.15, 0.34, 16, 0.35, 0),
    "flesh": ((0.110, 0.032, 0.055), (0.045, 0.014, 0.028), None, 0.0, 0.5, 34, 0.45, 0),
    "horn": ((0.34, 0.23, 0.20), (0.15, 0.085, 0.085), (0.55, 0.43, 0.36), 0.0, 0.42, 22, 0.25, 0),
    "orange": ((1.0, 0.16, 0.0), (1.0, 0.26, 0.01), None, 0.0, 0.4, 30, 0, 1),
    "green": ((0.20, 1.0, 0.36), (0.36, 1.0, 0.55), None, 0.0, 0.35, 24, 0, 1),
    "violet": ((0.46, 0.24, 1.0), (0.62, 0.42, 1.0), None, 0.0, 0.35, 24, 0, 1),
    "rock": ((0.060, 0.050, 0.056), (0.022, 0.018, 0.024), (0.17, 0.14, 0.14), 0.0, 0.86, 9, 1.0, 0),
    # the hollow ones: chalk, glass, and nothing inside
    "chalk": ((0.70, 0.66, 0.72), (0.42, 0.37, 0.47), (0.92, 0.90, 0.94), 0.0, 0.55, 12, 0.45, 0),
    "glass": ((0.62, 0.34, 0.52), (0.34, 0.12, 0.32), (0.98, 0.90, 0.97), 0.1, 0.16, 7, 0.06, 0),
    "void": ((0.020, 0.012, 0.026), (0.007, 0.004, 0.011), None, 0.0, 0.5, 20, 0.3, 0),
    "rose": ((1.0, 0.02, 0.22), (1.0, 0.06, 0.32), None, 0.0, 0.3, 24, 0, 1),
    "veil": ((0.075, 0.050, 0.140), (0.030, 0.020, 0.070), None, 0.0, 0.45, 12, 0.25, 0),
}
# the veins that glow in a creature's skin: how fine, how wide, and how much of the skin has none
VEINS = {"shell": (11, 0.055, 0.50), "flesh": (11, 0.055, 0.50), "horn": None, "rock": (6.5, 0.075, 0.30), "veil": (9, 0.05, 0.52), "chalk": (8, 0.045, 0.52), "glass": None, "void": (9, 0.05, 0.50)}
LIGHTS = {  # what glows in a creature, and what it turns to where it is brightest
    "orange": ((1.0, 0.17, 0.0), (1.0, 0.46, 0.06)),
    "green": ((0.16, 1.0, 0.32), (0.62, 1.0, 0.70)),
    "violet": ((0.40, 0.18, 1.0), (0.74, 0.60, 1.0)),
    "rose": ((1.0, 0.015, 0.20), (1.0, 0.22, 0.46)),
}
disguise = {}  # lets one creature's script make another of the same build: {"name", "more", ...}, see husk.py
look = {"light": "orange", "veins": {}, "tones": {}}  # how the creature that is being made differs from the others


class level:
    """Which of the two models is being built."""

    low = False


def use_graphics_card():
    """Cycles on the graphics card when there is one it can use."""
    settings = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "ONEAPI"):
        try:
            settings.compute_device_type = kind
        except TypeError:
            continue
        settings.get_devices()
        found = [d for d in settings.devices if d.type == kind]
        if found:
            for d in settings.devices:
                d.use = d.type == kind
            bpy.context.scene.cycles.device = "GPU"
            return kind
    return "processor"


def fewer(n, least=5):
    return n if not level.low or n <= 8 else max(least, round(n * 0.36))


def material(name):
    """A material with tones, worn edges and grain. Its values are kept, to be baked one by one."""
    colour, other, worn, metallic, roughness, grain, relief, glow = MATERIALS[name]
    colour, other = look["tones"].get(name, (colour, other))
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]
    where = nodes.new("ShaderNodeTexCoord").outputs["Object"]

    def noise(scale, detail=6):
        t = nodes.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = scale, detail
        links.new(where, t.inputs["Vector"])
        return t.outputs["Fac"]

    def remap(value, a, b, c, d):
        t = nodes.new("ShaderNodeMapRange")
        for i, x in enumerate((a, b, c, d)):
            t.inputs[i + 1].default_value = x
        links.new(value, t.inputs[0])
        return t.outputs[0]

    def mix(fac, a, b):
        t = nodes.new("ShaderNodeMix")
        t.data_type = "RGBA"
        links.new(fac, t.inputs[0])
        for x, socket in ((a, t.inputs[6]), (b, t.inputs[7])):
            if isinstance(x, tuple):
                socket.default_value = (*x, 1)
            else:
                links.new(x, socket)
        return t.outputs[2]

    def maths(kind, a, b):
        t = nodes.new("ShaderNodeMath")
        t.operation = kind
        for x, socket in ((a, t.inputs[0]), (b, t.inputs[1])):
            if isinstance(x, (int, float)):
                socket.default_value = x
            else:
                links.new(x, socket)
        return t.outputs[0]

    tone = mix(remap(noise(grain), 0.36, 0.64, 0, 1), colour, other)
    rough = remap(noise(grain * 2.3), 0.3, 0.7, roughness - 0.12, roughness + 0.14)
    if worn:
        # an edge is where the rounded surface leaves the real one
        soft = nodes.new("ShaderNodeBevel")
        soft.samples = 8
        soft.inputs["Radius"].default_value = 0.007
        dot = nodes.new("ShaderNodeVectorMath")
        dot.operation = "DOT_PRODUCT"
        links.new(soft.outputs[0], dot.inputs[0])
        links.new(nodes.new("ShaderNodeNewGeometry").outputs["Normal"], dot.inputs[1])
        edge = remap(dot.outputs["Value"], 0.985, 0.90, 0, 1)
        wear = maths("MULTIPLY", edge, remap(noise(38), 0.40, 0.56, 0.15, 1))
        tone = mix(wear, tone, worn)
    links.new(tone, shader.inputs["Base Color"])
    links.new(rough, shader.inputs["Roughness"])
    shader.inputs["Metallic"].default_value = metallic
    if relief:
        bump = nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = relief
        bump.inputs["Distance"].default_value = 0.006
        links.new(noise(grain * 3.5), bump.inputs["Height"])
        links.new(bump.outputs[0], shader.inputs["Normal"])
    if glow:
        links.new(tone, shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = GLOW
    glowing = None
    if name in VEINS:
        fine, wide, bare = look["veins"].get(name, VEINS[name]) or (11, 0.055, 9)
        light, hot = LIGHTS[look["light"]]
        warp = nodes.new("ShaderNodeVectorMath")
        warp.operation = "ADD"
        wobble = nodes.new("ShaderNodeTexNoise")
        wobble.inputs["Scale"].default_value = 11
        links.new(where, wobble.inputs["Vector"])
        shrink = nodes.new("ShaderNodeVectorMath")
        shrink.operation = "SCALE"
        shrink.inputs["Scale"].default_value = 0.10
        links.new(wobble.outputs["Color"], shrink.inputs[0])
        links.new(where, warp.inputs[0])
        links.new(shrink.outputs[0], warp.inputs[1])
        cells = nodes.new("ShaderNodeTexVoronoi")
        cells.feature = "DISTANCE_TO_EDGE"
        cells.inputs["Scale"].default_value = fine
        links.new(warp.outputs[0], cells.inputs["Vector"])
        vein = remap(cells.outputs["Distance"], 0.0, wide, 1, 0)
        vein = maths("MULTIPLY", vein, remap(noise(7, 2), bare, bare + 0.12, 0, 1))
        given = nodes.new("ShaderNodeAttribute")
        given.attribute_name = "ember"
        lit = maths("MAXIMUM", vein, given.outputs["Fac"])
        glowing = mix(remap(given.outputs["Fac"], 1, 2, 0, 1), mix(lit, (0, 0, 0), light), hot)
        links.new(glowing, shader.inputs["Emission Color"])
        shader.inputs["Emission Strength"].default_value = GLOW
        glowing.node.name = "glowing"
    pack = nodes.new("ShaderNodeCombineColor")
    pack.inputs[0].default_value, pack.inputs[2].default_value = 1, metallic
    links.new(rough, pack.inputs[1])
    show = nodes.new("ShaderNodeEmission")
    m["glow"] = glow
    show.name, pack.name, tone.node.name = "show", "pack", "tone"
    return m


def showing(what):
    """Makes every material show one of its values as plain light, or itself again (None)."""
    for name in MATERIALS:
        m = bpy.data.materials[name]
        nodes, links = m.node_tree.nodes, m.node_tree.links
        show, out = nodes["show"], nodes["Material Output"]
        for l in list(show.inputs["Color"].links):
            links.remove(l)
        show.inputs["Color"].default_value = (0, 0, 0, 1)
        if what == "tone" or (what == "glow" and m["glow"]):
            links.new(nodes["tone"].outputs[2], show.inputs["Color"])
        elif what == "glow" and "glowing" in nodes:
            links.new(nodes["glowing"].outputs[2], show.inputs["Color"])
        elif what == "pack":
            links.new(nodes["pack"].outputs[0], show.inputs["Color"])
        links.new((show if what else nodes["Principled BSDF"]).outputs[0], out.inputs["Surface"])


def pivot(name, at=(0, 0, 0), parent=None):
    """A point that the game turns or moves, with everything parented to it."""
    o = bpy.data.objects.new(name, None)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.parent = parent
    return o


def add(bm, material, parent=None, bevel=0.0, smooth=False, matrix=None, segments=1, fine=False):
    """Puts a shape into the model. A `fine` one is left out of the light model and only baked."""
    if fine and level.low:
        bm.free()
        return None
    if matrix is not None:
        bm.transform(matrix)
    if bevel and not level.low:
        sharp = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle() > 0.5]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=segments, profile=0.7, affect="EDGES")
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new(material)
    for f in bm.faces:
        f.smooth = bool(smooth)
    if smooth == "round":
        for e in bm.edges:
            e.smooth = len(e.link_faces) == 2 and e.calc_face_angle() < 0.6
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(bpy.data.materials[material])
    o = bpy.data.objects.new(material, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = parent
    return o


def rings(sections, sides, turn=0.0):
    """A closed shape through (z, radius) sections."""
    sides = fewer(sides)
    bm = bmesh.new()
    loops = []
    for z, r in sections:
        loops.append([
            bm.verts.new((r * math.cos(turn + 2 * math.pi * i / sides), r * math.sin(turn + 2 * math.pi * i / sides), z))
            for i in range(sides)
        ])
    for a, b in zip(loops, loops[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.faces.new(reversed(loops[0]))
    bm.faces.new(loops[-1])
    return bm


def box(size, at=(0, 0, 0), taper=1.0):
    """A box; `taper` narrows its front (+y) end."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        k = taper if v.co.y > 0 else 1.0
        v.co = Vector((v.co.x * size[0] * k, v.co.y * size[1], v.co.z * size[2] * k)) + Vector(at)
    return bm


def between(a, b, r1, r2, sides=16):
    """A tapered rod from a to b."""
    if level.low and min(r1, r2) < 0.002:
        sides = 4
    a, b = Vector(a), Vector(b)
    bm = rings([(0, r1), ((b - a).length, r2)], sides)
    bm.transform(Matrix.Translation(a) @ (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4())
    return bm


def dome(size, at, cut=-0.15, detail=(48, 28)):
    """The upper part of an ellipsoid."""
    detail = (fewer(detail[0], 8), fewer(detail[1], 5))
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=detail[0], v_segments=detail[1], radius=1)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, 0, cut), plane_no=(0, 0, 1), clear_inner=True)
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary])
    bm.transform(Matrix.Translation(at) @ Matrix.Diagonal((*size, 1)))
    return bm


def profile(points, width, taper=None):
    """A side view, as (y, z) points, given a width. `taper(y, z)` narrows it from place to place."""
    bm = bmesh.new()
    sides = [
        [bm.verts.new((x * width / 2 * (taper(y, z) if taper else 1), y, z)) for y, z in points]
        for x in (-1, 1)
    ]
    n = len(points)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((sides[0][i], sides[0][j], sides[1][j], sides[1][i]))
    bm.faces.new(reversed(sides[0]))
    bm.faces.new(sides[1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def panels(bm, wanted, gap=0.012, groove=0.008):
    """Cuts a groove round the faces for which `wanted(face)` holds, so each reads as a fitted plate."""
    if level.low:
        return bm
    faces = [f for f in bm.faces if wanted(f)]
    bmesh.ops.inset_individual(bm, faces=faces, thickness=gap, depth=0)
    bmesh.ops.inset_individual(bm, faces=faces, thickness=gap * 0.4, depth=-groove)
    bmesh.ops.inset_individual(bm, faces=faces, thickness=gap * 0.4, depth=groove)
    return bm


def lathe(sections, sides=32):
    """Like `rings`, but lying along +y, for barrels and cells."""
    bm = rings(sections, sides)
    bm.transform(Matrix.Rotation(-math.pi / 2, 4, "X"))
    return bm


def cable(points, radius, sides=10, steps=8):
    """A tube on a smooth curve through the points. `radius` is a number, or one for each point."""
    sides, steps = fewer(sides), max(2, round(steps * 0.4)) if level.low else steps
    radii = radius if isinstance(radius, (list, tuple)) else [radius] * len(points)
    p = [Vector(q) for q in points]
    p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
    way = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for i in range(steps):
            t = i / steps
            way.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    way.append(p[-2])
    bm = bmesh.new()
    loops = []
    side = None
    for i, at in enumerate(way):
        along = (way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)]).normalized()
        side = (along.orthogonal() if side is None else side - along * side.dot(along)).normalized()
        up = along.cross(side)
        k0 = min(i // steps, len(radii) - 2)
        f = i / steps - k0
        f = f * f * (3 - 2 * f)
        radius = radii[k0] * (1 - f) + radii[k0 + 1] * f
        loops.append([
            bm.verts.new(at + radius * (math.cos(2 * math.pi * k / sides) * side + math.sin(2 * math.pi * k / sides) * up))
            for k in range(sides)
        ])
    for a, b in zip(loops, loops[1:]):
        for k in range(sides):
            bm.faces.new((a[k], a[(k + 1) % sides], b[(k + 1) % sides], b[k]))
    bm.faces.new(loops[0])
    bm.faces.new(loops[-1])
    return bm


def bolt(at, way, radius=0.011, height=0.008):
    """A hexagonal bolt head at a point, facing `way`."""
    bm = rings([(-height, radius), (height * 0.6, radius), (height, radius * 0.75)], 6)
    bm.transform(Matrix.Translation(at) @ Vector(way).to_track_quat("Z", "Y").to_matrix().to_4x4())
    return bm


def bake(light, detailed):
    """Bakes the detailed model onto the light one and returns the material that shows it."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    print("baking on:", use_graphics_card())
    scene.cycles.use_denoising = False
    # everything light as one piece, only while baking
    copies = []
    for o in light:
        c = o.copy()
        c.data = o.data.copy()
        c.parent = None
        c.matrix_world = o.matrix_world.copy()
        bpy.context.collection.objects.link(c)
        copies.append(c)
        o.hide_render = True
    bpy.context.view_layer.update()
    with bpy.context.temp_override(active_object=copies[0], object=copies[0], selected_editable_objects=copies, selected_objects=copies):
        bpy.ops.object.join()
    target = copies[0]
    m = bpy.data.materials.new("baking")
    m.use_nodes = True
    slot = m.node_tree.nodes.new("ShaderNodeTexImage")
    m.node_tree.nodes.active = slot
    target.data.materials.clear()
    target.data.materials.append(m)

    def one(kind, samples, **more):
        image = bpy.data.images.new("bake", TEXTURE, TEXTURE, float_buffer=True, is_data=True)
        slot.image = image
        scene.cycles.samples = samples
        bpy.ops.object.select_all(action="DESELECT")
        for o in detailed:
            o.select_set(True)
        target.select_set(True)
        bpy.context.view_layer.objects.active = target
        bpy.ops.object.bake(type=kind, use_selected_to_active=True, cage_extrusion=0.016, max_ray_distance=0.045, margin=8, **more)
        return np.array(image.pixels[:], dtype=np.float32).reshape(-1, 4)[:, :3]

    showing("tone")
    colour = one("EMIT", 8)
    showing("pack")
    pack = one("EMIT", 8)
    showing("glow")
    glow = one("EMIT", 8)
    showing(None)
    relief = one("NORMAL", 8, normal_space="TANGENT")
    shade = one("AO", 48)[:, :1]
    thrown = one("DIFFUSE", 64, pass_filter={"DIRECT", "INDIRECT", "COLOR"})
    bpy.data.objects.remove(target)
    for o in light:
        o.hide_render = False

    def image(name, values, is_colour):
        values = np.clip(values, 0, 1)
        if is_colour:
            values = np.where(values <= 0.0031308, values * 12.92, 1.055 * np.maximum(values, 1e-6) ** (1 / 2.4) - 0.055)
        i = bpy.data.images.new(name, TEXTURE, TEXTURE, is_data=not is_colour)
        i.pixels.foreach_set(np.hstack([values, np.ones((len(values), 1), np.float32)]).astype(np.float32).ravel())
        i.pack()
        return i

    m = bpy.data.materials.new("baked")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]

    def texture(i):
        t = nodes.new("ShaderNodeTexImage")
        t.image = i
        return t.outputs["Color"]

    # some of the shade goes into the colour: a game's lamps don't know about corners
    links.new(texture(image("colour", colour * (0.35 + 0.65 * shade), True)), shader.inputs["Base Color"])
    glowing = texture(image("glow", glow + thrown * 0.9 / GLOW, True))
    links.new(glowing, shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = GLOW
    split = nodes.new("ShaderNodeSeparateColor")
    links.new(texture(image("occlusion_roughness_metallic", np.hstack([shade, pack[:, 1:]]), False)), split.inputs[0])
    links.new(split.outputs[1], shader.inputs["Roughness"])
    links.new(split.outputs[2], shader.inputs["Metallic"])
    group = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
    group.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    out = nodes.new("ShaderNodeGroup")
    out.node_tree = group
    links.new(split.outputs[0], out.inputs["Occlusion"])
    normal = nodes.new("ShaderNodeNormalMap")
    links.new(texture(image("relief", relief, False)), normal.inputs["Color"])
    links.new(normal.outputs[0], shader.inputs["Normal"])
    return m


def triangles(objects):
    return sum(len(p.vertices) - 2 for o in objects for p in o.data.polygons)


def joined(parts, name):
    if len(parts) > 1:
        with bpy.context.temp_override(active_object=parts[0], object=parts[0], selected_editable_objects=parts, selected_objects=parts):
            bpy.ops.object.join()
    parts[0].name = name
    return parts[0]


def begin():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    for each in MATERIALS:
        material(each)


def make(name, build, height, distance):
    """A machine: exported as it is built, with what moves together and is made of the same stuff joined."""
    begin()
    build()
    groups = {}
    for o in [o for o in bpy.data.objects if o.type == "MESH"]:
        groups.setdefault((o.parent, o.data.materials[0].name), []).append(o)
    pieces = [joined(g, f"{parent.name if parent else 'base'}_{stuff}") for (parent, stuff), g in groups.items()]
    # (plain values: grain and wear are only for baking)
    for each, (colour, _, _, metallic, roughness, *_, glow) in MATERIALS.items():
        m = bpy.data.materials[each]
        m.node_tree.nodes.clear()
        shader = m.node_tree.nodes.new("ShaderNodeBsdfPrincipled")
        m.node_tree.links.new(shader.outputs[0], m.node_tree.nodes.new("ShaderNodeOutputMaterial").inputs[0])
        for socket, value in (("Base Color", (*colour, 1)), ("Metallic", metallic), ("Roughness", roughness), ("Emission Color", (*colour, 1)), ("Emission Strength", GLOW * glow)):
            shader.inputs[socket].default_value = value
    out = ROOT / "assets/models" / f"{name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_apply=True)
    print(f"{name}: {triangles(pieces)} triangles in {len(pieces)} pieces, {out.stat().st_size // 1024} KB")
    show_exported(name, height, distance)


def show_exported(name, height, distance):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    shoot = stage(height, distance)
    for view in VIEWS:
        shoot(f"{name}_{view}", view)


# ── creatures ──


def smooth_step(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def turned(axis, angle):
    return Quaternion(axis, angle)


def lump(at, size, turn=0.0, detail=(24, 16)):
    """An egg of any proportions."""
    size = (size,) * 3 if isinstance(size, (int, float)) else size
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=detail[0], v_segments=detail[1], radius=1)
    bm.transform(Matrix.Translation(at) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Diagonal((*size, 1)))
    return bm


def grown(shape, across=60, along=26, thick=0.02):
    """A plate that has grown: `shape(u, v)` is its surface, u from -1 to 1 across it and v from 0 to 1
    along it. It thins out towards its edges."""
    bm = bmesh.new()
    top = [[Vector(shape(i / across * 2 - 1, j / along)) for i in range(across + 1)] for j in range(along + 1)]
    sheets = [[], []]
    for j in range(along + 1):
        for sheet in sheets:
            sheet.append([])
        for i in range(across + 1):
            a = top[j][min(i + 1, across)] - top[j][max(i - 1, 0)]
            b = top[min(j + 1, along)][i] - top[max(j - 1, 0)][i]
            normal = a.cross(b)
            normal = normal.normalized() if normal.length > 1e-9 else Vector((0, 0, 1))
            if normal.z < 0 and abs(normal.z) > 0.3:
                normal.negate()
            u, v = abs(i / across * 2 - 1), j / along
            thin = min(1, (1 - u) * 7) * min(1, (1 - v) * 5 + 0.25)
            sheets[0][j].append(bm.verts.new(top[j][i]))
            sheets[1][j].append(bm.verts.new(top[j][i] - normal * thick * (0.35 + 0.65 * thin)))
    above, under = sheets
    for j in range(along):
        for i in range(across):
            bm.faces.new((above[j][i], above[j][i + 1], above[j + 1][i + 1], above[j + 1][i]))
            bm.faces.new((under[j][i], under[j + 1][i], under[j + 1][i + 1], under[j][i + 1]))
    rim = [(j, 0) for j in range(along)] + [(along, i) for i in range(across)] + [(j, across) for j in range(along, 0, -1)] + [(0, i) for i in range(across, 0, -1)]
    for (a, b), (c, d) in zip(rim, rim[1:] + rim[:1]):
        bm.faces.new((above[a][b], above[c][d], under[c][d], under[a][b]))
    return bm


def fold(a, width):
    return math.exp(-((a / width) ** 2))


def arch(at, width, height, length, tip=0.0, seed=1.0, span=88, ragged=1.0, thick=0.02, flare=0.0):
    """A band of shell over a back, ragged behind. `at` is the middle of its length, on the axis it
    bends round; `span` is how far down each side it goes, `tip` how it leans, `flare` how much wider
    it is behind."""
    turn = Matrix.Translation(at) @ Matrix.Rotation(math.radians(tip), 4, "X")
    lean = 0.12 * noise.noise(Vector((seed * 3.7, 1.3, 0)))
    size = max(width, height)

    def shape(u, v):
        a = u * math.radians(span)
        p = Vector((u * 2.2, v * 1.3, seed * 5.1))
        r = 0.86 + 0.14 * math.sin(min(1, v / 0.7) * math.pi / 2) + flare * v * v
        r += ragged * (0.05 * v * fold(a - lean, 0.26) + 0.05 * noise.noise(p * 1.7))
        back = ragged * size * 0.24 * v**2 * (noise.noise(p * 3.3) + 0.9 * fold(a - lean, 0.35) - 0.8 * abs(u) ** 3)
        return turn @ Vector((width * math.sin(a) * r, length * (0.5 - v) - back, height * math.cos(a) * r))

    return grown(shape, 60, 26, thick)


def limb(put, chance, i, hip, knee, toe, thick, bulge=1.0, spur=1.0, claw=0.3):
    """A jointed leg: soft at the hip, shell along it, a horny toe. Its parts are thigh_i and shin_i."""
    hip, knee, toe = Vector(hip), Vector(knee), Vector(toe)
    out, up = (knee - hip).normalized(), Vector((0, 0, 1))
    away = Vector((out.x, out.y, 0)).normalized()

    def bend():
        return Vector((chance.uniform(-1, 1), chance.uniform(-1, 1), chance.uniform(-1, 1))) * thick * 0.25

    ankle = knee.lerp(toe, 1 - claw)
    put(f"thigh_{i}", "flesh", lump(hip + out * thick * 0.4, thick * 1.35))
    put(f"thigh_{i}", "flesh", cable([hip, hip.lerp(knee, 0.45) + up * thick * 0.4 + bend(), knee], [thick, thick * 0.95 * bulge, thick * 0.62], 16, 10))
    put(f"thigh_{i}", "shell", cable([hip.lerp(knee, 0.2) + up * thick * 0.4, hip.lerp(knee, 0.55) + up * thick * 0.75 + bend(), knee + up * thick * 0.15], [thick * 0.7, thick * 0.95 * bulge, thick * 0.55], 16, 10))
    put(f"shin_{i}", "shell", cable([knee, knee.lerp(toe, 0.35) + away * thick * 0.5 + bend(), ankle, toe], [thick * 0.62, thick * 0.85 * bulge, thick * 0.5, thick * 0.24], 16, 10))
    put(f"shin_{i}", "horn", cable([ankle, ankle.lerp(toe, 0.6), toe], [thick * 0.42, thick * 0.38, thick * 0.17], 12, 6))
    if spur:
        put(f"thigh_{i}", "horn", cable([knee - out * thick * 0.3, knee + (up * 0.9 + away * 0.2) * thick * spur, knee + (up * 1.8 - away * 0.2) * thick * spur], [thick * 0.45, thick * 0.3, thick * 0.12], 10, 6))


def thorn(at, way, long, thick, crook=0.3):
    """A spine that bends backwards."""
    at, way = Vector(at), Vector(way).normalized()
    side = Vector((0, -1, 0)) * crook * long
    return cable([at - way * thick, at + way * long * 0.5 + side * 0.25, at + way * long + side], [thick, thick * 0.6, thick * 0.12], 14, 8)


def boulder(at, size, seed=0, cuts=14, turn=0.0):
    """A broken rock: a ball with pieces struck off it."""
    size = (size,) * 3 if isinstance(size, (int, float)) else size
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=3, radius=1)
    for k in range(cuts):
        way = noise.random_unit_vector() if seed is None else Vector((noise.cell(Vector((seed * 7.3, k * 3.1, i * 5.7))) - 0.5 for i in range(3)))
        way.normalize()
        deep = 0.66 + 0.24 * noise.cell(Vector((seed * 2.9, k * 1.7, 41)))
        bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=way * deep, plane_no=way, clear_outer=True)
        bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary])
    bm.transform(Matrix.Translation(at) @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Diagonal((*(Vector(size) * 1.12), 1)))
    return bm


def crystal(at, way, long, thick, sides=6, turn=0.0, sharp=0.32):
    """A crystal: a prism that widens a little and ends in a point."""
    way = Vector(way).normalized()
    bm = rings([(-thick * 0.5, thick * 0.72), (long * (1 - sharp), thick), (long, thick * 0.06)], sides, turn)
    bm.transform(Matrix.Translation(at) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4())
    return bm


def cluster(chance, at, way, long, thick, count, spread=0.6):
    """Crystals that grow from one place, the largest in the middle."""
    way = Vector(way).normalized()
    side = way.orthogonal().normalized()
    out = [crystal(at, way, long, thick, turn=chance.uniform(0, 1))]
    for k in range(count - 1):
        d = Quaternion(way, 2 * math.pi * (k + chance.uniform(-0.25, 0.25)) / (count - 1)) @ side
        out.append(crystal(Vector(at) + d * thick * 0.9, way + d * spread * chance.uniform(0.7, 1.3), long * chance.uniform(0.42, 0.75), thick * chance.uniform(0.5, 0.75), turn=chance.uniform(0, 1)))
    return out


def follow(pose, bones, chain, way):
    """Lays a chain of bones along a curve. `way(point)` says where a point on the resting chain goes."""
    above = Matrix()
    for each in chain:
        head, tail = Vector(bones[each][0]), Vector(bones[each][1])
        a, b = way(head), way(tail)
        turn = (tail - head).rotation_difference(b - a)
        inside = above.inverted()
        shift = inside @ a - head if each == chain[0] else Vector()
        pose[each] = ((inside.to_quaternion() @ turn).normalized(), shift)
        above = placed(bones, pose, each)


def young(p, eggs, centre):
    """How brightly a sack of eggs, [(where, how large, how far turned)], shines at a point: lit from
    within, with something curled up and dark in each."""
    at, r, up = min(eggs, key=lambda e: (p - e[0]).length - e[1])
    d = (at - Vector(centre)).normalized()
    x = d.orthogonal().normalized()
    y = d.cross(x)
    q = p - at
    a, b = q.dot(x) / r, q.dot(y) / r
    a, b = a * math.cos(up) + b * math.sin(up), b * math.cos(up) - a * math.sin(up)
    dark = smooth_step(0.34, 0.22, math.hypot(a - 0.22, b - 0.18))
    ring = math.hypot(a, b)
    if -2.9 < math.atan2(b, a) < 0.9:
        dark = max(dark, smooth_step(0.17, 0.08, abs(ring - 0.34)))
    edge = smooth_step(0.45, 1.0, ring)
    return (0.52 - 0.38 * edge + 0.10 * noise.noise(p * 30)) * (1 - 0.95 * dark) * (0.5 + 0.5 * q.length / r)


def placed(bones, pose, name):
    """Where a bone's pose takes the skin that hangs on it."""
    head, _, parent = bones[name]
    turn, shift, *size = pose.get(name, (Quaternion(), (0, 0, 0)))
    size = Matrix.Diagonal((*size[0], 1)) if size else Matrix()
    own = Matrix.Translation(Vector(head) + Vector(shift)) @ turn.to_matrix().to_4x4() @ size @ Matrix.Translation(-Vector(head))
    return placed(bones, pose, parent) @ own if parent else own


def reach(bones, pose, thigh, shin, toe, target, foot=None):
    """Bends a leg so that its toe, which is at `toe` when the creature stands, gets to `target`. A
    `foot` bone, if there is one, stays level. What the leg hangs on must have its pose already."""
    hip, knee = Vector(bones[thigh][0]), Vector(bones[thigh][1])
    toe, above = Vector(toe), placed(bones, pose, bones[thigh][2])
    target = above.inverted() @ Vector(target)
    upper, lower = (knee - hip).length, (toe - knee).length
    before, way = (toe - hip).normalized(), target - hip
    pole = knee - hip - before * before.dot(knee - hip)
    pole = (before.rotation_difference(way) @ pole).normalized()
    far = min(max(way.length, abs(upper - lower) + 1e-4), upper + lower - 1e-4)
    way.normalize()
    a = (upper**2 - lower**2 + far**2) / (2 * far)
    bent = hip + way * a + pole * math.sqrt(max(0, upper**2 - a**2))
    end = hip + way * far

    def frame(along, side):
        x = along.normalized()
        y = side.normalized()
        return Matrix((x, y, x.cross(y))).transposed()

    was, now = before.cross(knee - hip), way.cross(pole)
    first = frame(bent - hip, now) @ frame(knee - hip, was).inverted()
    second = frame(end - bent, now) @ frame(toe - knee, was).inverted()
    pose[thigh] = (first.to_quaternion(), (0, 0, 0))
    pose[shin] = ((first.inverted() @ second).to_quaternion(), (0, 0, 0))
    if foot:
        pose[foot] = ((above.to_3x3() @ second).to_quaternion().inverted(), (0, 0, 0))


def curl(bones, pose, thigh, shin, up, fold):
    """Turns a leg up by an angle, and folds its lower half in under it by another."""
    (hip, knee, _), (_, toe, _) = bones[thigh], bones[shin]
    out = Vector(toe) - Vector(hip)
    hinge = Vector((out.x, out.y, 0)).normalized().cross(Vector((0, 0, 1)))
    pose[thigh] = (Quaternion(hinge, up), (0, 0, 0))
    pose[shin] = (Quaternion(hinge, -fold), (0, 0, 0))


def blend(a, b, k):
    """A pose on the way from one to another. `k` is a number, or gives one for each bone."""
    still = (Quaternion(), (0, 0, 0), (1, 1, 1))
    out = {}
    for each in a.keys() | b.keys():
        x, y = (tuple(p.get(each, still)) + (still[2],) for p in (a, b))
        w = min(1, max(0, k(each) if callable(k) else k))
        out[each] = (x[0].slerp(y[0], w), Vector(x[1]).lerp(Vector(y[1]), w), Vector(x[2]).lerp(Vector(y[2]), w))
    return out


def tread(t, toe, stride, lift, duty=0.55):
    """Where a toe is at t of its own step. While on the ground it goes back just as fast as the
    creature goes forward, `stride` in a cycle."""
    t %= 1
    x, y, z = toe
    if t < duty:
        return Vector((x, y + stride * duty * (0.5 - t / duty), z))
    k = (t - duty) / (1 - duty)
    return Vector((x, y + stride * duty * (smooth_step(0, 1, k) - 0.5), z + lift * math.sin(math.pi * k)))


def fuse(name, lumps, ember, budget, voxel, uneven=1.0):
    """Fuses lumps, [(object, part)], into one skin. Returns that, a light copy of it for the game with
    baked textures, and a function that tells which (part, stuff) is at a point."""
    corners, faces, about = [], [], []
    for o, part in lumps:
        base = len(corners)
        corners += [o.matrix_world @ v.co for v in o.data.vertices]
        faces += [[base + i for i in p.vertices] for p in o.data.polygons]
        about += [(part, o.data.materials[0].name)] * len(o.data.polygons)
    lookup = BVHTree.FromPolygons(corners, faces)

    def at(p):
        return about[lookup.find_nearest(p)[2]]

    skin = joined([o for o, _ in lumps], "detailed")
    m = skin.modifiers.new("fuse", "REMESH")
    m.mode, m.voxel_size, m.use_smooth_shade = "VOXEL", voxel, True
    m = skin.modifiers.new("soften", "SMOOTH")
    m.iterations, m.factor = 5, 0.5
    bpy.context.view_layer.objects.active = skin
    for m in list(skin.modifiers):
        with bpy.context.temp_override(object=skin, active_object=skin):
            bpy.ops.object.modifier_apply(modifier=m.name)

    # unevenness, so that no two sides are the same
    # (normals first: Blender works them all out again after every point that moves)
    for v, normal in zip(skin.data.vertices, [v.normal.copy() for v in skin.data.vertices]):
        p = v.co.copy()
        v.co = p + uneven * (normal * (0.0050 * noise.noise(p * 13) + 0.0026 * noise.noise(p * 34 + Vector((5, 1, 9)))) + 0.006 * noise.noise_vector(p * 5))
    # what each place is made of, and whether it glows
    skin.data.materials.clear()
    names = list(MATERIALS)
    for each in names:
        skin.data.materials.append(bpy.data.materials[each])
    skin.data.polygons.foreach_set("material_index", [names.index(at(p.center)[1]) for p in skin.data.polygons])
    glow = skin.data.attributes.new("ember", "FLOAT", "POINT")
    glow.data.foreach_set("value", [ember(*at(v.co), v.co) for v in skin.data.vertices])

    light = skin.copy()
    light.data = skin.data.copy()
    light.name = name
    bpy.context.collection.objects.link(light)
    m = light.modifiers.new("thin", "DECIMATE")
    m.ratio = budget / triangles([light])
    with bpy.context.temp_override(object=light, active_object=light):
        bpy.ops.object.modifier_apply(modifier=m.name)
    light.data.attributes.remove(light.data.attributes["ember"])
    print(f"{name}: {triangles([light])} triangles, from {triangles([skin])}")
    bpy.ops.object.select_all(action="DESELECT")
    light.select_set(True)
    bpy.context.view_layer.objects.active = light
    light.data.uv_layers.new(name="UVMap")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.004)
    bpy.ops.object.mode_set(mode="OBJECT")
    baked = bake([light], [skin])
    light.data.materials.clear()
    light.data.materials.append(baked)
    light.data.polygons.foreach_set("material_index", [0] * len(light.data.polygons))
    bpy.data.objects.remove(skin)
    return light, at


def wanted(what):
    """What was asked for after `--` on the command line: `quick` leaves out the pictures of the
    animations, `all` makes a picture of every frame."""
    return "--" in sys.argv and what in sys.argv[sys.argv.index("--") + 1 :]


def export(name, **more):
    out = ROOT / "assets/models" / f"{name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_image_quality=88, export_jpeg_quality=88, **more)
    data = out.read_bytes()
    about = json.loads(data[20 : 20 + int.from_bytes(data[12:16], "little")])
    corners = sum(about["accessors"][p["attributes"]["POSITION"]]["count"] for m in about["meshes"] for p in m["primitives"])
    moves = {a["name"]: round(max(about["accessors"][s["input"]]["max"][0] for s in a["samplers"]), 3) for a in about.get("animations", [])}
    print(f"{name}: {len(data) // 1024} KB, {corners} corners, animations {moves}")
    return moves


def start(texture, light, veins, tones):
    global TEXTURE
    TEXTURE = texture
    look.update(light=light, veins=veins or {}, tones=tones or {})
    begin()


def make_creature(name, build, bones, weigh, ember, walk, death, budget, height, distance, walk_frames=20, death_frames=20, texture=512, voxel=0.0036, uneven=1.0, light="orange", veins=None, tones=None, fade=None):
    """A creature: its lumps are fused into one skin, which is thinned out for the game, baked and
    hung on a skeleton.

    `build()` returns [(object, part)]; `bones` is {name: (head, tail, parent)}; `weigh(part, point)`
    gives {bone: weight}; `ember(part, stuff, point)` says how much a place glows, 2 being the most;
    `walk(t)` gives the pose at t from 0 to 1 as {bone: (turn, shift)} or {bone: (turn, shift, size)},
    all in the creature's own directions; `death(t)` does the same, but ends instead of repeating.
    `light` is what glows in it, one of LIGHTS. `fade(part, stuff, point)`, if given, says how solid it
    is, from 0 to 1.
    """
    if disguise:
        name, light, veins, tones = disguise["name"], disguise["light"], disguise["veins"], disguise["tones"]
        plain, budget = build, disguise.get("budget", budget)
        build = lambda: plain() + disguise["more"]()
    start(texture, light, veins, tones)
    body, at = fuse(name, build(), ember, budget, voxel, uneven)
    if fade:
        solid = body.data.color_attributes.new("solid", "FLOAT_COLOR", "POINT")
        for v, c in zip(body.data.vertices, solid.data):
            c.color = (1, 1, 1, fade(*at(v.co), v.co))
        body.data.color_attributes.active_color = solid
        m = body.data.materials[0]
        given = m.node_tree.nodes.new("ShaderNodeVertexColor")
        given.layer_name = "solid"
        shader = m.node_tree.nodes["Principled BSDF"]
        m.node_tree.links.new(given.outputs["Alpha"], shader.inputs["Alpha"])
        # (the exporter only writes the alpha of a colour that is used as a colour too)
        tint = m.node_tree.nodes.new("ShaderNodeMix")
        tint.data_type, tint.blend_type = "RGBA", "MULTIPLY"
        tint.inputs[0].default_value = 1
        m.node_tree.links.new(shader.inputs["Base Color"].links[0].from_socket, tint.inputs[6])
        m.node_tree.links.new(given.outputs["Color"], tint.inputs[7])
        m.node_tree.links.new(tint.outputs[2], shader.inputs["Base Color"])
        m.surface_render_method = "BLENDED"
        m.use_backface_culling = True
        # what is solid stays a material of its own, so that it hides what is behind it
        whole = m.copy()
        whole.name = "baked_solid"
        links = whole.node_tree.links
        links.remove(whole.node_tree.nodes["Principled BSDF"].inputs["Alpha"].links[0])
        whole.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 1
        whole.surface_render_method = "DITHERED"
        body.data.materials.append(whole)
        body.data.polygons.foreach_set("material_index", [int(all(solid.data[i].color[3] > 0.97 for i in p.vertices)) for p in body.data.polygons])

    # the skeleton
    frame = bpy.data.objects.new(f"{name}_skeleton", bpy.data.armatures.new(name))
    bpy.context.collection.objects.link(frame)
    bpy.context.view_layer.objects.active = frame
    bpy.ops.object.mode_set(mode="EDIT")
    for each, (head, tail, parent) in bones.items():
        e = frame.data.edit_bones.new(each)
        e.head, e.tail = head, tail
        e.parent = frame.data.edit_bones[parent] if parent else None
    bpy.ops.object.mode_set(mode="OBJECT")
    most = 40 if texture > 512 else 24
    assert len(frame.data.bones) == len(bones) <= most, f"{len(bones)} bones, at most {most}"
    weights = [weigh(at(v.co)[0], v.co) for v in body.data.vertices]
    near = [[] for _ in weights]
    for e in body.data.edges:
        i, j = e.vertices
        near[i].append(j)
        near[j].append(i)
    for _ in range(3):  # soft joints
        soft = []
        for i, w in enumerate(weights):
            total = {k: x * 0.5 for k, x in w.items()}
            for j in near[i]:
                for k, x in weights[j].items():
                    total[k] = total.get(k, 0) + 0.5 * x / len(near[i])
            soft.append(total)
        weights = soft
    groups = {each: body.vertex_groups.new(name=each) for each in bones}
    for i, w in enumerate(weights):
        best = sorted(w.items(), key=lambda kx: -kx[1])[:4]
        total = sum(x for _, x in best)
        for k, x in best:
            groups[k].add([i], x / total, "REPLACE")
    body.parent = frame
    body.modifiers.new("skeleton", "ARMATURE").object = frame

    # the animations
    bpy.context.scene.render.fps = 24
    frame.animation_data_create()
    for each in bones:
        frame.pose.bones[each].rotation_mode = "QUATERNION"
    for move, poses, frames in (("walk", lambda t: walk(t % 1), walk_frames), ("death", death, death_frames)):
        action = bpy.data.actions.new(move)
        frame.animation_data.action = action
        last = {}
        for f in range(frames + 1):
            pose = poses(f / frames)
            assert pose.keys() <= bones.keys(), pose.keys() - bones.keys()
            for each in bones:
                turn, shift, *size = pose.get(each, (Quaternion(), (0, 0, 0)))
                bone = frame.pose.bones[each]
                rest = bone.bone.matrix_local.to_quaternion()
                turn = rest.inverted() @ turn @ rest
                if each in last and last[each].dot(turn) < 0:
                    turn.negate()
                last[each] = turn
                bone.rotation_quaternion = turn
                bone.location = rest.inverted() @ Vector(shift)
                if size:  # along the bone's own directions, so only good for bones that lie along an axis
                    own = rest.inverted().to_matrix() @ Matrix.Diagonal(size[0]) @ rest.to_matrix()
                    bone.scale = [own[i][i] for i in range(3)]
                else:
                    bone.scale = (1, 1, 1)
                for value in ("rotation_quaternion", "location", "scale"):
                    bone.keyframe_insert(value, frame=f)
        track = frame.animation_data.nla_tracks.new()
        track.name = move
        track.strips.new(move, 0, action)
        track.mute = True
        frame.animation_data.action = None
    bpy.context.scene.frame_start, bpy.context.scene.frame_end = 0, max(walk_frames, death_frames)
    moves = export(name, export_animation_mode="ACTIONS", export_optimize_animation_size=True, **({"export_vertex_color": "MATERIAL"} if fade else {}))
    assert sorted(moves) == ["death", "walk"], moves
    print(f"{name}: {len(bones)} bones")
    show_creature(name, height, distance, {"walk": walk_frames, "death": death_frames})


def make_still(name, build, ember, budget, height, distance, texture=1024, voxel=0.0045, uneven=1.0, light="orange", veins=None, tones=None):
    """Something that has grown but doesn't move: fused and baked like a creature."""
    start(texture, light, veins, tones)
    fuse(name, build(), ember, budget, voxel, uneven)
    export(name)
    show_creature(name, height, distance, {})


def show_creature(name, height, distance, moves):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 24
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    frame = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)

    def play(move):
        for track in frame.animation_data.nla_tracks:
            track.mute = True
        action = next(a for a in bpy.data.actions if a.name.startswith(move))
        frame.animation_data.action = action
        frame.animation_data.action_slot = action.slots[0]

    shoot = stage(height, distance, field=True)
    if moves:
        play("walk")
        bpy.context.scene.frame_set(0)
    for view in VIEWS:
        shoot(f"{name}_{view}", view)
    if wanted("quick"):
        return
    for move, frames in moves.items():
        play(move)
        shown = range(frames + (move == "death"))
        if not wanted("all"):  # six of them; the last of the walk is the first again
            shown = [round(i * frames / (5 if move == "death" else 6)) for i in range(6)]
        # what flies falls when it dies: look at all of the way down
        look_at, far = (0.40, distance * 1.35) if move == "death" and height > 0.6 else (height, distance)
        for view in VIEWS:
            for i, f in enumerate(shown):
                bpy.context.scene.frame_set(f)
                shoot(f"{name}_{move}_{view}_{i:02}", view, 320, 24, look_at, far)


VIEWS = {"front": (0.62, 0.95, 0.5), "game": (0.0, -0.62, 1.0)}  # from the front, and from above as in the game


def stage(height, distance, field=False):
    """Ground, lamps and a camera. Returns a function that takes a picture."""
    scene = bpy.context.scene
    level.low = False
    rock = bpy.data.materials.new("ground")
    rock.use_nodes = True
    rock.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.075, 0.05, 0.12, 1)
    rock.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    # one hex of the map, or that and those round it
    places = [(0, 0)]
    if field:
        places = [(x + y / 2, y * math.sqrt(3) / 2) for x in range(-4, 5) for y in range(-4, 5) if abs(x + y) < 5]
    for x, y in places:
        size = 0.56 if not field else 0.565
        add(rings([(-0.12, size), (0, size)], 6, math.pi / 6), "ground", bevel=0.02, matrix=Matrix.Translation((x, y, 0)))

    big = max(1.0, distance / 2)

    def light(at, energy, size, colour):
        at = Vector(at) * big
        data = bpy.data.lights.new("light", "AREA")
        data.energy, data.size, data.color = energy * big**2, size * big, colour
        o = bpy.data.objects.new("light", data)
        scene.collection.objects.link(o)
        o.location = at
        o.rotation_euler = (Vector((0, 0, height)) - at).to_track_quat("-Z", "Y").to_euler()

    light((1.8, 2.2, 3.0), 110, 1.2, (1.0, 0.95, 0.9))
    light((-2.4, 0.6, 1.4), 45, 1.5, (0.5, 0.6, 1.0))
    light((0.5, -2.5, 2.0), 60, 1.0, (0.75, 0.6, 1.0))
    scene.world = bpy.data.worlds.new("world")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0.012, 0.01, 0.025, 1)
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.lens = 60
    scene.render.engine = "CYCLES"
    use_graphics_card()
    scene.cycles.use_denoising = True
    scene.view_settings.view_transform = "AgX"

    def shoot(file, view, size=640, samples=64, height=height, distance=distance):
        camera.location = Vector((0, 0, height)) + Vector(VIEWS[view]).normalized() * distance
        camera.rotation_euler = (Vector((0, 0, height)) - camera.location).to_track_quat("-Z", "Y").to_euler()
        scene.cycles.samples = samples
        scene.render.resolution_x = scene.render.resolution_y = size
        scene.render.filepath = str(ROOT / "target/previews" / f"{file}.png")
        bpy.ops.render.render(write_still=True)

    return shoot
