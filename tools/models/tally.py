"""Tally, the station's computer: an abacus that looks at you, made of light, over its projector.

Tally counts, so it is a smooth pebble with a face plate, and across that four wires. On one sit two large beads that are
its eyes, on the lowest five small ones that are its mouth; on the two others it counts. Three thin rings with more
beads go round it.

Origin on the floor below it, facing +y, its middle 1.655 high. One skeleton and two meshes: `tally_face` (the pebble and
what is on its wires), which alone has the shape keys `open wide round smile blink brows sad`, and `tally` (rings and the
beam). All of it is of one material, `voice`: greys in one picture and in the colours of the corners, which the game draws
as a hologram in the colour of whoever speaks. Nothing is drawn inside or behind it, as one would see that too.
"""
import json
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import numpy as np
from command_holo import ease, linear, wave
from kit import ROOT
from mathutils import Matrix, Vector

RATE, SIZE = 24, 2048
KEYS = ("open", "wide", "round", "smile", "blink", "brows", "sad")
VOICE = linear("35d0ff")  # its own colour, for whoever does not draw holograms
CENTRE, FLOOR = Vector((0, 0.02, 1.655)), 1.19  # the middle of the head, and the lens the beam comes from
NECK = Vector((0, 0.0, 1.55))  # what it turns about
LIT = np.array((-0.592, 0.543, 0.592))  # where the hologram's light comes from: what faces it is brightest


def soft(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)


def unit(v):
    return v / np.maximum(1e-9, np.linalg.norm(v, axis=-1, keepdims=True))


# ── the picture ──


class Picture:
    """What is drawn on the pebble, as seen from the front: x metres to its left, z up."""

    WIDE = 0.152  # to each side
    FROM = -0.158  # the lower edge. Below WHITE it is white, for what has its tone from its corners alone
    WHITE = -0.146
    BODY, PLATE = 0.42, 0.40

    def __init__(self):
        self.x = np.linspace(-self.WIDE, self.WIDE, SIZE, dtype=np.float32)
        self.z = np.linspace(self.FROM, self.FROM + 2 * self.WIDE, SIZE, dtype=np.float32)
        self.a = np.full((SIZE, SIZE), self.BODY, np.float32)
        x, z = np.meshgrid(self.x, self.z)
        self.a[inside(x, z) < 1] = self.PLATE
        self.a[self.z < self.WHITE] = 1.0

    def uv(self, x, z):
        return np.stack([0.5 + 0.5 * x / self.WIDE, (z - self.FROM) / (2 * self.WIDE)], axis=1)

    def line(self, points, wide, tone, both=True):
        for way in (points, [(-x, z) for x, z in points]) if both else (points,):
            for a, b in zip(way, way[1:]):
                far = wide + 0.001
                i0, i1 = np.searchsorted(self.x, (min(a[0], b[0]) - far, max(a[0], b[0]) + far))
                j0, j1 = np.searchsorted(self.z, (min(a[1], b[1]) - far, max(a[1], b[1]) + far))
                x, z = np.meshgrid(self.x[i0:i1], self.z[j0:j1])
                dx, dz = b[0] - a[0], b[1] - a[1]
                k = np.clip(((x - a[0]) * dx + (z - a[1]) * dz) / max(1e-12, dx * dx + dz * dz), 0, 1)
                t = np.clip(0.5 - (np.hypot(x - a[0] - k * dx, z - a[1] - k * dz) - wide) / 0.0002, 0, 1)
                self.a[j0:j1, i0:i1] += (tone - self.a[j0:j1, i0:i1]) * t

    def ring(self, x, z, r, wide, tone, corners=24, turn=0.0):
        self.line([(x + r * math.cos(turn + 2 * math.pi * i / corners), z + r * math.sin(turn + 2 * math.pi * i / corners)) for i in range(corners + 1)], wide, tone, both=bool(x))


def drawn():
    p = Picture()
    # deep in the plate, behind the wires, hexagons as those of the moon it watches over: faint, fainter at the edge
    s = 0.0165
    for r in range(-4, 5):
        for q in range(-8, 9):
            x, z = s * (q + (r % 2) / 2), s * 0.866 * r
            if (k := float(inside(x, z))) < 0.86:
                p.ring(x, z, s / 1.732 * 0.93, 0.00030, p.PLATE + 0.34 * (1 - k**3) + (0.20 if (q * 7 + r * 5) % 11 == 0 else 0), 6, math.pi / 6)
    # on the pebble a circuit that comes from a hexagon on its brow
    y = 0.1000
    p.ring(0, y, 0.0078, 0.0008, 0.95, 6, 0)
    p.ring(0, y, 0.0030, 0.0010, 0.95, 12)
    for way in ([(0.0078, y), (0.030, y), (0.038, y + 0.006), (0.060, y + 0.006)], [(0.0045, y + 0.0062), (0.010, y + 0.0125), (0.034, y + 0.0125)], [(0.0045, y - 0.0062), (0.010, y - 0.0085), (0.052, y - 0.0085), (0.066, y - 0.0025), (0.082, y - 0.0025)]):
        p.line(way, 0.00050, 0.80)
        p.ring(way[-1][0] + 0.0021, way[-1][1], 0.0021, 0.00050, 0.90, 12)
    for way in ([(0.121, 0.040), (0.121, 0.018), (0.127, 0.010), (0.127, -0.020)], [(0.118, -0.034), (0.118, -0.050), (0.108, -0.064)]):
        p.line(way, 0.00050, 0.75)
        p.ring(way[-1][0], way[-1][1] - 0.0021, 0.0021, 0.00050, 0.85, 12)
    # and below its mouth what it is called after: four strokes, and the fifth across
    for i in range(4):
        p.line([(-0.0080 + 0.0042 * i, -0.0935), (-0.0076 + 0.0042 * i, -0.1035)], 0.00060, 0.90, both=False)
    p.line([(-0.0105, -0.1020), (0.0076, -0.0952)], 0.00060, 0.90, both=False)
    return p


# ── the pebble ──
# From here to the rings everything is measured from the middle of the head.

PLANES = [((0, 1, 0.06), 0.092), ((0, 0.62, 0.78), 0.118), ((0, 0, 1), 0.124), ((1, 0, 0), 0.142), ((-1, 0, 0), 0.142), ((0, 0.62, -0.78), 0.118), ((0, 0, -1), 0.122), ((0, -1, 0), 0.10)]
PLANES += [((s * x, y, z), c) for s in (-1, 1) for x, y, z, c in ((0.75, 0.66, 0.1, 0.118), (0.70, 0.2, 0.70, 0.138), (0.70, 0.2, -0.70, 0.136))]
FACING, FAR, ROUND = unit(np.array([n for n, _ in PLANES], float)), np.array([c for _, c in PLANES]), 6
LONG, HIGH, SQUARE = 0.104, 0.080, 3.4  # half the size of the plate, and how square it is
DEEP, WIRE = 0.027, 0.0065  # how far its floor lies back, and how far the wires do


def size(v):
    """How far out a place is: 1 on the surface of the pebble, which is cut by planes with soft edges."""
    return (np.maximum(0, v @ FACING.T / FAR) ** ROUND).sum(axis=1) ** (1 / ROUND)


def front(x, z, back=0.0):
    """The place on the front of the pebble, or so far behind that."""
    x, z = np.broadcast_arrays(np.asarray(x, float), np.asarray(z, float))
    low, high = np.zeros(x.shape), np.full(x.shape, 0.4)
    for _ in range(26):
        y = (low + high) / 2
        within = size(np.stack([x, y, z], axis=1)) < 1
        low, high = np.where(within, y, low), np.where(within, high, y)
    return np.stack([x, low - back, z], axis=1)


def inside(x, z):
    """Where one is on the plate: 0 in its middle, 1 at its edge."""
    return ((np.abs(x) / LONG) ** SQUARE + (np.abs(z) / HIGH) ** SQUARE) ** (1 / SQUARE)


def edge(a, k=1.0):
    e = 2 / SQUARE
    return LONG * k * np.sign(np.cos(a)) * np.abs(np.cos(a)) ** e, HIGH * k * np.sign(np.sin(a)) * np.abs(np.sin(a)) ** e


def pebble(face, picture):
    n = 88
    a = 2 * np.pi * (np.arange(n) + 0.5) / n
    band = lambda j: [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for i in range(n)]

    def lay(rows, tones, turned=None):
        v, t = np.concatenate(rows), np.repeat(tones, n)
        face.add(v, [q for j in range(len(rows) - 1) for q in band(j)], t, "head", picture.uv(v[:, 0], v[:, 2]), normal=turned)

    # the floor of the plate looks away from the light, so that it is dark but hides what is behind it; it is a bowl
    lay([front(*edge(a, k), DEEP * (1 - 0.35 * k**4)) for k in (0.985, 0.8, 0.5, 0.2, 0.001)][::-1], [1.0, 1.0, 1.0, 1.0, 1.05], (0.50, 0.80, -0.33))
    lay([front(*edge(a, 0.985), DEEP * 0.65), front(*edge(a, 1.0), DEEP * 0.25), front(*edge(a, 1.008), 0.0)], [1.0, 1.25, 1.6])
    # a lip, and from there round to the back, where it fades away
    first = front(*edge(a, 1.075), 0.0)
    rows, tones = [front(*edge(a, 1.008), 0.0), front(*edge(a, 1.035), -0.0025), first], [1.35, 1.15, 1.0]
    start, way = np.arccos(unit(first)[:, 1]), np.arctan2(first[:, 2], first[:, 0])
    for k in np.linspace(0, 1, 13)[1:]:
        b = start + (np.radians(114) - start) * k
        d = np.stack([np.sin(b) * np.cos(way), np.cos(b), np.sin(b) * np.sin(way)], axis=1)
        v = d / size(d)[:, None]
        rows.append(v)
        tones.append(1.0)
    v = np.concatenate(rows)
    n_rows = len(rows)
    t = np.repeat(tones, n) * soft(-0.056, -0.022, v[:, 1])
    face.add(v, [q for j in range(n_rows - 1) for q in band(j)], t, "head", picture.uv(v[:, 0], v[:, 2]))
    # light in the groove of the lip
    face.tube(front(*edge(a, 1.004), -0.0010), 0.0011, 1.0, "head", 4, closed=True, normal=LIT)


# ── what is on its wires ──

ROWS = (0.047, 0.016, -0.015, -0.046)  # how high the wires are: to count, the eyes, to count, the mouth
EYE = 0.045  # how far to the side an eye is
BEADS = {0: 4, 2: 3}  # how many there are to count, on which wire
END, STEP = 0.0905, 0.0112  # where the outermost lies, and how far apart they are when pushed together
MOUTH = (-1.0, -0.5, 0.0, 0.5, 1.0)


def on_wire(x, z, out=0.0):
    return front(x, z, WIRE - out)


def bead(face, at, r, bone, shifts=None, tone=1.0, flat=1.0, around=12, rows=7):
    """A bead with a wire through it from the left to the right: its front half and a little more, as nobody sees the
    rest. Brighter in its middle, and in that a light."""
    wide, high = r if isinstance(r, tuple) else (r * 0.80, r)
    b = np.radians(np.linspace(0, 118, rows + 1))[1:]
    w = 2 * np.pi * np.arange(around) / around
    d = np.concatenate([[(0, 1, 0)], *(np.stack([np.sin(q) * np.cos(w), np.full(around, np.cos(q)), np.sin(q) * np.sin(w)], axis=1) for q in b)])
    v = np.asarray(at) + d * (wide, high * flat, high)
    f = [(0, 1 + (i + 1) % around, 1 + i) for i in range(around)]
    f += [(1 + j * around + i, 1 + j * around + (i + 1) % around, 1 + (j + 1) * around + (i + 1) % around, 1 + (j + 1) * around + i) for j in range(rows - 1) for i in range(around)]
    n = unit(unit(d / (wide, high * flat, high)) * 0.75 + LIT * 0.55)
    face.add(v, f, tone * (0.50 + 0.38 * np.maximum(0, d[:, 1]) ** 2), bone, shifts={k: np.broadcast_to(s, v.shape) for k, s in (shifts or {}).items()}, normal=n)
    core = np.concatenate([[(0, 0, 0)], *(np.stack([np.cos(w) * q, np.zeros(around), np.sin(w) * q], axis=1) for q in (0.36, 0.74))])
    v = np.asarray(at) + core * (wide, 1, high) + (0, high * flat + 0.0008, 0)
    g = [(0, 1 + (i + 1) % around, 1 + i) for i in range(around)] + [(1 + i, 1 + (i + 1) % around, 1 + around + (i + 1) % around, 1 + around + i) for i in range(around)]
    face.add(v, g, tone * np.array([1.0] * (1 + around) + [0.0] * around), bone, shifts={k: np.broadcast_to(s, v.shape) for k, s in (shifts or {}).items()}, normal=LIT)


def mouth(u, key=None):
    """How the row of beads that is its mouth lies, u from -1 to 1: at rest in a slight curve."""
    x, z = 0.0350 * u, 0.0045 * (u**2 - 0.45)
    if key == "open":  # they hop, each the other way than its neighbour
        z = z + 0.0120 * np.cos(2 * np.pi * u) * np.clip(1.6 - np.abs(u), 0, 1) * (1 - 0.30 * u**2) - 0.0015
    elif key == "wide":  # they spread
        x, z = x * 1.42, z + 0.0035 * u**2
    elif key == "round":  # they gather in a ring
        at = [-1.0, -0.5, 0.0, 0.5, 1.0]
        x = 0.0145 * np.interp(u, at, (-0.95, -0.59, 0.0, 0.59, 0.95))
        z = 0.0145 * np.interp(u, at, (0.31, -0.81, 1.0, -0.81, 0.31)) - 0.001
    elif key == "smile":
        x, z = x * 1.10, 0.0155 * (u**2 - 0.50)
    elif key == "sad":
        x, z = x * 0.92, -0.0095 * (u**2 - 0.35)
    return x, z


def eye(side):
    """The form of an eye bead, and what the keys make of it."""

    def plan(a, k, key=None):
        u = 2 * a - 1
        wide, z0 = 0.0190, 0.0
        h = 0.0205 * (1 - np.abs(u) ** 2.5) ** (1 / 2.5)
        up, low, thick = h, -h, 1.0
        if key == "brows":
            up, low = h * 1.22, -h * 1.08
        elif key == "blink":
            up, low, wide, thick = h * 0.13, -h * 0.13, 0.0205, 0.45
        elif key == "smile":
            top = 0.0185 * (1 - np.abs(u) ** 2.2)
            up, low, thick = top + 0.0010, top - 0.0135 * (1 - np.abs(u) ** 4) - 0.0010, 0.70
            z0, wide = -0.005, 0.0215
        elif key == "sad":
            up, low, z0 = h * 0.66 - 0.0050 * side * u, -h * 0.86 - 0.0022 * side * u, -0.0018
        return side * EYE + wide * u, ROWS[1] + z0 + low + (up - low) * k, thick

    return plan


def eyes(face):
    n, m = 20, 10
    a, k = np.repeat(np.linspace(0, 1, n + 1), m + 1), np.tile(np.linspace(0, 1, m + 1), n + 1)
    f = [(i * (m + 1) + j, i * (m + 1) + j + 1, (i + 1) * (m + 1) + j + 1, (i + 1) * (m + 1) + j) for i in range(n) for j in range(m)]
    dome = np.maximum(0, (1 - np.abs(2 * a - 1) ** 2.5)) ** 0.5 * np.maximum(0, (1 - np.abs(2 * k - 1) ** 2.2)) ** 0.5
    for side, bone in ((-1, "look_r"), (1, "look_l")):
        plan = eye(side)

        def lay(high, more, tone, normal):
            """The bead, or something on it: so high, so much larger."""

            def at(key=None):
                x, z, thick = plan(a, k, key)
                xm, zm, _ = plan(np.full_like(a, 0.5) if more > 1.2 else a, np.full_like(k, 0.5), key)
                xm = np.full_like(x, side * EYE)
                v = on_wire(xm + (x - xm) * more, zm + (z - zm) * more)
                v[:, 1] += (0.0145 * dome * thick if more <= 1 else -0.0055) + high
                return v

            base = at()
            face.add(base, f, tone, bone, shifts={q: at(q) - base for q in ("blink", "smile", "brows", "sad")}, normal=normal)

        # the shine on the floor behind it, the bead with its form, and the light in it
        glow = (1 - np.abs(2 * a - 1) ** 2) * (1 - np.abs(2 * k - 1) ** 2)
        lay(0.0, 1.45, 0.24 * glow, LIT)
        round_ = unit(np.stack([(2 * a - 1) * 0.9, 0.35 + dome, (2 * k - 1) * 0.9], axis=1))
        lay(0.0, 1.0, 0.70 + 0.25 * dome**2, unit(round_ * 0.7 + LIT * 0.7))
        lay(0.0012, 0.86, np.clip(1.25 * glow - 0.05, 0, 1), LIT)


def wires(face):
    for i, z in enumerate(ROWS):
        if i == 3:
            # the lowest goes with the beads that are on it
            u = np.concatenate([np.linspace(-0.0985 / 0.035, -1, 7)[:-1], np.linspace(-1, 1, 21), np.linspace(1, 0.0985 / 0.035, 7)[1:]])

            def at(key=None):
                k = np.clip((2.7 - np.abs(u)) / 1.7, 0, 1)
                _, h = mouth(np.clip(u, -1, 1), None if key == "round" else key)
                return on_wire(u * 0.035, z + h * k * k * (3 - 2 * k))

            base = at()
            face.tube(base, 0.00075, 0.72, "head", 4, shifts={q: at(q) - base for q in ("open", "smile", "sad")}, normal=LIT)
        else:
            x = np.linspace(-0.0985, 0.0985, 15)
            face.tube(on_wire(x, np.full_like(x, z)), 0.00075, 0.62, "head", 4, normal=LIT)
        for s in (-1, 1):
            bead(face, on_wire([s * 0.0995], [z])[0], (0.0024, 0.0040), "head", tone=0.8, around=8, rows=4)


def place(wire, n, left):
    """Where the nth bead to count lies, pushed to the left (as we see it) or to the right."""
    return END - STEP * n if left else -END + STEP * (BEADS[wire] - 1 - n)


def on_wires(face):
    for wire, many in BEADS.items():
        for n in range(many):
            bead(face, on_wire([place(wire, n, n < 1)], [ROWS[wire]])[0], 0.0066, f"count_{wire}_{n}", tone=0.92, around=10, rows=5)
    for n, u in enumerate(MOUTH):
        def at(key=None):
            x, z = mouth(u, key)
            return on_wire([x], [ROWS[3] + z])[0]

        bead(face, at(), (0.0066, 0.0078), f"voice_{n}", {q: at(q) - at() for q in ("open", "wide", "round", "smile", "sad")})


class Light:
    """Gathers what one of the two meshes is made of, with bones, tones, places in the picture and shape keys."""

    def __init__(self, middle=(0, 0, 0)):
        self.middle = np.array(middle, float)
        self.v, self.f, self.tone, self.uv, self.bone, self.shift, self.normal = [], [], [], [], [], {k: [] for k in KEYS}, {}

    def add(self, v, f, tone, bone, uv=None, shifts=None, normal=None):
        n, v = len(self.v), np.asarray(v, float)
        self.v += (v + self.middle).tolist()
        self.f += [tuple(int(i) + n for i in q) for q in f]
        self.tone += list(np.broadcast_to(tone, len(v)))
        self.uv += [(0.5, 0.010)] * len(v) if uv is None else [tuple(q) for q in np.asarray(uv)]
        self.bone += [bone] * len(v)
        for k in KEYS:
            self.shift[k] += (shifts[k] if shifts and k in shifts else np.zeros_like(v)).tolist()
        if normal is not None:
            for i, q in enumerate(np.broadcast_to(np.asarray(normal, float), v.shape)):
                self.normal[n + i] = tuple(q)

    def tube(self, points, r, tone, bone, sides=5, closed=False, shifts=None, normal=None):
        """A thread of light."""
        p = np.asarray(points, float)
        n = len(p)
        along = unit(np.roll(p, -1, axis=0) - np.roll(p, 1, axis=0) if closed else np.gradient(p, axis=0))
        out = np.cross(along, (0.13, 0.31, 0.94) if abs(along[:, 2]).max() < 0.9 else (0.0, 1.0, 0.05))
        out = unit(out)
        up = np.cross(along, out)
        v = np.concatenate([[p[i] + r * (math.cos(2 * math.pi * k / sides) * out[i] + math.sin(2 * math.pi * k / sides) * up[i]) for k in range(sides)] for i in range(n)])
        f = [(i * sides + k, i * sides + (k + 1) % sides, (i + 1) % n * sides + (k + 1) % sides, (i + 1) % n * sides + k) for i in range(n if closed else n - 1) for k in range(sides)]
        self.add(v, f, tone, bone, None, {k: np.repeat(s, sides, axis=0) for k, s in shifts.items()} if shifts else None, normal)

    def ball(self, at, r, tone, bone, around=10, rows=6, flat=1.0, axis=(0, 0, 1)):
        turn = Vector((0, 0, 1)).rotation_difference(Vector(axis)).to_matrix()
        v = [Vector((0, 0, r * flat))]
        for j in range(1, rows):
            b = math.pi * j / rows
            v += [Vector((r * math.sin(b) * math.cos(2 * math.pi * i / around), r * math.sin(b) * math.sin(2 * math.pi * i / around), r * flat * math.cos(b))) for i in range(around)]
        v.append(Vector((0, 0, -r * flat)))
        f = [(0, 1 + i, 1 + (i + 1) % around) for i in range(around)]
        for j in range(rows - 2):
            a, b = 1 + j * around, 1 + (j + 1) * around
            f += [(a + i, b + i, b + (i + 1) % around, a + (i + 1) % around) for i in range(around)]
        a = 1 + (rows - 2) * around
        f += [(a + i, len(v) - 1, a + (i + 1) % around) for i in range(around)]
        self.add([Vector(at) + turn @ p for p in v], f, tone, bone)

    def object(self, name, material, keys=False):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.v, [], self.f)
        mesh.materials.append(material)
        mesh.shade_smooth()
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        paint.data.foreach_set("color", np.stack([*[np.array(self.tone, float)] * 3, np.ones(len(self.v))], axis=1).astype(np.float32).ravel())
        layer = mesh.uv_layers.new(name="picture")
        for l in mesh.loops:
            layer.data[l.index].uv = self.uv[l.vertex_index]
        if self.normal:
            mesh.normals_split_custom_set_from_vertices([self.normal.get(i, tuple(v.normal)) for i, v in enumerate(mesh.vertices)])
        o = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(o)
        for i, b in enumerate(self.bone):
            (o.vertex_groups.get(b) or o.vertex_groups.new(name=b)).add([i], 1.0, "REPLACE")
        if keys:
            o.shape_key_add(name="Basis")
            base = np.array(self.v)
            for k in KEYS:
                block = o.shape_key_add(name=k)
                block.data.foreach_set("co", (base + np.array(self.shift[k])).astype(np.float32).ravel())
                block.value = 0
        return o


# ── what goes round it ──

# how large each path is, how it leans towards the viewer and to the side, how many times over it has its beads, and how
# far below the middle of the head its own is. None of them passes in front of the plate
PATHS = [(0.178, 60, -32, 3, 0.0), (0.186, -74, 27, 3, 0.0), (0.128, 6, 7, 3, 0.195)]
MIDDLES = [CENTRE - Vector((0, 0, p[4])) for p in PATHS]


def path(k):
    """The turn that lays the path of a ring from flat to where it is."""
    _, lean, side, *_ = PATHS[k]
    return Matrix.Rotation(math.radians(side), 4, "Y") @ Matrix.Rotation(math.radians(lean), 4, "X")


def rings(light):
    for k, (r, _, _, groups, _) in enumerate(PATHS):
        m = Matrix.Translation(MIDDLES[k]) @ path(k)
        light.tube([m @ Vector((r * math.cos(2 * math.pi * i / 64), r * math.sin(2 * math.pi * i / 64), 0)) for i in range(64)], 0.0011, 0.7, f"ring_{k}", 4, closed=True)
        for g in range(groups):
            # as on an abacus: some pushed together, one apart
            for step, size, flat in ((0.0, 0.0085, 1.0), (0.054, 0.0060, 0.72), (0.096, 0.0060, 0.72), (0.40, 0.0060, 0.72)):
                a = 2 * math.pi * g / groups + 0.5 * k + step * 0.18 / r
                p = m @ Vector((r * math.cos(a), r * math.sin(a), 0))
                light.ball(p, size, 0.75, f"ring_{k}", 8, 6, flat, m.to_3x3() @ Vector((-math.sin(a), math.cos(a), 0)))


def beam(light):
    """The cone of light it stands in, from the lens of the projector up to where it floats."""
    ahead = (0.0, 0.96, 0.28)  # (as if all of it faced the viewer: no bright rims)
    n = 40
    for r0, r1, top, tone in ((0.125, 0.135, 0.30, 0.13), (0.050, 0.085, 0.31, 0.16)):
        v, t = [], []
        for j in range(6):
            k = j / 5
            v += [(CENTRE.x + (r0 + (r1 - r0) * k) * math.cos(2 * math.pi * i / n), CENTRE.y + 0.02 + (r0 + (r1 - r0) * k) * math.sin(2 * math.pi * i / n), FLOOR + 0.004 + top * k) for i in range(n)]
            t += [tone * (1 - k) ** 1.5] * n
        light.add(v, [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for j in range(5) for i in range(n)], t, "root", normal=ahead)
    at = Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR + 0.006))

    def flat(r0, r1, t0, t1, bone, a0=0.0, a1=2 * math.pi, parts=48):
        w = [a0 + (a1 - a0) * i / parts for i in range(parts + 1)]
        v = [at + Vector((r * math.cos(a), r * math.sin(a), 0)) for r in (r0, r1) for a in w]
        light.add(v, [(i, parts + 1 + i, parts + 2 + i, i + 1) for i in range(parts)], [t0] * (parts + 1) + [t1] * (parts + 1), bone, normal=(0, 0.5, 0.86))

    flat(0.0, 0.055, 1.0, 0.35, "root")
    flat(0.055, 0.150, 0.35, 0.10, "root")
    for i in range(3):
        flat(0.085, 0.091, 0.9, 0.9, "dial", 2.1 * i, 2.1 * i + 1.3, 14)
        flat(0.118, 0.121, 0.8, 0.8, "dial", 2.1 * i + 0.6, 2.1 * i + 2.3, 18)
    for i in range(24):
        a = 2 * math.pi * i / 24
        flat(0.132, 0.142 if i % 6 else 0.150, 0.8, 0.8, "dial", a - 0.012, a + 0.012, 1)
    # sparks of numbers that stand in the beam, always two opposite each other: after half a turn it looks as at first
    chance = random.Random(5)
    for i in range(13):
        a, r, z, high = chance.uniform(0, 6.28), chance.uniform(0.04, 0.12), chance.uniform(0.03, 0.29), chance.uniform(0.004, 0.018)
        for b in (a, a + math.pi):
            p, w = at + Vector((r * math.cos(b), r * math.sin(b), z)), 0.0014
            v = [p + Vector((sx * w, 0, sz * high)) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            light.add(v, [(0, 3, 2, 1)], 0.8 * (1 - z / 0.36), f"bits_{i % 2}", normal=ahead)


# ── how it moves ──

PIVOTS = {
    "root": (None, Vector((0, 0, 0))),
    "head": ("root", NECK),
    "look_l": ("head", CENTRE + Vector((EYE, 0.09, ROWS[1]))),
    "look_r": ("head", CENTRE + Vector((-EYE, 0.09, ROWS[1]))),
    **{f"count_{w}_{n}": ("head", CENTRE + Vector((place(w, n, n < 1), 0.09, ROWS[w]))) for w, many in BEADS.items() for n in range(many)},
    **{f"voice_{n}": ("head", CENTRE + Vector((0.035 * u, 0.09, ROWS[3]))) for n, u in enumerate(MOUTH)},
    **{f"ring_{k}": ("root", MIDDLES[k]) for k in range(len(PATHS))},
    "dial": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
    "bits_0": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
    "bits_1": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
}


def solve(pose):
    """The place of every bone from a pose in plain words: at, yaw, nod (down), tilt, look (left and up), counted (how
    many beads are pushed over on each wire), hops (of its voice), turns, dial."""

    def about(p, m):
        return Matrix.Translation(p) @ m @ Matrix.Translation(-p)

    rx, ry, rz = (lambda a: Matrix.Rotation(a, 4, "X")), (lambda a: Matrix.Rotation(a, 4, "Y")), (lambda a: Matrix.Rotation(a, 4, "Z"))
    at = Matrix.Translation(Vector(pose.get("at", (0, 0, 0))))
    head = at @ about(NECK, rz(pose.get("yaw", 0)) @ rx(-pose.get("nod", 0)) @ ry(pose.get("tilt", 0)))
    move = {"head": head}
    x, z = pose.get("look", (0, 0))
    for b in ("look_l", "look_r"):
        # (the eyes slide along their wire, and lift it a little)
        side = EYE if b == "look_l" else -EYE
        y = on_wire([side + x * 0.075, side], [ROWS[1]] * 2)[:, 1]
        move[b] = head @ Matrix.Translation((x * 0.075, y[0] - y[1], z * 0.045))
    for w, over in zip(BEADS, pose.get("counted", (1, 1))):
        for n in range(BEADS[w]):
            k = max(0.0, min(1.0, over - n))
            a, b, first = place(w, n, False), place(w, n, True), place(w, n, n < 1)
            x = a + (b - a) * k
            y = on_wire([x, first], [ROWS[w]] * 2)[:, 1]
            move[f"count_{w}_{n}"] = head @ Matrix.Translation((x - first, y[0] - y[1], 0))
    for n in range(len(MOUTH)):
        move[f"voice_{n}"] = head @ Matrix.Translation((0, 0, pose.get("hops", (0,) * len(MOUTH))[n]))
    sway = pose.get("sway", 0)
    for k, a in enumerate(pose.get("turns", (0,) * len(PATHS))):
        lean = path(k)
        move[f"ring_{k}"] = Matrix.Translation(Vector(pose.get("at", (0, 0, 0))) * 0.6) @ about(MIDDLES[k], rz(pose.get("yaw", 0) * 0.15) @ rx(0.05 * sway * (-1) ** k) @ ry(0.04 * sway) @ lean @ rz(a) @ lean.inverted())
    move["dial"] = about(PIVOTS["dial"][1], rz(pose.get("dial", 0)))
    move["bits_0"] = about(PIVOTS["dial"][1], rz(pose.get("dial", 0) * 0.5)) @ Matrix.Translation((0, 0, 0.018 * pose.get("rise", 0)))
    move["bits_1"] = about(PIVOTS["dial"][1], rz(-pose.get("dial", 0) * 0.5)) @ Matrix.Translation((0, 0, -0.018 * pose.get("rise", 0)))
    return move


def track(t, keys):
    """A value that goes softly from one key to the next: (time, value)."""
    if t <= keys[0][0]:
        return keys[0][1]
    for (a, x), (b, y) in zip(keys, keys[1:]):
        if t < b:
            k = ease(a, b, t)
            return tuple(p + (q - p) * k for p, q in zip(x, y)) if isinstance(x, tuple) else x + (y - x) * k
    return keys[-1][1]


def counting(t, keys):
    """How many beads are pushed over at a time: at each moment named one or more go over, one after the other."""
    n = keys[0][1]
    for at, to in keys[1:]:
        if t >= at:
            n += (to - n) * ease(at, at + 0.22 * max(1, abs(to - n)) ** 0.7, t)
    return n


THIRD = 2 * math.pi / 3  # every path has its beads three times over: after a third of a turn it looks as at first


def turning(t, seconds, steps=((1, 0),) * 3):
    """How far each ring has turned: evenly, and with steps like a bead that is pushed over. Ends after a third."""
    out = []
    for k, (way, clicks) in enumerate(steps):
        a = t / seconds
        if clicks:
            n = a * clicks
            a = 0.35 * a + 0.65 * (math.floor(n) + ease(0.55, 1.0, n % 1)) / clicks
        out.append(way * THIRD * a * (-1) ** k)
    return out


def idle(t):
    """Eight seconds: it floats, looks about now and then, and lets its beads go round."""
    k = t / 8
    yaw = track(t, [(0, 0.0), (1.8, 0.0), (2.7, 0.20), (3.8, 0.18), (4.7, 0.0), (5.6, 0.0), (6.2, -0.09), (6.9, -0.08), (7.6, 0.0), (8, 0.0)])
    nod = track(t, [(0, 0.0), (1.9, 0.0), (2.8, 0.03), (3.8, 0.02), (4.7, 0.0), (5.6, 0.0), (6.3, 0.09), (6.9, 0.07), (7.6, 0.0), (8, 0.0)])
    look = track(t, [(0, (0, 0)), (1.6, (0, 0)), (1.75, (-0.13, 0.0)), (2.6, (-0.04, 0)), (3.7, (-0.04, 0)), (3.85, (0.05, 0)), (4.6, (0, 0)), (5.5, (0, 0)), (5.65, (0.07, -0.08)), (6.8, (0.03, -0.05)), (6.95, (0, 0)), (8, (0, 0))])
    return {"at": (0.004 * wave(k, 1), 0, 0.007 * wave(k, 2)), "yaw": yaw, "nod": nod + 0.012 * wave(k, 2, 0.1), "tilt": 0.018 * wave(k, 1) + track(t, [(0, 0.0), (2.2, 0.0), (3.0, 0.05), (3.9, 0.05), (4.8, 0.0), (8, 0.0)]), "look": look, "counted": (counting(t, [(0, 1), (2.9, 2), (6.0, 1)]), counting(t, [(0, 1), (3.5, 2), (6.4, 1)])), "turns": turning(t, 8, ((1, 0), (1, 4), (1, 4))), "sway": wave(k, 1), "dial": 2 * math.pi * k, "rise": wave(k, 2)}


def talk(t):
    """Eight seconds to the camera: small nods, its head a little to one side and to the other."""
    k = t / 8
    nod = track(t, [(0, 0), (0.45, 0.085), (0.9, -0.01), (1.35, 0.05), (1.9, 0.0), (2.7, -0.04), (3.2, 0.075), (3.7, 0.01), (4.4, 0.0), (4.9, 0.09), (5.4, 0.01), (5.8, 0.06), (6.3, 0.0), (7.0, -0.035), (7.5, 0.03), (8, 0)])
    tilt = track(t, [(0, 0), (0.8, 0.0), (1.6, 0.085), (2.6, 0.075), (3.4, -0.02), (4.3, -0.03), (5.0, -0.095), (5.9, -0.08), (6.7, 0.02), (7.3, 0.02), (8, 0)])
    yaw = track(t, [(0, 0), (1.0, 0.0), (1.7, 0.09), (2.5, 0.07), (3.3, -0.04), (4.2, -0.03), (5.0, -0.11), (5.8, -0.08), (6.6, 0.03), (8, 0)])
    look = track(t, [(0, (0, 0)), (1.0, (0, 0)), (1.6, (0.05, 0.0)), (2.5, (0.04, 0)), (3.2, (-0.02, 0)), (4.4, (-0.02, 0)), (5.0, (-0.06, 0)), (5.8, (-0.05, 0)), (6.2, (0, 0)), (6.35, (0.10, 0.08)), (6.85, (0.10, 0.08)), (7.0, (0, 0)), (8, (0, 0))])
    return {"at": (0.005 * wave(k, 1), 0, 0.006 * wave(k, 3)), "yaw": yaw, "nod": nod, "tilt": tilt, "look": look, "counted": (counting(t, [(0, 1), (2.0, 2), (5.1, 3), (7.2, 1)]), counting(t, [(0, 1), (3.4, 2), (6.5, 1)])), "turns": turning(t, 8, ((1, 8), (1, 5), (1, 6))), "sway": wave(k, 1), "dial": 2 * math.pi * k, "rise": wave(k, 3)}


def work(t):
    """Eight seconds at the table beside it: it looks over there, goes through what it sees, and counts."""
    there = ease(0, 1.1, t) * (1 - ease(6.8, 7.9, t))
    look = track(t, [(0, (0, 0)), (0.15, (-0.16, -0.05)), (1.0, (-0.08, -0.06)), (1.6, (-0.14, -0.04)), (2.2, (-0.05, -0.08)), (2.9, (-0.15, -0.05)), (3.6, (-0.04, -0.03)), (4.3, (-0.13, -0.08)), (5.0, (-0.08, -0.05)), (5.4, (0.02, 0.10)), (6.3, (0.02, 0.10)), (6.7, (0.08, 0.0)), (7.8, (0, 0)), (8, (0, 0))])
    # when it is through it looks up for a moment, as one does with a sum in one's head
    think = ease(5.2, 5.8, t) * (1 - ease(6.3, 6.9, t))
    counted = (
        counting(t, [(0, 1), (0.9, 2), (1.3, 3), (1.7, 4), (2.3, 0), (3.0, 1), (3.4, 2), (3.8, 3), (4.2, 4), (4.8, 0), (6.6, 1)]),
        counting(t, [(0, 1), (2.45, 2), (4.95, 3), (6.9, 1)]),
    )
    return {"at": (-0.010 * there, 0, 0.006 * wave(t / 8, 3)), "yaw": 0.46 * there - 0.14 * think, "nod": 0.14 * there - 0.20 * think + 0.012 * wave(t / 8, 4), "tilt": 0.05 * there - 0.09 * think, "look": look, "counted": counted, "turns": turning(t, 8, ((1, 16), (1, 12), (1, 10))), "sway": wave(t / 8, 1), "dial": 4 * math.pi * t / 8, "rise": wave(t / 8, 4)}


def glad(t):
    """Two seconds: it bobs up with a small wag of its head, its voice hops in a wave, and the rings go round fast."""
    hop = math.sin(math.pi * min(1, max(0, (t - 0.10) / 0.62))) if t < 0.72 else 0.35 * math.sin(math.pi * min(1, max(0, (t - 0.72) / 0.45)))
    wag = math.sin(2 * math.pi * (t - 0.15) / 0.8) * ease(0.1, 0.4, t) * (1 - ease(1.1, 1.8, t))
    k = ease(0.05, 1.75, t)
    hops = [0.011 * sum(math.sin(math.pi * min(1, max(0, (t - at - 0.09 * n) / 0.30))) for at in (0.15, 0.62, 1.09)) for n in range(len(MOUTH))]
    counted = (counting(t, [(0, 1), (0.25, 4), (1.2, 1)]), counting(t, [(0, 1), (0.35, 3), (1.3, 1)]))
    return {"at": (0, 0, 0.022 * hop), "tilt": 0.085 * wag, "nod": -0.09 * hop + track(t, [(0, 0), (1.05, 0), (1.3, 0.085), (1.55, 0.0), (2, 0)]), "yaw": 0.03 * wag, "look": (0, 0), "counted": counted, "hops": hops, "turns": [THIRD * n * k * (-1) ** i for i, n in enumerate((5, 4, 5))], "sway": 0, "dial": 2 * math.pi * k, "rise": math.sin(math.pi * k)}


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


# ── the file ──


def material(picture):
    a = np.clip(picture.a, 0, 1)
    a = np.where(a <= 0.0031308, a * 12.92, 1.055 * np.maximum(a, 1e-6) ** (1 / 2.4) - 0.055)  # (a game reads it as a colour)
    i = bpy.data.images.new("tally", SIZE, SIZE)
    i.pixels.foreach_set(np.stack([a, a, a, np.ones_like(a)], axis=2).astype(np.float32).ravel())
    i.pack()
    m = bpy.data.materials.new("voice")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    t = n.new("ShaderNodeTexImage")
    t.image = i
    l.new(t.outputs[0], n["Principled BSDF"].inputs["Base Color"])
    m.use_backface_culling = True
    return m


def finish(path):
    data = path.read_bytes()
    size = int.from_bytes(data[12:16], "little")
    about = json.loads(data[20 : 20 + size])
    for m in about["materials"]:
        m["pbrMetallicRoughness"] = {"baseColorTexture": m["pbrMetallicRoughness"]["baseColorTexture"], "baseColorFactor": [*VOICE, 0.75], "metallicFactor": 0, "roughnessFactor": 1}
        m["extensions"] = {"KHR_materials_unlit": {}}
        m["alphaMode"] = "BLEND"
        m.pop("doubleSided", None)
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
    picture = drawn()
    face, light = Light(CENTRE), Light()
    pebble(face, picture)
    wires(face)
    on_wires(face)
    eyes(face)
    rings(light)
    beam(light)
    look = material(picture)
    frame = skeleton()
    for o in (face.object("tally_face", look, True), light.object("tally", look)):
        o.parent = frame
        o.modifiers.new("skeleton", "ARMATURE").object = frame
    animate(frame)
    out = ROOT / "assets/models/tally.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_jpeg_quality=88, export_image_quality=88, export_animation_mode="ACTIONS", export_optimize_animation_size=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_morph_normal=False, export_try_sparse_sk=False)
    finish(out)


if __name__ == "__main__":
    main()
