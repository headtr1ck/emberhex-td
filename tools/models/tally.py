"""Tally, the station's computer: one large eye in a white mask, hung in gimbal rings inside a hexagonal abacus.

It hangs from an arm on the ceiling. Origin on the floor below its eye, facing +y, the eye 1.62 high. It is one
skeleton with two meshes: `tally` (all that is hard) and `tally_face` (iris, lids, brows and the bars of its voice),
which alone has the shape keys `open wide round smile blink brows`, and one more, `sad`.
"""
import json
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bmesh
import bpy
import numpy as np
from command_holo import ease, linear, wave
from command_view import Shader
from kit import ROOT, box, cable, rings, triangles, use_graphics_card
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

EYE = Vector((0, 0, 1.62))
RATE = 24
COLOUR, PACK = 2048, 1024
KEYS = ("open", "wide", "round", "smile", "blink", "brows", "sad")
SHINING = ("voice", "light")
VOICE = linear("35d0ff")  # its own colour
body, face = [], []

# ── the skeleton: where each part turns, and what it hangs from ──

HOOP, INNER, ROD = 0.405, 0.352, 0.322  # corners of the abacus; how far its bars and the rods with the beads are from the middle
SHOULDER, ELBOW, WRIST = Vector((0, -0.32, 2.72)), Vector((0.34, -0.40, 2.40)), Vector((0, -0.07, 2.105))
PIVOTS = {
    "root": (None, Vector((0, 0, 0))),
    "arm_1": ("root", SHOULDER),
    "arm_2": ("arm_1", ELBOW),
    "neck": ("root", WRIST),
    "hoop": ("neck", EYE),
    "dial": ("hoop", EYE + Vector((0, -0.075, 0))),
    "gimbal": ("hoop", EYE),
    "core": ("gimbal", EYE),
    "iris": ("core", EYE + Vector((0, 0.045, 0))),
}
BEADS = 5
COUNTED = [3, 1, 4, 2, 5, 2]  # how many beads of each side are pushed over when it does nothing


def side_of(i):
    """One side of the hexagon: its middle and the direction along it, in the plane of the ring."""
    a = math.radians(60 * i)
    return Vector((math.cos(a), 0, math.sin(a))), Vector((-math.sin(a), 0, math.cos(a)))


PITCH, ROOM = 0.0345, 0.232


def bead_at(side, bead, over):
    """Where a bead sits on its rod: with those counted (over = 1) or the others (0)."""
    first = -ROOM / 2 + PITCH / 2 + bead * PITCH
    return first + over * (ROOM - BEADS * PITCH)


def resting(side, bead):
    return 1.0 if bead >= BEADS - COUNTED[side] else 0.0


for s in range(6):
    for b in range(BEADS):
        out, along = side_of(s)
        PIVOTS[f"bead_{s}_{b}"] = ("hoop", EYE + out * ROD + along * bead_at(s, b, resting(s, b)))


# ── materials ──


def stuff(name, colour, other, worn, metal, rough, grain=7, scratches=0.0, dirt=0.6, stain=None):
    s = Shader(name)
    tone = s.mix(s.remap(s.noise(grain, 6), 0.35, 0.68), colour, other)
    if stain:
        tone = s.mix(s.math("MULTIPLY", s.remap(s.noise(3.1, 5), 0.54, 0.70), 0.55), tone, stain)
    dark = s.n.new("ShaderNodeAmbientOcclusion")
    dark.samples = 16
    dark.inputs["Distance"].default_value = 0.06
    dark.only_local = True  # (what moves must leave no stain where it was)
    shade = dark.outputs["AO"]
    shade = shade if dirt else s.remap(shade, 0, 1, 1, 1)
    tone = s.mix(s.math("MULTIPLY", s.remap(shade, 0.25, 0.9, 1, 0), dirt), tone, (0.022, 0.018, 0.016))
    rough_ = s.remap(s.noise(grain * 3, 5), 0.3, 0.7, rough - 0.08, rough + 0.12)
    if worn:
        soft = s.n.new("ShaderNodeBevel")
        soft.samples = 12
        soft.inputs["Radius"].default_value = 0.006
        dot = s.n.new("ShaderNodeVectorMath")
        dot.operation = "DOT_PRODUCT"
        s.l.new(soft.outputs[0], dot.inputs[0])
        s.l.new(s.n.new("ShaderNodeNewGeometry").outputs["Normal"], dot.inputs[1])
        rim = s.math("MULTIPLY", s.remap(dot.outputs["Value"], 0.985, 0.90), s.remap(s.noise(30, 6), 0.44, 0.58))
        if scratches:
            for turn, scale in (((0.3, 0.5, 0.9), 1.0), ((0.9, -0.4, -0.5), 1.7)):
                m = s.n.new("ShaderNodeMapping")
                m.inputs["Rotation"].default_value, m.inputs["Scale"].default_value = turn, (4 * scale, 150 * scale, 60 * scale)
                s.l.new(s.at(), m.inputs[0])
                line = s.math("MULTIPLY", s.remap(s.noise(1.0, 2, m.outputs[0]), 0.72, 0.75, 0, scratches), s.remap(s.noise(4.0 * scale, 2), 0.50, 0.60))
                rim = s.math("MAXIMUM", rim, line)
        tone = s.mix(rim, tone, worn)
    s.set(colour=tone, rough=rough_, metal=metal)
    pack = s.n.new("ShaderNodeCombineColor")
    s.l.new(s.remap(shade, 0.0, 0.9, 0.15, 1.0), pack.inputs[0])
    s.l.new(rough_, pack.inputs[1])
    pack.inputs[2].default_value = metal
    show = s.n.new("ShaderNodeEmission")
    show.name = "show"
    s.m["tone"], s.m["pack"] = tone.node.name, pack.name
    return s


def materials():
    stuff("ceramic", (0.74, 0.73, 0.70), (0.66, 0.66, 0.655), (0.30, 0.30, 0.31), 0.0, 0.30, 5, 0.55, 0.65, (0.60, 0.53, 0.43))
    stuff("lid", (0.60, 0.605, 0.61), (0.53, 0.54, 0.555), (0.30, 0.31, 0.33), 0.0, 0.34, 9, 0.3, 0.0)
    stuff("edge", (0.80, 0.50, 0.16), (0.66, 0.40, 0.12), None, 0.70, 0.30, 16, 0.0, 0.0)
    stuff("dark", (0.055, 0.062, 0.082), (0.034, 0.039, 0.056), (0.34, 0.35, 0.38), 0.55, 0.40, 9, 0.35)
    stuff("black", (0.012, 0.014, 0.020), (0.018, 0.020, 0.028), None, 0.1, 0.30, 9)
    stuff("steel", (0.44, 0.45, 0.48), (0.32, 0.33, 0.36), (0.72, 0.72, 0.74), 0.85, 0.30, 12, 0.3)
    stuff("brass", (0.80, 0.50, 0.16), (0.60, 0.35, 0.10), (0.98, 0.78, 0.42), 0.80, 0.27, 16, 0.3)
    stuff("rubber", (0.020, 0.021, 0.026), (0.030, 0.030, 0.034), None, 0.0, 0.65, 30)
    stuff("orange", (0.80, 0.22, 0.025), (0.62, 0.16, 0.02), (0.35, 0.35, 0.37), 0.1, 0.42, 14, 0.3)
    stuff("tape", (0.52, 0.45, 0.30), (0.42, 0.36, 0.24), None, 0.0, 0.85, 18)
    stuff("pencil", (0.10, 0.11, 0.16), (0.16, 0.17, 0.22), None, 0.0, 0.8, 60)
    # `voice`: greys, which the game gives the colour of whoever speaks through it; `light`: white, whoever it is
    for name in SHINING:
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        c = m.node_tree.nodes.new("ShaderNodeVertexColor")
        c.layer_name = "Color"
        m.node_tree.links.new(c.outputs[0], m.node_tree.nodes["Principled BSDF"].inputs["Base Color"])


def showing(what):
    for m in bpy.data.materials:
        if "tone" in m:
            n, l = m.node_tree.nodes, m.node_tree.links
            show = n["show"]
            source = n[m[what]]
            l.new(source.outputs[2] if what == "tone" else source.outputs[0], show.inputs["Color"])
            l.new(show.outputs[0], n["Material Output"].inputs[0])


# ── building ──


def part(bm, material, bone, smooth=True, at=None, into=None, bevel=0.0, tint=None, keep=False):
    if at is not None:
        bm.transform(at)
    if bevel:
        sharp = [e for e in bm.edges if len(e.link_faces) == 2 and e.calc_face_angle() > 0.5]
        bmesh.ops.bevel(bm, geom=sharp, offset=bevel, segments=1, profile=0.7, affect="EDGES")
    if not keep:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = bool(smooth)
    for e in bm.edges:
        e.smooth = len(e.link_faces) == 2 and e.calc_face_angle() < 0.62
    mesh = bpy.data.meshes.new(material)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(bpy.data.materials[material])
    paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
    for i, v in enumerate(mesh.vertices):
        paint.data[i].color = (*(tint(v.co) if tint else (1, 1, 1)), 1)
    o = bpy.data.objects.new(material, mesh)
    bpy.context.scene.collection.objects.link(o)
    names = bone if callable(bone) else (lambda p: {bone: 1.0})
    for v in mesh.vertices:
        for name, weight in names(v.co).items():
            (o.vertex_groups.get(name) or o.vertex_groups.new(name=name)).add([v.index], weight, "REPLACE")
    (body if into is None else into).append(o)
    return o


def loops(rows, closed=(True, True)):
    """A skin over rings of points, all with the same number of them."""
    bm = bmesh.new()
    made = [[bm.verts.new(p) for p in row] for row in rows]
    n = len(rows[0])
    for a, b in zip(made, made[1:]):
        for i in range(n):
            bm.faces.new((a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]))
    for row, shut in ((made[0], closed[0]), (made[-1], closed[1])):
        if shut:
            bm.faces.new(row)
    return bm


FACE = (0.196, 0.232)  # half the mask's width, and its height


def outline(angle, size, hexed):
    """The mask's outline: a hexagon that stands on a corner, much rounded, or a circle (hexed = 0)."""
    # a rounded hexagon: the distance to its sides, softened
    k = max(1e-6, sum(max(0.0, math.cos(angle - math.radians(60 * i))) ** 9 for i in range(6))) ** (-1 / 9)
    k = 1 + (k - 1) * hexed
    return Vector((math.cos(angle) * k * size, math.sin(angle) * k * size * (1 + 0.03 * hexed)))


SOCKET = 0.119
MASK = [  # size, how far forward, how much of a hexagon
    (0.105, -0.150, 0.0), (0.150, -0.135, 0.6), (0.186, -0.085, 1.0), (0.1985, -0.020, 1.0), (0.1985, 0.004, 1.0), (0.190, 0.032, 1.0), (0.172, 0.054, 0.95),
    (0.150, 0.068, 0.75), (0.134, 0.074, 0.35), (0.126, 0.076, 0.0), (0.121, 0.074, 0.0), (SOCKET, 0.066, 0.0), (SOCKET, 0.020, 0.0),
]


def mask():
    n = 60
    rows = []
    for size, y, hexed in MASK:
        rows.append([EYE + Vector((p.x, y, p.y)) for p in (outline(2 * math.pi * i / n, size, hexed) for i in range(n))])
    bm = loops(rows, (True, False))
    tree = BVHTree.FromBMesh(bm)
    part(bm, "ceramic", "core")

    def on(x, z, lift=0.0):
        """The place on the mask's front at these coordinates from the eye."""
        hit = tree.ray_cast(EYE + Vector((x, 0.4, z)), Vector((0, -1, 0)))
        return hit[0] + Vector((0, lift, 0)), hit[1] if hit[1].y > 0 else -hit[1]

    # its edge: a gasket and a rail of dark metal round it, with bolts
    rail = []
    for size, y in ((0.2000, -0.034), (0.2065, -0.030), (0.2065, -0.012), (0.2000, -0.008)):
        rail.append([EYE + Vector((p.x, y, p.y)) for p in (outline(2 * math.pi * i / n, size, 1.0) for i in range(n))])
    part(loops(rail, (False, False)), "dark", "core")
    # the back of its head: machinery
    turn = Matrix.Translation(EYE) @ Matrix.Rotation(math.pi / 2, 4, "X")  # z of a turned shape goes back
    part(rings([(0.13, 0.135), (0.16, 0.135), (0.165, 0.122), (0.185, 0.122), (0.19, 0.110), (0.205, 0.110), (0.215, 0.080), (0.235, 0.070)], 24), "dark", "core", at=turn)
    for i in range(8):
        a = Matrix.Rotation(math.radians(45 * i), 4, "Z")
        part(box((0.018, 0.05, 0.05), (0, 0.115, 0.165)), "steel", "core", False, turn @ a, bevel=0.003)
    part(rings([(0.23, 0.030), (0.25, 0.028)], 12), "brass", "core", at=turn)

    # the socket: a ring of brass, then dark, down to the iris
    front = Matrix.Translation(EYE) @ Matrix.Rotation(-math.pi / 2, 4, "X")
    m = 48
    rows = [[EYE + Vector((r * math.cos(2 * math.pi * i / m), y, r * math.sin(2 * math.pi * i / m))) for i in range(m)] for r, y in ((0.1235, 0.0745), (0.1215, 0.0790), (0.1175, 0.0790), (0.1155, 0.0740))]
    part(loops(rows, (False, False)), "brass", "core")
    rows = [[EYE + Vector((r * math.cos(2 * math.pi * i / m), y, r * math.sin(2 * math.pi * i / m))) for i in range(m)] for r, y in ((0.1165, 0.074), (0.1140, 0.050), (0.106, 0.036), (0.02, 0.030))]
    part(loops(rows, (False, True)), "black", "core")

    # what holds the brows: two slots, and small pins
    for side in (-1, 1):
        p, normal = on(side * 0.082, 0.146, 0.001)
        part(rings([(-0.004, 0.0065), (0.004, 0.0065), (0.005, 0.005)], 10), "steel", "core", at=Matrix.Translation(p) @ normal.to_track_quat("Z", "Y").to_matrix().to_4x4())

    # what its voice comes from: a row of slits under the eye, higher in the middle, each with a bar of light in it
    count = 20
    for b in range(BARS):
        u = (b - (BARS - 1) / 2) / ((BARS - 1) / 2)
        x0, half, high = u * SPREAD, 0.0066, slit(u)
        z0 = voice_line(x0)
        rows = []
        for w, lift in ((0.0012, 0.0004), (0.0004, 0.0022), (-0.0010, 0.0004)):
            ring = []
            for i in range(count):
                a = 2 * math.pi * (i + 0.5) / count
                x, z = (half + w) * math.cos(a), (half + w) * math.sin(a)
                ring.append(on(x0 + x, z0 + z + (high - half) * (1 if z > 0 else -1), lift)[0])
            rows.append(ring)
        for start, end, material in ((0, 2, "steel"), (2, 3, "black")):
            bm = bmesh.new()
            made = [[bm.verts.new(p) for p in ring] for ring in (rows[start : end + 1] if end < 3 else rows[2:])]
            for a, c in zip(made, made[1:]):
                for i in range(count):
                    bm.faces.new((a[i], a[(i + 1) % count], c[(i + 1) % count], c[i]))
            if material == "black":
                bm.faces.new(made[-1])
            for f in bm.faces:
                f.normal_update()
                if f.normal.y < 0:
                    f.normal_flip()
            part(bm, material, "core", keep=True)

    def ribbon(points, wide, material, lift=0.0012):
        """A flat band on the mask, for cracks and marks."""
        bm = bmesh.new()
        rows = []
        for i, (x, z) in enumerate(points):
            a, b = points[max(0, i - 1)], points[min(len(points) - 1, i + 1)]
            d = Vector((b[0] - a[0], b[1] - a[1])).normalized()
            w = wide[i] if isinstance(wide, list) else wide
            rows.append([bm.verts.new(on(x - d.y * w * s, z + d.x * w * s, lift + (0.0009 if s == 0 else 0))[0]) for s in (-1, 0, 1)])
        for a, b in zip(rows, rows[1:]):
            for c in range(2):
                f = bm.faces.new((a[c], a[c + 1], b[c + 1], b[c]))
                f.normal_update()
                if f.normal.y < 0:
                    f.normal_flip()
        part(bm, material, "core", keep=True)

    # it was broken once: somebody has mended it with brass
    ribbon([(0.165, 0.058), (0.150, 0.063), (0.146, 0.074), (0.133, 0.080), (0.127, 0.094), (0.116, 0.097)][::-1], [0.0010, 0.0022, 0.0018, 0.0026, 0.0018, 0.0028], "brass")
    ribbon([(0.146, 0.074), (0.153, 0.085), (0.150, 0.094)], [0.0018, 0.0014, 0.0006], "brass")
    ribbon([(0.133, 0.080), (0.126, 0.074), (0.1255, 0.066)], [0.0018, 0.0012, 0.0006], "brass")
    # and it has a count of its own on its cheek, in pencil
    for g, z in enumerate((-0.052, -0.083)):
        for i in range(4 if g == 0 else 3):
            x = -0.134 + 0.0085 * i - 0.006 * (g == 0)
            ribbon([(x, z - 0.010), (x + 0.0015, z + 0.010)], 0.0012, "pencil", 0.0008)
        if g == 0:
            ribbon([(-0.147, z - 0.007), (-0.128, z + 0.001), (-0.108, z + 0.008)], 0.0012, "pencil", 0.0012)
    return on


def voice_line(x, curve=1.0):
    """The height of the middle of the bars below the eye: it curves up to the sides, like a mouth that is content."""
    return -0.1570 + curve * 2.0 * x * x


BARS, SPREAD = 9, 0.068


def slit(u):
    """Half the height of a slit, u from -1 to 1 along the row."""
    return 0.0118 + 0.0092 * (1 - u * u)


def features(on):
    """All that moves in its face, with the shape keys."""
    blocks = []  # what each piece does with a point: (object, {key: how(point) -> shift})

    def iris():
        deep, blue, cyan, pale = [(x, x, x) for x in (0.030, 0.30, 0.68, 1.0)]
        spokes = 72
        chance = random.Random(4)
        streak = [chance.uniform(0.70, 1.0) if i % 2 else chance.uniform(0.86, 1.12) for i in range(spokes)]
        sections = [(0.1065, 0.052, deep, 0.6), (0.0985, 0.0470, blue, 0.75), (0.086, 0.0435, blue, 1.15), (0.070, 0.0415, cyan, 1.0), (0.056, 0.0405, cyan, 1.15), (0.0475, 0.0410, pale, 1.0), (0.0440, 0.0425, pale, 0.95), (0.0425, 0.0405, deep, 0.5), (0.034, 0.0385, (0.006,) * 3, 1), (0.012, 0.0370, (0.020,) * 3, 1)]
        bm = bmesh.new()
        rows, tones = [], {}
        for n, (r, y, colour, k) in enumerate(sections):
            row = []
            for i in range(spokes):
                a = 2 * math.pi * i / spokes
                v = bm.verts.new(EYE + Vector((r * math.cos(a), y, r * math.sin(a))))
                f = k * (streak[i] if 1 <= n <= 5 else 1)
                f *= 1.0 - 0.22 * math.sin(a) if n < 6 else 1  # the upper half lies in the lid's shade
                row.append(v)
                tones[v.co.to_tuple(6)] = tuple(min(1.0, c * f) for c in colour)
            rows.append(row)
        for a, b in zip(rows, rows[1:]):
            for i in range(spokes):
                bm.faces.new((a[i], b[i], b[(i + 1) % spokes], a[(i + 1) % spokes]))
        bm.faces.new(rows[-1])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.faces[0].normal.y < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
        o = part(bm, "voice", "iris", True, into=face, keep=True, tint=lambda p: tones[p.to_tuple(6)])

        def ring(p, grow):
            """The dark in the middle and the bright ring round it grow or shrink, the outer edge stays."""
            d = p - EYE
            r = math.hypot(d.x, d.z)
            k = grow * max(0.0, 1 - max(0.0, r - 0.0475) / 0.052)
            return Vector((d.x * k, 0, d.z * k))

        blocks.append((o, {"open": lambda p: ring(p, 0.26), "round": lambda p: ring(p, -0.22), "brows": lambda p: ring(p, 0.10), "wide": lambda p: ring(p, 0.10), "smile": lambda p: ring(p, 0.12), "sad": lambda p: ring(p, 0.14)}))
        # the edge of the dark is white-hot, whatever colour the rest has
        bm = bmesh.new()
        rows = [[bm.verts.new(EYE + Vector((r * math.cos(2 * math.pi * i / 48), y, r * math.sin(2 * math.pi * i / 48)))) for i in range(48)] for r, y in ((0.0482, 0.0420), (0.0462, 0.0432), (0.0438, 0.0428))]
        for a, b in zip(rows, rows[1:]):
            for i in range(48):
                f = bm.faces.new((a[i], b[i], b[(i + 1) % 48], a[(i + 1) % 48]))
                f.normal_update()
                if f.normal.y < 0:
                    f.normal_flip()
        o = part(bm, "light", "iris", True, into=face, keep=True, tint=lambda p: (0.80, 0.93, 1.0))
        blocks.append((o, blocks[-1][1]))
        # two glints, as on wet glass: they make it alive
        for x, z, r in ((-0.036, 0.042, 0.0150), (0.034, -0.034, 0.0065)):
            bm = bmesh.new()
            bmesh.ops.create_circle(bm, cap_ends=True, segments=16, radius=r)
            m = Matrix.Translation(EYE + Vector((-x, 0.0560, z))) @ Matrix.Rotation(-math.pi / 2, 4, "X")
            bm.transform(m)
            for f in bm.faces:
                f.normal_update()
                if f.normal.y < 0:
                    f.normal_flip()
            part(bm, "light", "iris", True, into=face, keep=True, tint=lambda p: (0.97, 1.0, 1.0))

    def bulge(x, z):
        return 0.0600 + 0.0135 * (1 - (x * x + z * z) / 0.0135)

    def lid(upper):
        """A curtain of three plates that slide over each other, with a brass edge."""
        columns, plates = 22, 3
        r = 0.1168
        sign = 1 if upper else -1
        front = 0.0 if upper else 0.0030

        def rim(x):
            return sign * math.sqrt(max(0.0, r * r - x * x))

        def edge(x, state):
            """The height of its edge over x, from the eye's middle."""
            u = x / r
            if upper:
                return {"rest": 0.070 - 0.055 * u * u, "blink": -0.030 - 0.020 * (1 - u * u) + 0.010, "brows": 0.100 - 0.050 * u * u, "smile": 0.064 - 0.050 * u * u, "sad": 0.040 - 0.006 * u * u}[state]
            return {"rest": -0.092 + 0.050 * u * u, "blink": -0.044 + 0.012 * u * u, "smile": -0.036 - 0.026 * u * u, "sad": -0.080 + 0.050 * u * u, "round": -0.080 + 0.050 * u * u}[state]

        def clamp(x, z):
            top = rim(x)
            return min(z, top) if upper else max(z, top)

        xs = [r * math.sin(math.radians(-86 + 172 * i / columns)) for i in range(columns + 1)]
        # (row along the plates, how far it stands out): each plate lies over the one before
        rows = []
        for k in range(plates):
            rows += [(k / plates, 0.0011 * k + front), ((k + 1) / plates - 0.0001, 0.0011 * k + front)]

        def place(x, k, lift, state):
            top, low = rim(x), clamp(x, edge(x, state))
            z = top + (low - top) * k
            return Vector((x, bulge(x, z) + lift, z))

        bm = bmesh.new()
        what = {}
        made = []
        for k, lift in rows:
            row = []
            for x in xs:
                v = bm.verts.new(EYE + place(x, k, lift, "rest"))
                what[v] = (x, k, lift)
                row.append(v)
            made.append(row)
        # the brass edge: a small half-round bar
        bar = []
        for dz, dy in ((0.0, rows[-1][1]), (0.0010, rows[-1][1] + 0.0030), (-0.0032, rows[-1][1] + 0.0036), (-0.0050, rows[-1][1] - 0.0010)):
            row = []
            for x in xs:
                v = bm.verts.new(EYE + place(x, 1, 0, "rest") + Vector((0, dy, dz * sign)))
                what[v] = (x, 1.0, dy, dz * sign)
                row.append(v)
            bar.append(row)
        steel_faces = []
        for a, b in zip(made, made[1:]):
            for i in range(columns):
                steel_faces.append(bm.faces.new((a[i], a[i + 1], b[i + 1], b[i])))
        edge_faces = []
        for a, b in zip(bar, bar[1:]):
            for i in range(columns):
                edge_faces.append(bm.faces.new((a[i], a[i + 1], b[i + 1], b[i])))
        for f in bm.faces:
            f.normal_update()
        for faces in (steel_faces, edge_faces):
            if sum(f.normal.y for f in faces) < 0:
                bmesh.ops.reverse_faces(bm, faces=faces)
        bm.verts.index_update()
        order = {v.index: w for v, w in what.items()}
        spots = [EYE.copy() for _ in order]
        states = ("blink", "brows", "smile", "sad") if upper else ("blink", "smile", "sad", "round")

        def target(i, state):
            w = order[i]
            extra = Vector((0, 0, w[3])) if len(w) > 3 else Vector()
            return EYE + place(w[0], w[1], w[2], state) + extra

        rest = {i: target(i, "rest") for i in order}
        shifts = {s: {i: target(i, s) - rest[i] for i in order} for s in states}
        for e in edge_faces:
            e.material_index = 1
        o = part(bm, "lid", "core", True, into=face, keep=True)
        o.data.materials.append(bpy.data.materials["edge"])
        blocks.append((o, {s: shifts[s] for s in states}))

    def brow(side):
        """A slim plate over the eye, on a pin."""
        bm = bmesh.new()
        n = 10
        rows = []
        for i in range(n + 1):
            k = i / n
            x = side * (0.032 + 0.104 * k)
            z = 0.1500 - 0.010 * k - 0.043 * k * k
            w = 0.0078 * (0.55 + 0.45 * math.sin(math.pi * min(1, 0.22 + 0.60 * k)))
            y = on(x, min(z, 0.175 - 0.5 * abs(x)))[0].y
            rows.append([(x, y + dy, z + dz) for dz, dy in ((-w, 0.001), (-w * 0.8, 0.0095), (w * 0.8, 0.0085), (w, 0.0))])
        made = [[bm.verts.new(EYE + Vector(p)) for p in row] for row in rows]
        for a, b in zip(made, made[1:]):
            for i in range(3):
                bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
        bm.faces.new(made[0])
        bm.faces.new(made[-1])
        o = part(bm, "dark", "core", True, into=face)

        def swing(p, up, inner, out=0.004):
            """Up as a whole, and its inner end more or less than that."""
            k = (abs(p.x) - 0.032) / 0.104
            return Vector((0, out, up + inner * (1 - k) - inner * 0.35 * k))

        blocks.append((o, {"brows": lambda p: swing(p, 0.030, 0.006, 0.003), "smile": lambda p: swing(p, 0.007, -0.004, 0.002), "sad": lambda p: swing(p, 0.004, 0.024, 0.004), "blink": lambda p: swing(p, -0.006, 0.0, 0.0), "round": lambda p: swing(p, 0.008, 0.0, 0.001)}))

    def bars():
        glow = (1.0, 1.0, 1.0)
        for b in range(BARS):
            u = (b - (BARS - 1) / 2) / ((BARS - 1) / 2)
            x0 = u * SPREAD
            half = 0.0036
            high = 0.0040 + 0.0035 * (1 - u * u)
            z0 = voice_line(x0)
            y = on(x0, z0)[0].y
            bm = bmesh.new()
            shape = [(-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0)]
            low = [bm.verts.new(EYE + Vector((x0 + half * sx, y - 0.002, z0 + high * sz))) for sx, sz, _ in shape]
            top = [bm.verts.new(EYE + Vector((x0 + half * 0.8 * sx, y + 0.0052, z0 + high * 0.86 * sz))) for sx, sz, _ in shape]
            for i in range(4):
                bm.faces.new((low[i], low[(i + 1) % 4], top[(i + 1) % 4], top[i]))
            bm.faces.new(top)
            o = part(bm, "voice", "core", False, into=face, tint=lambda p, y=y: glow if (p - EYE).y > y else [c * 0.45 for c in glow])

            def tall(p, k, dx=0.0, dz=0.0, x0=x0, z0=z0, thin=0.0):
                d = p - EYE
                return Vector((dx - (d.x - x0) * thin, 0, (d.z - z0) * k + dz))

            middle = 1 - u * u
            blocks.append((o, {
                "open": lambda p, m=middle, t=tall: t(p, (0.3 + 1.75 * m) if m > 0.2 else 0.9),
                "wide": lambda p, m=middle, t=tall, u=u: t(p, 1.7 - 1.3 * m, 0.0, 0.0),
                "round": lambda p, m=middle, t=tall, u=u: t(p, (1.75 if m > 0.6 else -0.45)),
                "smile": lambda p, t=tall, u=u: t(p, 0.15, 0.0, 0.0085 * (u * u - 0.35)),
                "sad": lambda p, t=tall, u=u: t(p, -0.10, 0.0, -0.0120 * (u * u - 0.35)),
                "brows": lambda p, m=middle, t=tall: t(p, 0.25 * m),
            }))

    iris()
    lid(True)
    lid(False)
    brow(-1)
    brow(1)
    bars()
    return blocks


def gimbals():
    """The ring round the head, the dial behind it and the hexagon with the beads."""
    n = 56
    section = [(0.252, -0.012), (0.268, -0.015), (0.274, -0.010), (0.274, 0.010), (0.268, 0.015), (0.252, 0.012)]
    rows = [[EYE + Vector((r * math.cos(2 * math.pi * i / n), y, r * math.sin(2 * math.pi * i / n))) for i in range(n)] for r, y in section]
    part(loops(rows + rows[:1], (False, False)), "dark", "gimbal")
    line = [(0.2585, 0.0145), (0.2605, 0.0165), (0.2635, 0.0165), (0.2655, 0.0150)]
    rows = [[EYE + Vector((r * math.cos(2 * math.pi * i / n), y, r * math.sin(2 * math.pi * i / n))) for i in range(n)] for r, y in line]
    part(loops(rows, (False, False)), "brass", "gimbal")
    for side in (-1, 1):
        across = Matrix.Translation(EYE) @ Matrix.Rotation(side * math.pi / 2, 4, "Y")
        part(rings([(0.186, 0.026), (0.222, 0.024), (0.236, 0.016), (0.256, 0.016)], 16), "steel", "core", at=across)
        part(rings([(0.246, 0.024), (0.284, 0.024), (0.290, 0.018)], 12), "brass", "gimbal", at=across)
        up = Matrix.Translation(EYE) @ Matrix.Rotation(0 if side > 0 else math.pi, 4, "X")
        part(rings([(0.246, 0.022), (0.290, 0.022), (0.296, 0.014), (0.352, 0.014)], 12), "brass", "gimbal", at=up)
    # the dial: a thin ring with marks, that turns as it counts
    n = 72
    behind = -0.075
    section = [(0.300, behind - 0.004), (0.332, behind - 0.004), (0.332, behind + 0.004), (0.300, behind + 0.004)]
    rows = [[EYE + Vector((r * math.cos(2 * math.pi * i / n), y, r * math.sin(2 * math.pi * i / n))) for i in range(n)] for r, y in section]
    part(loops(rows + rows[:1], (False, False)), "steel", "dial")
    for i in range(60):
        long = i % 5 == 0
        a = Matrix.Translation(EYE) @ Matrix.Rotation(math.radians(6 * i), 4, "Y")
        if long:
            part(box((0.0042, 0.004, 0.022), (0, behind + 0.0045, 0.316)), "voice", "dial", False, a, tint=lambda p: (1.0, 1.0, 1.0))
        else:
            part(box((0.0022, 0.003, 0.012), (0, behind + 0.0040, 0.322)), "black", "dial", False, a)
    for i in range(3):
        a = Matrix.Translation(EYE) @ Matrix.Rotation(math.radians(120 * i + 60), 4, "Y")
        part(rings([(0.330, 0.0055), (0.372, 0.0055)], 8), "dark", "hoop", at=a @ Matrix.Translation((0, behind + 0.022, 0)))
        part(box((0.020, 0.040, 0.020), (0, behind + 0.012, 0.334)), "dark", "hoop", False, a, bevel=0.003)


def abacus():
    corners = [EYE + Vector((math.sin(math.radians(60 * i)), 0, math.cos(math.radians(60 * i)))) * HOOP for i in range(6)]
    for i in range(6):
        # a corner: a dark knuckle with a white cap and a bolt
        a = Matrix.Translation(EYE) @ Matrix.Rotation(math.radians(60 * i), 4, "Y")
        shape = [(-0.066, 0.352), (-0.052, 0.386), (-0.016, 0.418), (0.016, 0.418), (0.052, 0.386), (0.066, 0.352), (0.052, 0.306), (0.034, 0.318), (0.0, 0.346), (-0.034, 0.318), (-0.052, 0.306)]
        bm = bmesh.new()
        rows = [[bm.verts.new((x, y, z)) for x, z in shape] for y in (-0.026, 0.026)]
        k = len(shape)
        for j in range(k):
            bm.faces.new((rows[0][j], rows[0][(j + 1) % k], rows[1][(j + 1) % k], rows[1][j]))
        bm.faces.new(rows[0])
        bm.faces.new(rows[1])
        part(bm, "dark", "hoop", False, a, bevel=0.004)
        cap = [(-0.054, 0.354), (-0.044, 0.380), (-0.013, 0.408), (0.013, 0.408), (0.044, 0.380), (0.054, 0.354), (0.036, 0.342), (0.0, 0.362), (-0.036, 0.342)]
        bm = bmesh.new()
        rows = [[bm.verts.new((x, y, z)) for x, z in cap] for y in (0.022, 0.034)]
        k = len(cap)
        for j in range(k):
            bm.faces.new((rows[0][j], rows[0][(j + 1) % k], rows[1][(j + 1) % k], rows[1][j]))
        bm.faces.new(rows[0])
        bm.faces.new(rows[1])
        part(bm, "ceramic" if i != 4 else "orange", "hoop", False, a, bevel=0.003)
        part(rings([(0.0, 0.0095), (0.006, 0.0095), (0.008, 0.007)], 6), "brass", "hoop", False, a @ Matrix.Translation((0, 0.033, 0.384)) @ Matrix.Rotation(-math.pi / 2, 4, "X"))
    for s in range(6):
        out, along = side_of(s)
        frame = Matrix((along, out.cross(along) * -1, out)).transposed().to_4x4()
        frame.translation = EYE
        # two bars from corner to corner, the rod for the beads, a white cover on the outside
        for y in (-0.015, 0.015):
            part(cable([(-0.16, y, INNER + 0.002), (0, y, INNER + 0.002), (0.16, y, INNER + 0.002)], 0.0075, 8, 1), "steel", "hoop", at=frame)
        part(box((0.236, 0.050, 0.024), (0, 0, INNER + 0.0205)), "ceramic" if s != 3 else "lid", "hoop", False, frame, bevel=0.004)
        part(cable([(-0.150, 0, ROD), (0, 0, ROD), (0.150, 0, ROD)], 0.0042, 8, 1), "brass", "hoop", at=frame)
        for b in range(BEADS):
            x = bead_at(s, b, resting(s, b))
            at = frame @ Matrix.Translation((x, 0, ROD)) @ Matrix.Rotation(math.pi / 2, 4, "Y")
            if (s, b) == (5, 1):  # one was lost, and a nut from the drill does as well
                part(rings([(-0.013, 0.021), (0.013, 0.021)], 6), "orange", f"bead_{s}_{b}", False, at, bevel=0.003)
            else:
                part(rings([(-0.0155, 0.0080), (-0.0125, 0.0135), (-0.0022, 0.0225), (0.0022, 0.0225), (0.0125, 0.0135), (0.0155, 0.0080)], 12), "ceramic" if b == 2 else "brass", f"bead_{s}_{b}", at=at)


def arm():
    top = Matrix.Translation((0, SHOULDER.y, 0))
    part(rings([(2.800, 0.090), (2.790, 0.098), (2.775, 0.098), (2.765, 0.085), (2.750, 0.050)], 20), "dark", "root", at=top)
    part(rings([(2.772, 0.1005), (2.780, 0.1005)], 20), "brass", "root", at=top)

    def joint(at, way, bone, r, long, material="dark"):
        m = Matrix.Translation(at) @ Vector(way).to_track_quat("Z", "Y").to_matrix().to_4x4()
        part(rings([(-long, r * 0.8), (-long * 0.8, r), (long * 0.8, r), (long, r * 0.8)], 18), material, bone, at=m)
        for z in (-1, 1):
            part(rings([(long * 0.98 * z, r * 0.55), (long * 1.16 * z, r * 0.5)], 12), "brass", bone, at=m)

    joint(SHOULDER, (0.3, 1, 0), "root", 0.042, 0.040)
    joint(ELBOW, (0.2, 1, 0), "arm_1", 0.040, 0.046)
    joint(WRIST, (0, 1, 0.0), "neck", 0.030, 0.036, "steel")
    for a, b, bone, material in ((SHOULDER, ELBOW, "arm_1", "ceramic"), (ELBOW, WRIST, "arm_2", "ceramic")):
        along = b - a
        long = along.length
        m = Matrix.Translation(a) @ along.to_track_quat("Z", "Y").to_matrix().to_4x4()
        r = 1.0 if bone == "arm_1" else 0.86
        part(rings([(0.030, 0.019 * r), (0.055, 0.028 * r), (long * 0.5, 0.031 * r), (long - 0.075, 0.024 * r), (long - 0.055, 0.017 * r)], 14), material, bone, at=m)
        part(rings([(0.02, 0.0135), (long - 0.02, 0.0135)], 10), "steel", bone, at=m)
        for k in (0.062, long - 0.090):
            part(rings([(k, 0.031 * r), (k + 0.012, 0.031 * r)], 14), "dark", bone, at=m)
    # a cable that goes along it, held with tape
    side = Vector((0.030, 0.042, 0.022))
    way = [SHOULDER + Vector((0.03, 0.05, 0.03)), SHOULDER.lerp(ELBOW, 0.35) + side, SHOULDER.lerp(ELBOW, 0.8) + side, ELBOW + Vector((0.060, 0.055, 0.010)), ELBOW + Vector((0.050, 0.055, -0.060)), ELBOW.lerp(WRIST, 0.35) + Vector((0.022, 0.045, -0.030)), ELBOW.lerp(WRIST, 0.75) + Vector((0.020, 0.040, -0.030)), WRIST + Vector((0.045, 0.030, 0.0)), Vector((0.05, -0.02, 2.035))]

    def held(p):
        if (p - SHOULDER).length < 0.075:
            return {"root": 1.0}
        k = (p - ELBOW).dot((SHOULDER - ELBOW).normalized()) - (p - ELBOW).dot((WRIST - ELBOW).normalized())
        k = min(1.0, max(0.0, 0.5 + k / 0.16))
        far = min(1.0, max(0.0, (2.17 - p.z) / 0.07)) if p.x < 0.2 else 0.0
        w = {"arm_1": k * (1 - far), "arm_2": (1 - k) * (1 - far), "neck": far}
        return {a: b for a, b in w.items() if b > 0.001}

    part(cable(way, 0.0085, 8, 5), "rubber", held)
    for k, bone, a, b, shift in ((0.55, "arm_1", SHOULDER, ELBOW, side * 0.4), (0.55, "arm_2", ELBOW, WRIST, Vector((0.010, 0.018, -0.012)))):
        along = b - a
        m = Matrix.Translation(a.lerp(b, k) + shift) @ along.to_track_quat("Z", "Y").to_matrix().to_4x4()
        part(rings([(-0.016, 0.046), (0.016, 0.046)], 14), "tape", bone, at=m)
    # the neck: a fork that holds the hexagon's upper corner
    m = Matrix.Translation(EYE)
    part(box((0.040, 0.048, 0.100), (0, WRIST.y + 0.012, 0.440)), "dark", "neck", False, m, bevel=0.005)
    part(rings([(0.400, 0.024), (0.424, 0.027), (0.436, 0.027), (0.442, 0.020)], 16), "brass", "neck", at=m)
    part(box((0.052, 0.080, 0.020), (0, -0.034, 0.430)), "steel", "neck", False, m, bevel=0.004)


# ── how it moves ──


def bead_pose(counts):
    """Which beads are over, from how many are counted on each side (may be in between)."""
    over = {}
    for s in range(6):
        for b in range(BEADS):
            over[s, b] = min(1.0, max(0.0, counts[s] - (BEADS - 1 - b)))
    return over


def solve(pose):
    """The place of every bone from a pose in plain words: at, yaw, nod (down), tilt, look, dial, counts."""
    at = Vector(pose.get("at", (0, 0, 0)))
    yaw, nod, tilt = pose.get("yaw", 0), pose.get("nod", 0), pose.get("tilt", 0)
    look = pose.get("look", (0, 0))
    move = {}

    def about(p, m):
        return Matrix.Translation(p) @ m @ Matrix.Translation(-p)

    rx, ry, rz = (lambda a: Matrix.Rotation(a, 4, "X")), (lambda a: Matrix.Rotation(a, 4, "Y")), (lambda a: Matrix.Rotation(a, 4, "Z"))
    top = EYE + Vector((0, 0, 0.42))
    neck = Matrix.Translation(at) @ about(WRIST, rz(yaw * 0.25) @ rx(-nod * 0.22) @ ry(tilt * 0.35))
    hoop = neck @ about(top, rz(yaw * 0.12) @ rx(-nod * 0.13) @ ry(tilt * 0.65))
    gimbal = hoop @ about(EYE, rz(yaw * 0.63))
    core = gimbal @ about(EYE, rx(-nod * 0.65))
    move["neck"], move["hoop"], move["gimbal"], move["core"] = neck, hoop, gimbal, core
    move["iris"] = core @ Matrix.Translation((look[0], 0, look[1]))
    move["dial"] = hoop @ about(EYE, ry(pose.get("dial", 0)))
    # the arm reaches for the neck: the elbow stays on its side
    wrist = neck @ WRIST
    l1, l2 = (ELBOW - SHOULDER).length, (WRIST - ELBOW).length
    d = wrist - SHOULDER
    long = min(d.length, (l1 + l2) * 0.999)
    way = d.normalized()
    k = (l1 * l1 - l2 * l2 + long * long) / (2 * long)
    first = (WRIST - SHOULDER).normalized()
    hint = (ELBOW - SHOULDER) - first * (ELBOW - SHOULDER).dot(first)
    hint = (hint - way * hint.dot(way)).normalized()
    elbow = SHOULDER + way * k + hint * math.sqrt(max(0, l1 * l1 - k * k))
    turn = (ELBOW - SHOULDER).rotation_difference(elbow - SHOULDER).to_matrix().to_4x4()
    move["arm_1"] = about(SHOULDER, turn)
    turn = (WRIST - ELBOW).rotation_difference(wrist - elbow).to_matrix().to_4x4()
    move["arm_2"] = Matrix.Translation(elbow) @ turn @ Matrix.Translation(-ELBOW)
    for (s, b), over in bead_pose(pose.get("counts", COUNTED)).items():
        shift = side_of(s)[1] * (over - resting(s, b)) * (ROOM - BEADS * PITCH)
        move[f"bead_{s}_{b}"] = hoop @ Matrix.Translation(shift)
    return move


def track(t, keys):
    """A value that goes softly from one key to the next: (time, value), each arriving with a little swing."""
    if t <= keys[0][0]:
        return keys[0][1]
    for (a, x), (b, y) in zip(keys, keys[1:]):
        if t < b:
            k = ease(a, b, t)
            return tuple(p + (q - p) * k for p, q in zip(x, y)) if isinstance(x, tuple) else x + (y - x) * k
    return keys[-1][1]


def clicks(t, changes, base=None):
    """The counts at a time: (when, side, how many); a bead needs a tenth of a second, and overshoots a hair."""
    now = list(base or COUNTED)
    for when, side, count in changes:
        if t >= when:
            k = min(1.0, (t - when) / 0.12)
            now[side] = now[side] + (count - now[side]) * (1 - (1 - k) ** 2)
    return now


def idle(t):
    """Eight seconds: it floats a little, looks round, moves a bead and moves it back."""
    k = t / 8
    yaw = track(t, [(0, 0.0), (1.7, 0.0), (2.2, 0.42), (3.5, 0.38), (4.1, 0.0), (5.0, 0.0), (5.4, -0.22), (6.3, -0.20), (6.9, 0.0), (8, 0.0)])
    nod = track(t, [(0, 0.0), (1.8, 0.0), (2.4, 0.05), (3.5, 0.02), (4.1, 0.0), (5.0, 0.0), (5.4, 0.34), (6.3, 0.30), (6.9, 0.0), (8, 0.0)])
    look = track(t, [(0, (0, 0)), (1.6, (0, 0)), (1.75, (0.012, 0)), (2.2, (0.004, 0)), (3.4, (0.004, 0)), (3.55, (-0.010, 0)), (4.1, (0, 0)), (4.95, (0, 0)), (5.1, (-0.006, -0.010)), (5.5, (-0.002, -0.004)), (6.2, (0, 0)), (6.35, (0.003, 0.010)), (6.9, (0, 0)), (8, (0, 0))])
    tilt = 0.022 * wave(k, 1) + track(t, [(0, 0.0), (2.2, 0.0), (2.8, 0.10), (3.4, 0.10), (4.0, 0.0), (8, 0.0)])
    return {"at": (0.010 * wave(k, 1), 0.008 * wave(k, 2) , 0.011 * wave(k, 2)), "yaw": yaw, "nod": nod + 0.018 * wave(k, 2), "tilt": tilt, "look": look, "dial": math.radians(60) * ease(0.5, 1.5, t) - math.radians(60) * ease(5.6, 6.6, t), "counts": clicks(t, [(2.75, 0, 4), (3.05, 0, 5), (5.75, 3, 3), (6.15, 3, 2), (7.1, 0, 3)])}


def talk(t):
    """Eight seconds to the camera: it nods, tilts, comes nearer, and counts on its beads what it says."""
    k = t / 8
    nod = track(t, [(0, 0), (0.35, 0.10), (0.7, -0.03), (1.1, 0.07), (1.6, 0.0), (2.5, -0.06), (3.0, 0.10), (3.4, 0.02), (4.3, 0.0), (4.7, 0.13), (5.1, 0.02), (5.5, 0.09), (6.0, 0.0), (6.8, -0.05), (7.3, 0.05), (8, 0)])
    tilt = track(t, [(0, 0), (0.8, 0.0), (1.4, 0.15), (2.4, 0.13), (3.0, -0.03), (4.2, -0.05), (4.7, -0.17), (5.7, -0.14), (6.4, 0.03), (7.2, 0.05), (8, 0)])
    yaw = track(t, [(0, 0), (1.0, 0.0), (1.5, 0.12), (2.3, 0.10), (3.0, -0.05), (4.0, -0.04), (4.8, -0.15), (5.6, -0.10), (6.4, 0.04), (8, 0)])
    near = track(t, [(0, 0), (2.4, 0.0), (3.1, 0.055), (4.4, 0.05), (5.2, 0.0), (8, 0)])
    look = track(t, [(0, (0, 0)), (1.0, (0, 0)), (1.2, (-0.004, 0.002)), (2.3, (-0.003, 0)), (2.6, (0.002, 0)), (4.6, (0.004, 0)), (5.7, (0.004, 0)), (6.0, (0, 0)), (6.25, (0.009, 0.007)), (6.7, (0.009, 0.007)), (6.9, (0, 0)), (8, (0, 0))])
    return {"at": (0.012 * wave(k, 1), near, 0.010 * wave(k, 3) - near * 0.25), "yaw": yaw, "nod": nod, "tilt": tilt, "look": look, "dial": math.radians(120) * ease(2.6, 3.3, t) - math.radians(120) * ease(6.0, 7.2, t), "counts": clicks(t, [(0.35, 2, 5), (1.1, 5, 3), (2.95, 0, 4), (3.2, 0, 5), (3.45, 1, 2), (4.65, 3, 1), (5.45, 3, 3), (5.7, 4, 3), (6.9, 2, 4), (7.05, 5, 2), (7.2, 0, 3), (7.3, 1, 1), (7.4, 3, 2), (7.5, 4, 5)])}


def work(t):
    """Eight seconds at the table: it leans down to what stands there, looks along it and counts it through."""
    down = ease(0, 0.9, t) * (1 - ease(6.9, 7.8, t))
    yaw = track(t, [(0, 0), (0.9, 0.0), (1.4, 0.24), (2.0, 0.20), (2.8, -0.02), (3.6, -0.26), (4.2, -0.22), (4.9, 0.03), (5.7, 0.0), (8, 0)])
    look = track(t, [(0, (0, 0)), (0.15, (0, -0.010)), (0.9, (0, -0.004)), (1.2, (0.009, -0.005)), (1.6, (0.003, -0.004)), (2.2, (-0.008, -0.004)), (2.9, (0.002, -0.004)), (3.2, (-0.009, -0.004)), (4.4, (0.008, -0.004)), (5.0, (0, -0.004)), (5.6, (0, 0.006)), (6.3, (0, 0.006)), (6.7, (0, 0.008)), (7.6, (0, 0)), (8, (0, 0))])
    changes, now = [], list(COUNTED)
    at = 1.05
    for side in (0, 1, 2, 3, 4, 5):
        while now[side] < 5:
            now[side] += 1
            changes.append((at, side, now[side]))
            at += 0.21 if side % 2 else 0.27
        at += 0.12
    changes += [(6.45 + 0.09 * s, s, COUNTED[s]) for s in range(6)]
    # when it is through it looks up for a moment, as one does with a sum in one's head
    think = ease(5.3, 5.8, t) * (1 - ease(6.3, 6.8, t))
    return {"at": (yaw * 0.14 * down, 0.115 * down, -0.075 * down + 0.03 * think + 0.006 * wave(t / 8, 4)), "yaw": yaw, "nod": 0.62 * down - 0.34 * think + 0.02 * wave(t / 8, 4), "tilt": 0.10 * think - yaw * 0.25, "look": look, "dial": -math.radians(30) * sum(ease(0.9 + 0.55 * i, 1.15 + 0.55 * i, t) for i in range(8)) + math.radians(240) * ease(6.3, 7.3, t), "counts": clicks(t, changes)}


def glad(t):
    """Two seconds: a hop, all beads at once, and the dial goes round."""
    hop = math.sin(math.pi * min(1, max(0, (t - 0.12) / 0.5))) if t < 0.62 else 0.42 * math.sin(math.pi * min(1, max(0, (t - 0.62) / 0.36)))
    dip = ease(0, 0.10, t) * (1 - ease(0.10, 0.25, t))
    wag = math.sin(2 * math.pi * (t - 0.15) / 0.62) * ease(0.1, 0.35, t) * (1 - ease(1.1, 1.75, t))
    changes = [(0.12 + 0.045 * s, s, 5) for s in range(6)] + [(0.62 + 0.045 * s, s, 0) for s in range(6)] + [(1.12 + 0.05 * s, s, COUNTED[s]) for s in range(6)]
    return {"at": (0.012 * wag, 0.03 * hop, 0.060 * hop - 0.018 * dip), "tilt": 0.20 * wag, "nod": -0.16 * hop + 0.12 * dip + track(t, [(0, 0), (1.0, 0), (1.2, 0.13), (1.4, 0.0), (1.58, 0.07), (1.8, 0), (2, 0)]), "yaw": 0.05 * wag, "dial": math.radians(360) * ease(0.1, 1.5, t), "counts": clicks(t, changes), "look": (0, 0.004 * hop)}


MOVES = {"idle": (idle, 8), "talk": (talk, 8), "work": (work, 8), "glad": (glad, 2)}


def skeleton():
    data = bpy.data.armatures.new("tally_skeleton")
    frame = bpy.data.objects.new("tally_skeleton", data)
    bpy.context.scene.collection.objects.link(frame)
    bpy.context.view_layer.objects.active = frame
    bpy.ops.object.mode_set(mode="EDIT")
    for name, (parent, at) in PIVOTS.items():
        b = data.edit_bones.new(name)
        b.head, b.tail = at, at + Vector((0, 0.05, 0))
        b.roll = 0
        if parent:
            b.parent = data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    return frame


def animate(frame):
    scene = bpy.context.scene
    scene.render.fps = RATE
    rest = {b.name: b.matrix_local.copy() for b in frame.data.bones}
    frame.animation_data_create()
    for b in frame.pose.bones:
        b.rotation_mode = "QUATERNION"
    for name, (how, seconds) in MOVES.items():
        action = bpy.data.actions.new(name)
        frame.animation_data.action = action
        last = {}
        for f in range(seconds * RATE + 1):
            moved = solve(how(f / RATE))
            for b in frame.pose.bones:
                world = moved.get(b.name, Matrix()) @ rest[b.name]
                if b.parent:
                    over = moved.get(b.parent.name, Matrix()) @ rest[b.parent.name]
                    local = (rest[b.parent.name].inverted() @ rest[b.name]).inverted() @ over.inverted() @ world
                else:
                    local = rest[b.name].inverted() @ world
                place, turn, _ = local.decompose()
                if b.name in last and last[b.name].dot(turn) < 0:
                    turn.negate()
                last[b.name] = turn
                b.location, b.rotation_quaternion = place, turn
                b.keyframe_insert("location", frame=f)
                b.keyframe_insert("rotation_quaternion", frame=f)
        line = frame.animation_data.nla_tracks.new()
        line.name = name
        line.strips.new(name, 0, action)
        line.mute = True
        frame.animation_data.action = None
    for b in frame.pose.bones:
        b.location, b.rotation_quaternion = (0, 0, 0), (1, 0, 0, 0)
    scene.frame_start, scene.frame_end = 0, 8 * RATE


# ── painting, and the file ──


def joined(parts, name):
    with bpy.context.temp_override(active_object=parts[0], object=parts[0], selected_editable_objects=parts, selected_objects=parts):
        bpy.ops.object.join()
    parts[0].name = parts[0].data.name = name
    return parts[0]


def paint(objects):
    """Gives both meshes their place in one picture, and bakes colour and surface into it."""
    scene = bpy.context.scene
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        uv = o.data.uv_layers.new(name="bake")
        o.data.uv_layers.active = uv
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(55), island_margin=0.0)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode="OBJECT")
    # what is lit by itself needs no place; the mask gets more than the rest
    for o in objects:
        lit = {i for i, m in enumerate(o.data.materials) if m.name in SHINING}
        uv = o.data.uv_layers["bake"].data
        for p in o.data.polygons:
            if p.material_index in lit:
                for l in p.loop_indices:
                    uv[l].uv = (0.5 + (uv[l].uv.x % 1) * 1e-5, 0.5 + (uv[l].uv.y % 1) * 1e-5)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="ADD", margin=0.0015, shape_method="CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")
    scene.render.engine = "CYCLES"
    print("baking on:", use_graphics_card())
    scene.cycles.use_denoising = False
    done = {}
    for what, size, samples in (("tone", COLOUR, 32), ("pack", PACK, 32)):
        image = bpy.data.images.new(what, size, size, float_buffer=True, is_data=True)
        for m in bpy.data.materials:
            if not m.node_tree:
                continue
            slot = m.node_tree.nodes.get("slot") or m.node_tree.nodes.new("ShaderNodeTexImage")
            slot.name, slot.image = "slot", image
            m.node_tree.nodes.active = slot
        showing(what)
        scene.cycles.samples = samples
        scene.render.bake.margin = 6
        bpy.ops.object.select_all(action="DESELECT")
        for o in objects:
            o.select_set(True)
        bpy.context.view_layer.objects.active = objects[0]
        bpy.ops.object.bake(type="EMIT", use_clear=True)
        v = np.clip(np.array(image.pixels[:], np.float32).reshape(-1, 4), 0, 1)
        if what == "tone":
            v[:, :3] = np.where(v[:, :3] <= 0.0031308, v[:, :3] * 12.92, 1.055 * np.maximum(v[:, :3], 1e-6) ** (1 / 2.4) - 0.055)
        v[:, 3] = 1
        i = bpy.data.images.new("tally_" + what, size, size, is_data=what != "tone")
        i.pixels.foreach_set(v.ravel())
        i.pack()
        done[what] = i
    m = bpy.data.materials.new("tally")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    shader = n["Principled BSDF"]
    t = n.new("ShaderNodeTexImage")
    t.image = done["tone"]
    l.new(t.outputs[0], shader.inputs["Base Color"])
    t = n.new("ShaderNodeTexImage")
    t.image = done["pack"]
    split = n.new("ShaderNodeSeparateColor")
    l.new(t.outputs[0], split.inputs[0])
    l.new(split.outputs[1], shader.inputs["Roughness"])
    l.new(split.outputs[2], shader.inputs["Metallic"])
    m.use_backface_culling = True
    for name in SHINING:
        bpy.data.materials[name].use_backface_culling = True
    for o in objects:
        names = [each.name for each in o.data.materials]
        used = [n for n in SHINING if n in names]
        which = [1 + used.index(names[p.material_index]) if names[p.material_index] in used else 0 for p in o.data.polygons]
        o.data.materials.clear()
        for each in (m, *(bpy.data.materials[n] for n in used)):
            o.data.materials.append(each)
        o.data.polygons.foreach_set("material_index", which)


def finish(path):
    data = path.read_bytes()
    size = int.from_bytes(data[12:16], "little")
    about = json.loads(data[20 : 20 + size])
    for m in about["materials"]:
        m.pop("extensions", None)
        if m["name"] in SHINING:
            m["pbrMetallicRoughness"] = {"metallicFactor": 0, "roughnessFactor": 1} | ({"baseColorFactor": [*VOICE, 1]} if m["name"] == "voice" else {})
            m["extensions"] = {"KHR_materials_unlit": {}}
        else:
            m["occlusionTexture"] = {"index": m["pbrMetallicRoughness"]["metallicRoughnessTexture"]["index"]}
    about["extensionsUsed"] = ["KHR_materials_unlit"]
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    rest = data[20 + size :]
    path.write_bytes(b"glTF" + (2).to_bytes(4, "little") + (20 + len(text) + len(rest)).to_bytes(4, "little") + len(text).to_bytes(4, "little") + b"JSON" + text + rest)
    corners = sum(about["accessors"][p["indices"]]["count"] for m in about["meshes"] for p in m["primitives"]) // 3
    moves = {a["name"]: round(max(about["accessors"][s["input"]]["max"][0] for s in a["samplers"]), 2) for a in about["animations"]}
    keys = [m.get("extras", {}).get("targetNames") for m in about["meshes"]]
    print(f"{path.name}: {path.stat().st_size / 1e6:.2f} MB, {corners} triangles, {len(about['materials'])} materials, {len(about['images'])} pictures, {len(about['skins'][0]['joints'])} bones, animations {moves}, keys {keys}")


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    materials()
    on = mask()
    blocks = features(on)
    gimbals()
    abacus()
    arm()
    # the shape keys, written down before the pieces are put together
    shifts = {k: [] for k in KEYS}
    counts = 0
    for o in face:
        how = next((h for each, h in blocks if each is o), {})
        for v in o.data.vertices:
            for k in KEYS:
                d = how.get(k)
                shifts[k].append(Vector() if d is None else d(v.co) if callable(d) else d[v.index])
        counts += len(o.data.vertices)
    hard, soft = joined(body, "tally"), joined(face, "tally_face")
    assert len(soft.data.vertices) == counts
    paint([hard, soft])
    soft.shape_key_add(name="Basis")
    for k in KEYS:
        block = soft.shape_key_add(name=k)
        for i, d in enumerate(shifts[k]):
            block.data[i].co = soft.data.vertices[i].co + d
        block.value = 0
    frame = skeleton()
    for o in (hard, soft):
        o.parent = frame
        o.modifiers.new("skeleton", "ARMATURE").object = frame
    animate(frame)
    print(triangles([hard]), "+", triangles([soft]), "triangles")
    out = ROOT / "assets/models/tally.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_jpeg_quality=82, export_image_quality=82, export_animation_mode="ACTIONS", export_optimize_animation_size=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_morph_normal=False, export_try_sparse_sk=False)
    finish(out)


if __name__ == "__main__":
    main()
