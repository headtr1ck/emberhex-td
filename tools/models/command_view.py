"""What is seen through the window of the command cockpit: the moon's hexagon canyons with rivers of ember far
below, a ringed giant, stars, and the ship Long Patience.

It is a real scene, rendered once in all directions the window shows, and then painted onto a few curved surfaces
at different distances (`room_command.py`), which shift against each other when the camera moves. Directions are
azimuth (to the right) and elevation in degrees, as seen from the commander's seat, looking along +y.
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bmesh
import bpy
import numpy as np
from kit import ROOT, use_graphics_card
from mathutils import Matrix, Vector, noise

SIZE = 2048
WIDE, DENSE = 50.0, 2.4  # how far to the side it goes, and how much denser the middle is painted than the sides
LOW, HIGH = -19.0, 14.0
FLOOR = 0.27  # below that part of the picture lies the ship
SHIP = (-7.9, 1.3, 4.0, 8.6)  # the window of directions the ship is painted from: azimuth, then elevation
SHIP_AT = (0.0, 0.0, 0.52, FLOOR - 0.01)  # and where in the picture
FAR = 45.0  # how far away the ship's small model is
DIP = -2.0  # the horizon of a small moon lies lower than one looks
CACHE = ROOT / "target/scratch/command"


def across(azimuth):
    return 0.5 + 0.5 * np.arcsinh(np.asarray(azimuth) / WIDE * math.sinh(DENSE)) / DENSE


def upward(elevation):
    return FLOOR + (1 - FLOOR) * (np.asarray(elevation) - LOW) / (HIGH - LOW)


def direction(azimuth, elevation):
    a, e = math.radians(azimuth), math.radians(elevation)
    return Vector((math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e)))


def nodes_of(name):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    return m, m.node_tree.nodes, m.node_tree.links


class Shader:
    """Short words for the nodes of a material."""

    def __init__(self, name):
        self.m, self.n, self.l = nodes_of(name)
        self.b = self.n["Principled BSDF"]
        self.out = self.n["Material Output"]

    def put(self, value, socket):
        if hasattr(value, "links") or isinstance(value, bpy.types.NodeSocket):
            self.l.new(value, socket)
        elif isinstance(value, (tuple, list)) and socket.type == "RGBA":
            socket.default_value = (*value[:3], 1)
        else:
            socket.default_value = value

    def at(self, kind="Object"):
        return self.n.new("ShaderNodeTexCoord").outputs[kind]

    def noise(self, scale, detail=5, where=None, rough=0.5, warp=0.0):
        t = self.n.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = scale, detail
        t.inputs["Roughness"].default_value, t.inputs["Distortion"].default_value = rough, warp
        self.l.new(where or self.at(), t.inputs["Vector"])
        return t.outputs["Fac"]

    def cells(self, scale, where=None, feature="DISTANCE_TO_EDGE", out="Distance"):
        t = self.n.new("ShaderNodeTexVoronoi")
        t.feature = feature
        t.inputs["Scale"].default_value = scale
        self.l.new(where or self.at(), t.inputs["Vector"])
        return t.outputs[out]

    def remap(self, value, a, b, c=0.0, d=1.0, smooth=False):
        t = self.n.new("ShaderNodeMapRange")
        if smooth:
            t.interpolation_type = "SMOOTHSTEP"
        for i, x in enumerate((a, b, c, d)):
            t.inputs[i + 1].default_value = x
        self.l.new(value, t.inputs[0])
        return t.outputs[0]

    def mix(self, fac, a, b, how="MIX"):
        t = self.n.new("ShaderNodeMix")
        t.data_type, t.blend_type = "RGBA", how
        self.put(fac, t.inputs[0])
        self.put(a, t.inputs[6])
        self.put(b, t.inputs[7])
        return t.outputs[2]

    def math(self, kind, a, b=0.0):
        t = self.n.new("ShaderNodeMath")
        t.operation = kind
        self.put(a, t.inputs[0])
        self.put(b, t.inputs[1])
        return t.outputs[0]

    def ramp(self, value, stops):
        t = self.n.new("ShaderNodeValToRGB")
        e = t.color_ramp.elements
        while len(e) < len(stops):
            e.new(0.5)
        for each, (at, colour) in zip(e, stops):
            each.position, each.color = at, (*colour, 1)
        self.l.new(value, t.inputs[0])
        return t.outputs[0]

    def bump(self, height, strength=0.4, distance=0.02, normal=None):
        t = self.n.new("ShaderNodeBump")
        t.inputs["Strength"].default_value, t.inputs["Distance"].default_value = strength, distance
        self.l.new(height, t.inputs["Height"])
        if normal:
            self.l.new(normal, t.inputs["Normal"])
        return t.outputs[0]

    def set(self, **values):
        names = {"colour": "Base Color", "rough": "Roughness", "metal": "Metallic", "normal": "Normal", "glow": "Emission Color", "power": "Emission Strength", "alpha": "Alpha"}
        for k, v in values.items():
            self.put(v, self.b.inputs[names[k]])
        return self


def in_haze(s, thick, near, far):
    """The further away, the more of the moon's thin violet air lies before it."""
    d = s.n.new("ShaderNodeCameraData").outputs["View Distance"]
    k = s.remap(s.math("SUBTRACT", 1.0, s.math("EXPONENT", s.math("MULTIPLY", d, -1 / thick))), 0.0, 1.0, 0.0, 0.93)
    air = s.n.new("ShaderNodeEmission")
    at = s.n.new("ShaderNodeSeparateXYZ")
    s.l.new(s.n.new("ShaderNodeNewGeometry").outputs["Position"], at.inputs[0])
    s.l.new(s.mix(s.remap(s.math("DIVIDE", at.outputs[0], s.math("MAXIMUM", at.outputs[1], 0.1)), -0.35, 0.5, 0, 1, True), near, far), air.inputs[0])
    both = s.n.new("ShaderNodeMixShader")
    s.l.new(k, both.inputs[0])
    s.l.new(s.b.outputs[0], both.inputs[1])
    s.l.new(air.outputs[0], both.inputs[2])
    s.l.new(both.outputs[0], s.out.inputs[0])


def ground():
    """Hexagon columns down to the horizon. Where the noise runs low there is a canyon, with ember on its floor."""
    size, high = 0.16, 1.0
    bend = (high / (1 / math.cos(math.radians(DIP)) - 1))  # the moon's radius, for the horizon to dip that much
    reach = math.sqrt(2 * bend * high) * 1.15
    rows = []
    step = size * math.sqrt(3) / 2
    for j in range(int(1.6 / step), int(reach / step)):
        y = j * step
        half = y * math.tan(math.radians(WIDE + 4)) if y < 14 else min(y * math.tan(math.radians(WIDE + 4)), 14 + y * 0.75)
        n = int(half / size)
        for i in range(-n, n + 1):
            rows.append(((i + (j % 2) / 2) * size, y))
    at = np.array(rows)
    print(len(at), "hexes, moon's radius", round(bend), "horizon at", round(reach))

    def height(x, y):
        p = Vector((x * 0.30 + 3.1, y * 0.30 + 7.7, 0.3))
        w = Vector((noise.noise(p * 1.3), noise.noise(p * 1.3 + Vector((9, 2, 4))), 0)) * 0.7
        river = abs(noise.noise((p + w) * 0.85))
        second = abs(noise.noise((p + w) * 1.55 + Vector((31, 17, 5)))) * 1.25
        deep = min(river, second)
        hill = noise.fractal(p * 0.9, 0.9, 2.1, 4)
        if deep < 0.085:
            return -0.50
        shelf = min(1.0, (deep - 0.085) / 0.15)
        return -0.27 + 0.27 * round(shelf * 3) / 3 + 0.20 * max(-0.6, hill) * shelf

    chance = random.Random(4)
    h = np.array([height(x, y) + chance.uniform(-0.013, 0.013) for x, y in at])
    turn = [math.radians(30 + 60 * k) for k in range(6)]
    ring = np.array([(math.cos(a), math.sin(a)) for a in turn]) * size / math.sqrt(3)
    levels = [(0.965, -1.2), (0.965, -0.012), (0.89, 0.0)]
    verts = np.zeros((len(at), 18, 3))
    for k, (r, z) in enumerate(levels):
        verts[:, k * 6 : k * 6 + 6, :2] = at[:, None, :] + ring[None] * r
        verts[:, k * 6 : k * 6 + 6, 2] = h[:, None] + z
    verts = verts.reshape(-1, 3)
    verts[:, 2] -= high + (verts[:, 0] ** 2 + verts[:, 1] ** 2) / (2 * bend)
    faces = []
    for k in range(2):
        for i in range(6):
            j = (i + 1) % 6
            faces.append((k * 6 + i, k * 6 + j, k * 6 + 6 + j, k * 6 + 6 + i))
    quads = (np.array(faces)[None] + np.arange(len(at))[:, None, None] * 18).reshape(-1, 4)
    tops = (np.arange(12, 18)[None] + np.arange(len(at))[:, None] * 18)
    mesh = bpy.data.meshes.new("ground")
    mesh.vertices.add(len(verts))
    mesh.vertices.foreach_set("co", verts.astype(np.float32).ravel())
    mesh.loops.add(quads.size + tops.size)
    mesh.loops.foreach_set("vertex_index", np.concatenate([quads.ravel(), tops.ravel()]).astype(np.int32))
    mesh.polygons.add(len(quads) + len(tops))
    mesh.polygons.foreach_set("loop_start", np.concatenate([np.arange(len(quads)) * 4, quads.size + np.arange(len(tops)) * 6]).astype(np.int32))
    mesh.update(calc_edges=True)
    mesh.shade_flat()
    o = bpy.data.objects.new("ground", mesh)
    bpy.context.collection.objects.link(o)
    tone = mesh.attributes.new("tone", "FLOAT", "POINT")
    tone.data.foreach_set("value", np.repeat(np.array([chance.random() for _ in at]), 18).astype(np.float32))

    s = Shader("ground")
    t = s.n.new("ShaderNodeAttribute")
    t.attribute_name = "tone"
    colour = s.mix(t.outputs["Fac"], (0.085, 0.048, 0.135), (0.175, 0.105, 0.235))
    colour = s.mix(s.remap(s.noise(14, 6), 0.35, 0.7), colour, (0.055, 0.032, 0.085))
    crack = s.remap(s.cells(7), 0.0, 0.035, 1, 0)
    crack = s.math("MULTIPLY", crack, s.remap(s.noise(0.9, 3), 0.56, 0.66))
    s.set(colour=colour, rough=0.8, normal=s.bump(s.noise(34, 8), 0.35, 0.008), glow=(1.0, 0.20, 0.02), power=s.math("MULTIPLY", crack, 2.4))
    in_haze(s, 34, (0.050, 0.034, 0.120), (0.30, 0.125, 0.19))
    mesh.materials.append(s.m)

    # the ember on the canyons' floor: one sheet under it all, crusted over
    bm = bmesh.new()
    near = 60
    for j in range(near + 1):
        y = 1.0 + (reach - 1) * (j / near) ** 1.7
        for i in range(41):
            x = (i / 20 - 1) * y * 1.3
            bm.verts.new((x, y, -1.32 - (x * x + y * y) / (2 * bend)))
    bm.verts.ensure_lookup_table()
    for j in range(near):
        for i in range(40):
            a = j * 41 + i
            bm.faces.new([bm.verts[k] for k in (a, a + 1, a + 42, a + 41)])
    mesh = bpy.data.meshes.new("ember")
    bm.to_mesh(mesh)
    o = bpy.data.objects.new("ember", mesh)
    bpy.context.collection.objects.link(o)
    s = Shader("ember")
    crust = s.remap(s.cells(11), 0.0, 0.16, 1, 0, True)
    flow = s.remap(s.noise(3.2, 6, warp=0.6), 0.38, 0.62)
    lit = s.math("ADD", s.math("MULTIPLY", crust, 0.9), s.math("MULTIPLY", flow, 0.55))
    s.set(colour=(0.02, 0.01, 0.01), rough=0.9, glow=s.ramp(lit, [(0.12, (0.22, 0.012, 0.0)), (0.55, (1.0, 0.13, 0.008)), (0.95, (1.0, 0.36, 0.05))]), power=s.remap(lit, 0.0, 1.0, 0.8, 6.0))
    in_haze(s, 60, (0.050, 0.034, 0.120), (0.30, 0.125, 0.19))
    mesh.materials.append(s.m)


PLANET = (6.3, 4.6, 5.1)  # azimuth, elevation and radius in degrees


def planet():
    away = 400.0
    at = direction(*PLANET[:2]) * away
    r = away * math.tan(math.radians(PLANET[2]))
    lean = Matrix.Translation(at) @ Matrix.Rotation(math.radians(24), 4, "Y") @ Matrix.Rotation(math.radians(17), 4, "X")
    bpy.ops.mesh.primitive_uv_sphere_add(segments=160, ring_count=80, radius=1)
    ball = bpy.context.object
    ball.matrix_world = lean @ Matrix.Diagonal((r, r, r * 0.955, 1))
    bpy.ops.object.shade_smooth()
    s = Shader("giant")
    where = s.at()
    split = s.n.new("ShaderNodeSeparateXYZ")
    s.l.new(where, split.inputs[0])
    flat = s.n.new("ShaderNodeMapping")
    flat.inputs["Scale"].default_value = (1.0, 1.0, 4.5)
    s.l.new(where, flat.inputs[0])
    swirl = s.noise(2.6, 7, flat.outputs[0], 0.62, 1.4)
    fine = s.noise(7.0, 6, flat.outputs[0], 0.6, 2.2)
    band = s.math("ADD", s.math("ADD", split.outputs[2], s.math("MULTIPLY", s.math("SUBTRACT", swirl, 0.5), 0.17)), s.math("MULTIPLY", s.math("SUBTRACT", fine, 0.5), 0.06))
    cream, amber, rose, teal, dusk = (0.86, 0.66, 0.44), (0.62, 0.33, 0.16), (0.52, 0.22, 0.20), (0.20, 0.33, 0.42), (0.24, 0.14, 0.24)
    stops = [(0.02, dusk), (0.12, teal), (0.22, rose), (0.30, amber), (0.37, cream), (0.43, amber), (0.48, cream), (0.53, rose), (0.57, amber), (0.65, cream), (0.72, amber), (0.79, rose), (0.87, teal), (0.97, dusk)]
    colour = s.ramp(s.remap(band, -1, 1), stops)
    s.set(colour=colour, rough=1.0)
    ball.data.materials.append(s.m)
    # its air, a thin shell that is bright where the sun comes in
    bpy.ops.mesh.primitive_uv_sphere_add(segments=160, ring_count=80, radius=1)
    air = bpy.context.object
    air.matrix_world = lean @ Matrix.Diagonal((r * 1.022, r * 1.022, r * 0.978, 1))
    bpy.ops.object.shade_smooth()
    s = Shader("air")
    edge = s.n.new("ShaderNodeLayerWeight")
    edge.inputs[0].default_value = 0.5
    rim = s.remap(edge.outputs["Facing"], 0.45, 0.9, 0.0, 0.55, True)
    s.set(colour=(0.95, 0.75, 0.62), rough=1.0, alpha=s.math("MULTIPLY", rim, s.remap(edge.outputs["Facing"], 0.90, 1.0, 1.0, 0.0)))
    air.data.materials.append(s.m)
    # the rings
    bm = bmesh.new()
    inner, outer, n = 1.32, 2.25, 256
    a = [bm.verts.new((inner * math.cos(2 * math.pi * i / n), inner * math.sin(2 * math.pi * i / n), 0)) for i in range(n)]
    b = [bm.verts.new((outer * math.cos(2 * math.pi * i / n), outer * math.sin(2 * math.pi * i / n), 0)) for i in range(n)]
    for i in range(n):
        bm.faces.new((a[i], b[i], b[(i + 1) % n], a[(i + 1) % n]))
    mesh = bpy.data.meshes.new("rings")
    bm.to_mesh(mesh)
    o = bpy.data.objects.new("rings", mesh)
    bpy.context.collection.objects.link(o)
    o.matrix_world = lean @ Matrix.Scale(r, 4)
    s = Shader("rings")
    length = s.n.new("ShaderNodeVectorMath")
    length.operation = "LENGTH"
    s.l.new(s.at(), length.inputs[0])
    k = s.remap(length.outputs["Value"], inner, outer)
    line = s.n.new("ShaderNodeCombineXYZ")
    s.l.new(k, line.inputs[0])
    bands = s.noise(9, 8, line.outputs[0], 0.72)
    thick = s.math("MULTIPLY", s.remap(bands, 0.36, 0.6, 0.10, 0.95), s.ramp(k, [(0.0, (0, 0, 0)), (0.04, (0.5,) * 3), (0.30, (0.9,) * 3), (0.575, (1,) * 3), (0.60, (0.04,) * 3), (0.64, (0.04,) * 3), (0.665, (0.85,) * 3), (0.92, (0.6,) * 3), (1.0, (0, 0, 0))]))
    s.set(colour=s.mix(bands, (0.95, 0.72, 0.52), (0.62, 0.44, 0.42)), rough=1.0, alpha=thick, glow=(0.9, 0.62, 0.45), power=0.05)
    mesh.materials.append(s.m)


# ── the ship ──


def ship_parts():
    """The Long Patience, along x with its bow at +x, 2 long: (kind, mesh) pieces of few triangles."""
    parts = []

    def put(kind, bm):
        parts.append((kind, bm))

    def box(x, y, z, sx, sy, sz, taper=1.0):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        for v in bm.verts:
            if v.co.x > 0:
                v.co.y *= taper
                v.co.z *= taper
        bm.transform(Matrix.Translation((x, y, z)) @ Matrix.Diagonal((sx, sy, sz, 1)))
        return bm

    def tube(x0, x1, r0, r1, sides=12, y=0.0, z=0.0, turn=0.0):
        bm = bmesh.new()
        loops = [[bm.verts.new((x, y + r * math.cos(turn + 2 * math.pi * i / sides), z + r * math.sin(turn + 2 * math.pi * i / sides))) for i in range(sides)] for x, r in ((x0, r0), (x1, r1))]
        for i in range(sides):
            bm.faces.new((loops[0][i], loops[0][(i + 1) % sides], loops[1][(i + 1) % sides], loops[1][i]))
        bm.faces.new(loops[0])
        bm.faces.new(loops[1])
        return bm

    # the spine, and on it the sleepers: ten drums of four hundred
    put("hull", box(-0.05, 0, 0, 1.5, 0.035, 0.05))
    put("hull", box(-0.05, 0, 0.075, 1.36, 0.02, 0.016))
    put("hull", box(-0.05, 0, -0.075, 1.36, 0.02, 0.016))
    for k in range(10):
        x = -0.50 + 0.105 * k
        put("drum", tube(x, x + 0.074, 0.112, 0.112, 14))
        put("hull", tube(x + 0.074, x + 0.105, 0.07, 0.07, 10))
        put("lamp", box(x + 0.037, 0, 0.118, 0.018, 0.022, 0.010))
    # the bow: a long hammer with the bridge on it
    put("hull", tube(0.55, 0.64, 0.075, 0.125, 8, turn=math.pi / 8))
    put("deck", tube(0.64, 0.86, 0.125, 0.105, 8, turn=math.pi / 8))
    put("deck", tube(0.86, 0.99, 0.105, 0.045, 8, turn=math.pi / 8))
    put("deck", box(0.74, 0, 0.135, 0.16, 0.09, 0.055, 0.7))
    put("hull", box(0.70, 0, -0.14, 0.20, 0.05, 0.05, 0.5))
    put("hull", box(0.66, 0, 0.19, 0.008, 0.008, 0.12))
    put("hull", box(0.69, 0, 0.18, 0.006, 0.006, 0.09))
    # the engines: a block, four cold nozzles, fins to cool it
    put("hull", tube(-0.62, -0.55, 0.13, 0.09, 8, turn=math.pi / 8))
    put("hull", box(-0.71, 0, 0, 0.20, 0.24, 0.22))
    put("hull", box(-0.71, 0, 0, 0.14, 0.29, 0.13))
    for y in (-0.07, 0.07):
        for z in (-0.06, 0.06):
            put("hull", tube(-0.93, -0.80, 0.062, 0.032, 10, y, z))
    for side in (-1, 1):
        put("fin", box(-0.52, 0, side * 0.24, 0.24, 0.008, 0.24))
        put("hull", box(-0.52, 0, side * 0.115, 0.26, 0.018, 0.02))
        put("hull", box(-0.52, 0, side * 0.365, 0.25, 0.014, 0.014))
    # what was repaired and put on during the years
    put("hull", box(0.10, 0.08, 0.10, 0.12, 0.05, 0.05))
    put("hull", box(-0.22, -0.09, 0.095, 0.08, 0.05, 0.05))
    put("hull", tube(0.22, 0.34, 0.03, 0.03, 8, -0.10, -0.09))
    return parts


def ship_place():
    """Where it hangs: high on the left, seen from below and a little from ahead."""
    middle = direction((SHIP[0] + SHIP[1]) / 2, (SHIP[2] + SHIP[3]) / 2 - 0.05) * FAR
    return Matrix.Translation(middle) @ Matrix.Rotation(math.radians(9), 4, "Y") @ Matrix.Rotation(math.radians(-28), 4, "Z") @ Matrix.Rotation(math.radians(24), 4, "X") @ Matrix.Scale(3.55, 4)


def ship():
    def stuff(kind):
        s = Shader("ship_" + kind)
        where = s.at()
        soft = s.n.new("ShaderNodeBevel")
        soft.inputs["Radius"].default_value = 0.02
        plates = s.n.new("ShaderNodeTexBrick")
        for name, value in (("Scale", 22.0), ("Mortar Size", 0.02), ("Brick Width", 0.9), ("Row Height", 0.42)):
            plates.inputs[name].default_value = value
        plates.inputs["Color1"].default_value, plates.inputs["Color2"].default_value, plates.inputs["Mortar"].default_value = (0.20, 0.22, 0.27, 1), (0.11, 0.12, 0.155, 1), (0.03, 0.03, 0.04, 1)
        turn = s.n.new("ShaderNodeMapping")
        turn.inputs["Rotation"].default_value = (math.pi / 2, 0, 0)
        s.l.new(where, turn.inputs[0])
        s.l.new(turn.outputs[0], plates.inputs[0])
        s.set(colour=s.mix(s.remap(s.noise(9), 0.4, 0.7), plates.outputs[0], (0.07, 0.065, 0.08)), rough=0.5, metal=0.4, normal=s.bump(plates.outputs["Fac"], -0.4, 0.004, soft.outputs[0]))
        if kind == "fin":
            s.set(colour=(0.16, 0.10, 0.09), rough=0.4)
        if kind == "lamp":
            s.set(glow=(1.0, 0.30, 0.08), power=5.0)
        if kind in ("deck", "drum"):
            # a few windows with somebody awake behind them
            grid = s.n.new("ShaderNodeMapping")
            grid.inputs["Scale"].default_value = (1 / 0.016, 1 / 0.016, 1 / 0.024)
            s.l.new(where, grid.inputs[0])
            cell = s.n.new("ShaderNodeVectorMath")
            cell.operation = "FLOOR"
            s.l.new(grid.outputs[0], cell.inputs[0])
            white = s.n.new("ShaderNodeTexWhiteNoise")
            s.l.new(cell.outputs[0], white.inputs[0])
            inside = s.n.new("ShaderNodeVectorMath")
            inside.operation = "FRACTION"
            s.l.new(grid.outputs[0], inside.inputs[0])
            part = s.n.new("ShaderNodeSeparateXYZ")
            s.l.new(inside.outputs[0], part.inputs[0])
            shape = s.math("MULTIPLY", s.math("GREATER_THAN", part.outputs[0], 0.4), s.math("GREATER_THAN", part.outputs[2], 0.62))
            on = s.math("MULTIPLY", shape, s.math("GREATER_THAN", white.outputs[0], 0.90 if kind == "deck" else 0.975))
            s.set(glow=(1.0, 0.62, 0.24), power=s.math("MULTIPLY", on, 9.0))
        return s.m

    made = {kind: stuff(kind) for kind in ("hull", "drum", "deck", "fin", "lamp")}
    out = []
    for kind, bm in ship_parts():
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new(kind)
        bm.to_mesh(mesh)
        o = bpy.data.objects.new("ship", mesh)
        bpy.context.collection.objects.link(o)
        o.matrix_world = ship_place()
        mesh.materials.append(made[kind])
        out.append(o)
    return out


# ── painting ──


def shot(name, window, dots, samples):
    """All that is there, seen in a window of directions, as linear colours with alpha, lowest row first."""
    scene = bpy.context.scene
    c = scene.camera.data
    c.longitude_min, c.longitude_max = math.radians(window[0]), math.radians(window[1])
    c.latitude_min, c.latitude_max = math.radians(window[2]), math.radians(window[3])
    scene.render.resolution_x = round((window[1] - window[0]) * dots)
    scene.render.resolution_y = round((window[3] - window[2]) * dots)
    scene.cycles.samples = samples
    path = CACHE / f"{name}.exr"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    i = bpy.data.images.load(str(path), check_existing=False)
    i.colorspace_settings.name = "Non-Color"
    return np.array(i.pixels[:], np.float32).reshape(i.size[1], i.size[0], 4)


def sample(picture, x, y):
    """The picture between its points, x and y from 0 to 1."""
    h, w = picture.shape[:2]
    x, y = np.clip(x * w - 0.5, 0, w - 1.001), np.clip(y * h - 0.5, 0, h - 1.001)
    i, j = x.astype(int), y.astype(int)
    fx, fy = (x - i)[..., None], (y - j)[..., None]
    return (picture[j, i] * (1 - fx) + picture[j, i + 1] * fx) * (1 - fy) + (picture[j + 1, i] * (1 - fx) + picture[j + 1, i + 1] * fx) * fy


def soft_noise(shape, cell, seed):
    chance = np.random.default_rng(seed)
    small = chance.random((shape[0] // cell + 3, shape[1] // cell + 3, 1)).astype(np.float32)
    y, x = np.mgrid[0 : shape[0], 0 : shape[1]] / cell
    i, j = x.astype(int), y.astype(int)
    fx, fy = x - i, y - j
    fx, fy = (fx * fx * (3 - 2 * fx))[..., None], (fy * fy * (3 - 2 * fy))[..., None]
    return ((small[j, i] * (1 - fx) + small[j, i + 1] * fx) * (1 - fy) + (small[j + 1, i] * (1 - fx) + small[j + 1, i + 1] * fx) * fy)[..., 0]


def shown(linear):
    """Light as the screen shows it: bright things roll off instead of being cut."""
    x = np.maximum(linear, 0)
    grey = x.max(axis=-1, keepdims=True)
    knee = 0.55
    rolled = np.where(grey > knee, knee + (1 - knee) * (1 - np.exp(-(grey - knee) / (1 - knee))), grey)
    x = x * rolled / np.maximum(grey, 1e-6)
    # what is far too bright turns pale
    x = x + (1 - x) * np.clip((grey - 1.6) / 9, 0, 0.75)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.maximum(x, 1e-6) ** (1 / 2.4) - 0.055)


def make_view(quick=False):
    """Paints the picture, and keeps it as target/scratch/command/view.npy (and .png to look at)."""
    CACHE.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    print("painting on:", use_graphics_card())
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 4
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.view_settings.view_transform = "Standard"
    c = bpy.data.cameras.new("eye")
    c.type, c.panorama_type, c.clip_end = "PANO", "EQUIRECTANGULAR", 2000
    eye = bpy.data.objects.new("eye", c)
    eye.rotation_euler = (math.pi / 2, 0, 0)
    scene.collection.objects.link(eye)
    scene.camera = eye
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.16, 0.15, 0.42, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.30

    def sun(way, colour, power, wide):
        l = bpy.data.lights.new("sun", "SUN")
        l.color, l.energy, l.angle = colour, power, math.radians(wide)
        o = bpy.data.objects.new("sun", l)
        o.rotation_euler = (-Vector(way)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(o)
        return o

    # from the right and a little from behind the planet, low: long shadows, bright edges
    low = sun((1.0, 0.34, 0.36), (1.0, 0.72, 0.52), 9.0, 1.5)
    high = sun((1.0, -0.62, 0.45), (1.0, 0.80, 0.62), 7.5, 1.5)
    sun((-0.7, -0.6, 0.6), (0.35, 0.45, 1.0), 0.35, 20)
    ground()
    planet()
    # (the giant stands so far away that its sun may stand elsewhere: more of its face is lit)
    for each, names in ((low, ("ground", "ember")), (high, ("Sphere", "Sphere.001", "rings"))):
        lit = bpy.data.collections.new("lit")
        for name in names:
            lit.objects.link(bpy.data.objects[name])
        each.light_linking.receiver_collection = lit
    dots = 24 if quick else 50
    land = shot("land", (-WIDE, WIDE, LOW, HIGH), dots, 48 if quick else 160)
    for o in list(bpy.data.objects):
        if o.type == "MESH":
            o.hide_render = True
    low.light_linking.receiver_collection = None
    high.hide_render = True
    ship()
    boat = shot("ship", SHIP, 60 if quick else 110, 64 if quick else 200)

    picture = np.zeros((SIZE, SIZE, 3), np.float32)
    y, x = (np.mgrid[0:SIZE, 0:SIZE] + 0.5) / SIZE
    azimuth = WIDE * np.sinh((x * 2 - 1) * DENSE) / math.sinh(DENSE)
    elevation = LOW + (y - FLOOR) / (1 - FLOOR) * (HIGH - LOW)
    seen = sample(land, (azimuth + WIDE) / (2 * WIDE), (elevation - LOW) / (HIGH - LOW))
    # the sky behind it: blue-black, a far cloud of dust, stars
    up = np.clip((elevation - DIP) / 16, 0, 1)[..., None]
    sky = np.array((0.030, 0.022, 0.075)) * (1 - up) + np.array((0.0045, 0.007, 0.026)) * up
    glow = np.exp(-np.clip(elevation - DIP, 0, 99) / 1.6)[..., None] * np.clip(0.5 + azimuth / 40, 0.15, 1)[..., None]
    sky = sky + glow * np.array((0.30, 0.125, 0.19)) * 0.62
    dust = sum(soft_noise(x.shape, cell, cell) * w for cell, w in ((420, 0.5), (180, 0.27), (70, 0.15), (26, 0.08)))
    lane = np.exp(-(((elevation - 6 + azimuth * 0.42) / 5.5) ** 2))
    cloud = np.clip((dust - 0.40) * 2.6, 0, 1) * lane
    sky = sky + cloud[..., None] * np.array((0.050, 0.045, 0.125)) + (np.clip(dust - 0.56, 0, 1) * lane)[..., None] * np.array((0.42, 0.18, 0.30))
    chance = np.random.default_rng(12)
    stars = np.zeros((SIZE, SIZE, 3), np.float32)
    for _ in range(2600):
        i, j = chance.integers(3, SIZE - 3), chance.integers(int(SIZE * FLOOR), SIZE - 3)
        bright = 0.04 + 1.3 * chance.random() ** 14
        tint = np.array([(1, 0.82, 0.62), (0.75, 0.85, 1), (1, 1, 1)][chance.integers(3)])
        fat = 0.62 + 0.55 * bright
        for dj in range(-3, 4):
            for di in range(-3, 4):
                stars[j + dj, i + di] += tint * bright * math.exp(-(di * di + dj * dj) / (2 * fat * fat))
    sky = sky + stars * (1 - 0.8 * np.exp(-np.clip(elevation - DIP, 0, 99) / 1.2))[..., None]
    whole = seen[..., :3] + sky * (1 - seen[..., 3:4])
    high = y >= FLOOR
    picture[high] = whole[high]
    # the ship lies below, on what is behind it, so that no edge of its small model shows a wrong colour
    u0, v0, u1, v1 = SHIP_AT
    inside = (x >= u0) & (x < u1) & (y >= v0) & (y < v1)
    part = sample(boat, (x - u0) / (u1 - u0), (y - v0) / (v1 - v0))
    solid = part[..., :3] / np.maximum(part[..., 3:4], 0.05)
    hull = np.where(part[..., 3:4] > 0.5, solid, solid * 0.9 + 0.002)
    picture[inside] = hull[inside]
    done = shown(picture)
    np.save(CACHE / "view.npy", done.astype(np.float32))
    i = bpy.data.images.new("view", SIZE, SIZE)
    i.pixels.foreach_set(np.concatenate([done, np.ones((SIZE, SIZE, 1))], axis=2).astype(np.float32).ravel())
    i.filepath_raw, i.file_format = str(CACHE / "view.png"), "PNG"
    i.save()
    return done


if __name__ == "__main__":
    make_view("quick" in sys.argv)
