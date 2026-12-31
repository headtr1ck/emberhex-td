"""The command cockpit: consoles round the commander's seat, a holo table with the four powers, and a window over the
moon's canyons. Tally (`tally.py`) hangs behind the table; on the bridge of the ship above Captain Varga stands there.

    room_command.py [-- quick] [-- view]     quick: a rough bake, to look at; view: paint the window's view anew

Everything that stands still is lit by Cycles and baked as it is seen from the seat. What cannot be seen from there is
left out of the file. The view through the window is painted by `command_view.py`, the holograms are in `command_holo.py`.
"""
import json
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bmesh
import bpy
import command_view as view
import numpy as np
from command_holo import ALL, Ink, ease, linear, wave
from command_view import CACHE, Shader, direction
from kit import ROOT, box, cable, rings, triangles, use_graphics_card, wanted
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

EYE, DOWN = Vector((0, -4.2, 1.72)), -13.0
NEAR, NEAR_DOWN = Vector((0, -2.42, 1.74)), -10.5
SEAT = Vector((0, -3.3, 0))  # what the consoles curve round
TABLE = Vector((0, -1.3, 1.05))
STAND, HANGS = Vector((0, 0, 0)), Vector((0, 0, 0.05))  # where a person stands, and the floor below Tally
SECONDS, RATE = 12, 24
SIZE = 2048
pieces = []
now = {"group": "room", "dense": 1.0, "piece": 0}


# ── what things are made of ──


def stuff(name, colour, other=None, worn=None, metal=0.0, rough=0.5, grain=6.0, relief=0.0, edge=0.006, dirt=0.5, seams=None):
    """A surface with two tones, edges that are rounded and rubbed bare, and dirt where nobody wipes."""
    s = Shader(name)
    tone = s.mix(s.remap(s.noise(grain, 7), 0.36, 0.66), colour, other or [c * 0.6 for c in colour])
    round_ = s.n.new("ShaderNodeBevel")
    round_.samples = 6
    round_.inputs["Radius"].default_value = edge
    normal = round_.outputs[0]
    roughness = s.remap(s.noise(grain * 2.7, 6), 0.3, 0.7, rough - 0.12, rough + 0.14)
    if seams:
        lines = s.n.new("ShaderNodeTexBrick")
        for key, value in (("Scale", 1.0), ("Mortar Size", 0.0035), ("Mortar Smooth", 0.2), ("Brick Width", seams[0]), ("Row Height", seams[1])):
            lines.inputs[key].default_value = value
        s.l.new(s.at("UV") if len(seams) > 2 else s.at(), lines.inputs[0])
        tone = s.mix(lines.outputs["Fac"], tone, (0.004, 0.005, 0.008))
        normal = s.bump(lines.outputs["Fac"], -0.6, 0.004, normal)
    dark = s.n.new("ShaderNodeAmbientOcclusion")
    dark.samples = 8
    dark.inputs["Distance"].default_value = 0.10
    corner = s.math("MULTIPLY", s.remap(dark.outputs["AO"], 0.25, 0.85, 1, 0), s.remap(s.noise(11, 5), 0.3, 0.6, 0.3, 1))
    tone = s.mix(s.math("MULTIPLY", corner, dirt), tone, (0.012, 0.010, 0.010))
    if worn:
        dot = s.n.new("ShaderNodeVectorMath")
        dot.operation = "DOT_PRODUCT"
        s.l.new(round_.outputs[0], dot.inputs[0])
        s.l.new(s.n.new("ShaderNodeNewGeometry").outputs["Normal"], dot.inputs[1])
        rim = s.math("MULTIPLY", s.remap(dot.outputs["Value"], 0.985, 0.91), s.remap(s.noise(23, 6), 0.42, 0.58, 0.1, 1))
        scratch = s.n.new("ShaderNodeMapping")
        scratch.inputs["Scale"].default_value, scratch.inputs["Rotation"].default_value = (3, 90, 40), (0.4, 0.3, 0.7)
        s.l.new(s.at(), scratch.inputs[0])
        lines = s.math("MULTIPLY", s.remap(s.noise(1.6, 3, scratch.outputs[0]), 0.70, 0.73, 0, 0.55), s.remap(s.noise(2.2, 2), 0.5, 0.6))
        bare = s.math("MAXIMUM", rim, lines)
        tone = s.mix(bare, tone, worn)
    if relief:
        normal = s.bump(s.noise(grain * 6, 6), relief, 0.003, normal)
    s.set(colour=tone, rough=roughness, metal=metal, normal=normal)
    return s


def light_of(name, colour, power):
    s = Shader(name)
    s.set(colour=(0, 0, 0), rough=0.4, glow=colour, power=power)
    return s


def materials():
    stuff("hull", (0.085, 0.105, 0.150), (0.050, 0.062, 0.095), (0.34, 0.36, 0.40), 0.35, 0.46, 5, seams=(0.44, 0.31))
    stuff("rib", (0.115, 0.135, 0.185), (0.070, 0.085, 0.125), (0.42, 0.43, 0.46), 0.4, 0.42, 4)
    stuff("dark", (0.030, 0.034, 0.048), (0.016, 0.019, 0.029), (0.20, 0.21, 0.24), 0.3, 0.42, 8)
    stuff("desk", (0.022, 0.026, 0.044), (0.014, 0.017, 0.030), (0.20, 0.21, 0.25), 0.0, 0.60, 9)
    stuff("steel", (0.42, 0.43, 0.46), (0.28, 0.29, 0.32), (0.75, 0.75, 0.77), 0.9, 0.34, 12)
    stuff("brass", (0.72, 0.47, 0.17), (0.46, 0.28, 0.10), (0.95, 0.74, 0.40), 0.95, 0.30, 14)
    stuff("rubber", (0.016, 0.017, 0.021), (0.028, 0.028, 0.032), None, 0.0, 0.62, 20, relief=0.2)
    stuff("leather", (0.115, 0.045, 0.026), (0.060, 0.022, 0.014), (0.30, 0.165, 0.10), 0.0, 0.48, 9, relief=0.5, edge=0.02)
    stuff("white", (0.62, 0.63, 0.62), (0.48, 0.49, 0.50), (0.20, 0.21, 0.23), 0.0, 0.38, 6)
    stuff("yellow", (0.72, 0.36, 0.030), (0.52, 0.24, 0.02), (0.16, 0.16, 0.17), 0.0, 0.45, 8)
    stuff("blue", (0.040, 0.105, 0.235), (0.024, 0.066, 0.160), (0.34, 0.36, 0.40), 0.1, 0.40, 5)
    stuff("orange", (0.68, 0.190, 0.028), (0.48, 0.120, 0.018), (0.30, 0.29, 0.29), 0.0, 0.42, 6)
    stuff("red", (0.52, 0.045, 0.030), (0.34, 0.03, 0.02), (0.5, 0.3, 0.25), 0.0, 0.40, 8)
    stuff("paper", (0.78, 0.70, 0.46), (0.70, 0.62, 0.40), None, 0.0, 0.9, 5, dirt=0.2)
    stuff("ink", (0.05, 0.05, 0.10), None, None, 0.0, 0.9)
    stuff("leaf", (0.045, 0.190, 0.050), (0.095, 0.250, 0.060), None, 0.0, 0.42, 30, dirt=0.2)
    stuff("clay", (0.40, 0.155, 0.075), (0.28, 0.10, 0.05), (0.52, 0.27, 0.16), 0.0, 0.8, 16)
    stuff("letters", (0.55, 0.60, 0.66), (0.35, 0.40, 0.46), None, 0.0, 0.6, 30)
    light_of("cyan", linear("35d2ff"), 5.0)
    light_of("cyan_dim", linear("2aa9e0"), 1.6)
    light_of("gold", linear("ffb43c"), 5.0)
    light_of("gold_dim", linear("ff9a2e"), 1.8)
    light_of("green", linear("5dff9a"), 3.0)
    light_of("alarm", linear("ff4a2c"), 4.0)
    light_of("lamp", linear("ffd9a0"), 14.0)
    off = stuff("glass", (0.006, 0.009, 0.018), (0.010, 0.014, 0.026), None, 0.0, 0.10, 3, dirt=0.1)
    off.b.inputs["Specular IOR Level"].default_value = 0.06
    off.set(rough=0.35)
    s = Shader("screen")
    t = s.n.new("ShaderNodeTexImage")
    t.image = screens()
    which = s.n.new("ShaderNodeUVMap")
    which.uv_map = "screen"
    s.l.new(which.outputs[0], t.inputs[0])
    s.set(colour=(0.004, 0.006, 0.010), rough=0.12, glow=t.outputs[0], power=1.35)


# ── screens ──

CELLS = (4, 2)
CELL = (320, 224)


def screens():
    """Eight pictures side by side: what this station keeps an eye on."""
    w, h = CELL
    sheet = np.zeros((h * CELLS[1], w * CELLS[0], 3), np.float32)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    chance = np.random.default_rng(5)
    cyan, gold, red, green = (np.array(linear(c), np.float32) for c in ("37cfff", "ffb23a", "ff4c2e", "66ffa8"))

    def line(p, ax, ay, bx, by, colour, wide=1.1, k=1.0):
        dx, dy = bx - ax, by - ay
        t = np.clip(((x - ax) * dx + (y - ay) * dy) / max(1e-6, dx * dx + dy * dy), 0, 1)
        d = np.hypot(x - ax - t * dx, y - ay - t * dy)
        p += (np.clip(wide - d + 0.5, 0, 1) * k)[..., None] * colour

    def circle(p, cx, cy, r, colour, wide=1.0, k=1.0):
        p += (np.clip(wide - abs(np.hypot(x - cx, y - cy) - r) + 0.5, 0, 1) * k)[..., None] * colour

    def block(p, x0, y0, x1, y1, colour, k=1.0):
        p[int(y0) : int(y1), int(x0) : int(x1)] += colour * k

    def words(p, x0, y0, rows, long, colour, step=11, high=4):
        for r in range(rows):
            at = x0
            while at < x0 + long * chance.uniform(0.5, 1.0):
                n = chance.integers(5, 22)
                block(p, at, y0 - r * step, min(at + n, x0 + long), y0 - r * step + high, colour, chance.uniform(0.35, 0.9))
                at += n + 5

    def base(tint):
        p = np.zeros((h, w, 3), np.float32) + tint * 0.035
        for k in range(0, h, 16):
            p[k] += tint * 0.03
        for k in range(0, w, 16):
            p[:, k] += tint * 0.03
        block(p, 8, h - 22, 110, h - 10, tint, 0.75)
        block(p, w - 40, h - 20, w - 10, h - 12, tint, 0.3)
        return p

    done = []
    # the field as seen from above: hexes, the way through them, the reactor
    p = base(cyan)
    s = 27.0
    for q in range(-7, 8):
        for r in range(-5, 6):
            cx, cy = w / 2 + s * (q + r / 2), h / 2 - 10 + s * r * 0.866
            if 12 < cx < w - 12 and 14 < cy < h - 34:
                way = abs(r - round(1.6 * math.sin(q * 0.9))) < 1
                c = [(cx + 0.92 * s / 1.732 * math.cos(math.radians(30 + 60 * i)), cy + 0.92 * s / 1.732 * math.sin(math.radians(30 + 60 * i))) for i in range(6)]
                for i in range(6):
                    line(p, *c[i], *c[(i + 1) % 6], gold if way else cyan, 0.8, 0.9 if way else 0.35)
                if way:
                    p += (np.clip(9 - np.hypot(x - cx, y - cy), 0, 1) * 0.35)[..., None] * gold
    done.append(p)
    # the reactor's pulse
    p = base(gold)
    last = None
    for i in range(0, w - 20, 3):
        v = 96 + 10 * math.sin(i * 0.05) + (62 * math.exp(-(((i % 74) - 30) / 4.0) ** 2) - 34 * math.exp(-(((i % 74) - 40) / 4.0) ** 2))
        if last:
            line(p, i + 7, last, i + 10, v, gold, 1.6)
        last = v
    words(p, 12, 38, 3, 150, gold)
    for i in range(10):
        block(p, 200 + i * 10, 12, 207 + i * 10, 16 + 34 * chance.random(), gold, 0.7)
    done.append(p)
    # a list of guns with how full they are
    p = base(cyan)
    for i in range(8):
        yy = h - 48 - i * 21
        block(p, 12, yy, 24, yy + 12, cyan if i % 3 else gold, 0.8)
        words(p, 32, yy + 4, 1, 80, cyan)
        fill = chance.uniform(0.25, 1)
        block(p, 140, yy + 2, 300, yy + 10, cyan, 0.10)
        block(p, 140, yy + 2, 140 + 160 * fill, yy + 10, gold if fill < 0.45 else cyan, 0.8)
    done.append(p)
    # the sky: orbits
    p = base(cyan)
    cx, cy = w / 2, h / 2 - 8
    p += (np.clip(20 - np.hypot(x - cx, y - cy), 0, 1) * 0.55)[..., None] * gold
    for r, a in ((38, 0.6), (58, 2.4), (80, 4.4)):
        circle(p, cx, cy, r, cyan, 0.9, 0.6)
        px, py = cx + r * math.cos(a), cy + r * math.sin(a)
        p += (np.clip(5 - np.hypot(x - px, y - py), 0, 1))[..., None] * (red if r == 80 else cyan)
    line(p, cx - 120, cy, cx + 120, cy, cyan, 0.7, 0.25)
    line(p, cx, cy - 88, cx, cy + 88, cyan, 0.7, 0.25)
    words(p, 12, 34, 2, 60, cyan)
    done.append(p)
    # columns: Tally counts
    p = base(gold)
    for i in range(18):
        v = 26 + 100 * abs(math.sin(i * 0.37 + 0.4)) * (0.65 + 0.35 * chance.random())
        block(p, 14 + i * 16.4, 24, 14 + i * 16.4 + 11, 24 + v, red if i == 13 else gold, 0.75)
    line(p, 12, 22, w - 12, 22, gold, 1.0, 0.8)
    done.append(p)
    # the drill's shaft through the rock
    p = base(green)
    for i in range(7):
        a = 30 + i * 24
        for k in range(0, w - 20, 4):
            yy = a + 7 * math.sin(k * 0.03 + i) + 3 * math.sin(k * 0.11 + 2 * i)
            block(p, 10 + k, yy, 13 + k, yy + 1.6, green, 0.5)
    line(p, 150, h - 30, 150, 60, gold, 2.4)
    p += (np.clip(10 - np.hypot(x - 150, y - 56), 0, 1))[..., None] * gold
    done.append(p)
    # plain words, a long report
    p = base(cyan)
    words(p, 14, h - 44, 14, 285, cyan, 12, 5)
    done.append(p)
    # tally marks
    p = base(cyan)
    for r in range(3):
        for g in range(4):
            x0, y0 = 22 + g * 74, 138 - r * 54
            for i in range(4):
                line(p, x0 + i * 11, y0, x0 + i * 11 + 2, y0 + 34, cyan if (r, g) != (2, 3) else gold, 1.6)
            if (r, g) != (2, 3):
                line(p, x0 - 7, y0 + 5, x0 + 42, y0 + 29, cyan, 1.6)
    done.append(p)
    for i, p in enumerate(done):
        shade = 1 - 0.35 * np.clip(np.hypot((x - w / 2) / w * 1.9, (y - h / 2) / h * 1.9) - 0.6, 0, 1)[..., None]
        sheet[(i // CELLS[0]) * h : (i // CELLS[0] + 1) * h, (i % CELLS[0]) * w : (i % CELLS[0] + 1) * w] = p * shade
    i = bpy.data.images.new("screens", w * CELLS[0], h * CELLS[1], float_buffer=True, is_data=True)
    i.pixels.foreach_set(np.concatenate([sheet, np.ones((*sheet.shape[:2], 1), np.float32)], axis=2).ravel())
    i.pack()
    return i


# ── building ──


def put(bm, material, at=None, smooth=False, dense=None, small=False):
    """A piece of the room. `smooth`: round things, with hard edges where they are hard. `small`: it is painted as it
    is seen from the seat, all sides at once, and not side by side."""
    if at is not None:
        bm.transform(at)
        if at.determinant() < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces)
    if smooth is not None:
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = bool(smooth)
    if smooth:
        for e in bm.edges:
            e.smooth = len(e.link_faces) == 2 and e.calc_face_angle() < 0.6
    mesh = bpy.data.meshes.new(material)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(bpy.data.materials[material])
    n = len(mesh.polygons)
    mesh.attributes.new("dense", "FLOAT", "FACE").data.foreach_set("value", [(dense or 1.0) * now["dense"]] * n)
    mesh.attributes.new("only", "INT", "FACE").data.foreach_set("value", [("room", "only_station", "only_ship").index(now["group"])] * n)
    now["piece"] += 1
    mesh.attributes.new("small", "INT", "FACE").data.foreach_set("value", [now["piece"] if small else 0] * n)
    o = bpy.data.objects.new(material, mesh)
    bpy.context.scene.collection.objects.link(o)
    pieces.append(o)
    return o


def frame(at, right, up):
    """Where something is put: its x to the right, y up along the surface, z out of it."""
    right, up = Vector(right).normalized(), Vector(up)
    out = right.cross(up).normalized()
    up = out.cross(right)
    m = Matrix((right, up, out)).transposed().to_4x4()
    m.translation = at
    return m


def beam(a, b, wide, deep, towards, material="rib", ends=(1.0, 1.0)):
    """A bar from a to b, `wide` across and `deep` in the direction `towards`."""
    a, b = Vector(a), Vector(b)
    along = (b - a).normalized()
    out = Vector(towards)
    out = (out - along * out.dot(along)).normalized()
    side = along.cross(out)
    bm = bmesh.new()
    c = wide * 0.22
    shape = [(-wide / 2, -deep / 2), (wide / 2, -deep / 2), (wide / 2, deep / 2 - c), (wide / 2 - c, deep / 2), (-wide / 2 + c, deep / 2), (-wide / 2, deep / 2 - c)]
    loops = [[bm.verts.new(p + side * x * k + out * y * k) for x, y in shape] for p, k in ((a, ends[0]), (b, ends[1]))]
    for i in range(6):
        bm.faces.new((loops[0][i], loops[0][(i + 1) % 6], loops[1][(i + 1) % 6], loops[1][i]))
    bm.faces.new(loops[0])
    bm.faces.new(loops[1])
    put(bm, material)
    return along, out, side


def plate(points, thick, material, dense=None):
    """A flat piece with these corners, thick towards the back."""
    bm = bmesh.new()
    front = [bm.verts.new(p) for p in points]
    n = (front[1].co - front[0].co).cross(front[2].co - front[0].co).normalized()
    back = [bm.verts.new(v.co - n * thick) for v in front]
    bm.faces.new(front)
    bm.faces.new(reversed(back))
    k = len(points)
    for i in range(k):
        bm.faces.new((front[i], back[i], back[(i + 1) % k], front[(i + 1) % k]))
    return put(bm, material, dense=dense)


def screen(at, wide, high, which, bezel="dark", rim=0.012, dense=1.5):
    """A screen on a surface: a frame, and one of the pictures behind glass."""
    x, y = wide / 2, high / 2
    bm = bmesh.new()
    outer = [bm.verts.new((sx * (x + rim), sy * (y + rim), z)) for z in (0, 0.014) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    inner = [bm.verts.new((sx * x, sy * y, z)) for z in (0.014, 0.006) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((outer[i], outer[j], outer[4 + j], outer[4 + i]))
        bm.faces.new((outer[4 + i], outer[4 + j], inner[j], inner[i]))
        bm.faces.new((inner[i], inner[j], inner[4 + j], inner[4 + i]))
    put(bm, bezel, at, smooth=None)
    bm = bmesh.new()
    f = bm.faces.new([bm.verts.new((sx * x, sy * y, 0.006)) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    uv = bm.loops.layers.uv.new("screen")
    cx, cy = which % CELLS[0], which // CELLS[0]
    flip = at.determinant() < 0
    for l, (u, v) in zip(f.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        u = 1 - u if flip else u
        l[uv].uv = ((cx + 0.01 + 0.98 * u) / CELLS[0], (cy + 0.01 + 0.98 * v) / CELLS[1])
    put(bm, "screen", at, smooth=None, dense=dense)


def button(at, size=0.012, lit=None, high=0.006):
    bm = box((size, size, high), (0, 0, high / 2), 0.86)
    put(bm, lit or "white", at, small=True)


def toggle(at, chance, metal="steel"):
    """A switch: a nut, and a lever that is up or down."""
    put(rings([(0, 0.0085), (0.005, 0.0085), (0.006, 0.006)], 6), metal, at, small=True)
    lean = Matrix.Rotation(math.radians(24 if chance.random() < 0.7 else -24), 4, "X")
    put(rings([(0.004, 0.0024), (0.026, 0.0042), (0.031, 0.0030)], 6), metal, at @ lean, smooth=True, small=True)


def knob(at, r=0.013, metal="dark"):
    put(rings([(0, r * 1.25), (0.004, r * 1.25), (0.005, r), (0.018, r * 0.86), (0.020, r * 0.7)], 12), metal, at, smooth=True, small=True)
    put(box((0.002, r * 0.8, 0.002), (0, r * 0.4, 0.0205)), "white", at, small=True)


def lever(at, chance, head="yellow"):
    """A long slot with a handle in it."""
    put(box((0.030, 0.13, 0.006), (0, 0, 0.003)), "steel", at)
    put(box((0.010, 0.115, 0.002), (0, 0, 0.0068)), "rubber", at)
    y = chance.uniform(-0.04, 0.045)
    lean = Matrix.Translation((0, y, 0.004)) @ Matrix.Rotation(math.radians(-14), 4, "X")
    put(rings([(0, 0.0045), (0.058, 0.0040)], 6), "steel", at @ lean, smooth=True, small=True)
    put(box((0.034, 0.020, 0.022), (0, 0, 0.066), 0.8), head, at @ lean, small=True)


def words(text, at, high, material="letters", middle=True):
    """Letters painted on a surface."""
    path = str(ROOT / "assets/fonts/ChakraPetch-Bold.ttf")
    curve = bpy.data.curves.new("words", "FONT")
    curve.font = bpy.data.fonts.load(path, check_existing=True)
    curve.body, curve.size, curve.resolution_u = text, high, 2
    curve.align_x = "CENTER" if middle else "LEFT"
    curve.align_y = "CENTER"
    o = bpy.data.objects.new("words", curve)
    bpy.context.scene.collection.objects.link(o)
    bpy.context.view_layer.update()
    mesh = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bpy.data.objects.remove(o)
    bm.transform(at @ Matrix.Translation((0, 0, 0.0012)))
    put(bm, material, smooth=None, dense=1.4, small=True)


def bolts(points, out, r=0.010, material="steel"):
    for p in points:
        put(rings([(-0.002, r), (0.007, r), (0.009, r * 0.75)], 6), material, frame(p, Vector(out).orthogonal(), Vector(out).cross(Vector(out).orthogonal())), small=True)


POSTS = [((0.88, 1.95, 0.40), (0.67, 1.15, 2.78)), ((2.25, 1.15, 0.43), (1.75, 0.50, 2.78)), ((3.25, -0.55, 0.48), (2.55, -0.75, 2.72)), ((3.55, -2.7, 0.5), (2.8, -2.6, 2.6))]


def window():
    """Strong ribs that lean in over one's head, and what holds them together."""
    for side in (-1, 1):
        posts = [[Vector((side * x, y, z)) for x, y, z in p] for p in POSTS]
        for i, (low, high) in enumerate(posts):
            middle = (low + high) / 2
            towards = Vector((EYE.x, EYE.y, middle.z)) - middle
            towards.z = 0
            along, out, across = beam(low - (high - low) * 0.04, high + (high - low) * 0.22, 0.175, 0.22, towards, ends=(1.15, 0.95))
            # an inner flange, lighter, with holes and bolts
            beam(low + out * 0.115, high + (high - low) * 0.20 + out * 0.11, 0.075, 0.06, towards, "blue")
            long = (high - low).length
            count = 11
            for k in range(count):
                p = low + along * long * (k + 0.5) / count + out * 0.112
                bolts([p + across * 0.060, p - across * 0.060], out, 0.0100)
            # light in a groove along the side that looks to the middle
            inward = across * (-1 if across.x * side > 0 else 1)
            beam(low + along * 0.25 + out * 0.03 + inward * 0.092, high + out * 0.03 + inward * 0.086, 0.018, 0.010, inward, "cyan" if i == 0 else "cyan_dim")
            # stiffeners that go out to the glass
            for k in range(4):
                p = low.lerp(high, 0.12 + 0.25 * k)
                put(box((0.23, 0.07, 0.05), (0, 0, 0), 0.9), "rib", frame(p + out * 0.02, across, along))
        # a gusset in the upper corner of the middle pane, so that the opening has eight corners
        low, high = posts[0]
        a, b = low.lerp(high, 0.80), high + Vector((-side * 0.40, -0.02, 0.0))
        beam(a, b, 0.12, 0.16, (0, -1, -0.2), "orange")
        beam(a + Vector((0, -0.09, -0.01)), b + Vector((0, -0.09, -0.01)), 0.045, 0.03, (0, -1, -0.2), "rib")
        bolts([a.lerp(b, k) + Vector((0, -0.088, 0)) for k in (0.12, 0.30, 0.70, 0.88)], (0, -1, -0.2), 0.010)
        shape = [a, high, b]
        plate([p + Vector((0, 0.03, 0)) for p in (shape if side < 0 else shape[::-1])], 0.03, "rib")
        for (a0, a1), (b0, b1) in zip(posts, posts[1:]):
            face = (Vector((0, -2.5, 1.5)) - (a0 + b1) / 2)
            beam(a0, b0, 0.16, 0.16, face)
            beam(a1, b1, 0.15, 0.17, face)
            beam(a0.lerp(a1, 0.80), b0.lerp(b1, 0.80), 0.05, 0.09, face)
        a, b = posts[0]
        c, d = posts[1]
        beam(a.lerp(b, 0.80), c.lerp(d, 0.52), 0.05, 0.07, (0, -1, 0))
    for k, wide, deep in ((0, 0.15, 0.18), (1, 0.16, 0.19)):
        z = POSTS[0][k]
        beam((-z[0], z[1], z[2]), (z[0], z[1], z[2]), wide, deep, (0, -1, 0.1))
    # the sill's own lights and words
    sill = POSTS[0][0]
    words("KEEPER STATION 01", frame((0, sill[1] - 0.095, sill[2] + 0.01), (1, 0, 0), (0, -0.1, 1)), 0.05)
    # blind walls where the window ends, and the shell over it
    for side in (-1, 1):
        low, high = [Vector((side * x, y, z)) for x, y, z in POSTS[3]]
        second, top = [Vector((side * x, y, z)) for x, y, z in POSTS[2]]
        shape = [second, low, high, top]
        plate(shape if side < 0 else shape[::-1], 0.05, "hull")
        shape = [low, Vector((side * 3.4, -6.2, 0.4)), Vector((side * 2.7, -6.2, 2.6)), high]
        plate(shape if side < 0 else shape[::-1], 0.05, "hull")
        for i in range(3):
            a, b = [Vector((side * x, y, z)) for x, y, z in (POSTS[i][0], POSTS[i + 1][0])]
            shape = [Vector((a.x, a.y, 0)), Vector((b.x, b.y, 0)), b, a]
            plate(shape[::-1] if side > 0 else shape, 0.05, "hull")
        tops = [Vector((side * x, y, z)) for x, y, z in (p[1] for p in POSTS)]
        for i in range(3):
            a, b = tops[i], tops[i + 1]
            shape = [a, b, Vector((b.x * 0.42, min(b.y, -1.3), 3.02)), Vector((a.x * 0.42, min(a.y, -0.2), 3.02))]
            plate(shape if side < 0 else shape[::-1], 0.05, "hull")
    plate([(-0.67, 1.15, 2.78), (0.67, 1.15, 2.78), (0.29, -0.2, 3.02), (-0.29, -0.2, 3.02)][::-1], 0.05, "hull")
    plate([(-1.4, -0.1, 3.02), (1.4, -0.1, 3.02), (1.4, -6.2, 3.02), (-1.4, -6.2, 3.02)][::-1], 0.05, "hull")
    plate([(-3.4, -6.1, 0), (3.4, -6.1, 0), (3.4, -6.1, 3.0), (-3.4, -6.1, 3.0)][::-1], 0.05, "hull")
    # the floor, a grating with light below its edge
    bm = rings([(-0.06, 3.6), (0.0, 3.6)], 40)
    put(bm, "dark", Matrix.Translation((0, -2.0, 0)), dense=0.5)


def dashboard():
    """Below the window: a long low desk with its row of lights, that joins the two consoles."""
    chance = random.Random(31)
    ends = [(-2.0, 0.55), (-0.85, 1.42), (0.85, 1.42), (2.0, 0.55)]
    for (ax, ay), (bx, by) in zip(ends, ends[1:]):
        a, b = Vector((ax, ay, 0)), Vector((bx, by, 0))
        along = (b - a).normalized()
        front = along.cross(Vector((0, 0, 1)))
        long = (b - a).length
        up = Vector((0, 0, 1))

        def at(k, out, z):
            return a.lerp(b, k) + front * out + up * z

        plate([at(0, 0.34, 0.50), at(1, 0.34, 0.50), at(1, -0.30, 0.66), at(0, -0.30, 0.66)], 0.04, "desk")
        plate([at(0, 0.34, 0.0), at(1, 0.34, 0.0), at(1, 0.34, 0.50), at(0, 0.34, 0.50)], 0.04, "hull")
        plate([at(0, -0.30, 0.62), at(1, -0.30, 0.62), at(1, -0.38, 0.80), at(0, -0.38, 0.80)], 0.05, "dark")
        beam(at(0, 0.35, 0.50), at(1, 0.35, 0.50), 0.05, 0.05, front, "rubber")
        beam(at(0, -0.36, 0.805), at(1, -0.36, 0.805), 0.035, 0.05, front, "rib")
        slope = at(0, -0.30, 0.66) - at(0, 0.34, 0.50)
        steep = at(0, -0.38, 0.80) - at(0, -0.30, 0.62)
        n = int(long / 0.052)
        for i in range(n):
            k = (i + 0.5) / n
            button(frame(at(k, -0.352, 0.745), along, steep), 0.022, chance.choice(["cyan", "cyan_dim", "gold", "gold_dim", "glass", "glass", "green"]))
            for r in range(3):
                if chance.random() < 0.8:
                    p = at(k, -0.18 + 0.15 * r, 0.63 - 0.0375 * r)
                    if r == 2 and i % 3 == 0:
                        toggle(frame(p, along, slope), chance)
                    else:
                        button(frame(p, along, slope), 0.018, chance.choice(["white", "dark", "glass", "gold_dim", "cyan_dim", "red"]))


PROFILE = [(2.42, 0.10), (2.30, 0.80), (2.335, 0.862), (2.73, 0.968), (2.86, 1.285), (2.80, 1.325), (2.83, 1.362), (3.04, 1.350), (3.10, 1.28), (3.02, 0.0)]
SKIN = ["hull", "rubber", "desk", "dark", "blue", "blue", "blue", "blue", "hull"]
START, END = 9.0, 128.0


def on(side, turn, segment, k, lift=0.0):
    """A place on a console: so many degrees round the seat, on this strip of its profile, k of the way up it."""
    (r0, z0), (r1, z1) = PROFILE[segment], PROFILE[segment + 1]
    a = math.radians(turn)
    out = Vector((side * math.sin(a), math.cos(a), 0))
    right = Vector((math.cos(a), -side * math.sin(a), 0)) if side > 0 else Vector((math.cos(a), math.sin(a), 0))
    up = out * (r1 - r0) + Vector((0, 0, z1 - z0))
    p = SEAT + out * (r0 + (r1 - r0) * k) + Vector((0, 0, z0 + (z1 - z0) * k))
    m = frame(p, right, up)
    m.translation = p + m.to_3x3() @ Vector((0, 0, lift))
    return m


def consoles():
    chance = random.Random(11)
    steps = 34
    for side in (-1, 1):
        turns = [START + (END - START) * i / steps for i in range(steps + 1)]
        spots = [[SEAT + Vector((side * math.sin(math.radians(a)) * r, math.cos(math.radians(a)) * r, z)) for a in turns] for r, z in PROFILE]
        for s, material in enumerate(SKIN):
            bm = bmesh.new()
            low, high = ([bm.verts.new(p) for p in spots[s + k]] for k in (0, 1))
            for i in range(steps):
                f = (low[i], low[i + 1], high[i + 1], high[i])
                bm.faces.new(f if side > 0 else f[::-1])
            o = put(bm, material, smooth=None)
            for each in o.data.polygons:
                each.use_smooth = True
        # its cut end, towards the middle: a cheek of metal with a light in it
        bm = bmesh.new()
        shape = [row[0] for row in spots]
        inward = Vector((-side * math.cos(math.radians(START)), math.sin(math.radians(START)), 0))
        f = bm.faces.new([bm.verts.new(p) for p in shape])
        solid = bmesh.ops.extrude_face_region(bm, geom=[f])
        bmesh.ops.translate(bm, vec=inward * 0.035, verts=[v for v in solid["geom"] if isinstance(v, bmesh.types.BMVert)])
        put(bm, "orange")
        bolts([SEAT + Vector((side * math.sin(math.radians(START)) * r, math.cos(math.radians(START)) * r, z)) + inward * 0.036 for r, z in ((2.90, 1.25), (2.97, 1.25), (2.78, 0.96), (2.97, 0.6))], inward, 0.010)

        # the upright: screens between columns of small things
        slots = [(9.9, 16.6, 0 if side < 0 else 1), (19.4, 26.6, 4 if side < 0 else 2), (29.4, 37.4, 3 if side < 0 else 7), (41, 48, 6), (52, 60, 5 if side < 0 else 0), (64, 72, 2), (77, 85, 1 if side < 0 else 3), (90, 98, 6)]
        reach = math.hypot(PROFILE[4][0] - PROFILE[3][0], PROFILE[4][1] - PROFILE[3][1])
        for i, (a, b, which) in enumerate(slots):
            wide = math.radians(b - a) * 2.79
            put(box((wide + 0.05, reach * 0.94, 0.016), (0, 0, 0.004), 0.97), "rib", on(side, (a + b) / 2, 3, 0.5))
            screen(on(side, (a + b) / 2, 3, 0.53, 0.012), wide, reach * 0.70, which)
            for k in range(3):
                button(on(side, a + (b - a) * (0.2 + 0.12 * k), 3, 0.095, 0.012), 0.012, chance.choice(["gold", "cyan", "alarm" if i == 3 else "gold", "glass"]))
            words(["RIVER", "REACTOR", "GUNS", "ORBIT", "COUNT", "DRILL", "LOG", "TALLY"][{0: 0, 1: 1, 2: 2, 3: 3, 4: 4, 5: 5, 6: 6, 7: 7}[which]], on(side, a + (b - a) * 0.76, 3, 0.095, 0.012), 0.020)
            gap = b + 1.4
            for k in range(6):
                spot = on(side, gap, 3, 0.12 + 0.15 * k)
                if k % 3 == 1:
                    knob(spot, 0.012)
                elif k % 3 == 2:
                    toggle(spot, chance)
                else:
                    button(spot, 0.018, chance.choice(["cyan", "gold", "gold_dim", "cyan_dim", "white"]))
        # the desk: keys in rows, levers, slides
        turn = 10.5
        while turn < 112:
            kind = chance.choice(["keys", "keys", "levers", "switches", "knobs", "pad"])
            if turn < 12:
                kind = "keys" if side < 0 else "switches"
            if kind == "keys":
                put(box((0.27, 0.15, 0.010), (0, 0, 0.002), 0.98), "dark", on(side, turn + 2.6, 2, 0.56))
                for r in range(5):
                    for c in range(9):
                        lit = chance.random()
                        m = on(side, turn + 2.6, 2, 0.56) @ Matrix.Translation(((c - 4) * 0.0285, (r - 2) * 0.0275, 0.007))
                        button(m, 0.0225, "gold_dim" if lit < 0.05 else "cyan_dim" if lit < 0.12 else "red" if lit < 0.14 else "white" if lit < 0.55 else "desk", 0.007)
                turn += 6.8
            elif kind == "levers":
                for c in range(4):
                    lever(on(side, turn + 0.9 + c * 1.2, 2, 0.5), chance, ["yellow", "white", "red", "white"][c])
                turn += 6.0
            elif kind == "switches":
                put(box((0.20, 0.17, 0.008), (0, 0, 0.002), 0.98), "rib", on(side, turn + 2.2, 2, 0.54))
                for r in range(3):
                    for c in range(5):
                        m = on(side, turn + 2.2, 2, 0.54) @ Matrix.Translation(((c - 2) * 0.037, (r - 1) * 0.054, 0.006))
                        toggle(m, chance)
                        button(m @ Matrix.Translation((0, 0.022, 0)), 0.008, chance.choice(["gold", "cyan", "glass", "glass", "green"]), 0.003)
                turn += 5.6
            elif kind == "knobs":
                for r in range(2):
                    for c in range(3):
                        knob(on(side, turn + 0.9 + c * 1.35, 2, 0.34 + 0.3 * r), 0.017)
                turn += 4.6
            else:
                screen(on(side, turn + 2.0, 2, 0.55, 0.002), 0.17, 0.13, chance.choice([3, 5, 6, 7]))
                turn += 5.2
        # a warm strip under the hood that lights the upright, cool light where the desk ends
        for i in range(steps):
            a, b = turns[i] + 0.25, turns[i + 1] - 0.25
            p, q = on(side, a, 4, 0.35).translation, on(side, b, 4, 0.35).translation
            down = Vector((0, 0, -0.012))
            if i % 4 != 3:
                beam(p + down, q + down, 0.010, 0.008, (0, 0, -1), "gold_dim" if i % 8 < 4 else "cyan_dim")
        words("HANDS OFF. TALLY IS COUNTING." if side > 0 else "MIND THE EDGE", on(side, 22 if side > 0 else 20, 2, 0.06, 0.0), 0.022)


def table():
    """The round table the holograms stand on."""
    at = Matrix.Translation((TABLE.x, TABLE.y, TABLE.z - 1.0))
    put(rings([(0.0, 0.36), (0.05, 0.36), (0.09, 0.28), (0.40, 0.19), (0.62, 0.21), (0.80, 0.33), (0.86, 0.43)], 24), "hull", at, smooth=True)
    for i in range(6):
        a = math.radians(60 * i)
        put(box((0.05, 0.16, 0.30), (0, 0.27, 0.68), 0.8), "rib", at @ Matrix.Rotation(a, 4, "Z"))
    put(rings([(0.86, 0.43), (0.875, 0.500), (0.905, 0.522), (0.975, 0.522), (0.992, 0.508)], 48), "rib", at, smooth=True)
    # the top: a rim with brass in it, then a step down to dark glass with a lens
    bm = bmesh.new()
    n = 72
    rows = [(0.992, 0.508), (0.996, 0.470), (0.996, 0.420), (0.984, 0.412), (0.984, 0.355)]
    loops = [[bm.verts.new((r * math.sin(2 * math.pi * i / n), r * math.cos(2 * math.pi * i / n), z)) for i in range(n)] for z, r in rows]
    for a, b in zip(loops, loops[1:]):
        for i in range(n):
            bm.faces.new((a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]))
    put(bm, "desk", at, smooth=True, dense=1.5)
    for r, wide, z, material in ((0.445, 0.012, 0.9975, "brass"), (0.384, 0.006, 0.9865, "cyan"), (0.352, 0.010, 0.990, "brass"), (0.205, 0.003, 0.9885, "cyan_dim")):
        bm = bmesh.new()
        rim = [[bm.verts.new(((r + s * wide / 2) * math.sin(2 * math.pi * i / n), (r + s * wide / 2) * math.cos(2 * math.pi * i / n), z)) for i in range(n)] for s in (1, -1)]
        for i in range(n):
            bm.faces.new((rim[0][i], rim[0][(i + 1) % n], rim[1][(i + 1) % n], rim[1][i]))
        put(bm, material, at, dense=1.4)
    put(rings([(0.96, 0.35), (0.986, 0.35)], 48), "glass", at, dense=1.2)
    # marks for every ten degrees, longer ones for every sixty; grips and small keys in the rim
    for i in range(36):
        a = Matrix.Rotation(math.radians(10 * i), 4, "Z")
        long = 0.030 if i % 6 else 0.044
        put(box((0.003, long, 0.001), (0, 0.418 + 0.0, 0.9972)), "white" if i % 6 else "gold", at @ a)
    chance = random.Random(2)
    for i in range(6):
        a = at @ Matrix.Rotation(math.radians(60 * i + 30), 4, "Z")
        put(cable([(-0.11, 0.525, 0.93), (-0.09, 0.565, 0.945), (0.09, 0.565, 0.945), (0.11, 0.525, 0.93)], 0.011, 8, 5), "steel", a, smooth=True)
        for k in range(5):
            button(a @ Matrix.Rotation(math.radians((k - 2) * 3.4), 4, "Z") @ Matrix.Translation((0, 0.474, 0.9955)), 0.016, chance.choice(["cyan", "gold", "cyan_dim", "white", "glass"]))
    # three arms that throw the picture up
    for i in range(3):
        a = at @ Matrix.Rotation(math.radians(120 * i + 60), 4, "Z")
        put(box((0.055, 0.05, 0.034), (0, 0.392, 1.000), 0.8), "dark", a)
        put(box((0.030, 0.006, 0.014), (0, 0.366, 1.006)), "cyan", a @ Matrix.Rotation(0.0, 4, "X"))


def overhead():
    """Panels over one's head, full of switches, and the cables that hang from them."""
    chance = random.Random(17)
    a, b = Vector((0, -1.62, 2.110)), Vector((0, -2.62, 2.32))
    up = a - b

    def at(x, k, lift=0.0):
        m = frame(b.lerp(a, k) + Vector((x, 0, 0)), (1, 0, 0), up)
        m = m @ Matrix.Rotation(math.pi, 4, "Y") if m.to_3x3() @ Vector((0, 0, 1)) @ Vector((0, 0, 1)) > 0 else m
        m.translation = m.translation + m.to_3x3() @ Vector((0, 0, lift))
        return m

    for i in range(5):
        x = (i - 2) * 0.53
        p = [Vector((x + s * 0.255, *(q.yz))) for q, s in ((a, -1), (a, 1), (b, 1), (b, -1))]
        plate(p[::-1] if (p[1] - p[0]).cross(p[2] - p[0]).z > 0 else p, 0.05, "dark")
        for k in range(9):
            for c in range(8):
                xx = x + (c - 3.5) * 0.056
                m = at(xx, 0.07 + 0.105 * k)
                kind = (k + i) % 4
                if chance.random() < 0.12:
                    continue
                if kind == 0:
                    toggle(m, chance)
                elif kind == 1:
                    button(m, 0.026, chance.choice(["cyan", "gold", "gold_dim", "cyan_dim", "glass", "white", "green"]))
                elif kind == 2:
                    button(m, 0.020, chance.choice(["white", "desk", "red", "yellow", "white"]))
                elif c % 2 == 0:
                    knob(m, 0.014)
    # the edge one looks at: a thick lip with a row of lamps
    beam((-1.42, a.y + 0.05, a.z + 0.03), (1.42, a.y + 0.05, a.z + 0.03), 0.11, 0.10, (0, -1, 0))
    lip = [(x * 0.105 - 1.31) for x in range(26)]
    for i, x in enumerate(lip):
        m = frame((x, a.y - 0.002, a.z + 0.030), (1, 0, 0), (0, 0, 1))
        if i % 5 == 2:
            continue
        button(m, 0.028 if i % 5 == 0 else 0.018, chance.choice(["gold", "cyan", "gold_dim", "cyan_dim", "cyan"]))
    front = a.y - 0.0012
    words("WATCH YOUR HEAD", frame((0, front, a.z + 0.004), (1, 0, 0), (0, 0, 1)), 0.030)
    for side in (-1, 1):
        for i in range(7):
            x = side * (0.20 + 0.028 * i)
            bm = bmesh.new()
            bm.faces.new([bm.verts.new((x + dx, front, a.z + 0.004 + dz)) for dx, dz in ((-0.013, -0.014), (0.001, -0.014), (0.013, 0.014), (-0.001, 0.014))])
            put(bm, "yellow", smooth=None)
        bolts([(side * x, a.y, a.z + 0.004) for x in (0.155, 0.41, 0.47, 0.53)], (0, -1, 0), 0.008)
    words("AIR", frame((-1.31 + 0.105 * 12, a.y - 0.002, a.z + 0.03), (1, 0, 0), (0, 0, 1)), 0.035)
    for side in (-1, 1):
        beam((side * 1.36, a.y, a.z + 0.06), (side * 1.55, 0.6, 2.84), 0.09, 0.09, (0, 0, -1))
        beam((side * 0.62, a.y + 0.05, a.z + 0.07), (side * 0.60, 0.9, 2.86), 0.06, 0.08, (0, 0, -1))
        # cables, each hanging as it likes
        for n in range(6):
            p = Vector((side * chance.uniform(0.40, 0.80), a.y + 0.10, a.z + 0.05))
            q = Vector((side * chance.uniform(0.56, 1.05), chance.uniform(0.3, 1.0), 2.84))
            sag = chance.uniform(0.10, 0.34)
            way = [p.lerp(q, k / 8) - Vector((0, 0, sag * 4 * (k / 8) * (1 - k / 8))) for k in range(9)]
            r = chance.choice([0.007, 0.010, 0.014])
            put(cable(way, r, 7, 3), chance.choice(["rubber", "rubber", "dark", "yellow", "red"]) if r < 0.012 else "rubber", smooth=True)
        # a rail to hold on to, that comes down to the console in front of the ribs, with a grip and a line of light
        way = [(0.45, -1.60, 2.20), (0.475, -1.50, 2.02), (0.525, -1.28, 1.84), (0.585, -0.98, 1.62), (0.63, -0.70, 1.42), (0.64, -0.60, 1.30)]
        way = [Vector((side * x, y, z)) for x, y, z in way]
        put(cable(way, 0.026, 10, 6), "dark", smooth=True, dense=1.2)
        put(cable([p + Vector((-side * 0.026, -0.012, 0)) for p in way], 0.0050, 6, 6), "cyan", smooth=True)
        put(cable([way[2].lerp(way[3], k) for k in (0.0, 0.25, 0.5, 0.75, 1.0)], 0.0335, 12, 3), "orange", smooth=True, dense=1.2)
        for q in (way[1], way[2].lerp(way[3], -0.10), way[3].lerp(way[4], 0.10), way[4]):
            along = (way[3] - way[2]).normalized()
            put(rings([(-0.014, 0.036), (0.014, 0.036)], 12), "steel", Matrix.Translation(q) @ along.to_track_quat("Z", "Y").to_matrix().to_4x4(), smooth=True, small=True)
        # a small screen that hangs from the lip and is turned to the seat
        spot = Vector((side * 0.585, -1.42, 1.955))
        back = (EYE - spot).normalized()
        right = Vector((0, 0, 1)).cross(back).normalized()
        m = frame(spot, right, back.cross(right))
        put(box((0.30, 0.205, 0.05), (0, 0, -0.027), 1.0), "blue", m)
        put(box((0.27, 0.030, 0.030), (0, 0.115, -0.03)), "orange", m)
        screen(m, 0.245, 0.150, 3 if side < 0 else 4)
        for k in range(4):
            button(m @ Matrix.Translation(((k - 1.5) * 0.022, -0.088, 0)), 0.012, ["gold", "cyan", "glass", "alarm"][k], 0.006)
        beam(spot - back * 0.05, (side * 0.62, -1.55, 2.24), 0.035, 0.035, (0, -1, 0), "steel")
        # small lamps on the lip that light the consoles
        put(rings([(0, 0.035), (0.05, 0.028), (0.075, 0.012)], 14), "rib", Matrix.Translation((side * 0.98, a.y + 0.02, a.z - 0.075)), smooth=True)
        put(rings([(-0.004, 0.028), (0.002, 0.028)], 14), "lamp", Matrix.Translation((side * 0.98, a.y + 0.02, a.z - 0.075)))


def seat():
    """The two armrests of the seat one sits in, worn through where the hands lie."""
    for side in (-1, 1):
        x = side * 0.40
        put(rings([(0, 0.07), (0.62, 0.05)], 10), "rib", Matrix.Translation((x, -3.75, 0.4)), smooth=True)
        put(box((0.12, 0.62, 0.05), (x, -3.68, 1.055)), "dark")
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        bmesh.ops.bevel(bm, geom=bm.edges, offset=0.18, segments=3, profile=0.7, affect="EDGES")
        bm.transform(Matrix.Translation((x, -3.70, 1.105)) @ Matrix.Diagonal((0.125, 0.60, 0.065, 1)))
        put(bm, "leather", smooth=True, dense=0.8)
        put(box((0.10, 0.10, 0.03), (x, -3.36, 1.10)), "rib")
        put(rings([(0, 0.024), (0.014, 0.022), (0.02, 0.012)], 14), "gold_dim" if side > 0 else "cyan_dim", Matrix.Translation((x, -3.36, 1.115)), smooth=True)


def mug(at, marks, glaze="white"):
    bm = rings([(0, 0.036), (0.004, 0.040), (0.088, 0.042), (0.092, 0.041), (0.090, 0.037), (0.070, 0.036)], 20)
    put(bm, glaze, at, smooth=True, dense=1.3)
    put(cable([(0.040, 0, 0.074), (0.066, 0, 0.070), (0.068, 0, 0.034), (0.039, 0, 0.022)], 0.0055, 8, 4), glaze, at, smooth=True)
    if marks:
        for i in range(4):
            put(box((0.0035, 0.0016, 0.036), ((i - 1.5) * 0.0105, -0.0415 + 0.0011 * (i - 1.5) ** 2, 0.046)), "ink", at)
        put(box((0.052, 0.0016, 0.0035), (0, -0.0425, 0.046)), "ink", at @ Matrix.Translation((0, 0, 0.046)) @ Matrix.Rotation(-0.5, 4, "Y") @ Matrix.Translation((0, 0, -0.046)))


def plant(at):
    chance = random.Random(6)
    put(rings([(0, 0.042), (0.075, 0.055), (0.078, 0.060), (0.095, 0.060), (0.094, 0.052), (0.080, 0.050)], 16), "clay", at, smooth=True, dense=1.2)
    for i in range(17):
        a, lean = i * 2.4, chance.uniform(0.15, 1.15)
        long, wide = chance.uniform(0.11, 0.20), chance.uniform(0.012, 0.019)
        out, side = Vector((math.cos(a), math.sin(a), 0)), Vector((-math.sin(a), math.cos(a), 0))
        bm = bmesh.new()
        rows = []
        for k in range(6):
            t = k / 5
            p = Vector((0, 0, 0.082)) + out * (0.012 + long * t * math.sin(lean) * (0.5 + 0.7 * t)) + Vector((0, 0, long * (t * math.cos(lean * 0.6) - 0.35 * lean * t * t)))
            w = wide * math.sin(math.pi * min(1, 0.12 + 0.88 * t)) + 0.0008
            rows.append([bm.verts.new(p - side * w + Vector((0, 0, w * 0.4))), bm.verts.new(p), bm.verts.new(p + side * w + Vector((0, 0, w * 0.4)))])
        for r, q in zip(rows, rows[1:]):
            for c in range(2):
                bm.faces.new((r[c], r[c + 1], q[c + 1], q[c]))
        both = bmesh.ops.duplicate(bm, geom=bm.faces[:])
        bmesh.ops.reverse_faces(bm, faces=[f for f in both["geom"] if isinstance(f, bmesh.types.BMFace)])
        put(bm, "leaf", at, smooth=None, small=True)


def note(at, lines, turn=0.0):
    at = at @ Matrix.Rotation(turn, 4, "Z") @ Matrix.Diagonal((1.5, 1.5, 1.0, 1))
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(p) for p in ((-0.034, -0.034, 0.009), (0.034, -0.034, 0.012), (0.034, 0.034, 0.002), (-0.034, 0.034, 0.002))])
    put(bm, "paper", at, smooth=None, dense=1.6)
    for i, text in enumerate(lines):
        words(text, at @ Matrix.Translation((0, 0.014 - 0.024 * i, 0.004 + 0.0045 * i)) @ Matrix.Rotation(-0.12, 4, "X"), 0.022, "ink")


def of_the_station():
    """What there is only in the station, where Tally is."""
    now["group"] = "only_station"
    # where Tally hangs from
    put(rings([(0, 0.20), (0.05, 0.20), (0.07, 0.17), (0.10, 0.17)], 6), "rib", Matrix.Translation((0, 0.32, 2.85)))
    put(rings([(0, 0.135), (0.02, 0.135)], 24), "brass", Matrix.Translation((0, 0.32, 2.835)), smooth=True)
    beam((-0.72, 0.32, 2.94), (0.72, 0.32, 2.94), 0.16, 0.10, (0, 0, -1), "dark")
    m = Matrix.Translation((TABLE.x, TABLE.y, TABLE.z - 0.0035)) @ Matrix.Rotation(math.radians(38), 4, "Z") @ Matrix.Translation((0, 0.468, 0))
    mug(m @ Matrix.Rotation(math.radians(-60), 4, "Z"), True)
    plant(Matrix.Translation(on(-1, 10.3, 6, 0.30).translation))
    note(on(1, 11.6, 3, 0.80, 0.030), ["4012", "+ 1"], 0.12)
    now["group"] = "room"


def of_the_ship():
    """What there is only on the bridge of the Long Patience: its bell, and a picture somebody drew."""
    now["group"] = "only_ship"
    at = Matrix.Translation((0.47, -0.55, 2.10))
    put(rings([(0.0, 0.088), (0.006, 0.090), (0.02, 0.078), (0.07, 0.056), (0.12, 0.046), (0.135, 0.030), (0.142, 0.010)], 24), "brass", at, smooth=True, dense=1.4)
    put(rings([(-0.022, 0.006), (-0.012, 0.014), (0.0, 0.014), (0.01, 0.006)], 10), "steel", at, smooth=True)
    put(cable([(0, 0, 0.140), (0, 0, 0.30), (0.02, 0.05, 0.62), (0.05, 0.3, 0.75)], 0.006, 8, 5), "rubber", at, smooth=True)
    m = Matrix.Translation((TABLE.x, TABLE.y, TABLE.z - 0.0035)) @ Matrix.Rotation(math.radians(-40), 4, "Z") @ Matrix.Translation((0, 0.468, 0))
    mug(m @ Matrix.Rotation(math.radians(200), 4, "Z"), False, "steel")
    note(on(-1, 11.2, 3, 0.80, 0.030), ["DAD", "WAKE US"], -0.1)
    put(rings([(0.0, 0.050), (0.20, 0.050), (0.215, 0.038), (0.26, 0.036)], 16), "red", Matrix.Translation(on(-1, 13.4, 6, 0.5).translation), smooth=True)
    now["group"] = "room"


# ── light, and baking it ──


def lights():
    scene = bpy.context.scene

    def area(at, to, size, colour, power, spread=180):
        l = bpy.data.lights.new("area", "AREA")
        l.shape, l.size, l.color, l.energy, l.spread = "DISK", size, colour, power, math.radians(spread)
        o = bpy.data.objects.new("area", l)
        o.location = at
        o.rotation_euler = (Vector(to) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(o)
        return o

    # the sun beside the giant, low and gold, through the right half of the window
    area((6.4, 7.5, 4.6), (-0.5, -1.6, 1.0), 1.0, (1.0, 0.62, 0.30), 4200, 60)
    # (but not onto the table and the desk before the window, where words and holograms have to be read)
    at, to = Vector((6.4, 7.5, 4.6)), Vector((0, -0.05, 0.85))
    middle = to.lerp(at, 0.45)
    along = Vector((0, 1, -0.16)).normalized()
    side = along.cross(at - to).normalized()
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(middle + along * a + side * b) for a, b in ((-1.15, -0.42), (1.15, -0.42), (1.15, 0.42), (-1.15, 0.42))])
    mesh = bpy.data.meshes.new("card")
    bm.to_mesh(mesh)
    card = bpy.data.objects.new("card", mesh)
    scene.collection.objects.link(card)
    # the sky and the violet ground
    sky = area((0, 4.5, 3.4), (0, -2, 1.0), 5.0, (0.26, 0.32, 1.0), 150)
    sky.visible_glossy = False  # (or the table and the desks shine like water, with words lying over them)
    area((0, 3.4, 5.0), (0, -1.6, 1.0), 1.4, (0.30, 0.38, 1.0), 26)
    area((0, 3.4, -1.6), (0, -0.6, 1.8), 3.0, (1.0, 0.30, 0.08), 90)
    # from behind the seat, so that what faces one is not black
    area((-1.2, -5.6, 2.6), (0.2, -0.5, 1.0), 1.6, (0.26, 0.42, 1.0), 40)
    area((1.8, -5.0, 2.7), (0.3, 0.8, 1.5), 0.8, (1.0, 0.72, 0.45), 9)
    # the table's own light, and two pools on the consoles
    area((0, -1.3, 1.08), (0, -1.3, 3), 0.55, (0.25, 0.80, 1.0), 13)
    for side in (-1, 1):
        area((side * 0.98, -1.60, 2.06), (side * 0.95, -0.9, 0.9), 0.05, (1.0, 0.66, 0.30), 16, 120)
    world = bpy.data.worlds.new("dark")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.10, 0.12, 0.35, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.10
    scene.world = world


def looking(at, down):
    m = Matrix.Translation(at) @ Matrix.Rotation(math.radians(90 + down), 4, "X")
    return m


def together(objects, name):
    with bpy.context.temp_override(active_object=objects[0], object=objects[0], selected_editable_objects=objects, selected_objects=objects):
        bpy.ops.object.join()
    objects[0].name = name
    return objects[0]


def seen_only(whole):
    """Parts the room into what can be seen from the seat and what only throws shadows and light."""
    bm = bmesh.new()
    bm.from_mesh(whole.data)
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
    bm.to_mesh(whole.data)
    tree = BVHTree.FromBMesh(bm)
    eyes = [(p + Vector(d), math.tan(math.radians(down)), ) for p, down in ((EYE, DOWN), (NEAR, NEAR_DOWN)) for d in ((0, 0, 0), (0.28, 0, 0), (-0.28, 0, 0), (0, 0, 0.2), (0, 0.25, -0.15))]
    lit = {i for i, m in enumerate(whole.data.materials) if m.name in ("screen",)}
    keep = []
    for f in bm.faces:
        middle, normal = f.calc_center_median(), f.normal
        spots = [middle] + [middle.lerp(v.co, 0.86) for v in f.verts]
        ok = False
        for eye, tilt in eyes:
            if (eye - middle).dot(normal) <= 0:
                continue
            for p in spots:
                d = p - eye
                if d.y <= 0.15 or abs(d.x) > d.y * 0.95 or not -0.80 < d.z / d.y < 0.36:
                    continue
                way = d.normalized()
                hit = tree.ray_cast(eye, way, d.length - 0.0035)
                if hit[0] is None or hit[2] == f.index:
                    ok = True
                    break
            if ok:
                break
        if ok or f.material_index in lit:
            keep.append(f.index)
    keep = set(keep)
    rest = bm.copy()
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.index not in keep], context="FACES")
    rest.faces.ensure_lookup_table()
    bmesh.ops.delete(rest, geom=[f for f in rest.faces if f.index in keep], context="FACES")
    other = whole.data.copy()
    rest.to_mesh(other)
    bm.to_mesh(whole.data)
    o = bpy.data.objects.new("unseen", other)
    bpy.context.scene.collection.objects.link(o)
    print(f"seen: {triangles([whole])} triangles, unseen: {triangles([o])}")
    return whole, o


def unwrap(whole):
    """A place in the picture for every face, larger for what is near, and in the middle of the screen."""
    mesh = whole.data
    uv = mesh.uv_layers.get("bake") or mesh.uv_layers.new(name="bake")
    mesh.uv_layers.active = uv
    bpy.ops.object.select_all(action="DESELECT")
    whole.select_set(True)
    bpy.context.view_layer.objects.active = whole
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.0, scale_to_bounds=False)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode="OBJECT")
    bm = bmesh.new()
    bm.from_mesh(mesh)
    layer = bm.loops.layers.uv["bake"]
    dense = bm.faces.layers.float["dense"]
    small = bm.faces.layers.int["small"]

    def flat_area(f):
        p = [l[layer].uv for l in f.loops]
        return abs(sum(a.x * b.y - b.x * a.y for a, b in zip(p, p[1:] + p[:1]))) / 2

    big = [f for f in bm.faces if not f[small]]
    unit = math.sqrt(sum(map(flat_area, big)) / sum(f.calc_area() for f in big))
    middle = {}
    for f in bm.faces:
        if f[small]:
            middle.setdefault(f[small], []).append(f.calc_center_median() - EYE)
    middle = {k: sum((v for v in m), Vector()) / len(m) for k, m in middle.items()}
    for f in bm.faces:
        if f[small]:
            m = middle[f[small]]
            for l in f.loops:
                d = l.vert.co - EYE
                l[layer].uv = Vector((d.x / d.y - m.x / m.y, d.z / d.y - m.z / m.y)) * m.length * unit + Vector((f[small] % 97, f[small] // 97))
    seen = set()
    count = 0
    for start in bm.faces:
        if start.index in seen:
            continue
        island, stack = [], [start]
        seen.add(start.index)
        while stack:
            f = stack.pop()
            island.append(f)
            for l in f.loops:
                other = l.link_loop_radial_next
                g = other.face
                if g.index in seen:
                    continue
                if (l[layer].uv - other.link_loop_next[layer].uv).length < 1e-6 and (l.link_loop_next[layer].uv - other[layer].uv).length < 1e-6:
                    seen.add(g.index)
                    stack.append(g)
        count += 1
        area = sum(f.calc_area() for f in island) or 1e-9
        p = sum((f.calc_center_median() * f.calc_area() for f in island), Vector()) / area
        n = sum((f.normal * f.calc_area() for f in island), Vector()) / area
        d = p - EYE
        k = sum(f[dense] * f.calc_area() for f in island) / area / max(0.9, d.length)
        side, up = abs(math.degrees(math.atan2(d.x, d.y))), math.degrees(math.atan2(d.z, d.y)) - DOWN
        k *= 1.0 if side < 12 else 0.75 if side < 20 else 0.5
        k *= 1.0 if up > -6 else 0.6
        k *= 0.45 + 0.55 * min(1.0, abs(n.dot(d.normalized())) * 1.8) if n.length > 0.1 and not start[small] else 1.0
        loops = [l for f in island for l in f.loops]
        c = loops[0][layer].uv.copy()
        for l in loops:
            l[layer].uv = c + (l[layer].uv - c) * k
    bm.to_mesh(mesh)
    bm.free()
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="ADD", margin=0.0009, shape_method="AABB" if wanted("quick") else "CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")
    print(count, "islands")


def bake(whole, hidden, samples):
    scene = bpy.context.scene
    image = bpy.data.images.new("baked", SIZE, SIZE, float_buffer=True, is_data=True)
    for m in whole.data.materials:
        n = m.node_tree.nodes
        slot = n.new("ShaderNodeTexImage")
        slot.image = image
        n.active = slot
    scene.render.engine = "CYCLES"
    print("baking on:", use_graphics_card())
    c = scene.cycles
    c.samples, c.use_denoising, c.sample_clamp_indirect, c.max_bounces = samples, False, 3.0, 6
    c.use_adaptive_sampling = False
    scene.render.bake.view_from = "ACTIVE_CAMERA"
    scene.render.bake.margin = 5
    for o in hidden:
        o.hide_render = True
    bpy.ops.object.select_all(action="DESELECT")
    whole.select_set(True)
    bpy.context.view_layer.objects.active = whole
    bpy.ops.object.bake(type="COMBINED", use_clear=True)
    for o in hidden:
        o.hide_render = False
    return cleaned(np.array(image.pixels[:], np.float32).reshape(SIZE, SIZE, 4))


def cleaned(values):
    """The baked picture without its grain, through Blender's denoiser."""
    values[..., 3] = 1
    noisy, clean = CACHE / "noisy.exr", CACHE / "clean.exr"
    i = bpy.data.images.new("noisy", SIZE, SIZE, float_buffer=True, is_data=True)
    i.pixels.foreach_set(values.ravel())
    i.filepath_raw, i.file_format = str(noisy), "OPEN_EXR"
    i.save()
    i = bpy.data.images.load(str(noisy))
    i.colorspace_settings.name = "Non-Color"
    tree = bpy.data.node_groups.new("clean", "CompositorNodeTree")
    tree.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    source, filter_, out = tree.nodes.new("CompositorNodeImage"), tree.nodes.new("CompositorNodeDenoise"), tree.nodes.new("NodeGroupOutput")
    source.image = i
    tree.links.new(source.outputs[0], filter_.inputs[0])
    tree.links.new(filter_.outputs[0], out.inputs[0])
    scene = bpy.data.scenes.new("clean")
    scene.compositing_node_group = tree
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 1
    scene.render.resolution_x = scene.render.resolution_y = SIZE
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.view_settings.view_transform = "Standard"
    eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    scene.collection.objects.link(eye)
    scene.camera = eye
    scene.render.filepath = str(clean)
    bpy.ops.render.render(write_still=True, scene=scene.name)
    i = bpy.data.images.load(str(clean))
    i.colorspace_settings.name = "Non-Color"
    done = np.array(i.pixels[:], np.float32).reshape(SIZE, SIZE, 4)
    bpy.data.scenes.remove(scene)
    return done


# ── what is exported ──


def plain(name, image=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    shader = n["Principled BSDF"]
    shader.inputs["Metallic"].default_value, shader.inputs["Roughness"].default_value = 0, 1
    if image:
        t = n.new("ShaderNodeTexImage")
        t.image = image
        l.new(t.outputs[0], shader.inputs["Base Color"])
    else:
        c = n.new("ShaderNodeVertexColor")
        c.layer_name = "Color"
        l.new(c.outputs[0], shader.inputs["Base Color"])
    m.use_backface_culling = True
    return m


def picture(name, values):
    i = bpy.data.images.new(name, SIZE, SIZE)
    i.pixels.foreach_set(np.concatenate([np.clip(values[..., :3], 0, 1), np.ones((*values.shape[:2], 1))], axis=2).astype(np.float32).ravel())
    i.pack()
    return i


def moves(o, how, sharp=False):
    """Lets something move: `how(t)`, t from 0 to 1, gives where it is, how it is turned about its z and how large."""
    base = o.location.copy()
    o.rotation_mode = "XYZ"
    o.animation_data_create()
    action = bpy.data.actions.new(o.name + "_moves")
    o.animation_data.action = action
    frames = SECONDS * RATE
    first = how(0)
    for f in range(0, frames + 1, 1 if sharp else 2):
        pose = how(f / frames if f < frames else (1.0 if not sharp else 0.0))
        if "at" in first:
            o.location = base + Vector(pose["at"])
            o.keyframe_insert("location", frame=f)
        if "turn" in first or "tip" in first:
            o.rotation_euler = (*pose.get("tip", (0, 0)), pose.get("turn", 0))
            o.keyframe_insert("rotation_euler", frame=f)
        if "size" in first:
            o.scale = pose["size"]
            o.keyframe_insert("scale", frame=f)
    for layer in action.layers:
        for strip in layer.strips:
            for bag in strip.channelbags:
                for curve in bag.fcurves:
                    for k in curve.keyframe_points:
                        k.interpolation = "LINEAR"
    track = o.animation_data.nla_tracks.new()
    track.name = "room"
    track.strips.new("room", 0, action)
    o.animation_data.action = None


def empty(name, at, parent=None, **more):
    o = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(o)
    o.matrix_world = at if isinstance(at, Matrix) else Matrix.Translation(at)
    o.parent = parent
    for k, v in more.items():
        o[k] = v
    return o


def outside(station):
    """The view: the sky far away, the ground below it, and the ship as a small model of its own."""

    def curved(name, azimuths, elevations, far):
        bm = bmesh.new()
        layer = bm.loops.layers.uv.new("bake")
        rows = [[bm.verts.new(EYE + direction(a, e) * far(e)) for a in azimuths] for e in elevations]
        for j in range(len(rows) - 1):
            for i in range(len(azimuths) - 1):
                f = bm.faces.new((rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]))
                for l, (jj, ii) in zip(f.loops, ((j, i), (j, i + 1), (j + 1, i + 1), (j + 1, i))):
                    l[layer].uv = (view.across(azimuths[ii]), view.upward(elevations[jj]))
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        mesh.materials.append(bpy.data.materials["view"])
        o = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(o)
        return o

    steps = sorted({round(s * x, 3) for x in (0, 1, 2, 3, 4, 5, 6, 7.5, 9, 10.5, 12, 14, 16, 19, 22, 26, 30, 35, 40, 45, 50) for s in (-1, 1)})
    curved("sky", steps, [view.DIP - 0.2, 2, 6, 10, view.HIGH - 0.05], lambda e: 88)
    curved("land", steps, [view.LOW + 0.05, -17, -15, -13, -11, -9, -7.5, -6, -5, -4, -3, -2.5, view.DIP], lambda e: min(80, 5.4 / math.sin(math.radians(-e))))
    bm = bmesh.new()
    for _, part in view.ship_parts():
        mesh = bpy.data.meshes.new("part")
        bmesh.ops.recalc_face_normals(part, faces=part.faces)
        part.to_mesh(mesh)
        bm.from_mesh(mesh)
    bm.transform(view.ship_place())
    layer = bm.loops.layers.uv.new("bake")
    u0, v0, u1, v1 = view.SHIP_AT
    for f in bm.faces:
        for l in f.loops:
            p = l.vert.co
            a, e = math.degrees(math.atan2(p.x, p.y)), math.degrees(math.atan2(p.z, math.hypot(p.x, p.y)))
            l[layer].uv = (u0 + (u1 - u0) * (a - view.SHIP[0]) / (view.SHIP[1] - view.SHIP[0]), v0 + (v1 - v0) * (e - view.SHIP[2]) / (view.SHIP[3] - view.SHIP[2]))
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.normal.dot(f.calc_center_median()) > 0], context="FACES")
    middle = view.ship_place().translation
    bm.transform(Matrix.Translation(-middle))
    mesh = bpy.data.meshes.new("long_patience")
    bm.to_mesh(mesh)
    mesh.materials.append(bpy.data.materials["view"])
    ship = bpy.data.objects.new("long_patience", mesh)
    bpy.context.scene.collection.objects.link(ship)
    ship.location = EYE + middle
    ship.parent = station
    moves(ship, lambda t: {"at": (0.10 * wave(t), 0, 0.03 * wave(t, 1, 0.25)), "tip": (0, 0.004 * wave(t, 1, 0.1))})

    # a boat with people's dinner on its way down, and its light that blinks
    boat = Ink()
    for a in range(3):
        w = Vector((math.cos(a * math.pi / 3), 0, math.sin(a * math.pi / 3))) * 0.055
        boat.line([-w, w], 0.018, linear("ffe2ae"))
    start, end = EYE + direction(-2.4, 6.0) * 44, EYE + direction(9.5, -3.2) * 44

    def flies(t):
        k = ease(0.02, 0.08, t) * (1 - ease(0.90, 0.97, t))
        blink = 1.0 if (t * 12) % 1 < 0.25 else 0.45
        p = start.lerp(end, t ** 1.3) - start
        return {"at": (p.x, p.y, p.z), "size": (max(0.001, k * blink),) * 3}

    moves(boat.object("boat", "glow", station, start), flies)

    # thin air that drifts along the horizon
    for n, (low, high, far, count, strong) in enumerate(((-3.1, -1.1, 78, 6, 0.30), (-5.2, -2.6, 60, 8, 0.16))):
        air = Ink()
        parts = count * 8
        span = 2 * math.pi * 0.4
        verts, tones, faces = [], [], []
        for i in range(parts + 1):
            a = -span / 2 + span * i / parts
            k = 0.5 + 0.5 * math.sin(2 * math.pi * i / 8) * (0.7 + 0.3 * math.sin(2 * math.pi * i / 8 * 2 + n))
            for e, w in ((low, 0), ((low + high) / 2, 1), (high, 0)):
                p = Vector((math.sin(a), math.cos(a), math.tan(math.radians(e)))) * far
                verts.append(p)
                tones.append((*linear("b06a9a"), strong * k * w))
        for i in range(parts):
            for r in range(2):
                a = i * 3 + r
                faces.append((a, a + 3, a + 4, a + 1))
        air.add(verts, tones, faces)
        step = span / count * (1 if n else -1)
        moves(air.object(f"air_{n}", "veil", None, EYE), lambda t, step=step: {"turn": step * (t - 0.5)})


def alive():
    """The small things that move in the room itself."""
    cyan, gold, white, red = linear("35d2ff"), linear("ffb43c"), linear("e8fbff"), linear("ff4a2c")
    turning = Ink()
    for i in range(6):
        a = math.radians(60 * i)
        turning.line([(0.322 * math.sin(a + k * 0.09), 0.322 * math.cos(a + k * 0.09), 0) for k in range(7)], 0.0022, white if i % 2 else cyan, fade=lambda k: 0.35 + 0.65 * k)
    moves(turning.object("table_ring", "glow", None, TABLE + Vector((0, 0, -0.008))), lambda t: {"turn": -2 * math.pi * t})
    ring = Ink()
    ring.ring(0.0, 0.345, 0, cyan, 0.30, 0.06, 48)
    moves(ring.object("table_light", "veil", None, TABLE + Vector((0, 0, -0.011))), lambda t: {"size": (1.0 + 0.02 * wave(t, 3), 1.0 + 0.02 * wave(t, 3), 1)})
    # lights that come and go, three bundles
    chance = random.Random(9)
    for n in range(3):
        ink = Ink()
        for side in (-1, 1):
            for _ in range(9):
                m = on(side, chance.uniform(10, 40), chance.choice([3, 3, 6]), chance.uniform(0.03, 0.06) if chance.random() < 0.5 else 0.955, 0.0145)
                s = 0.0055
                c = chance.choice([cyan, gold, gold, red if n == 2 else cyan])
                ink.add([m @ Vector(p) for p in ((-s, -s, 0), (s, -s, 0), (s, s, 0), (-s, s, 0))], [(*c, 1)] * 4, [(0, 1, 2, 3)])
        rate = (12, 7, 18)[n]
        moves(ink.object(f"blink_{n}", "glow", None), lambda t, rate=rate, n=n: {"size": (1, 1, 1) if (t * rate + n * 0.3) % 1 < (0.5, 0.7, 0.2)[n] else (0.0001,) * 3}, sharp=True)
    # a hand that goes round on one screen, a line that runs through another
    hand = Ink()
    m = on(-1, (9.9 + 16.6) / 2, 3, 0.50, 0.0205)
    hand.add([(-0.0015, -0.095, 0), (0.0015, -0.095, 0), (0.0015, 0.095, 0), (-0.0015, 0.095, 0), (-0.030, -0.095, 0), (-0.030, 0.095, 0)], [(*cyan, 0.45)] * 4 + [(*cyan, 0.0)] * 2, [(0, 1, 2, 3), (4, 0, 3, 5)])
    turn = empty("scan", m)
    moves(hand.object("scan_line", "veil", turn), lambda t: {"at": (-0.125 + 0.275 * (t * 3 % 1), 0, 0), "size": (1, 1, 1) if t * 3 % 1 < 0.97 else (0.001, 1, 1)}, sharp=True)
    beat = Ink()
    m = on(1, (9.9 + 16.6) / 2, 3, 0.53, 0.0205)
    beat.add([(-0.0015, -0.09, 0), (0.0015, -0.09, 0), (0.0015, 0.09, 0), (-0.0015, 0.09, 0), (-0.03, -0.09, 0), (-0.03, 0.09, 0)], [(*gold, 0.40)] * 4 + [(*gold, 0.0)] * 2, [(0, 1, 2, 3), (4, 0, 3, 5)])
    turn = empty("pulse", m)
    moves(beat.object("pulse_line", "veil", turn), lambda t: {"at": (-0.120 + 0.27 * (t * 6 % 1), 0, 0), "size": (1, 1, 1) if t * 6 % 1 < 0.95 else (0.001, 1, 1)}, sharp=True)


def flat(name):
    """The material as the game shall read it: unlit, and see-through where it says so."""
    return {"room": {}, "view": {}, "glow": {}, "ghost": {"alphaMode": "BLEND"}, "veil": {"alphaMode": "BLEND", "doubleSided": True}}[name]


def finish(path):
    """Writes into the file what Blender does not say: that all of this is unlit."""
    data = path.read_bytes()
    size = int.from_bytes(data[12:16], "little")
    about = json.loads(data[20 : 20 + size])
    for m in about["materials"]:
        rough = m.get("pbrMetallicRoughness", {})
        m["pbrMetallicRoughness"] = {k: v for k, v in rough.items() if k == "baseColorTexture"} | {"metallicFactor": 0, "roughnessFactor": 1}
        m["extensions"] = {"KHR_materials_unlit": {}}
        for k in ("emissiveFactor", "alphaMode", "doubleSided"):
            m.pop(k, None)
        m.update(flat(m["name"]))
    about["extensionsUsed"] = sorted(set(about.get("extensionsUsed", [])) - {"KHR_materials_specular", "KHR_materials_ior"} | {"KHR_materials_unlit"})
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    rest = data[20 + size :]
    whole = 12 + 8 + len(text) + len(rest)
    path.write_bytes(b"glTF" + (2).to_bytes(4, "little") + whole.to_bytes(4, "little") + len(text).to_bytes(4, "little") + b"JSON" + text + rest)
    corners = sum(about["accessors"][p["indices"]]["count"] for m in about["meshes"] for p in m["primitives"]) // 3
    moves_ = {a["name"]: (round(max(about["accessors"][s["input"]]["max"][0] for s in a["samplers"]), 2), len(a["channels"])) for a in about["animations"]}
    print(f"{path.name}: {path.stat().st_size / 1e6:.2f} MB, {corners} triangles, {len(about['materials'])} materials, {len(about['images'])} pictures, {len(about['meshes'])} meshes, animations {moves_}")


def main():
    quick = wanted("quick")
    if wanted("view") or not (CACHE / "view.npy").exists():
        view.make_view(quick)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.fps = RATE
    scene.view_settings.view_transform = "Standard"
    materials()
    window()
    dashboard()
    consoles()
    table()
    overhead()
    seat()
    of_the_station()
    of_the_ship()
    print(len(pieces), "pieces,", triangles(pieces), "triangles")
    whole = together(pieces, "room")
    lights()
    camera = bpy.data.objects.new("seat", bpy.data.cameras.new("seat"))
    camera.matrix_world = looking(EYE, DOWN)
    scene.collection.objects.link(camera)
    scene.camera = camera
    whole, unseen = seen_only(whole)
    unwrap(whole)
    baked = bake(whole, [], 64 if quick else 260)
    np.save(CACHE / "baked.npy", baked)
    for o in list(bpy.data.objects):
        if o.type in ("LIGHT", "CAMERA") or o is unseen or o.name == "card":
            bpy.data.objects.remove(o)

    scene.world = None
    plain("room", picture("room", view.shown(baked[..., :3])))
    plain("view", picture("view", np.load(CACHE / "view.npy")))
    for each in ("glow", "ghost", "veil"):
        plain(each)
    whole.data.materials.clear()
    whole.data.materials.append(bpy.data.materials["room"])
    whole.data.polygons.foreach_set("material_index", [0] * len(whole.data.polygons))
    for each in [l.name for l in whole.data.uv_layers if l.name != "bake"]:
        whole.data.uv_layers.remove(whole.data.uv_layers[each])
    station, ship = empty("only_station", (0, 0, 0)), empty("only_ship", (0, 0, 0))
    # part it again into what is always there and what belongs to one of the two
    for i, (name, parent) in enumerate((("room", None), ("station_things", station), ("ship_things", ship))):
        bm = bmesh.new()
        bm.from_mesh(whole.data)
        layer = bm.faces.layers.int["only"]
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[layer] != i], context="FACES")
        bm.faces.layers.int.remove(layer)
        bm.faces.layers.float.remove(bm.faces.layers.float["dense"])
        bm.faces.layers.int.remove(bm.faces.layers.int["small"])
        mesh = bpy.data.meshes.new(name)
        bm.to_mesh(mesh)
        mesh.materials.append(bpy.data.materials["room"])
        o = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(o)
        o.parent = parent
    bpy.data.objects.remove(whole)
    outside(station)
    alive()
    for name, build in ALL.items():
        build(empty(name, TABLE), moves)

    def camera_point(name, at, down):
        # (in the exported file it looks along its -z with +y up, as a camera of the game does)
        forward = looking(at, down).to_3x3() @ Vector((0, 0, -1))
        up = looking(at, down).to_3x3() @ Vector((0, 1, 0))
        m = Matrix((forward.cross(up), forward, up)).transposed().to_4x4()
        m.translation = at
        empty(name, m)

    camera_point("camera", EYE, DOWN)
    camera_point("camera_near", NEAR, NEAR_DOWN)
    back = Matrix.Rotation(math.pi, 4, "Z")
    empty("stand", Matrix.Translation(STAND) @ back)
    empty("tally", Matrix.Translation(HANGS) @ back)
    bench = empty("bench", TABLE)
    bench.scale = (0.5,) * 3
    empty("fx_0", TABLE + Vector((-0.30, -0.12, 0.06)))
    empty("fx_1", TABLE + Vector((0.30, -0.12, 0.06)))
    for i, (at, colour, power) in enumerate((((-1.35, -2.1, 2.55), (1.0, 0.92, 0.82), 210.0), ((0.0, -1.05, 1.20), (0.25, 0.80, 1.0), 16.0), ((1.35, 1.05, 2.35), (1.0, 0.66, 0.34), 170.0))):
        empty(f"lamp_{i}", Vector(at), r=colour[0], g=colour[1], b=colour[2], power=power)
    scene.frame_start, scene.frame_end = 0, SECONDS * RATE
    out = ROOT / "assets/models/room_command.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_jpeg_quality=86, export_image_quality=86, export_animation_mode="NLA_TRACKS", export_optimize_animation_size=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_extras=True, export_apply=False)
    finish(out)


main()
