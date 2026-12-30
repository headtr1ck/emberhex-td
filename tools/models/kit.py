"""What every model is built from: shapes, materials, and how a model gets into the game.

Each model is built twice by the same script. The detailed one has every bolt and vein. The light
one, for the game, has the same outline with few triangles, and what it lacks is baked into its
textures from the detailed one: relief, colour, wear, shade, and the light that glowing parts throw
on what is next to them.

Models stand on z = 0 and face +y, which becomes Bevy's forward (-z) in the exported file. A hex
of the map is one unit across its flats.
"""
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
}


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
    if name in ("shell", "flesh", "horn"):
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
        cells.inputs["Scale"].default_value = 11
        links.new(warp.outputs[0], cells.inputs["Vector"])
        vein = remap(cells.outputs["Distance"], 0.0, 0.055, 1, 0)
        vein = maths("MULTIPLY", vein, remap(noise(7, 2), 0.50, 0.62, 0, 1))
        given = nodes.new("ShaderNodeAttribute")
        given.attribute_name = "ember"
        if name == "horn":
            vein = maths("MULTIPLY", vein, 0)
        lit = maths("MAXIMUM", vein, given.outputs["Fac"])
        glowing = mix(lit, (0, 0, 0), (1.0, 0.17, 0.0))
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


def show_exported(name, height, distance, frames=0):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    picture(name, height, distance, frames)


def smooth_step(a, b, x):
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def make_creature(name, build, bones, weigh, ember, walk, budget, height, distance):
    """A creature: its lumps are fused into one skin, which is thinned out for the game, baked and
    hung on a skeleton.

    `build()` returns [(object, part)]; `bones` is {name: (head, tail, parent)}; `weigh(part, point)`
    gives {bone: weight}; `ember(part, stuff, point)` says how much a place glows; `walk(t)` gives
    the pose at t from 0 to 1 as {bone: (turn, shift)}, both in the creature's own directions.
    """
    begin()
    lumps = build()
    corners, faces, about = [], [], []
    for o, part in lumps:
        base = len(corners)
        corners += [o.matrix_world @ v.co for v in o.data.vertices]
        faces += [[base + i for i in p.vertices] for p in o.data.polygons]
        about += [(part, o.data.materials[0].name)] * len(o.data.polygons)
    lookup = BVHTree.FromPolygons(corners, faces)
    skin = joined([o for o, _ in lumps], "detailed")
    m = skin.modifiers.new("fuse", "REMESH")
    m.mode, m.voxel_size, m.use_smooth_shade = "VOXEL", 0.0036, True
    m = skin.modifiers.new("soften", "SMOOTH")
    m.iterations, m.factor = 5, 0.5
    bpy.context.view_layer.objects.active = skin
    for m in list(skin.modifiers):
        with bpy.context.temp_override(object=skin, active_object=skin):
            bpy.ops.object.modifier_apply(modifier=m.name)

    # unevenness, so that no two sides are the same
    for v in skin.data.vertices:
        p = v.co.copy()
        v.co += v.normal * (0.0050 * noise.noise(p * 13) + 0.0026 * noise.noise(p * 34 + Vector((5, 1, 9))))
        v.co += 0.006 * noise.noise_vector(p * 5)
    # what each place is made of, and whether it glows
    skin.data.materials.clear()
    names = list(MATERIALS)
    for each in names:
        skin.data.materials.append(bpy.data.materials[each])
    skin.data.polygons.foreach_set("material_index", [names.index(about[lookup.find_nearest(p.center)[2]][1]) for p in skin.data.polygons])
    glow = skin.data.attributes.new("ember", "FLOAT", "POINT")
    where = [about[lookup.find_nearest(v.co)[2]] for v in skin.data.vertices]
    glow.data.foreach_set("value", [ember(*w, v.co) for w, v in zip(where, skin.data.vertices)])

    light = skin.copy()
    light.data = skin.data.copy()
    light.name = name
    bpy.context.collection.objects.link(light)
    m = light.modifiers.new("thin", "DECIMATE")
    m.ratio = budget / triangles([light])
    with bpy.context.temp_override(object=light, active_object=light):
        bpy.ops.object.modifier_apply(modifier=m.name)
    light.data.attributes.remove(light.data.attributes["ember"])
    a, b = triangles([skin]), triangles([light])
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
    light.data.polygons.foreach_set("material_index", [0] * b)
    bpy.data.objects.remove(skin)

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
    weights = [weigh(about[lookup.find_nearest(v.co)[2]][0], v.co) for v in light.data.vertices]
    near = [[] for _ in weights]
    for e in light.data.edges:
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
    groups = {each: light.vertex_groups.new(name=each) for each in bones}
    for i, w in enumerate(weights):
        best = sorted(w.items(), key=lambda kx: -kx[1])[:4]
        total = sum(x for _, x in best)
        for k, x in best:
            groups[k].add([i], x / total, "REPLACE")
    light.parent = frame
    light.modifiers.new("skeleton", "ARMATURE").object = frame

    # the walk
    scene = bpy.context.scene
    scene.render.fps, scene.frame_start, scene.frame_end = 24, 0, 20
    for f in range(0, 21):
        for each, (turn, shift) in walk((f % 20) / 20).items():
            pose = frame.pose.bones[each]
            pose.rotation_mode = "QUATERNION"
            rest = pose.bone.matrix_local.to_quaternion()
            pose.rotation_quaternion = rest.inverted() @ turn @ rest
            pose.location = rest.inverted() @ Vector(shift)
            pose.keyframe_insert("rotation_quaternion", frame=f)
            pose.keyframe_insert("location", frame=f)
    frame.animation_data.action.name = "walk"
    out = ROOT / "assets/models" / f"{name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_optimize_animation_size=True)
    print(f"{name}: {b} triangles in 1 piece (detailed: {a}), {len(bones)} bones, {out.stat().st_size // 1024} KB")
    show_exported(name, height, distance, frames=20)


def picture(name, height, distance, frames=0):
    scene = bpy.context.scene
    level.low = False
    rock = bpy.data.materials.new("rock")
    rock.use_nodes = True
    rock.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.075, 0.05, 0.12, 1)
    rock.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    add(rings([(-0.12, 0.56), (0, 0.56)], 6, math.pi / 6), "rock", bevel=0.02)

    def light(at, energy, size, colour):
        data = bpy.data.lights.new("light", "AREA")
        data.energy, data.size, data.color = energy, size, colour
        o = bpy.data.objects.new("light", data)
        scene.collection.objects.link(o)
        o.location = at
        o.rotation_euler = (Vector((0, 0, height)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()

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
    scene.cycles.samples = 64
    scene.cycles.use_denoising = True
    scene.render.resolution_x = scene.render.resolution_y = 640
    scene.view_settings.view_transform = "AgX"
    # from the front, and from above as in the game
    for view, way in (("front", (0.62, 0.95, 0.5)), ("game", (0.0, -0.62, 1.0))):
        camera.location = Vector((0, 0, height)) + Vector(way).normalized() * distance
        camera.rotation_euler = (Vector((0, 0, height)) - camera.location).to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = str(ROOT / "target/previews" / f"{name}_{view}.png")
        bpy.ops.render.render(write_still=True)
    if frames:
        scene.render.resolution_x = scene.render.resolution_y = 400
        scene.cycles.samples = 24
        for each, way in (("walk", (0.62, 0.95, 0.5)), ("walkgame", (0.0, -0.62, 1.0))):
            camera.location = Vector((0, 0, height)) + Vector(way).normalized() * distance
            camera.rotation_euler = (Vector((0, 0, height)) - camera.location).to_track_quat("-Z", "Y").to_euler()
            for f in range(frames):
                scene.frame_set(f)
                scene.render.filepath = str(ROOT / "target/previews" / f"{name}_{each}_{f:02}.png")
                bpy.ops.render.render(write_still=True)
