"""What the machines share, on top of kit.py: more materials, more shapes, levels, and `make()`.

Everything that moves together becomes one piece, whatever it is made of: the materials are columns
of one small picture, darker towards the ground, and every corner only says which column it shows.
Edges that were bevelled get a lighter tone, as if worn, which is what makes shapes readable from
far away.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/<id>.py -- [quick]

renders the model in its first final form from the front and from the game's angle, the same with its parts moved
(`_moved`), and all steps (`_l1` to `_l3`, `_f0` to `_f2`, and `_front` of each). `quick` leaves out all but the first two.
"""
import json
import re
import struct

import kit
from kit import *

flat = math.pi / 6
# at 150 pixels nobody sees whether a tube has 28 sides or 16
kit.fewer = lambda n, least=5: n if n <= 12 else max(12, round(n * 0.6))
STUFF = {
    # name: colour, metallic, roughness, glow
    "hull": ((0.27, 0.32, 0.41), 0.55, 0.42, 0),
    "dark": ((0.050, 0.060, 0.085), 0.6, 0.48, 0),
    "cyan": ((0.0, 0.55, 1.0), 0.0, 0.4, 1),
    "pale": ((0.62, 0.68, 0.76), 0.25, 0.38, 0),
    "steel": ((0.42, 0.45, 0.50), 0.85, 0.30, 0),
    "black": ((0.010, 0.011, 0.016), 0.2, 0.60, 0),
    "yellow": ((0.85, 0.52, 0.02), 0.1, 0.45, 0),
    "red": ((0.62, 0.025, 0.020), 0.1, 0.40, 0),
    "copper": ((0.60, 0.24, 0.10), 0.9, 0.32, 0),
    "ice": ((0.55, 0.85, 1.0), 0.0, 0.18, 0.28),
    "frost": ((0.70, 0.86, 0.96), 0.0, 0.55, 0.05),
    "snow": ((0.42, 0.76, 1.0), 0.0, 0.35, 0.42),
    "violet": ((0.42, 0.16, 1.0), 0.0, 0.3, 1),
    "spark": ((0.80, 0.66, 1.0), 0.0, 0.3, 1),
    "magenta": ((1.0, 0.03, 0.34), 0.0, 0.2, 0.9),
    "gold": ((1.0, 0.66, 0.06), 0.0, 0.35, 0.30),
    "beam": ((1.0, 0.16, 0.50), 0.0, 0.2, 1),
    "white": ((0.90, 0.97, 1.0), 0.0, 0.3, 1),
    "acid": ((0.18, 0.90, 0.02), 0.0, 0.25, 0.50),
    "slime": ((0.35, 1.0, 0.05), 0.0, 0.25, 1),
    "brew": ((0.05, 0.34, 0.015), 0.0, 0.12, 0.22),
    "moss": ((0.10, 0.27, 0.06), 0.2, 0.45, 0),
    "flame": ((1.0, 0.10, 0.012), 0.0, 0.3, 0.9),
    "fuel": ((0.50, 0.050, 0.018), 0.25, 0.36, 0),
    "amber": ((1.0, 0.62, 0.05), 0.0, 0.3, 0.9),
}
EDGE = "_edge"


def grown(n, parent=None):
    """The parent of what a machine only has from level n on."""
    return pivot(f"{parent.name}_level_{n}" if parent else f"level_{n}", (0, 0, 0), parent)


def until(n, parent=None):
    """The parent of what a machine loses at level n, when something else takes its place."""
    return pivot(f"{parent.name}_until_{n}" if parent else f"until_{n}", (0, 0, 0), parent)


def form(n, parent=None):
    """The parent of what a machine only has in its final form n: 0, 1 or 2. (That is level 4.)"""
    return pivot(f"{parent.name}_form_{n}" if parent else f"form_{n}", (0, 0, 0), parent)


def muzzle(name, at, parent=None):
    """Where shots leave a barrel that points along the +y of `at`."""
    o = pivot(name, parent=parent)
    o.matrix_basis = at
    return o


def arm(name, at, parent):
    """What the game turns by itself so that the muzzles on it point at their goal. What hangs on it lies along +y."""
    return muzzle(name, at, parent)


def hinges(step, parent, rear=0.0, front=0.0, at=None):
    """Lets a gun that would sink into its foot turn about a point further back when it points up, and further
    ahead when it points down. Both are measured along its barrel, which is +y of `at`. `step` is that of its muzzles."""
    for name, y in (("rear", -rear), ("front", front)):
        if y:
            pivot(step + name, (at or Matrix()) @ Vector((0, y, 0)), parent)


def loaded(n, at, tip, parent, step=""):
    """What a rocket or a bomb hangs on that is really fired: it lies along the +y of `at`, `tip` long. Its number
    says when its turn comes, and which muzzle is its own."""
    pivot(f"{step}muzzle_{n}", at @ Vector((0, tip, 0)), parent)
    o = pivot(f"{step}tube_{n}", parent=parent)
    o.matrix_basis = at
    return o


def feed(back, down, parent, step=""):
    """Where a new one waits before it slides into its tube: so far back along its own way, so far below."""
    pivot(f"{step}load", (0, -back, -down), parent)


def add(bm, stuff, parent=None, bevel=0.0, smooth=False, matrix=None, segments=1, fine=False):
    """As in kit.py, but bevelled edges get the lighter tone."""
    if matrix is not None:
        bm.transform(matrix)
    if bevel:
        sharp = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle() > 0.5]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=segments, profile=0.7, affect="EDGES", material=1)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = bool(smooth)
    if smooth == "round":
        for e in bm.edges:
            e.smooth = len(e.link_faces) == 2 and e.calc_face_angle() < 0.6
    mesh = bpy.data.meshes.new(stuff)
    mesh.materials.append(bpy.data.materials[stuff])
    mesh.materials.append(bpy.data.materials[stuff + EDGE])
    bm.to_mesh(mesh)
    bm.free()
    o = bpy.data.objects.new(stuff, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = parent
    return o


# ── places ──
def move(x=0, y=0, z=0):
    return Matrix.Translation((x, y, z))


def spin_z(a):
    """Turns about the vertical, by degrees."""
    return Matrix.Rotation(math.radians(a), 4, "Z")


def tilt(a):
    """Raises what lies along +y, by degrees."""
    return Matrix.Rotation(math.radians(a), 4, "X")


def roll(a):
    return Matrix.Rotation(math.radians(a), 4, "Y")


def around(n, start=0.0):
    """n turns about the vertical, for what is made facing +y."""
    return [spin_z(start + 360 * i / n) for i in range(n)]


# ── shapes ──
def plate(points, thick, scale=1.0):
    """A flat shape given as (x, y) points, standing `thick` up from z = 0."""
    bm = bmesh.new()
    low = [bm.verts.new((x * scale, y * scale, 0)) for x, y in points]
    high = [bm.verts.new((x * scale, y * scale, thick)) for x, y in points]
    n = len(points)
    for i in range(n):
        bm.faces.new((low[i], low[(i + 1) % n], high[(i + 1) % n], high[i]))
    bm.faces.new(reversed(low))
    bm.faces.new(high)
    return bm


def torus(big, small, around_it=32, sides=10, part=360.0, start=0.0):
    """A ring lying flat, or a part of one."""
    bm = bmesh.new()
    whole = part >= 360
    loops = []
    for i in range(around_it + (0 if whole else 1)):
        a = math.radians(start + part * i / around_it)
        loops.append([
            bm.verts.new(((big + small * math.cos(b)) * math.cos(a), (big + small * math.cos(b)) * math.sin(a), small * math.sin(b)))
            for b in (2 * math.pi * k / sides for k in range(sides))
        ])
    pairs = list(zip(loops, loops[1:])) + ([(loops[-1], loops[0])] if whole else [])
    for a, b in pairs:
        for k in range(sides):
            bm.faces.new((a[k], b[k], b[(k + 1) % sides], a[(k + 1) % sides]))
    if not whole:
        bm.faces.new(loops[0])
        bm.faces.new(loops[-1])
    return bm


def band(outer, inner, low, high, sides=40, turn=0.0):
    """A flat ring with a hole, like a washer."""
    bm = bmesh.new()
    loops = []
    for r, z in ((inner, low), (outer, low), (outer, high), (inner, high)):
        loops.append([bm.verts.new((r * math.cos(turn + 2 * math.pi * i / sides), r * math.sin(turn + 2 * math.pi * i / sides), z)) for i in range(sides)])
    for a, b in zip(loops, loops[1:] + loops[:1]):
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((a[i], a[j], b[j], b[i]))
    return bm


def ball(r, at=(0, 0, 0), detail=(20, 12)):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=detail[0], v_segments=detail[1], radius=r)
    bm.transform(Matrix.Translation(at))
    return bm


def crystal(r, low, high, sides=6, waist=0.0):
    """A cut stone standing on its point: `low` below and `high` above its waist."""
    return rings([(-low, r * 0.02), (waist - 0.0, r), (waist + high * 0.35, r * 0.86), (high, r * 0.05)], sides)


def zigzag(points, r):
    """A stroke of lightning: thin, straight, pointed."""
    parts = bmesh.new()
    n = len(points) - 1
    for i, (a, b) in enumerate(zip(points, points[1:])):
        piece = between(a, b, r * (1 - 0.6 * i / n), r * (1 - 0.6 * (i + 1) / n), 4)
        m = bpy.data.meshes.new("t")
        piece.to_mesh(m)
        piece.free()
        parts.from_mesh(m)
        bpy.data.meshes.remove(m)
    return parts


# ── signs, about 1 across ──
BOLT = [(0.12, 0.5), (-0.26, -0.06), (-0.02, -0.06), (-0.14, -0.5), (0.27, 0.10), (0.03, 0.10), (0.22, 0.5)]
FLAME = [(0.0, -0.5), (0.22, -0.44), (0.34, -0.26), (0.34, -0.04), (0.22, 0.16), (0.19, 0.02), (0.10, 0.10), (0.08, 0.30), (-0.06, 0.5), (-0.07, 0.28), (-0.20, 0.10), (-0.24, -0.02), (-0.31, 0.06), (-0.36, -0.14), (-0.31, -0.34), (-0.17, -0.46)]
CHEVRON = [(-0.5, -0.30), (0, 0.10), (0.5, -0.30), (0.5, 0.0), (0, 0.40), (-0.5, 0.0)]
DROP = [(0.5 * k * math.sin(a), -0.15 + 0.35 * -math.cos(a)) for a, k in ((math.pi * i / 8, 0.7) for i in range(-6, 7))] + [(0.0, 0.5)]


def skull(parent, stuff, eyes, matrix, size):
    """A skull lying flat, looking up."""
    k = size
    head = [(0.48 * math.cos(a), 0.10 + 0.40 * math.sin(a)) for a in (math.radians(-35 + 250 * i / 12) for i in range(13))]
    jaw = [(-0.24, -0.20), (-0.24, -0.50), (0.24, -0.50), (0.24, -0.20)]
    add(plate(head[:] + jaw, 0.012, k), stuff, parent, matrix=matrix)
    for x in (-0.19, 0.19):
        add(rings([(0.010, 0.13 * k), (0.016, 0.13 * k)], 10), eyes, parent, matrix=matrix @ move(x * k, 0.06 * k, 0))
    add(plate([(-0.06, -0.20), (0.06, -0.20), (0, -0.06)], 0.016, k), eyes, parent, matrix=matrix)
    for x in (-0.12, 0, 0.12):
        add(box((0.035 * k, 0.17 * k, 0.016), (x * k, -0.42 * k, 0.008)), eyes, parent, matrix=matrix)


def stripes(parent, length, width, matrix, n=5, thick=0.006, first="yellow", second="black"):
    """A warning strip along x, lying flat."""
    step = length / (2 * n)
    for i in range(2 * n):
        a, s = -length / 2 + i * step, width * 0.45
        x0, x1 = a, a + step
        left, right = -length / 2, length / 2
        add(plate([(max(left, x0 - s / 2), -width / 2), (max(left, x1 - s / 2), -width / 2), (min(right, x1 + s / 2), width / 2), (min(right, x0 + s / 2), width / 2)], thick), first if i % 2 else second, parent, matrix=matrix)


# ── parts that several machines have ──
def claw(turn, parent=None, near=0.355, far=0.505, wide=0.105, top=0.115):
    """A foot at the edge with a piston that presses it down, made facing +y."""
    d = far - 0.505
    add(profile([(near, 0), (far, 0), (far, 0.025), (far - 0.030, 0.060), (near, top)], wide), "dark", parent, bevel=0.007, matrix=turn)
    add(profile([(near - 0.035, top - 0.010), (near + 0.045, top - 0.003), (far - 0.037, 0.075), (far - 0.030, 0.050), (far - 0.065, 0.050), (near + 0.025, top - 0.035), (near - 0.035, top - 0.035)], wide * 0.5), "hull", parent, bevel=0.005, matrix=turn)
    add(between((0, 0.445 + d, 0.080), (0, near - 0.010, top + 0.050), 0.010, 0.010, 10), "steel", parent, smooth="round", matrix=turn)
    add(between((0, 0.405 + d, 0.114), (0, near - 0.030, top + 0.067), 0.017, 0.017, 12), "dark", parent, smooth="round", matrix=turn)
    for x in (-0.35, 0.35):
        add(bolt((x * wide, far - 0.020, 0.050), (0, 0.8, 0.6), 0.010), "steel", parent, matrix=turn)


def vent(at, parent=None, w=0.13, h=0.085, slats=4):
    """A dark recess with slats, lying flat at `at`."""
    add(box((w, h, 0.012)), "black", parent, bevel=0.004, matrix=at)
    for k in range(slats):
        add(box((w * 0.88, h * 0.09, 0.018), (0, (k - (slats - 1) / 2) * h * 0.23, 0.008)), "hull", parent, matrix=at)


def hatch(at, parent=None, w=0.12, h=0.08, stuff="hull"):
    """A plate with bolts at its corners, lying flat at `at`."""
    add(box((w, h, 0.016)), stuff, parent, bevel=0.006, matrix=at)
    for x in (-0.38, 0.38):
        for y in (-0.34, 0.34):
            add(bolt((x * w, y * h, 0.010), (0, 0, 1), 0.008, 0.006), "dark", parent, matrix=at)


def bearing(z, r, parent=None, stuff="dark", high=0.05, teeth=20):
    """The toothed ring that a head turns on."""
    add(rings([(z, r), (z + high, r), (z + high, r * 0.93), (z + high + 0.012, r * 0.93)], 36), stuff, parent, smooth="round")
    for turn in around(teeth):
        add(box((0.014, 0.014, high * 0.7), (0, r + 0.003, z + high / 2)), "hull", parent, matrix=turn)


def bolts(n, r, z, parent=None, stuff="dark", size=0.008, start=0.0):
    for turn in around(n, start):
        add(bolt((0, r, z), (0, 0, 1), size, size * 0.7), stuff, parent, matrix=turn)


def tube(length, r, bore, stuff, parent, matrix, sides=24, lip=0.0, deep=None):
    """A barrel along +y that is open at its far end; `lip` thickens the mouth."""
    deep = deep or min(length * 0.6, 0.12)
    s = [(0, r), (length - lip * 2.2, r), (length - lip * 1.6, r + lip), (length, r + lip), (length, bore), (length - deep, bore)] if lip else [(0, r), (length, r), (length, bore), (length - deep, bore)]
    add(lathe(s, sides), stuff, parent, smooth="round", matrix=matrix)
    add(lathe([(length - deep, bore * 0.99), (length - deep + 0.004, bore * 0.99)], sides), "black", parent, matrix=matrix)


# ── into the game ──
def make(name, build, height, distance, pose=None, small=False):
    """Builds, exports, checks and renders a machine. `pose` is {node: (dx, dy, dz, turn in degrees)},
    how its parts are moved in the `_moved` pictures."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    names = []
    for each in STUFF:
        for end in ("", EDGE):
            names.append(each + end)
            bpy.data.materials.new(each + end)
    build()
    bpy.context.view_layer.update()
    # one picture with a column for each material, from dark at the ground to light
    rows, wide = 32, 4
    n = len(names)
    colour, glow, rough = (np.zeros((rows, n * wide, 4), np.float32) for _ in range(3))
    for i, each in enumerate(names):
        base, metallic, roughness, shine = STUFF[each.removesuffix(EDGE)]
        base = np.array(base)
        if each.endswith(EDGE) and not shine:
            base = np.minimum(1, base * 1.55 + 0.055)
            roughness = max(0.2, roughness - 0.08)
        here = slice(i * wide, (i + 1) * wide)
        shade = np.linspace(0.55, 1.0, rows)[:, None, None] if not shine else np.ones((rows, 1, 1))
        colour[:, here, :3] = base * shade
        glow[:, here, :3] = base * shine
        rough[:, here, :3] = (1, roughness, metallic)

    def image(title, values, is_colour):
        v = values.copy()
        if is_colour:
            v = np.where(v <= 0.0031308, v * 12.92, 1.055 * np.maximum(v, 1e-6) ** (1 / 2.4) - 0.055)
        v[:, :, 3] = 1
        im = bpy.data.images.new(title, n * wide, rows, is_data=not is_colour)
        im.pixels.foreach_set(v.astype(np.float32).ravel())
        im.pack()
        return im

    m = bpy.data.materials.new("machine")
    m.use_nodes = True
    m.use_backface_culling = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]

    def texture(im):
        t = nodes.new("ShaderNodeTexImage")
        t.image, t.extension = im, "EXTEND"
        return t.outputs["Color"]

    links.new(texture(image("colour", colour, True)), shader.inputs["Base Color"])
    links.new(texture(image("glow", glow, True)), shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = kit.GLOW
    split = nodes.new("ShaderNodeSeparateColor")
    links.new(texture(image("roughness_metallic", rough, False)), split.inputs[0])
    links.new(split.outputs[1], shader.inputs["Roughness"])
    links.new(split.outputs[2], shader.inputs["Metallic"])

    groups = {}
    edge = {}
    for o in [o for o in bpy.data.objects if o.type == "MESH"]:
        columns = [names.index(s.name) for s in o.data.materials]
        uv = o.data.uv_layers.new(name="UVMap")
        for p in o.data.polygons:
            u = (columns[p.material_index] + 0.5) / n
            for l in p.loop_indices:
                z = (o.matrix_world @ o.data.vertices[o.data.loops[l].vertex_index].co).z
                uv.data[l].uv = (u, min(0.98, max(0.02, z / (0.12 if small else 0.40))))
        o.data.materials.clear()
        o.data.materials.append(m)
        o.data.polygons.foreach_set("material_index", [0] * len(o.data.polygons))
        for v in o.data.vertices:
            w = o.matrix_world @ v.co
            r, z = edge.get("r", (0, "")), edge.get("z", (0, ""))
            edge["r"] = max(r, (round(math.hypot(w.x, w.y), 3), o.parent.name if o.parent else "base"))
            edge["z"] = max(z, (round(w.z, 3), o.parent.name if o.parent else "base"))
        groups.setdefault(o.parent, []).append(o)
    pieces = [joined(g, f"{parent.name if parent else name}_mesh") for parent, g in groups.items()]
    # rockets that are all the same share one mesh, so that they are drawn at once
    first = {}
    for p in pieces:
        kind = re.fullmatch(r"(.*tube)_\d+_mesh", p.name)
        one = first.setdefault(kind[1], p) if kind else p
        if len(one.data.vertices) == len(p.data.vertices) and all((a.co - b.co).length < 1e-5 for a, b in zip(one.data.vertices, p.data.vertices)):
            p.data = one.data
    out = ROOT / "assets/models" / f"{name}.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB")
    count = {p.name.removesuffix("_mesh"): triangles([p]) for p in pieces}
    raw = out.read_bytes()
    there = [x["name"] for x in json.loads(raw[20 : 20 + struct.unpack("<I", raw[12:16])[0]])["nodes"] if "mesh" not in x]
    print(f"REPORT {name}: {sum(count.values())} triangles in {len(pieces)} pieces, {out.stat().st_size // 1024} KB, reaches {edge['r']}, high {edge['z']}")
    print(f"REPORT   each: {count}")
    print(f"REPORT   named points: {' '.join(there)}")
    pictures(name, height, distance, pose, small)


def pictures(name, height, distance, pose, small):
    quick = "quick" in sys.argv
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    steps = {(kind, n): [o for o in bpy.data.objects if any(p.name.split(".")[0].endswith(f"{kind}_{n}") for p in line(o))] for kind in ("level", "until", "form") for n in range(5)}
    several = any(steps.values())
    scene = bpy.context.scene
    rock = bpy.data.materials.new("rock")
    rock.use_nodes = True
    rock.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.075, 0.05, 0.12, 1)
    rock.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.9
    size = 1
    kit.add(rings([(-0.12, 0.56 * size), (0, 0.56 * size)], 6, flat), "rock", bevel=0.02)

    def light(at, energy, size, tone):
        data = bpy.data.lights.new("light", "AREA")
        data.energy, data.size, data.color = energy, size, tone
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
    scene.cycles.samples = 48
    scene.cycles.use_denoising = True
    scene.view_settings.view_transform = "AgX"

    def shoot(view, title, pixels):
        way = {"front": (0.62, 0.95, 0.5), "game": (0.0, -0.62, 1.0)}[view]
        camera.location = Vector((0, 0, height)) + Vector(way).normalized() * distance
        camera.rotation_euler = (Vector((0, 0, height)) - camera.location).to_track_quat("-Z", "Y").to_euler()
        scene.render.resolution_x = scene.render.resolution_y = pixels
        scene.render.filepath = str(ROOT / "target/previews" / f"{name}_{title}.png")
        bpy.ops.render.render(write_still=True)

    def show(level, form):
        gone = set()
        for (kind, n), those in steps.items():
            if (kind == "level" and n > level) or (kind == "until" and n <= level) or (kind == "form" and (level < 4 or n != form)):
                gone.update(those)
        for o in bpy.data.objects:
            if o.type == "MESH":
                o.hide_render = o in gone
        return sum(triangles([o]) for o in bpy.data.objects if o.type == "MESH" and not o.hide_render)

    show(4, 0)

    shoot("front", "front", 640)
    shoot("game", "game", 640)
    # as large as it is in the game: a hex 150 pixels wide
    shoot("game", "small", round(150 * distance * 0.6))
    if quick:
        return
    if several:
        for title, level, which in (("l1", 1, 0), ("l2", 2, 0), ("l3", 3, 0), ("f0", 4, 0), ("f1", 4, 1), ("f2", 4, 2)):
            print(f"REPORT   {title}: {show(level, which)} triangles to be seen")
            shoot("game", title, 400)
            shoot("front", f"{title}_front", 400)
        show(4, 0)
    for each, (x, y, z, turn) in (pose or {"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0), "spin": (0, 0, 0, 40)}).items():
        o = bpy.data.objects.get(each)
        if o:
            o.rotation_mode = "QUATERNION"
            o.location = o.location + o.rotation_quaternion @ Vector((x, y, z))
            o.rotation_quaternion = o.rotation_quaternion @ Matrix.Rotation(math.radians(turn), 3, "Z").to_quaternion()
    shoot("game", "moved", 640)
    shoot("front", "moved_front", 640)


def line(o):
    while o:
        yield o
        o = o.parent
