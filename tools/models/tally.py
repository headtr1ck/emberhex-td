"""Tally, the station's computer: a calm face of light over its projector, with rings round it on which beads count.

Origin on the floor below the face, facing +y, the face about 1.66 high. One skeleton and two meshes: `tally_face` (the
skin and the eyes), which alone has the shape keys `open wide round smile blink brows sad`, and `tally` (rings, beads and
the beam). All of it is of one material, `voice`: greys in one picture and in the colours of the corners, which the game
draws as a hologram in the colour of whoever speaks. As one sees through everything, there is nothing behind anything:
no back of the head, no hollow of the mouth, no eyeballs.

The head it begins with is `stylized_head` of Blender Studio's Human Base Meshes (CC0), kept in `sources/`.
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
from kit import ROOT
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree


RATE, SIZE = 24, 2048
KEYS = ("open", "wide", "round", "smile", "blink", "brows", "sad")
VOICE = linear("35d0ff")  # its own colour, for whoever does not draw holograms
LARGE = 1.72  # how much larger than the head it is made from
EYES, FLOOR = Vector((0, 0.135, 1.665)), 1.19  # between the eyes, and the lens the beam comes from
NECK = Vector((0, -0.02, 1.47))
EYE, BALL = Vector((0.0440, 0.0932, 0.1726)), 0.0368  # of the head as it comes: the middle of an eye (the other is mirrored)
AXIS = 0.02  # what the picture is wrapped round, in the head as it comes: so far in front of its middle
WRAP = 0.125  # metres of the picture for each radian round that
LOW, HIGH = 0.022, 0.325  # what of the head, as it comes, the picture covers


def bump(x, wide):
    return np.exp(-0.5 * (x / wide) ** 2)


def soft(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)


# ── the skin ──
# Everything here is in the measures of the head as it comes: x to its left, y forward, z up, about 0.3 high.


class Head:
    def __init__(self):
        kept = np.load(ROOT / "tools/models/sources/stylized_head.npz")
        v, f, g = kept["v"].astype(float), kept["f"].astype(int), kept["g"].astype(int)
        v[:, 0], v[:, 1] = -v[:, 0], -v[:, 1]  # it looks along +y
        middle = v[np.where(f < 0, f[:, :1], f)].mean(axis=1)
        # one skin: without the neck, the hollow of the mouth, the sockets of the eyes, and the back of the head
        gone = np.isin(g, (6, 359, 49, 48, 47, 37)) | (middle[:, 1] < -0.045)
        f, g = f[~gone], g[~gone]
        used = np.unique(f[f >= 0])
        new = np.full(len(v) + 1, -1)
        new[used] = np.arange(len(used))
        self.v, self.f, self.g = v[used], new[f], g
        self.sets = {k: np.unique(self.f[(g == k)][self.f[(g == k)] >= 0]) for k in np.unique(g)}
        sides = [(q[i], q[(i + 1) % len(q)]) for q in (r[r >= 0] for r in self.f) for i in range(len(q))]
        self.edges = np.unique(np.sort(np.array(sides), axis=1), axis=0)
        both = {}
        for a, b in sides:
            both[min(a, b), max(a, b)] = both.get((min(a, b), max(a, b)), 0) + 1
        self.rim = np.unique([k for k, n in both.items() if n == 1])
        self.soften()
        self.lids()
        # its lids hang a little: it is at ease
        self.v = self.v + 0.26 * self.blink(self.v)
        self.lids()
        self.jaw = self.weights()

    def soften(self):
        """From a child's head with a stern look to a calm face of no age."""
        v = self.v
        x, y, z = v.T.copy()
        side = np.sign(x)
        ear = soft(0.090, 0.100, abs(x)) * soft(0.05, 0.03, y)
        x = np.where(ear > 0, side * (abs(x) - ear * (abs(x) - 0.093) * 0.62), x)
        y, z = y - ear * (y - 0.02) * 0.22, z - ear * (z - 0.150) * 0.24
        z = np.where(z > 0.2, 0.2 + (z - 0.2) * 0.88, z)
        nose = bump(z - 0.124, 0.022) * soft(0.128, 0.150, y) * soft(0.045, 0.03, abs(x))
        x, y = x * (1 - 0.29 * nose), y - 0.007 * nose * bump(x, 0.02)
        z = z + 0.004 * nose
        brow = bump(z - 0.200, 0.013)
        z = z + 0.0075 * brow * bump(abs(x) - 0.018, 0.013) - 0.0015 * brow * bump(abs(x) - 0.075, 0.014)
        y = y - 0.0045 * brow * bump(abs(x) - 0.030, 0.026)
        # slimmer lips, their corners a little up, and a chin that is not a point
        lower = bump(z - 0.078, 0.012) * bump(x, 0.034) * soft(0.10, 0.12, y)
        z, y = z + 0.0055 * lower, y - 0.0035 * lower
        upper = bump(z - 0.104, 0.008) * bump(x, 0.030) * soft(0.10, 0.12, y)
        z, y = z - 0.0015 * upper, y - 0.0035 * upper
        corner = bump(abs(x) - 0.046, 0.013) * bump(z - 0.095, 0.012) * soft(0.09, 0.11, y)
        z, x = z + 0.0052 * corner, x + side * 0.0012 * corner
        cheek = bump(abs(x) - 0.066, 0.020) * bump(z - 0.128, 0.022) * soft(0.06, 0.09, y)
        y = y + 0.0035 * cheek
        jaw = soft(0.12, 0.05, z)
        x = x * (1 + 0.10 * jaw * soft(0.10, 0.04, z))
        x = x * (1 - 0.30 * np.clip((z - 0.215) / 0.10, 0, 1.2) ** 2)
        self.v = np.stack([x, y, z], axis=1)

    def about_eye(self, v, side):
        """Where points are about an eye: across it, how high as an angle, how far from its axis."""
        d = v - np.array((side * EYE.x, EYE.y, EYE.z))
        return d[:, 0] * side, np.arctan2(d[:, 2], d[:, 1]), np.hypot(d[:, 1], d[:, 2])

    def lids(self):
        """The upper and the lower edge of the opening, as angles, for places across the eye."""
        self.edge = {}
        for side in (-1, 1):
            at = self.v[self.rim]
            a, e, _ = self.about_eye(at, side)
            near = np.linalg.norm(at - np.array((side * EYE.x, EYE.y, EYE.z)), axis=1) < 0.052
            a, e = a[near], e[near]
            inner, outer = a.min(), a.max()
            line = e[a.argmin()] + (e[a.argmax()] - e[a.argmin()]) * (a - inner) / (outer - inner)
            grid = np.linspace(inner, outer, 41)
            pair = []
            for up in (True, False):
                pick = (e >= line) if up else (e <= line)
                order = np.argsort(a[pick])
                pair.append(np.interp(grid, a[pick][order], e[pick][order]))
            self.edge[side] = (grid, *pair)

    def meet(self, x):
        """How high the lips meet, at places across the mouth."""
        q = self.v[np.intersect1d(self.rim, self.sets[46])]
        q = q[(q[:, 2] > 0.08) & (q[:, 1] > 0.09)]
        q = q[np.argsort(q[:, 0])]
        return np.interp(x, q[:, 0], q[:, 2])

    def shut(self, side, a, close=0.32):
        grid, high, low = self.edge[side]
        u, l = np.interp(a, grid, high), np.interp(a, grid, low)
        return u, l, l + close * (u - l)

    def blink(self, v, upper=1.0, lower=1.0):
        """How the lids move when they close: over the ball, and the skin about them follows."""
        out = np.zeros_like(v)
        for side in (-1, 1):
            a, e, r = self.about_eye(v, side)
            u, l, c = self.shut(side, a)
            grid = self.edge[side][0]
            beside = soft(0.016, 0.0, np.maximum(grid[0] - a, a - grid[-1])) * soft(0.070, 0.055, r) * (v[:, 1] > EYE.y)
            above = np.clip(1 - (e - u) / 0.46, 0, 1) ** 1.5 * (e >= (u + l) / 2)
            below = np.clip(1 - (l - e) / 0.50, 0, 1) ** 2 * (e < (u + l) / 2)
            turn = beside * (above * (c - u) * upper + below * (c - l) * lower)
            # (what lies between the edges, the thickness of the lids, comes to lie on the line where they meet)
            turn = np.where((e >= (u + l) / 2) & (above > 0), np.maximum(turn, np.minimum(0, u + (c - u) * upper - e)), turn)
            turn = np.where((e < (u + l) / 2) & (below > 0), np.minimum(turn, np.maximum(0, l + (c - l) * lower - e)), turn)
            out[:, 1] += r * (np.cos(e + turn) - np.cos(e))
            out[:, 2] += r * (np.sin(e + turn) - np.sin(e))
        return out

    def weights(self):
        """How much each place goes with the jaw. The two lips are joined at their corners only."""
        w = np.zeros(len(self.v))
        w[self.sets[46]] = 1
        x, y, z = self.v.T
        fixed = (abs(x) < 0.032) & (y > 0.10) & (abs(z - 0.094) < 0.016)
        fixed |= z < 0.05
        first = w.copy()
        a, b = self.edges.T
        count = np.bincount(np.concatenate([a, b]), minlength=len(w))
        for _ in range(26):
            w = 0.4 * w + 0.6 * (np.bincount(a, w[b], len(w)) + np.bincount(b, w[a], len(w))) / count
            w = np.where(fixed, first, w)
        return w

    def opened(self, degrees):
        a = math.radians(degrees) * self.jaw
        y, z = self.v[:, 1] - 0.005, self.v[:, 2] - 0.135
        return np.stack([0 * a, y * np.cos(a) + z * np.sin(a) - y, -y * np.sin(a) + z * np.cos(a) - z], axis=1)

    def shifts(self):
        """What each shape key does to the skin."""
        v = self.v
        x, y, z = v.T
        side = np.sign(x)
        front = soft(0.085, 0.115, y)
        mouth = np.exp(-0.5 * ((x / 0.042) ** 2 + ((z - 0.094) / 0.021) ** 2)) * front
        corner = bump(abs(x) - 0.046, 0.017) * bump(z - 0.097, 0.017) * front
        cheek = bump(abs(x) - 0.058, 0.020) * bump(z - 0.128, 0.018) * soft(0.06, 0.09, y)
        brow = bump(z - 0.209, 0.016) * bump(abs(x) - 0.042, 0.034) * soft(0.05, 0.08, y)
        inner = bump(z - 0.208, 0.015) * bump(abs(x) - 0.020, 0.015) * soft(0.05, 0.08, y)
        zero = 0 * x

        def move(dx, dy, dz):
            return np.stack([dx + zero, dy + zero, dz + zero], axis=1)

        return {
            "open": self.opened(7.5) + move(-0.05 * x * mouth, 0, 0),
            "wide": self.opened(2.2) + move(0.20 * x * mouth, -0.003 * mouth, 0.0025 * corner),
            "round": self.opened(3.6) + move(-0.40 * x * mouth, 0.0085 * mouth, 0),
            "smile": move(side * 0.0085 * corner, -0.0045 * corner + 0.0045 * cheek, 0.0125 * corner + 0.0055 * cheek) + self.blink(v, 0.10, 2.2),
            "blink": self.blink(v),
            "brows": move(0, 0.001 * brow, 0.0115 * brow) + self.blink(v, -0.17, 0),
            "sad": move(-side * 0.002 * corner, 0, 0.0085 * inner - 0.0085 * corner) + self.blink(v, 0.16, 0),
        }


def placed(v):
    """From the measures of the head as it comes to where it is in the room."""
    v = np.asarray(v, float)
    return (v - np.array((0, 0.135, EYE.z))) * LARGE + np.array(EYES)


def wrapped(v):
    """Where a place of the skin is in the picture, in metres of the head as it comes: round it, and up."""
    return np.arctan2(v[:, 0], v[:, 1] - AXIS) * WRAP, v[:, 2]


# ── the picture: greys ──


class Picture:
    """Draws on the unrolled skin. x is metres round the head from the middle of the face, z metres up."""

    WIDE = 0.262  # to each side
    FROM = 0.03  # below that share of the picture everything is white, for what has its tone from its corners

    def __init__(self):
        self.a = np.full((SIZE, SIZE), 1.0, np.float32)
        self.x = np.linspace(-self.WIDE, self.WIDE, SIZE, dtype=np.float32)
        self.z = np.linspace(LOW - (HIGH - LOW) * self.FROM / (1 - self.FROM), HIGH, SIZE, dtype=np.float32)
        self.a[int(SIZE * self.FROM) - 8 :] = SKIN

    def uv(self, x, z):
        return 0.5 + 0.5 * x / self.WIDE, self.FROM + (1 - self.FROM) * (z - LOW) / (HIGH - LOW)

    def part(self, x0, x1, z0, z1):
        i0, i1 = np.searchsorted(self.x, (x0, x1))
        j0, j1 = np.searchsorted(self.z, (z0, z1))
        return slice(j0, j1), slice(i0, i1)

    def line(self, points, wide, tone, glow=0.0, both=True):
        """A line of light, `wide` a number or one for each point; `glow`: how far it shines on the skin beside it."""
        points = [tuple(map(float, p)) for p in points]
        wides = wide if isinstance(wide, (list, tuple, np.ndarray)) else [wide] * len(points)
        for way in (points, [(-x, z) for x, z in points]) if both else (points,):
            for (a, b), wa, wb in zip(zip(way, way[1:]), wides, wides[1:]):
                far = max(wa, wb) + max(3 * glow, 0.001)
                where = self.part(min(a[0], b[0]) - far, max(a[0], b[0]) + far, min(a[1], b[1]) - far, max(a[1], b[1]) + far)
                x, z = np.meshgrid(self.x[where[1]], self.z[where[0]])
                dx, dz = b[0] - a[0], b[1] - a[1]
                k = np.clip(((x - a[0]) * dx + (z - a[1]) * dz) / max(1e-12, dx * dx + dz * dz), 0, 1)
                d = np.hypot(x - a[0] - k * dx, z - a[1] - k * dz) - (wa + (wb - wa) * k)
                t = np.clip(0.5 - d / 0.00026, 0, 1) * tone
                if glow:
                    t = np.maximum(t, SKIN + (tone - SKIN) * 0.40 * np.exp(-np.maximum(d, 0) / glow))
                self.a[where] = np.maximum(self.a[where], t)

    def dot(self, x, z, r, tone, hole=0.0, both=True):
        for s in (1, -1) if both and x else (1,):
            where = self.part(s * x - r - 0.002, s * x + r + 0.002, z - r - 0.002, z + r + 0.002)
            xx, zz = np.meshgrid(self.x[where[1]], self.z[where[0]])
            d = np.hypot(xx - s * x, zz - z)
            t = np.clip(0.5 - (d - r) / 0.00026, 0, 1) * tone
            if hole:
                t = t * np.clip(0.5 + (d - hole) / 0.00026, 0, 1)
            self.a[where] = np.maximum(self.a[where], t)

    def tint(self, x, z, wide, high, to, k=1.0, both=True):
        """A soft patch that is darker or lighter."""
        for s in (1, -1) if both and x else (1,):
            xx, zz = np.meshgrid(self.x, self.z)
            g = np.exp(-0.5 * (((xx - s * x) / wide) ** 2 + ((zz - z) / high) ** 2)) * k
            g[: int(SIZE * self.FROM)] = 0
            self.a += (to - self.a) * g

    def fill(self, shape, tone, blur):
        """A patch with soft edges, inside a closed line."""
        shape = np.asarray(shape, float)
        far = blur * 2
        where = self.part(shape[:, 0].min() - far, shape[:, 0].max() + far, shape[:, 1].min() - far, shape[:, 1].max() + far)
        x, z = np.meshgrid(self.x[where[1]], self.z[where[0]])
        inside, d = np.zeros(x.shape, bool), np.full(x.shape, 9.0)
        for a, b in zip(shape, np.roll(shape, -1, axis=0)):
            dx, dz = b - a
            k = np.clip(((x - a[0]) * dx + (z - a[1]) * dz) / max(1e-12, dx * dx + dz * dz), 0, 1)
            d = np.minimum(d, np.hypot(x - a[0] - k * dx, z - a[1] - k * dz))
            inside ^= ((a[1] > z) != (b[1] > z)) & (x < dx * (z - a[1]) / (dz if dz else 1e-12) + a[0])
        k = soft(-blur, blur, np.where(inside, d, -d))
        self.a[where] += (tone - self.a[where]) * k


SKIN = 0.50


def drawn(head):
    """The skin with what shines on it: lips, brows, the edges of the lids, and the fine lines of a circuit."""
    p = Picture()
    # planes: a little darker beside the nose, under the lip and the brow, lighter on cheekbones, nose and forehead
    p.tint(0.027, 0.186, 0.008, 0.010, 0.22, 0.8)
    p.tint(0.050, 0.172, 0.030, 0.017, 0.26, 0.7)
    p.tint(0.026, 0.115, 0.007, 0.012, 0.30, 0.6)
    p.tint(0.0, 0.0715, 0.018, 0.0045, 0.26, 0.7)
    p.tint(0.078, 0.095, 0.018, 0.026, 0.30, 0.6)
    p.tint(0.072, 0.140, 0.018, 0.010, 0.52, 0.6)
    p.tint(0.0, 0.150, 0.0045, 0.030, 0.54, 0.7)
    p.tint(0.0, 0.238, 0.040, 0.024, 0.50, 0.6)
    p.tint(0.0, 0.050, 0.014, 0.010, 0.50, 0.5)
    # the lips, above and below the line where they meet
    k = np.linspace(-1, 1, 41)
    x, z = 0.0435 * k, head.meet(0.0425 * k)
    over = z + 0.0098 * (1 - abs(k) ** 2.2) ** 0.8 - 0.0022 * bump(k, 0.13)
    under = z - 0.0112 * (1 - abs(k) ** 2.6) ** 0.75
    p.fill(list(zip(x, over)) + list(zip(x[::-1], z[::-1] - 0.0005)), 0.74, 0.0012)
    p.fill(list(zip(x, z + 0.0005)) + list(zip(x[::-1], under[::-1])), 0.90, 0.0014)
    # the edges of the lids, brighter above; and the brows
    for side in (1,):
        grid, high, low = head.edge[side]

        def on(a, e, more=0.0):
            r = np.sqrt(np.maximum(1e-9, BALL**2 - a**2)) + more
            q = np.stack([side * (EYE.x + a), EYE.y + r * np.cos(e), EYE.z + r * np.sin(e)], axis=1)
            return list(zip(*wrapped(q)))

        k = np.linspace(0, 1, 41)
        p.line(on(grid, high + 0.04), list(0.0007 + 0.0011 * np.sin(np.pi * k**0.8)), 1.0, 0.0022)
        p.line(on(grid, low - 0.03), list(0.0004 + 0.0004 * k), 0.80, 0.0014)
    way = [(0.0225, 0.2085), (0.031, 0.2115), (0.042, 0.2135), (0.054, 0.2135), (0.066, 0.2100), (0.077, 0.2040), (0.083, 0.1985)]
    p.line(smooth(way), list(np.interp(np.linspace(0, 1, 49), (0, 0.15, 0.5, 1), (0.0010, 0.0022, 0.0019, 0.0003))), 0.86, 0.002)

    def trace(way, wide=0.00052, tone=0.95, end=True, start=False):
        p.line(way, wide, tone, 0.0011)
        if end:
            p.dot(*way[-1], 0.0021, tone, 0.0011)
        if start:
            p.dot(*way[0], 0.0021, tone, 0.0011)

    # the forehead: a hexagon, and lines that go up and out from it
    c = 0.238
    for r, w in ((0.0098, 0.0007), (0.0062, 0.0004)):
        ring = [(r * math.sin(math.radians(60 * i)), c + r * math.cos(math.radians(60 * i))) for i in range(7)]
        p.line(ring, w, 1.0, 0.0014, both=False)
    p.dot(0, c, 0.0026, 1.0)
    p.line([(0, c - 0.0098), (0, 0.2175), (0, 0.206)], [0.0006, 0.0006, 0.0002], 0.95, 0.001, both=False)
    p.line([(0, c + 0.0098), (0, 0.300)], [0.0006, 0.0003], 0.95, 0.001, both=False)
    trace([(0.0085, c + 0.0049), (0.014, c + 0.0105), (0.014, 0.268), (0.021, 0.275), (0.021, 0.292)])
    trace([(0.0085, c - 0.0049), (0.0165, c - 0.0049), (0.0225, c + 0.0011), (0.0225, 0.257), (0.032, 0.2665), (0.032, 0.281)])
    trace([(0.0055, 0.2215), (0.012, 0.2215), (0.0195, 0.229), (0.037, 0.229), (0.043, 0.235), (0.043, 0.252)])
    trace([(0.0305, 0.238), (0.0305, 0.249), (0.0395, 0.258), (0.0395, 0.268)], start=True)
    trace([(0.0530, 0.224), (0.0530, 0.240), (0.063, 0.250), (0.063, 0.264)], start=True)
    # the temples, and down the cheeks to the jaw
    trace([(0.0755, 0.262), (0.0755, 0.236), (0.092, 0.2195), (0.092, 0.186), (0.0990, 0.179)])
    trace([(0.1010, 0.232), (0.1010, 0.197), (0.1085, 0.1895), (0.1085, 0.150), (0.088, 0.1295), (0.071, 0.1295), (0.0645, 0.123)])
    trace([(0.1085, 0.172), (0.0985, 0.162), (0.0985, 0.147), (0.0905, 0.139), (0.078, 0.139)])
    trace([(0.1085, 0.137), (0.0955, 0.124), (0.0955, 0.103), (0.075, 0.0825), (0.075, 0.068)])
    trace([(0.0830, 0.1130), (0.0830, 0.104), (0.0655, 0.0865), (0.0655, 0.070), (0.056, 0.0605)], start=True)
    trace([(0.0, 0.0580), (0.0, 0.050), (0.0085, 0.0415), (0.021, 0.0415)])
    # it keeps count on its temple: four, and one across
    for i in range(4):
        p.line([(0.0705 + 0.0032 * i, 0.2235 - 0.0008 * i), (0.0712 + 0.0032 * i, 0.2325 - 0.0008 * i)], 0.0005, 0.9, both=False)
    p.line([(0.0683, 0.2255), (0.0830, 0.2275)], 0.0005, 0.9, both=False)
    return p


def smooth(points, each=8):
    """A soft curve through the points."""
    p = [np.array(q, float) for q in points]
    p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for i in range(each):
            t = i / each
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t**3)))
    return [*out, tuple(p[-2])]


# ── pieces of light ──


class Light:
    """Gathers what one of the two meshes is made of, with bones, tones, places in the picture and shape keys."""

    def __init__(self):
        self.v, self.f, self.tone, self.uv, self.bone, self.shift, self.normal = [], [], [], [], [], {k: [] for k in KEYS}, {}

    def add(self, v, f, tone, bone, uv=None, shifts=None, normal=None):
        n, v = len(self.v), np.asarray(v, float)
        self.v += v.tolist()
        self.f += [tuple(int(i) + n for i in q) for q in f]
        self.tone += list(np.broadcast_to(tone, len(v)))
        self.uv += [(0.5, 0.010)] * len(v) if uv is None else [tuple(q) for q in np.asarray(uv)]
        self.bone += [bone] * len(v)
        for k in KEYS:
            self.shift[k] += (shifts[k] if shifts and k in shifts else np.zeros_like(v)).tolist()
        if normal is not None:
            for i in range(len(v)):
                self.normal[n + i] = normal

    def tube(self, points, r, tone, bone, sides=5):
        """A closed ring of light."""
        points = [Vector(p) for p in points]
        n = len(points)
        v = []
        middle = sum(points, Vector()) / n
        for i, p in enumerate(points):
            along = (points[(i + 1) % n] - points[i - 1]).normalized()
            out = (p - middle).normalized()
            up = along.cross(out)
            v += [p + r * (math.cos(2 * math.pi * k / sides) * out + math.sin(2 * math.pi * k / sides) * up) for k in range(sides)]
        f = [(i * sides + k, (i + 1) % n * sides + k, (i + 1) % n * sides + (k + 1) % sides, i * sides + (k + 1) % sides) for i in range(n) for k in range(sides)]
        self.add(v, [q[::-1] for q in f] if self.inside_out(v, f, points[0]) else f, tone, bone)

    def inside_out(self, v, f, middle):
        a, b, c = (Vector(v[i]) for i in f[0][:3])
        return (b - a).cross(c - a).dot((a + c) / 2 - Vector(middle)) < 0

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


def skin(face, head, picture):
    v = head.v
    x, y, z = v.T
    # darker where light does not come, and gone towards the back
    fade = soft(-0.040, 0.030, y) * soft(0.020, 0.050, z + 0.35 * np.maximum(0, y))
    ear = soft(0.0905, 0.094, abs(x)) * soft(0.05, 0.03, y)
    tone = np.clip(hollow(head), 0, 1) * fade * (1 - 0.45 * ear)
    u, w = picture.uv(*wrapped(v))
    face.add(placed(v), [q[q >= 0] for q in head.f], tone, "head", np.stack([u, w], axis=1), {k: d * LARGE for k, d in head.shifts().items()})


def hollow(head, rays=90):
    """How open each place of the skin is to the air before it."""
    bm = bmesh.new()
    made = [bm.verts.new(p) for p in head.v]
    for q in head.f:
        bm.faces.new([made[i] for i in q[q >= 0]])
    bm.normal_update()
    tree = BVHTree.FromBMesh(bm)
    chance = random.Random(1)
    ways = []
    while len(ways) < rays:
        d = Vector((chance.gauss(0, 1), chance.gauss(0, 1), chance.gauss(0, 1))).normalized()
        ways.append(d)
    out = []
    for m in made:
        free = whole = 0.0
        for d in ways:
            k = d.dot(m.normal)
            if k > 0.05:
                whole += k
                hit = tree.ray_cast(m.co + m.normal * 0.0008, d, 0.05)
                free += k * (1.0 if hit[0] is None else min(1.0, hit[3] / 0.05) ** 1.5)
        out.append(free / max(1e-6, whole))
    bm.free()
    return 0.25 + 0.75 * np.clip((np.array(out) - 0.25) / 0.65, 0, 1)


def eyes(face, head):
    """Almonds of soft light in the openings of the skin, on each a lens with a light in it."""
    for side in (-1, 1):
        middle = np.array((side * EYE.x, EYE.y, EYE.z))
        name = "look_l" if side > 0 else "look_r"
        grid, _, _ = head.edge[side]

        def on(a, e, lift=0.0):
            r = np.sqrt(np.maximum(1e-9, BALL**2 - a**2)) + lift
            return middle + np.stack([side * a, r * np.cos(e), r * np.sin(e)], axis=1)

        def pieces(a, e, f, tone, bone, lift, hold=1.0):
            """Adds a surface on the ball, and lets the lids press it flat when they close."""
            u, l, c = head.shut(side, a)
            first = on(a, e, lift)
            k = np.clip((e - l) / np.maximum(1e-6, u - l), 0, 1)

            def between(up, down):
                """The same place when the lids are so far closed."""
                uu, ll = u + (c - u) * up, l + (c - l) * down
                return on(a, np.minimum(uu, np.maximum(ll, ll + (uu - ll) * k if hold else e)), lift) - first

            shifts = {"blink": between(0.985, 0.985), "smile": between(0.10, 2.2), "brows": between(-0.17, 0), "sad": between(0.16, 0)}
            face.add(placed(first), f if side > 0 else [q[::-1] for q in f], tone, bone, None, {n: d * LARGE for n, d in shifts.items()})

        # what is white in other eyes: dim, darker towards the lids
        n, m = 18, 7
        a = np.repeat(np.linspace(grid[0], grid[-1], n + 1), m + 1)
        k = np.tile(np.linspace(0, 1, m + 1), n + 1)
        u, l, _ = head.shut(side, a)
        tone = 0.17 + 0.16 * np.sin(np.pi * k) * np.sin(np.pi * np.repeat(np.linspace(0.05, 0.95, n + 1), m + 1))
        pieces(a, l + (u - l) * k, [(i * (m + 1) + j, i * (m + 1) + j + 1, (i + 1) * (m + 1) + j + 1, (i + 1) * (m + 1) + j) for i in range(n) for j in range(m)], tone, "head", 0.0)

        # the lens: a dark middle, a bright ring, soft rays, and a rim. It lies partly under the upper lid
        big, parts = 0.0170, 40
        across, high = -0.0005, float(np.interp(0.0, grid, (head.edge[side][1] + head.edge[side][2]) / 2)) + 0.03
        rings = [(0.0, 0.05), (0.36, 0.08), (0.43, 1.0), (0.52, 0.85), (0.68, 0.55), (0.80, 0.55), (0.88, 1.0), (0.94, 1.0), (1.02, 0.0)]
        a, e, tone = [across], [high], [rings[0][1]]
        for r, t in rings[1:]:
            for i in range(parts):
                w = 2 * math.pi * i / parts
                a.append(across + big * r * math.cos(w))
                e.append(high + big * r * math.sin(w) / BALL)
                tone.append(t * (1.0 if r < 0.4 or r > 0.85 else 0.80 + 0.35 * (i % 4 == 0) - 0.15 * (i % 2)) * (1.0 if r > 0.85 else 0.85 - 0.25 * math.sin(w)))
        a, e = np.array(a), np.array(e)
        u, l, _ = head.shut(side, a)
        e = np.minimum(np.maximum(e, l), u)
        f = [(0, 1 + (i + 1) % parts, 1 + i) for i in range(parts)]
        for r in range(len(rings) - 2):
            p, q = 1 + r * parts, 1 + (r + 1) * parts
            f += [(p + i, p + (i + 1) % parts, q + (i + 1) % parts, q + i) for i in range(parts)]
        pieces(a, e, f, np.clip(tone, 0, 1), name, 0.0006)
        # (once more, so that it is brighter than the skin can be)
        bright = [i for i in range(len(f)) if parts * 1 <= i]
        pieces(a, e, [f[i] for i in bright], np.clip(np.array(tone) * 0.55, 0, 1), name, 0.0009)
        # the light in it: one large, one small, both on the same side for both eyes
        for x, z, r, t in ((-0.0052, 0.0050, 0.0040, 1.0), (-0.0052, 0.0050, 0.0034, 1.0), (-0.0052, 0.0050, 0.0028, 1.0), (0.0046, -0.0058, 0.0018, 1.0)):
            w = np.linspace(0, 2 * np.pi, 15)[:-1]
            a = np.concatenate([[0], r * np.cos(w)]) + across + side * x
            e = np.concatenate([[0], r * np.sin(w)]) / BALL + high + z / BALL
            u, l, _ = head.shut(side, a)
            pieces(a, np.minimum(e, u), [(0, 1 + (i + 1) % 14, 1 + i) for i in range(14)], t, name, 0.0012)


# ── what goes round it ──

# how large each path is, how it leans towards the viewer and to the side, how many times over it has its beads, and how
# far below the eyes its middle is. None of them passes in front of the eyes, the nose or the mouth
PATHS = [(0.282, 57, -34, 3, 0.0), (0.292, -60, 28, 3, 0.0), (0.306, 66, 62, 3, 0.0), (0.205, 6, 7, 3, 0.285)]
CENTRE = EYES + Vector((0, -0.125, 0.0))
MIDDLES = [CENTRE - Vector((0, 0, p[4])) for p in PATHS]


def path(k):
    """The turn that lays the path of a ring from flat to where it is."""
    _, lean, side, *_ = PATHS[k]
    return Matrix.Rotation(math.radians(side), 4, "Y") @ Matrix.Rotation(math.radians(lean), 4, "X")


def rings(light):
    for k, (r, _, _, groups, _) in enumerate(PATHS):
        m = Matrix.Translation(MIDDLES[k]) @ path(k)
        for more, wide, tone in ((0.0, 0.0020, 0.85), (0.0095, 0.0009, 0.55)):
            light.tube([m @ Vector(((r + more) * math.cos(2 * math.pi * i / 72), (r + more) * math.sin(2 * math.pi * i / 72), 0)) for i in range(72)], wide, tone, f"ring_{k}", 5)
        for g in range(groups):
            at = 2 * math.pi * g / groups + 0.5 * k
            # as on an abacus: some pushed together, one apart
            for step, size, flat in ((0.0, 0.0135, 1.0), (0.082, 0.0092, 0.72), (0.146, 0.0092, 0.72), (0.52, 0.0092, 0.72)):
                a = at + step * 0.284 / r
                p = m @ Vector((r * math.cos(a), r * math.sin(a), 0))
                along = m.to_3x3() @ Vector((-math.sin(a), math.cos(a), 0))
                light.ball(p, size, 0.78 if flat < 1 else 0.62, f"ring_{k}", 9, 6, flat, along)
            a = at
            p = m @ Vector((r * math.cos(a), r * math.sin(a), 0))
            light.tube([p + (m.to_3x3() @ Vector((math.cos(a) * math.cos(w), math.sin(a) * math.cos(w), math.sin(w)))) * 0.0195 for w in (2 * math.pi * i / 16 for i in range(16))], 0.0010, 0.8, f"ring_{k}", 4)


def beam(light):
    """The cone of light it stands in, from the lens of the projector up to its chin."""
    ahead = (0.0, 0.96, 0.28)  # (as if all of it faced the viewer: no bright rims)
    n = 40
    for r0, r1, top, tone in ((0.135, 0.190, 0.21, 0.13), (0.060, 0.120, 0.225, 0.16)):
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
    # sparks of numbers that stand in the beam
    chance = random.Random(5)
    for i in range(26):
        a, r, z, high = chance.uniform(0, 6.28), chance.uniform(0.07, 0.17), chance.uniform(0.03, 0.21), chance.uniform(0.004, 0.018)
        p, w = at + Vector((r * math.cos(a), r * math.sin(a), z)), 0.0014
        v = [p + Vector((sx * w, 0, sz * high)) for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        light.add(v, [(0, 3, 2, 1)], 0.8 * (1 - z / 0.30), f"bits_{i % 2}", normal=ahead)


# ── how it moves ──

PIVOTS = {
    "root": (None, Vector((0, 0, 0))),
    "head": ("root", NECK),
    "look_l": ("head", Vector(placed(EYE))),
    "look_r": ("head", Vector(placed((-EYE.x, EYE.y, EYE.z)))),
    **{f"ring_{k}": ("root", MIDDLES[k]) for k in range(len(PATHS))},
    "dial": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
    "bits_0": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
    "bits_1": ("root", Vector((CENTRE.x, CENTRE.y + 0.02, FLOOR))),
}


def solve(pose):
    """The place of every bone from a pose in plain words: at, yaw, nod (down), tilt, look (right and up), turns, dial."""

    def about(p, m):
        return Matrix.Translation(p) @ m @ Matrix.Translation(-p)

    rx, ry, rz = (lambda a: Matrix.Rotation(a, 4, "X")), (lambda a: Matrix.Rotation(a, 4, "Y")), (lambda a: Matrix.Rotation(a, 4, "Z"))
    at = Matrix.Translation(Vector(pose.get("at", (0, 0, 0))))
    head = at @ about(NECK, rz(pose.get("yaw", 0)) @ rx(-pose.get("nod", 0)) @ ry(pose.get("tilt", 0)))
    move = {"head": head}
    x, z = pose.get("look", (0, 0))
    for b in ("look_l", "look_r"):
        move[b] = head @ about(PIVOTS[b][1], rz(-x) @ rx(z))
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


THIRD = 2 * math.pi / 3  # every path has its beads three times over: after a third of a turn it looks as at first


def turning(t, seconds, steps=((1, 0),) * 4):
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
    return {"at": (0.004 * wave(k, 1), 0, 0.007 * wave(k, 2)), "yaw": yaw, "nod": nod + 0.012 * wave(k, 2, 0.1), "tilt": 0.018 * wave(k, 1) + track(t, [(0, 0.0), (2.2, 0.0), (3.0, 0.05), (3.9, 0.05), (4.8, 0.0), (8, 0.0)]), "look": look, "turns": turning(t, 8, ((1, 0), (1, 4), (1, 0), (1, 4))), "sway": wave(k, 1), "dial": 2 * math.pi * k, "rise": wave(k, 2)}


def talk(t):
    """Eight seconds to the camera: small nods, its head a little to one side and to the other."""
    k = t / 8
    nod = track(t, [(0, 0), (0.45, 0.085), (0.9, -0.01), (1.35, 0.05), (1.9, 0.0), (2.7, -0.04), (3.2, 0.075), (3.7, 0.01), (4.4, 0.0), (4.9, 0.09), (5.4, 0.01), (5.8, 0.06), (6.3, 0.0), (7.0, -0.035), (7.5, 0.03), (8, 0)])
    tilt = track(t, [(0, 0), (0.8, 0.0), (1.6, 0.085), (2.6, 0.075), (3.4, -0.02), (4.3, -0.03), (5.0, -0.095), (5.9, -0.08), (6.7, 0.02), (7.3, 0.02), (8, 0)])
    yaw = track(t, [(0, 0), (1.0, 0.0), (1.7, 0.09), (2.5, 0.07), (3.3, -0.04), (4.2, -0.03), (5.0, -0.11), (5.8, -0.08), (6.6, 0.03), (8, 0)])
    look = track(t, [(0, (0, 0)), (1.0, (0, 0)), (1.6, (0.05, 0.0)), (2.5, (0.04, 0)), (3.2, (-0.02, 0)), (4.4, (-0.02, 0)), (5.0, (-0.06, 0)), (5.8, (-0.05, 0)), (6.2, (0, 0)), (6.35, (0.10, 0.08)), (6.85, (0.10, 0.08)), (7.0, (0, 0)), (8, (0, 0))])
    return {"at": (0.005 * wave(k, 1), 0, 0.006 * wave(k, 3)), "yaw": yaw, "nod": nod, "tilt": tilt, "look": look, "turns": turning(t, 8, ((1, 8), (1, 5), (1, 0), (1, 6))), "sway": wave(k, 1), "dial": 2 * math.pi * k, "rise": wave(k, 3)}


def work(t):
    """Eight seconds at the table beside it: it looks over there, goes through what it sees, and counts."""
    there = ease(0, 1.1, t) * (1 - ease(6.8, 7.9, t))
    look = track(t, [(0, (0, 0)), (0.15, (-0.16, -0.05)), (1.0, (-0.08, -0.06)), (1.6, (-0.14, -0.04)), (2.2, (-0.05, -0.08)), (2.9, (-0.15, -0.05)), (3.6, (-0.04, -0.03)), (4.3, (-0.13, -0.08)), (5.0, (-0.08, -0.05)), (5.4, (0.02, 0.10)), (6.3, (0.02, 0.10)), (6.7, (0.08, 0.0)), (7.8, (0, 0)), (8, (0, 0))])
    # when it is through it looks up for a moment, as one does with a sum in one's head
    think = ease(5.2, 5.8, t) * (1 - ease(6.3, 6.9, t))
    return {"at": (-0.010 * there, 0, 0.006 * wave(t / 8, 3)), "yaw": 0.46 * there - 0.14 * think, "nod": 0.14 * there - 0.20 * think + 0.012 * wave(t / 8, 4), "tilt": 0.05 * there - 0.09 * think, "look": look, "turns": turning(t, 8, ((1, 16), (1, 12), (2, 14), (1, 10))), "sway": wave(t / 8, 1), "dial": 4 * math.pi * t / 8, "rise": wave(t / 8, 4)}


def glad(t):
    """Two seconds: it bobs up with a small wag of its head, and all beads go round at once."""
    hop = math.sin(math.pi * min(1, max(0, (t - 0.10) / 0.62))) if t < 0.72 else 0.35 * math.sin(math.pi * min(1, max(0, (t - 0.72) / 0.45)))
    wag = math.sin(2 * math.pi * (t - 0.15) / 0.8) * ease(0.1, 0.4, t) * (1 - ease(1.1, 1.8, t))
    k = ease(0.05, 1.75, t)
    return {"at": (0, 0, 0.022 * hop), "tilt": 0.085 * wag, "nod": -0.09 * hop + track(t, [(0, 0), (1.05, 0), (1.3, 0.085), (1.55, 0.0), (2, 0)]), "yaw": 0.03 * wag, "look": (0, 0), "turns": [THIRD * n * k * (-1) ** i for i, n in enumerate((3, 3, 4, 2))], "sway": 0, "dial": 2 * math.pi * k, "rise": math.sin(math.pi * k)}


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
    i = bpy.data.images.new("tally", SIZE, SIZE, is_data=True)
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
    head = Head()
    picture = drawn(head)
    face, light = Light(), Light()
    skin(face, head, picture)
    eyes(face, head)
    rings(light)
    beam(light)
    look = material(picture)
    frame = skeleton()
    for o in (face.object("tally_face", look, True), light.object("tally", look)):
        o.parent = frame
        o.modifiers.new("skeleton", "ARMATURE").object = frame
    animate(frame)
    out = ROOT / "assets/models/tally.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="JPEG", export_jpeg_quality=88, export_image_quality=88, export_animation_mode="ACTIONS", export_optimize_animation_size=True, export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_morph_normal=True, export_try_sparse_sk=False)
    finish(out)


if __name__ == "__main__":
    main()
