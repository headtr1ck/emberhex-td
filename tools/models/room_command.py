"""The command bridge: ribs and a great window over one's head with the ringed giant and the small moon where our
turrets stand, rows of consoles, chairs, and in the foreground on the left the projector in which Tally (`tally.py`)
appears; on the right the holo table with the four powers. On the bridge of the ship Captain Varga stands in its place.

    room_command.py [-- quick] [-- view]     quick: a rough bake, to look at; view: paint the window's view anew

Everything that stands still is lit by Cycles and baked as it is seen from the seat. What cannot be seen from there is
left out of the file. The view through the window is painted by `command_view.py`, the holograms are in `command_holo.py`.
What lies about are the game's own models, and what the screens show are its icons.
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

EYE, DOWN = Vector((0, -4.2, 1.85)), -15.0
NEAR, NEAR_DOWN, NEAR_LEFT = Vector((-0.125, -2.76, 1.87)), -15.5, 2.5
TABLE, LARGE = Vector((0.445, 0.30, 0.80)), 0.86  # the holo table, and how large it is beside the one it was drawn as
STAND = Vector((-0.20, -1.465, 0))  # where a person stands, and the floor below Tally
PROJECTOR = Vector((-0.20, -1.495, 1.183))  # the lens of the projector
GLASS = 2.4  # how far to the front the window is
HOLO = 1.24  # how large the holograms stand on the table
SECONDS, RATE = 12, 24
SIZE = 2048
pieces, blinking, scanned = [], [], []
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
    stuff("hull", (0.075, 0.095, 0.130), (0.046, 0.060, 0.086), (0.30, 0.34, 0.39), 0.35, 0.46, 5, seams=(0.44, 0.31))
    stuff("rib", (0.115, 0.135, 0.185), (0.070, 0.085, 0.125), (0.42, 0.43, 0.46), 0.4, 0.42, 4)
    stuff("dark", (0.030, 0.034, 0.048), (0.016, 0.019, 0.029), (0.20, 0.21, 0.24), 0.3, 0.42, 8)
    stuff("desk", (0.022, 0.026, 0.044), (0.014, 0.017, 0.030), (0.20, 0.21, 0.25), 0.0, 0.60, 9)
    stuff("steel", (0.42, 0.43, 0.46), (0.28, 0.29, 0.32), (0.75, 0.75, 0.77), 0.9, 0.34, 12)
    stuff("brass", (0.72, 0.47, 0.17), (0.46, 0.28, 0.10), (0.95, 0.74, 0.40), 0.95, 0.30, 14)
    stuff("rubber", (0.016, 0.017, 0.021), (0.028, 0.028, 0.032), None, 0.0, 0.62, 20, relief=0.2)
    stuff("leather", (0.235, 0.105, 0.050), (0.150, 0.062, 0.030), (0.42, 0.24, 0.14), 0.0, 0.48, 9, relief=0.5, edge=0.02)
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
    ember = stuff("crystal", (0.80, 0.235, 0.020), (0.52, 0.110, 0.012), (1.0, 0.62, 0.22), 0.0, 0.22, 9, dirt=0.0)
    ember.b.inputs["Emission Color"].default_value = (1.0, 0.20, 0.012, 1)
    ember.b.inputs["Emission Strength"].default_value = 0.32
    off = stuff("glass", (0.006, 0.009, 0.018), (0.010, 0.014, 0.026), None, 0.0, 0.10, 3, dirt=0.1)
    off.b.inputs["Specular IOR Level"].default_value = 0.06
    off.set(rough=0.35)
    s = Shader("screen")
    t = s.n.new("ShaderNodeTexImage")
    t.image = screens()
    which = s.n.new("ShaderNodeUVMap")
    which.uv_map = "screen"
    s.l.new(which.outputs[0], t.inputs[0])
    s.set(colour=(0.004, 0.006, 0.010), rough=0.12, glow=t.outputs[0], power=1.6)


# ── screens ──

CELLS = (4, 4)
CELL = (320, 224)


def screens():
    """Sixteen pictures side by side: what this station keeps an eye on."""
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
    # with the game's own icons: its guns, the four powers, what was seen today, and maps with the way through them
    def icon(p, name, x0, y0, size, k=1.0, tint=None):
        i = bpy.data.images.load(str(ROOT / "assets" / f"{name}.png"), check_existing=True)
        a = np.array(i.pixels[:], np.float32).reshape(i.size[1], i.size[0], 4)
        step = max(1, i.size[0] // size)
        n = i.size[0] // step
        a = a[: n * step, : n * step].reshape(n, step, n, step, 4)
        cover = a[..., 3:].mean(axis=(1, 3))
        a = (a[..., :3] * a[..., 3:]).mean(axis=(1, 3)) / np.maximum(cover, 1e-3)
        a = np.where(a <= 0.04045, a / 12.92, ((np.maximum(a, 0) + 0.055) / 1.055) ** 2.4) if i.colorspace_settings.name == "sRGB" else a
        x0, y0 = int(x0 - n / 2), int(y0 - n / 2)
        part = p[y0 : y0 + n, x0 : x0 + n]
        part[:] = part * (1 - cover) + (a if tint is None else a.max(axis=2, keepdims=True) * tint) * cover * k

    def hexagon(p, cx, cy, r, colour, wide=1.2, k=1.0, fill=0.0):
        c = [(cx + r * math.cos(math.radians(30 + 60 * i)), cy + r * math.sin(math.radians(30 + 60 * i))) for i in range(6)]
        if fill:
            inside = np.ones(x.shape, bool)
            for i in range(6):
                a, b = c[i], c[(i + 1) % 6]
                inside &= (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) > 0
            p[inside] += colour * fill
        for i in range(6):
            line(p, *c[i], *c[(i + 1) % 6], colour, wide, k)

    p = base(cyan)
    for i, name in enumerate(("pulse", "laser", "mortar", "tesla", "cryo", "railgun", "rockets", "flak")):
        cx, cy = 48 + 75 * (i % 4), 146 - 84 * (i // 4)
        hexagon(p, cx, cy, 38, cyan, 1.2, 0.8, 0.05)
        icon(p, "icons/" + name, cx, cy, 58, 1.25)
    done.append(p)
    p = base(cyan)
    for i, (name, c) in enumerate((("lance", "3fd8ff"), ("stasis", "c8f0ff"), ("surge", "ffc23c"), ("aegis", "9a7bff"))):
        c = np.array(linear(c), np.float32)
        cx, cy = 48 + 75 * i, 112
        hexagon(p, cx, cy, 36, c, 1.6, 1.0, 0.10)
        icon(p, "ui/" + name, cx, cy, 44, 1.3, c)
        block(p, cx - 26, 52, cx + 26, 58, c, 0.15)
        block(p, cx - 26, 52, cx - 26 + 52 * (1.0, 0.6, 0.85, 0.3)[i], 58, c, 0.9)
    done.append(p)
    p = base(gold)
    for i, name in enumerate(("crawler", "skitterer", "shellback", "manta", "titan", "burrower")):
        cx, cy = 58 + 102 * (i % 3), 150 - 82 * (i // 3)
        icon(p, "icons/" + name, cx, cy, 66, 1.35)
        words(p, cx - 26, cy - 44, 1, 54, gold)
    done.append(p)

    def field(p, cells, way, guns, s, tone):
        for q, r in cells:
            cx, cy = w / 2 + s * (q + r / 2), h / 2 - 10 + s * r * 0.866
            on_way = (q, r) in way
            hexagon(p, cx, cy, s / 1.732 * 0.92, gold if on_way else tone, 1.0, 0.95 if on_way else 0.45, 0.22 if on_way else 0.03)
            if (q, r) in guns:
                icon(p, "icons/" + guns[q, r], cx, cy, 32, 1.3)

    cells = [(q, r) for r in range(-2, 3) for q in range(-5, 6) if abs(q + r / 2) <= 4]
    way = [(4, -1), (3, -1), (2, 0), (1, 0), (0, 1), (-1, 1), (-2, 1), (-2, 0), (-3, 0), (-4, 1)]
    p = base(cyan)
    field(p, cells, way, {(2, -1): "tesla", (1, 1): "pulse", (0, 0): "mortar", (-1, 0): "cryo", (-3, 1): "laser", (3, 0): "railgun", (-4, 1): "reactor", (4, -1): "crawler"}, 34, cyan)
    done.append(p)
    p = base(cyan)
    field(p, cells, [(-4, 2), (-3, 1), (-2, 1), (-1, 0), (0, 0), (1, -1), (2, -1), (3, -2)], {(-2, 2): "rockets", (0, -1): "flak", (1, 0): "tesla", (-1, 1): "pulse", (3, -2): "shellback", (-4, 2): "reactor"}, 34, green)
    done.append(p)
    # how much ember there is
    p = base(gold)
    icon(p, "ui/ember", 62, 112, 88, 1.5, np.array(linear("ff8a2c"), np.float32))
    for i in range(6):
        block(p, 128, 60 + i * 19, 300, 71 + i * 19, gold, 0.10)
        block(p, 128, 60 + i * 19, 128 + 172 * (0.9, 0.72, 0.8, 0.45, 0.6, 0.35)[i], 71 + i * 19, gold if i != 3 else red, 0.8)
    done.append(p)
    # the giant with its ring, and our moon
    p = base(cyan)
    cx, cy = 150, 108
    p += (np.clip(46 - np.hypot(x - cx, y - cy), 0, 1) * (0.25 + 0.2 * np.sin((y - cy) * 0.35)))[..., None] * cyan
    circle(p, cx, cy, 46, cyan, 1.0, 1.0)
    d = np.hypot((x - cx) * 0.94 + (y - cy) * 0.34, ((y - cy) * 0.94 - (x - cx) * 0.34) * 3.6)
    for r0 in (72, 80, 90):
        p += (np.clip(3.0 - abs(d - r0), 0, 1) * 0.7)[..., None] * cyan
    circle(p, cx, cy, 104, cyan, 0.8, 0.4)
    p += (np.clip(7 - np.hypot(x - 238, y - 158), 0, 1))[..., None] * gold
    words(p, 236, 60, 4, 70, cyan)
    done.append(p)
    # what comes in the next wave
    p = base(gold)
    for i, name in enumerate(("crawler", "manta", "shellback")):
        icon(p, "icons/" + name, 34, 166 - 54 * i, 46, 1.3)
        for k in range(12):
            block(p, 68 + k * 19, 156 - 54 * i, 82 + k * 19, 176 - 54 * i, red if k < (9, 4, 6)[i] else gold, 0.85 if k < (9, 4, 6)[i] else 0.12)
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


def seen(across, down, far):
    """The place that is seen from the seat at this share of the picture's width and height (on an upright phone), so
    far to the front."""
    x, z = (across - 0.5) * 2 * 0.1865, (0.5 - down) * 2 * math.tan(math.radians(22.5))
    a = math.radians(DOWN)
    y, z = math.cos(a) - z * math.sin(a), z * math.cos(a) + math.sin(a)
    return EYE + Vector((x, y, z)) * (far / y)


FAR = GLASS - EYE.y
LEFT = [(-0.05, 0.56), (-0.055, 0.33), (0.045, 0.128)]  # the corners of the great pane, in the picture
RIGHT = [(1.09, 0.56), (1.10, 0.27), (1.03, 0.062)]
NEXT = [(2.25, 0.56), (2.27, 0.25), (2.05, -0.008)]  # and of the one beside it, which only a wide screen shows


def rib(a, b, wide=0.17, deep=0.24, light=None, towards=(0, -1, 0.1), ends=(1.0, 1.0), count=None):
    """A strong bar of the frame: with a flange, bolts, and a groove of light if one is asked for."""
    a, b = Vector(a), Vector(b)
    along, out, side = beam(a, b, wide, deep, towards, ends=ends)
    beam(a + out * deep * 0.5, b + out * deep * 0.5, wide * 0.52, 0.05, towards, "blue")
    long = (b - a).length
    count = count or max(3, int(long / 0.16))
    bolts([a + along * long * (k + 0.5) / count + out * (deep * 0.5 - 0.004) + side * s * wide * 0.36 for k in range(count) for s in (-1, 1)], out, 0.0095)
    for k in range(1, count, 3):
        put(box((wide * 1.16, 0.055, 0.05), (0, 0, 0), 0.9), "rib", frame(a + along * long * k / count + out * deep * 0.36, side, along))
    if light:
        for s, name in light:
            beam(a + along * 0.10 + out * deep * 0.22 + side * s * (wide * 0.5 + 0.004), b - along * 0.10 + out * deep * 0.22 + side * s * (wide * 0.5 + 0.004), 0.022, 0.012, side * s, name)
    return along, out, side


def window():
    """The frame of the great window, which goes on over one's head."""
    left, right, far = ([seen(x, y, FAR) for x, y in row] for row in (LEFT, RIGHT, NEXT))
    # the two bars at the sides are bent; light runs along the edge of the glass
    for row, s in ((left, -1), (right, 1)):
        for a, b in zip(row, row[1:]):
            _, out, side = rib(a, b, 0.18, 0.26)
            way = 1 if side.x * -s > 0 else -1
            beam(a.lerp(b, 0.04) + side * way * 0.098 + out * 0.02, a.lerp(b, 0.96) + side * way * 0.098 + out * 0.02, 0.018, 0.012, side * way, "cyan_dim")
        put(rings([(-0.15, 0.12), (0.15, 0.12), (0.17, 0.09)], 8), "rib", Matrix.Translation(row[1]) @ Matrix.Rotation(math.pi / 2, 4, "X"))
    for a, b in zip(far, far[1:]):
        rib(a, b, 0.18, 0.26)
    # the bar over it, not level, as we do not sit level either
    ends = left[2].lerp(right[2], -0.45), right[2].lerp(far[2], 1.25)
    rib(ends[0], ends[1], 0.19, 0.30, count=34)
    along = (right[2] - left[2]).normalized()
    up = Vector((0, -1, 0)).cross(along)
    up = up if up.z > 0 else -up
    m = frame(left[2].lerp(right[2], 0.66) + Vector((0, -0.20, -0.02)), along, up)
    put(box((0.46, 0.15, 0.10), (0, 0, 0), 0.86), "rib", m)
    put(box((0.52, 0.11, 0.06), (0, 0, -0.03), 0.95), "dark", m)
    put(box((0.17, 0.034, 0.012), (0, 0, 0.052)), "cyan", m)
    for s in (-1, 1):
        for k in range(2):
            bm = bmesh.new()
            bm.faces.new([bm.verts.new((s * (0.115 + 0.042 * k + dx), dz, 0.052)) for dx, dz in ((0, -0.032), (0.018, -0.032), (0.034, 0), (0.018, 0.032), (0, 0.032), (0.016, 0))])
            put(bm, "gold", m, smooth=None)
    for k, name in ((0.10, "gold"), (0.125, "gold_dim"), (0.36, "cyan"), (0.93, "gold")):
        put(box((0.06, 0.020, 0.012), (0, 0, 0)), name, frame(left[2].lerp(right[2], k) + Vector((0, -0.176, 0)), along, up))
    words("KEEPER STATION 01", frame(left[2].lerp(right[2], 0.23) + Vector((0, -0.176, 0.0)), along, up), 0.052)
    # what goes on from there over our heads
    roof = [seen(x, y, 4.4) for x, y in ((-0.75, -0.13), (0.10, -0.075), (0.93, -0.085), (1.9, -0.15))]
    for k, q in ((-0.42, 0), (0.27, 1), (0.80, 2), (1.75, 3)):
        a = left[2].lerp(right[2], k)
        rib(a + Vector((0, -0.05, 0.05)), a.lerp(roof[q], 1.15), 0.12, 0.17, count=7)
        put(box((0.26, 0.20, 0.10), (0, 0, 0), 0.8), "rib", frame(a + Vector((0, -0.13, 0.06)), along, up))
    for a, b in zip(roof, roof[1:]):
        rib(a, b, 0.17, 0.22, count=8)
    # the sill
    rib(left[0].lerp(right[0], -0.4), right[0].lerp(far[0], 1.2), 0.20, 0.26, count=30)


def walls():
    """Where there is no window. A phone sees next to nothing of it, a wide screen all of it."""
    chance = random.Random(23)
    for side in (-1, 1):
        near = seen(LEFT[1][0] - 0.02, 0.3, FAR).x if side < 0 else seen(NEXT[1][0], 0.3, FAR).x
        wall = side * 3.35 if side > 0 else -3.0
        corners = [Vector((near, GLASS - 0.02, -0.6)), Vector((wall, GLASS - 0.4, -0.6)), Vector((wall, GLASS - 0.4, 3.2)), Vector((near, GLASS - 0.02, 3.2))]
        plate(corners if side > 0 else corners[::-1], 0.05, "hull")
        corners = [Vector((wall, GLASS - 0.4, -0.6)), Vector((wall * 0.97, -6, -0.6)), Vector((wall * 0.97, -6, 3.2)), Vector((wall, GLASS - 0.4, 3.2))]
        plate(corners if side > 0 else corners[::-1], 0.05, "hull")
        # chunky lockers and panels on it, with lamps between them
        x0, x1 = sorted((near + side * 0.12, wall - side * 0.05))
        n = max(1, round((x1 - x0) / 0.62))
        for i in range(n):
            x = x0 + (x1 - x0) * (i + 0.5) / n
            wide = (x1 - x0) / n
            y = GLASS - 0.10 - 0.36 * abs(x - near) / abs(wall - near)
            face = (0, -1, 0)
            m = frame((x, y, 0), (1, 0, 0), (0, 0, 1))
            put(box((wide * 0.90, 0.95, 0.16), (0, 0.55, 0), 0.96), "blue", m)
            put(box((wide * 0.72, 0.70, 0.05), (0, 0.56, 0.08), 0.9), "hull", m)
            put(box((wide * 0.10, 0.20, 0.04), (wide * 0.26, 0.56, 0.11)), "gold_dim", m)
            put(box((wide * 0.92, 0.62, 0.20), (0, 1.46, 0), 0.94), "rib", m)
            screen(m @ Matrix.Translation((0, 1.47, 0.10)), wide * 0.72, 0.40, chance.choice([8, 10, 11, 14, 5]))
            put(box((wide * 0.94, 0.09, 0.14), (0, 1.96, 0.02), 0.9), "dark", m)
            put(box((wide * 0.60, 0.022, 0.02), (0, 1.96, 0.095)), "cyan", m)
            put(box((wide * 0.90, 0.60, 0.16), (0, 2.42, 0), 0.92), "hull", m)
            for s in (-1, 1):
                bolts([m @ Vector((s * wide * 0.40, z, 0.085)) for z in (0.14, 0.96)], face, 0.012)
            beam((x + wide * 0.5, y - 0.02, -0.5), (x + wide * 0.5, y - 0.02, 3.1), 0.07, 0.14, face)
            put(box((0.022, 0.30, 0.02), (wide * 0.5, 1.30, 0.10)), "gold", m)
        for k in range(5):
            y = 1.5 - 1.05 * k
            beam((wall - side * 0.05, y, -0.5), (wall - side * 0.10, y, 3.1), 0.16, 0.18, (-side, 0, 0))
            m = frame((wall - side * 0.04, y - 0.52, 0), (0, side * 1.0, 0) if side < 0 else (0, 1, 0), (0, 0, 1))
            m = m if (m.to_3x3() @ Vector((0, 0, 1))).x * side < 0 else m @ Matrix.Rotation(math.pi, 4, "Y")
            put(box((0.80, 0.60, 0.12), (0, 1.42, 0.02), 0.95), "rib", m)
            screen(m @ Matrix.Translation((0, 1.42, 0.08)), 0.60, 0.40, chance.choice([1, 2, 9, 12, 13, 15]))
            put(box((0.80, 0.80, 0.14), (0, 0.55, 0), 0.95), "blue", m)
            put(box((0.50, 0.024, 0.02), (0, 1.90, 0.05)), "cyan", m)
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(p) for p in ((-3.4, -6, -0.6), (3.6, -6, -0.6), (3.6, GLASS + 0.1, -0.6), (-3.4, GLASS + 0.1, -0.6))])
    put(bm, "dark", dense=0.4)
    a, b = seen(-1.2, -0.13, 4.4).z + 0.10, 3.15
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(p) for p in ((-3.4, 0.25, a), (3.6, 0.25, a), (3.6, -6.0, b), (-3.4, -6.0, b))])
    put(bm, "hull", dense=0.5)


def overhead():
    """What hangs from the ceiling at the upper edge of the picture: a bridge of pipes with a lamp on it."""
    for (a, b, lamp, where), s in (((seen(-0.55, 0.075, 3.5), seen(0.34, -0.045, 3.5), "cyan", 0.66), 1), ((seen(0.70, -0.045, 3.7), seen(1.60, 0.060, 3.7), "gold", 0.36), -1)):
        along, out, side = beam(a, b, 0.20, 0.20, (0, -1, -0.35), "rib")
        up = side if side.z > 0 else -side
        beam(a + out * 0.10, b + out * 0.10, 0.10, 0.03, out, "blue")
        n = 9
        bolts([a.lerp(b, (k + 0.5) / n) + out * 0.101 + up * 0.078 * q for k in range(n) for q in (-1, 1)], out, 0.008)
        m = frame(a.lerp(b, where) + out * 0.125, along, up)
        put(box((0.24, 0.13, 0.05), (0, 0, 0), 0.9), "dark", m)
        put(box((0.19, 0.040, 0.02), (0, 0, 0.026)), lamp, m)
        for k, (r, name) in enumerate(((0.030, "steel"), (0.024, "dark"), (0.030, "blue"), (0.016, "orange"))):
            p = up * (0.135 + 0.052 * k) + out * 0.02
            put(cable([a + p, a.lerp(b, 0.5) + p, b + p], r, 10, 2), name, smooth=True)
            for q in (0.22, 0.5, 0.78):
                put(rings([(-0.018, r * 1.35), (0.018, r * 1.35)], 10), "steel", Matrix.Translation(a.lerp(b, q) + p) @ along.to_track_quat("Z", "Y").to_matrix().to_4x4(), smooth=True, small=True)


def chair(at, turn, high=1.0):
    """A brown chair, worn where people lean."""
    m = Matrix.Translation(at) @ Matrix.Rotation(math.radians(turn), 4, "Z")

    def cushion(size, where, lean=0.0, round_=0.22):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        bmesh.ops.bevel(bm, geom=bm.edges, offset=round_, segments=3, profile=0.6, affect="EDGES")
        bm.transform(Matrix.Translation(where) @ Matrix.Rotation(math.radians(lean), 4, "X") @ Matrix.Diagonal((*size, 1)))
        put(bm, "leather", m, smooth=True, dense=0.9)

    put(rings([(0, 0.24), (0.03, 0.24), (0.05, 0.05), (0.40, 0.045)], 12), "steel", m, smooth=True)
    cushion((0.46, 0.46, 0.11), (0, 0, 0.46))
    cushion((0.44, 0.10, 0.36 * high), (0, -0.24, 0.72 + 0.03 * high), 8)
    cushion((0.34, 0.09, 0.15), (0, -0.285, 0.99 + 0.16 * (high - 0.8)), 10)
    put(box((0.10, 0.04, 0.55), (0, -0.30, 0.66)), "dark", m @ Matrix.Rotation(0.03, 4, "X"))
    for s in (-1, 1):
        put(box((0.055, 0.30, 0.035), (s * 0.27, -0.02, 0.68), 0.9), "dark", m)
        put(box((0.03, 0.03, 0.20), (s * 0.27, -0.10, 0.58)), "steel", m)


SHAPE = [(0.02, 0.0), (0.0, 0.60), (-0.02, 0.63), (-0.02, 0.665), (0.02, 0.680), (0.34, 0.735), (0.40, 0.750), (0.505, 1.085), (0.53, 1.110), (0.64, 1.110), (0.70, 1.06), (0.70, 0.0)]


def station(at, turn, wide, which, base=0.0, chance=None, scan=False):
    """A desk with a large screen that leans back, keys before it, and lamps: its user sits on the side of -y."""
    m = Matrix.Translation(Vector((at[0], at[1], base))) @ Matrix.Rotation(math.radians(turn), 4, "Z")
    skins = ["hull", "rubber", "dark", "rib", "desk", "rib", "rib", "rib", "blue", "rib", "hull"]
    for (a, b), material in zip(zip(SHAPE, SHAPE[1:]), skins):
        bm = bmesh.new()
        bm.faces.new([bm.verts.new((x, y, z)) for x, (y, z) in ((-wide / 2, a), (wide / 2, a), (wide / 2, b), (-wide / 2, b))])
        put(bm, material, m, smooth=None)
    for s in (-1, 1):
        # a cheek at each end, chunky, with a line of light
        bm = bmesh.new()
        f = bm.faces.new([bm.verts.new((s * wide / 2, y + (0.0 if y > 0.3 else -0.015), z + (0.025 if z > 0.1 else 0))) for y, z in SHAPE])
        solid = bmesh.ops.extrude_face_region(bm, geom=[f])
        bmesh.ops.translate(bm, vec=(s * 0.045, 0, 0), verts=[v for v in solid["geom"] if isinstance(v, bmesh.types.BMVert)])
        put(bm, "rib", m)
        put(box((0.012, 0.012, 0.30), (s * (wide / 2 + 0.022), 0.432, 0.92)), "gold_dim" if s < 0 else "cyan_dim", m @ Matrix.Translation((0, 0.432, 0.92)) @ Matrix.Rotation(math.radians(-17.4), 4, "X") @ Matrix.Translation((0, -0.450, -0.92)))
    up = Vector((0, 0.105, 0.335))
    slope = m.to_3x3().to_4x4()

    def on_screen(x, k, lift=0.0):
        q = frame(Vector((x, 0.40, 0.750)) + up * k, (1, 0, 0), up)
        q.translation = q.translation + q.to_3x3() @ Vector((0, 0, lift))
        return m @ q

    def on_desk(x, k, lift=0.0):
        q = frame(Vector((x, 0.02 + 0.32 * k, 0.680 + 0.055 * k)), (1, 0, 0), (0, 0.32, 0.055))
        q.translation = q.translation + q.to_3x3() @ Vector((0, 0, lift))
        return m @ q

    del slope
    n = len(which)
    each = (wide - 0.06) / n
    for i, cell in enumerate(which):
        x = (i - (n - 1) / 2) * each
        size = min(each - 0.05, 0.42)
        put(box((size + 0.05, 0.31, 0.018), (0, 0, 0.006), 0.97), "dark", on_screen(x, 0.53))
        screen(on_screen(x, 0.55, 0.012), size, 0.255, cell)
        if scan and i == 0:
            scanned.append((on_screen(x, 0.55, 0.012), size, 0.255))
        for k in range(5):
            q = on_screen(x + (k - 2) * 0.024, 0.075, 0.014)
            button(q, 0.013, chance.choice(["gold", "cyan", "gold_dim", "glass", "green"]), 0.005)
            if k == 1:
                blinking.append(q)
    # keys, in the middle of the desk, and lit fields beside them
    put(box((0.30, 0.15, 0.012), (0, 0, 0.003), 0.97), "dark", on_desk(0, 0.46))
    for r in range(4):
        for c in range(10):
            lit = chance.random()
            button(on_desk(0, 0.46, 0.009) @ Matrix.Translation(((c - 4.5) * 0.0285, (r - 1.5) * 0.0320, 0)), 0.0235, "cyan_dim" if lit < 0.10 else "gold_dim" if lit < 0.15 else "white" if lit < 0.42 else "blue", 0.007)
    x = 0.185
    while x < wide / 2 - 0.05:
        for s in (-1, 1):
            kind = chance.choice(["lit", "lit", "lever", "knobs", "gold"])
            if kind in ("lit", "gold"):
                for r in range(4):
                    for c in range(2):
                        q = on_desk(s * (x + 0.036 * c), 0.20 + 0.19 * r, 0.002)
                        button(q, 0.030, chance.choice(["cyan", "cyan_dim", "cyan_dim", "cyan"]) if kind == "lit" else chance.choice(["gold", "gold_dim", "glass"]), 0.006)
                        if chance.random() < 0.12:
                            blinking.append(q)
            elif kind == "lever":
                lever(on_desk(s * (x + 0.02), 0.5), chance, chance.choice(["yellow", "white", "red"]))
            else:
                for r in range(3):
                    knob(on_desk(s * (x + 0.018), 0.22 + 0.27 * r), 0.016)
        x += 0.095
    for k in range(int(wide / 0.07)):
        x = -wide / 2 + 0.05 + 0.07 * k
        put(box((0.040, 0.010, 0.012), (0, 0, 0)), chance.choice(["gold", "gold_dim", "cyan_dim", "glass"]), m @ frame((x, -0.021, 0.648), (1, 0, 0), (0, 0, 1)))
    return m


LEDGE = 1.110  # how high the top of such a desk is


def consoles():
    chance = random.Random(11)
    # the row before the window, a step lower; the ones beside it only on wide screens
    row = [(-2.35, 0.92, 24, (15, 11)), (-1.42, 1.22, 10, (8, 14)), (-0.44, 1.36, 3, (12, 3)), (0.54, 1.36, -3, (11, 9)), (1.52, 1.22, -10, (10, 13)), (2.45, 0.92, -24, (8, 1))]
    for i, (x, y, turn, which) in enumerate(row):
        station((x, y), turn, 0.90, which, -0.47, chance, scan=i in (3, 4))
    for x, y, turn in ((-1.30, 0.52, 14), (-0.02, 0.62, -22), (1.33, 0.40, -26), (2.10, 0.30, 12), (-2.05, 0.35, 30)):
        chair((x, y, -0.50), turn, 1.15)
    # one nearer on each side, turned to the seat
    global DESK
    DESK = station((-0.77, -0.62), 15, 0.84, (9, 11), 0.075, chance, scan=True)
    station((1.95, -0.75), -27, 0.90, (13, 12), 0.0, chance)
    chair((-1.35, -1.55, 0.0), 40, 1.0)
    chair((1.55, -1.45, 0.0), -35, 1.0)


def table():
    """The round table the holograms stand on."""
    at = Matrix.Translation(TABLE) @ Matrix.Scale(LARGE, 4) @ Matrix.Translation((0, 0, -1))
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


def seat():
    """The edge of one's own desk, at the lower edge of the picture."""
    chance = random.Random(41)
    m = Matrix.Translation((0.12, -2.98, 1.06)) @ Matrix.Rotation(math.radians(9), 4, "Z")
    low, high = Vector((0, -0.42, -0.06)), Vector((0, 0.42, 0.11))
    plate([m @ Vector(p) for p in ((-0.85, *low.yz), (0.95, *low.yz), (0.95, *high.yz), (-0.85, *high.yz))], 0.05, "desk")
    plate([m @ Vector(p) for p in ((0.95, 0.44, 0.10), (-0.85, 0.44, 0.10), (-0.85, 0.52, -0.6), (0.95, 0.52, -0.6))], 0.04, "hull")
    beam(m @ Vector((-0.87, 0.43, 0.115)), m @ Vector((0.97, 0.43, 0.115)), 0.06, 0.05, (0, 0, 1), "rib")

    def on_it(x, k, lift=0.0):
        q = frame(low.lerp(high, k) + Vector((x, 0, 0)), (1, 0, 0), high - low)
        q.translation = q.translation + q.to_3x3() @ Vector((0, 0, lift))
        return m @ q

    screen(on_it(-0.12, 0.58), 0.42, 0.30, 11)
    screen(on_it(0.50, 0.66), 0.34, 0.24, 9)
    for i in range(4):
        lever(on_it(-0.62 + 0.055 * i, 0.72), chance, ["yellow", "white", "red", "white"][i])
    for r in range(3):
        for c in range(6):
            button(on_it(-0.66 + 0.042 * c, 0.34 + 0.055 * r), 0.034, chance.choice(["cyan_dim", "cyan", "gold_dim", "gold", "white", "blue"]))
            button(on_it(0.38 + 0.042 * c, 0.26 + 0.055 * r), 0.034, chance.choice(["cyan_dim", "white", "gold_dim", "blue", "blue"]))
    # a heavy cheek on its right side
    put(box((0.16, 0.80, 0.26), (0.80, 0.02, 0.08), 0.8), "rib", m)
    put(box((0.10, 0.62, 0.05), (0.80, 0.02, 0.22), 0.9), "leather", m)
    put(box((0.012, 0.60, 0.012), (0.715, 0.02, 0.15)), "gold", m)


def ours(name, at, only=None, dense=1.3):
    """One of the game's own models, as it is at first, set down in the room. `only`: just this one of its meshes."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    new = [o for o in bpy.data.objects if o not in before]
    bpy.context.view_layer.update()

    def later(o):
        while o:
            if any(w in o.name for w in ("level_", "form_", "path_", "end_")) or o.name.startswith("Icosphere"):
                return True
            o = o.parent
        return False

    for o in new:
        if o.type != "MESH" or later(o) or (only and o.name.split(".")[0] != only):
            continue
        mesh = o.data.copy()
        mesh.transform(at @ o.matrix_world)
        for i, layer in enumerate(list(mesh.uv_layers)):
            layer.name = "ours" if i == 0 else f"spare_{i}"
        for m in mesh.materials:
            # (their pictures have to find their own places again when all is one mesh)
            n, l = m.node_tree.nodes, m.node_tree.links
            for t in [t for t in n if t.type in ("TEX_IMAGE", "NORMAL_MAP")]:
                if t.type == "NORMAL_MAP":
                    t.uv_map = "ours"
                elif not t.inputs[0].links:
                    where = n.new("ShaderNodeUVMap")
                    where.uv_map = "ours"
                    l.new(where.outputs[0], t.inputs[0])
                else:
                    for q in n:
                        if q.type == "UVMAP":
                            q.uv_map = "ours"
        k = len(mesh.polygons)
        mesh.attributes.new("dense", "FLOAT", "FACE").data.foreach_set("value", [dense] * k)
        mesh.attributes.new("only", "INT", "FACE").data.foreach_set("value", [("room", "only_station", "only_ship").index(now["group"])] * k)
        now["piece"] += 1
        mesh.attributes.new("small", "INT", "FACE").data.foreach_set("value", [now["piece"]] * k)
        q = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(q)
        pieces.append(q)
    for o in new:
        bpy.data.objects.remove(o)


def crystal(at, high, seed):
    """Ember as it grows on the moon: five-sided splinters that glow."""
    chance = random.Random(seed)
    for i in range(5):
        a, lean = 2.4 * i, 0.0 if i == 0 else chance.uniform(0.3, 0.65)
        tall = high * (1.0 if i == 0 else chance.uniform(0.40, 0.70))
        m = at @ Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((0.0 if i == 0 else high * 0.16, 0, 0)) @ Matrix.Rotation(lean, 4, "Y")
        put(rings([(-0.004, tall * 0.13), (tall * 0.66, tall * 0.17), (tall, 0.001)], 5), "crystal", m, small=True)


def things():
    """What lies about: on a desk a drone in its cradle and the empty husk of a crawler, on the table's rim a mine that
    holds down papers, and a piece of ember."""
    top = DESK @ Matrix.Translation((0, 0.585, LEDGE + 0.002))
    m = top @ Matrix.Translation((0.285, 0, 0))
    put(rings([(0, 0.075), (0.012, 0.075), (0.020, 0.060)], 8), "dark", m)
    put(rings([(0.020, 0.052), (0.026, 0.052)], 24), "cyan", m)
    for s in (-1, 1):
        put(cable([(s * 0.045, 0, 0.012), (s * 0.075, 0, 0.045), (s * 0.060, 0, 0.078)], 0.007, 8, 4), "steel", m, smooth=True)
    ours("drone", m @ Matrix.Translation((0, 0, 0.082)) @ Matrix.Rotation(math.radians(205), 4, "Z") @ Matrix.Rotation(math.radians(-10), 4, "X") @ Matrix.Scale(0.86, 4))
    ours("shells", top @ Matrix.Translation((-0.13, 0.0, 0.0)) @ Matrix.Rotation(math.radians(150), 4, "Z") @ Matrix.Scale(0.36, 4), "crawler")

    def on_rim(turn, r=0.462):
        return Matrix.Translation(TABLE + Vector((0, 0, -0.003))) @ Matrix.Rotation(math.radians(turn), 4, "Z") @ Matrix.Translation((0, r * LARGE, 0))

    m = on_rim(142)
    for i, (turn, x) in enumerate(((14, 0.0), (-9, 0.012), (31, -0.006))):
        put(box((0.115, 0.080, 0.0008), (x, 0, 0.001 + 0.0012 * i)), "paper", m @ Matrix.Rotation(math.radians(turn), 4, "Z"), dense=1.5)
    for i in range(4):
        put(box((0.070 - 0.012 * (i % 2), 0.0022, 0.0004), (-0.012, 0.028 - 0.010 * i, 0.0046)), "ink", m @ Matrix.Rotation(math.radians(31), 4, "Z"), small=True)
    ours("mine", m @ Matrix.Translation((0.012, -0.004, 0.0045)) @ Matrix.Scale(0.52, 4))
    crystal(on_rim(-140, 0.455), 0.105, 4)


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
    """What there is only in the station: the projector Tally appears in, a mug with its count, a plant, a note."""
    now["group"] = "only_station"
    at = Matrix.Translation((PROJECTOR.x, PROJECTOR.y, PROJECTOR.z - 1.0)) @ Matrix.Rotation(math.radians(22.5), 4, "Z")
    put(rings([(-1.2, 0.26), (-0.12, 0.26), (-0.08, 0.17), (0.66, 0.17), (0.80, 0.215), (0.835, 0.236)], 8), "hull", at)
    put(rings([(0.835, 0.236), (0.850, 0.252), (0.955, 0.252), (0.985, 0.236)], 8), "rib", at)
    bm = bmesh.new()
    rows = [[bm.verts.new((r * math.cos(math.pi * i / 4), r * math.sin(math.pi * i / 4), z)) for i in range(8)] for z, r in ((0.985, 0.236), (0.994, 0.222), (0.994, 0.190), (0.982, 0.182), (0.982, 0.160))]
    for a, b in zip(rows, rows[1:]):
        for i in range(8):
            bm.faces.new((a[i], a[(i + 1) % 8], b[(i + 1) % 8], b[i]))
    put(bm, "rib", at, dense=1.5)
    put(rings([(0.960, 0.168), (0.984, 0.168)], 48), "glass", at, dense=1.3)
    for r, wide, material in ((0.160, 0.006, "cyan"), (0.112, 0.003, "cyan_dim"), (0.060, 0.005, "cyan")):
        put(rings([(0.983, r + wide), (0.9865, r + wide)], 48), material, at)
        put(rings([(0.984, r), (0.9872, r)], 48), "glass", at)
    for i in range(8):
        face = Matrix.Translation(PROJECTOR) @ Matrix.Rotation(math.radians(45 * i), 4, "Z")
        m = face @ frame((0, -0.2335, -0.098), (1, 0, 0), (0, 0, 1))
        put(box((0.165, 0.074, 0.010), (0, 0, 0), 0.95), "dark", m)
        if i % 2 == 0:
            screen(m @ Matrix.Translation((-0.020, 0, 0.004)), 0.092, 0.050, 15 if i else 9)
            for k in range(3):
                button(m @ Matrix.Translation((0.050, -0.020 + 0.020 * k, 0.005)), 0.015, ("gold", "gold_dim", "cyan")[k])
        else:
            for k in range(8):
                button(m @ Matrix.Translation((-0.058 + 0.0165 * k, 0.016 - 0.032 * (k % 2), 0.005)), 0.013, ("gold", "gold_dim", "cyan_dim", "glass")[k % 4])
        put(box((0.12, 0.006, 0.010), (0, 0.050, -0.004)), "cyan_dim", m)
        bolts([face @ Vector((s * 0.080, -0.207, 0.0)) for s in (-1, 1)], (0, 0, 1), 0.008)
        put(box((0.030, 0.012, 0.036), (0, -0.171, -0.012)), "steel", face, small=True)
    top = DESK @ Matrix.Translation((0, 0.585, LEDGE + 0.002))
    mug(top @ Matrix.Translation((0.075, -0.02, 0)) @ Matrix.Rotation(math.radians(-40), 4, "Z") @ Matrix.Scale(0.95, 4), True)
    plant(Matrix.Translation((0.175, 1.955, LEDGE - 0.47)) @ Matrix.Scale(0.95, 4))
    note(DESK @ Matrix.Translation((0.350, 0.485, 1.030)) @ Matrix.Rotation(math.radians(72), 4, "X"), ["4012", "+ 1"], 0.10)
    now["group"] = "room"


def of_the_ship():
    """What there is only on the bridge of the Long Patience: its bell, and a picture somebody drew."""
    now["group"] = "only_ship"
    at = Matrix.Translation(seen(0.60, 0.145, 3.9)) @ Matrix.Scale(1.0, 4)
    put(rings([(0.0, 0.088), (0.006, 0.090), (0.02, 0.078), (0.07, 0.056), (0.12, 0.046), (0.135, 0.030), (0.142, 0.010)], 24), "brass", at, smooth=True, dense=1.4)
    put(rings([(-0.022, 0.006), (-0.012, 0.014), (0.0, 0.014), (0.01, 0.006)], 10), "steel", at, smooth=True)
    put(cable([(0, 0, 0.140), (0, 0, 0.30), (0.01, 0.05, 0.62), (0.03, 0.1, 0.95)], 0.006, 8, 5), "rubber", at, smooth=True)
    top = DESK @ Matrix.Translation((0, 0.585, LEDGE + 0.002))
    mug(top @ Matrix.Translation((0.075, -0.02, 0)) @ Matrix.Rotation(math.radians(-40), 4, "Z"), False, "steel")
    note(DESK @ Matrix.Translation((0.350, 0.485, 1.030)) @ Matrix.Rotation(math.radians(72), 4, "X"), ["DAD", "WAKE US"], -0.08)
    put(rings([(0.0, 0.050), (0.20, 0.050), (0.215, 0.038), (0.26, 0.036)], 16), "red", Matrix.Translation((0.175, 1.955, LEDGE - 0.47)), smooth=True)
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

    # through the window: the sky, the giant's pale light from high on the left, and the glow of the moon from below
    sky = area((0.2, 5.0, 3.6), (0, -2, 0.8), 5.0, (0.30, 0.36, 1.0), 120)
    sky.visible_glossy = False  # (or the desks shine like water)
    pale = area((1.4, 6.5, 4.4), (-0.4, -1.6, 0.8), 1.2, (1.0, 0.82, 0.70), 130, 60)
    pale.visible_glossy = False
    area((0.4, 3.2, -0.6), (0, -0.6, 1.6), 2.6, (0.70, 0.34, 1.0), 60)
    # lamps in the ceiling: cool ones over the desks, warm ones at the sides
    area((-1.35, 0.2, 2.75), (-1.0, -0.2, 0.9), 0.35, (0.45, 0.80, 1.0), 20, 110)
    area((1.9, 1.2, 2.75), (1.6, 0.8, 0.7), 0.35, (0.45, 0.80, 1.0), 9, 110)
    area((-1.9, -1.4, 2.5), (-1.2, 0.6, 1.0), 0.25, (1.0, 0.58, 0.26), 16, 120)
    area((2.1, -0.8, 2.5), (1.4, 0.8, 0.7), 0.25, (1.0, 0.58, 0.26), 11, 120)
    # from behind the seat, so that what faces one is not black
    area((-0.6, -5.8, 2.9), (0.0, 0.2, 0.9), 1.8, (0.36, 0.56, 1.0), 52)
    area((1.6, -5.2, 2.8), (0.3, 1.0, 1.0), 0.8, (1.0, 0.78, 0.55), 12)
    # the light of the holo table and of the projector on what is about them
    area(TABLE + Vector((0, 0, 0.03)), TABLE + Vector((0, 0, 2)), 0.55, (0.25, 0.80, 1.0), 7)
    area(PROJECTOR + Vector((0, 0, 0.42)), PROJECTOR, 0.32, (0.25, 0.80, 1.0), 5)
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
    eyes = [(p + Vector(d), 0) for p in (EYE, NEAR) for d in ((0, 0, 0), (0.28, 0, 0), (-0.28, 0, 0), (0, 0, 0.2), (0, 0.25, -0.15))]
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
                if d.y <= 0.15 or abs(d.x) > d.y * 0.90 or not -0.85 < d.z / d.y < 0.24:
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


def outside():
    """The view, on one large curved surface, and what moves in it."""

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
    curved("sky", steps, [view.LOW + 0.05, -20, -15, -11, -7, -3, 1, 5, 10, view.HIGH - 0.05], lambda e: 80)

    # shots that are fired out there, over those that are painted: a flash at the muzzle, one where it strikes, the line
    def seen_at(p):
        return p.normalized() * 76

    for n in range(len(view.SHOTS)):
        a, b, colour, _ = view.shot_line(n)
        a, b = seen_at(a + (b - a).normalized() * 0.42), seen_at(b)
        middle = (a + b) / 2
        ink = Ink()
        bright = [0.45 + 0.55 * c for c in colour]
        ink.line([a - middle, b - middle], 0.050, bright, sides=4)
        shine = Ink()
        for p, size in ((a, 0.55), (b, 0.80)):
            out = p.normalized()
            u = out.cross(Vector((0, 0, 1))).normalized()
            w = u.cross(out)
            rim = [p - middle + (u * math.cos(2 * math.pi * i / 16) + w * math.sin(2 * math.pi * i / 16)) * size * (1.0 if i % 4 else 1.7) for i in range(16)]
            shine.add([p - middle, *rim], [(*bright, 0.95)] + [(*colour, 0.0)] * 16, [(0, 1 + i, 1 + (i + 1) % 16) for i in range(16)])
        rate, shift = (5, 4, 7, 6, 3)[n % 5], n * 0.23

        def fires(t, rate=rate, shift=shift):
            k = (t * rate + shift) % 1
            return {"size": (1, 1, 1) if k < 0.07 or 0.12 < k < 0.16 else (0.0001,) * 3}

        moves(ink.object(f"shot_{n}", "glow", None, EYE + middle), fires, sharp=True)
        moves(shine.object(f"shot_shine_{n}", "veil", None, EYE + middle), fires, sharp=True)

    # the volcano breathes, and sparks go up from it
    p, up = view.standing(*view.VOLCANO)
    top = seen_at(p + up * 2.5)
    glow = Ink()
    out = top.normalized()
    u = out.cross(Vector((0, 0, 1))).normalized()
    w = u.cross(out)
    glow.add([Vector(), *[(u * math.cos(2 * math.pi * i / 24) * 1.5 + w * math.sin(2 * math.pi * i / 24) * 1.2) for i in range(24)]], [(1.0, 0.36, 0.08, 0.55)] + [(1.0, 0.16, 0.02, 0.0)] * 24, [(0, 1 + i, 1 + (i + 1) % 24) for i in range(24)])
    moves(glow.object("volcano_glow", "veil", None, EYE + top), lambda t: {"size": (0.85 + 0.15 * wave(t, 2) + 0.05 * wave(t, 5),) * 3})
    chance = random.Random(3)
    for n in range(3):
        sparks = Ink()
        for _ in range(7):
            a, r = chance.uniform(0, 6.28), chance.uniform(0.0, 0.5)
            c = u * r * math.cos(a) + w * r * math.sin(a)
            sparks.line([c, c + w * 0.09], 0.028, (1.0, 0.55, 0.16), sides=3)
        moves(sparks.object(f"sparks_{n}", "glow", None, EYE + top), lambda t, n=n: {"at": tuple(w * (2.6 * ((t * 3 + n / 3) % 1)) + u * 0.7 * ((t * 3 + n / 3) % 1) ** 2), "size": (max(0.001, 1 - ((t * 3 + n / 3) % 1)),) * 3}, sharp=True)


def alive():
    """The small things that move in the room itself."""
    cyan, gold, white, red = linear("35d2ff"), linear("ffb43c"), linear("e8fbff"), linear("ff4a2c")
    turning = Ink()
    for i in range(6):
        a = math.radians(60 * i)
        turning.line([(0.322 * LARGE * math.sin(a + k * 0.09), 0.322 * LARGE * math.cos(a + k * 0.09), 0) for k in range(7)], 0.0024, white if i % 2 else cyan, fade=lambda k: 0.35 + 0.65 * k)
    moves(turning.object("table_ring", "glow", None, TABLE + Vector((0, 0, -0.006))), lambda t: {"turn": -2 * math.pi * t})
    ring = Ink()
    ring.ring(0.0, 0.345 * LARGE, 0, cyan, 0.34, 0.07, 48)
    moves(ring.object("table_light", "veil", None, TABLE + Vector((0, 0, -0.009))), lambda t: {"size": (1.0 + 0.02 * wave(t, 3), 1.0 + 0.02 * wave(t, 3), 1)})
    # lights that come and go, three bundles
    chance = random.Random(9)
    for n in range(3):
        ink = Ink()
        for m in blinking[n::3]:
            s = 0.0075
            c = chance.choice([cyan, gold, gold, red if n == 2 else cyan])
            ink.add([m @ Vector(p) for p in ((-s, -s, 0.0075), (s, -s, 0.0075), (s, s, 0.0075), (-s, s, 0.0075))], [(*c, 1)] * 4, [(0, 1, 2, 3)])
        rate = (12, 7, 18)[n]
        moves(ink.object(f"blink_{n}", "glow", None), lambda t, rate=rate, n=n: {"size": (1, 1, 1) if (t * rate + n * 0.3) % 1 < (0.5, 0.7, 0.2)[n] else (0.0001,) * 3}, sharp=True)
    # a line that runs over some of the screens
    for n, (m, wide, high) in enumerate(scanned):
        hand = Ink()
        h, c = high / 2 * 0.94, gold if n % 2 else cyan
        hand.add([(-0.0015, -h, 0), (0.0015, -h, 0), (0.0015, h, 0), (-0.0015, h, 0), (-0.030, -h, 0), (-0.030, h, 0)], [(*c, 0.45)] * 4 + [(*c, 0.0)] * 2, [(0, 1, 2, 3), (4, 0, 3, 5)])
        turn = empty(f"scan_{n}", m @ Matrix.Translation((0, 0, 0.010)))
        rate = (3, 6, 4, 5)[n % 4]
        moves(hand.object(f"scan_line_{n}", "veil", turn), lambda t, rate=rate, wide=wide: {"at": (-wide / 2 + 0.03 + (wide - 0.03) * (t * rate % 1), 0, 0), "size": (1, 1, 1) if t * rate % 1 < 0.96 else (0.001, 1, 1)}, sharp=True)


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
    walls()
    overhead()
    consoles()
    table()
    seat()
    things()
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
        if o.type in ("LIGHT", "CAMERA") or o is unseen:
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
    outside()
    alive()
    for name, build in ALL.items():
        root = empty(name, TABLE)
        build(root, moves)
        root.scale = (HOLO,) * 3

    def camera_point(name, at, down, left=0.0):
        # (in the exported file it looks along its -z with +y up, as a camera of the game does)
        turned = Matrix.Rotation(math.radians(left), 3, "Z") @ looking(at, down).to_3x3()
        forward, up = turned @ Vector((0, 0, -1)), turned @ Vector((0, 1, 0))
        m = Matrix((forward.cross(up), forward, up)).transposed().to_4x4()
        m.translation = at
        empty(name, m)

    camera_point("camera", EYE, DOWN)
    camera_point("camera_near", NEAR, NEAR_DOWN, NEAR_LEFT)
    back = Matrix.Rotation(math.pi + math.radians(3.5), 4, "Z")
    empty("stand", Matrix.Translation(STAND) @ back)
    empty("tally", Matrix.Translation(STAND) @ back)
    bench = empty("bench", TABLE)
    bench.scale = (0.62,) * 3
    empty("fx_0", TABLE + Vector((-0.30, -0.12, 0.06)))
    empty("fx_1", TABLE + Vector((0.30, -0.12, 0.06)))
    lamps = (((0.75, -3.25, 2.60), (1.0, 0.92, 0.84), 150.0), ((0.44, 0.15, 1.05), (0.25, 0.80, 1.0), 26.0), ((-1.25, -0.35, 2.30), (0.62, 0.55, 1.0), 190.0))
    for i, (at, colour, power) in enumerate(lamps):
        empty(f"lamp_{i}", Vector(at), r=colour[0], g=colour[1], b=colour[2], power=power)
    scene.frame_start, scene.frame_end = 0, SECONDS * RATE
    out = ROOT / "assets/models/room_command.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_jpeg_quality=86, export_image_quality=86, export_animation_mode="NLA_TRACKS", export_optimize_animation_size=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_extras=True, export_apply=False)
    finish(out)


main()
