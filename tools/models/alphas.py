"""What the alphas wear, so that one sees from afar which of the five sorts it is: a crown and a mane,
plates, bladders and sails, sacs with young in them, or new growth with green veins.

    flatpak run org.blender.Blender --background --python-exit-code 1 --python $PWD/tools/models/alphas.py

All of it is one file, `alphas.glb`. Every piece in it is called `kind/breed/bone/part` and lies where it
sits on the standing body of that kind; the game hangs it on that bone (see docs/models.md). It is fitted
by measuring: rays from all sides tell how far the body reaches there. What that doesn't settle is in the
table `BODIES`. There are no textures, only colours in the corners.
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

# what each body is measured by: the bones of its trunk (the first ones carry the dress), where the dress
# begins and ends along it, how large it is made, and what carries the crown
BODIES = {
    "crawler": dict(trunk=["chest", "belly"], front=0.17, rear=-0.31, head="head"),
    "skitterer": dict(trunk=["chest", "belly"], front=0.15, rear=-0.20, head="head", size=0.86),
    "shellback": dict(trunk=["body", "band_0", "band_1", "band_2", "band_3", "band_4"], front=0.26, rear=-0.38, head="head", size=1.2),
    "brood": dict(trunk=["chest", "sack"], front=0.17, rear=-0.40, head="head", size=1.1),
    "magmite": dict(trunk=["chest", "hips"], front=0.27, rear=-0.36, head="head", size=1.1),
    "wraith": dict(trunk=["core", "back_0", "back_1"], also=["rag_0", "rag_1", "rag_2", "rag_3", "rag_4"], front=0.27, rear=-0.34, head="head"),
    "husk": dict(trunk=["chest", "belly"], front=0.17, rear=-0.31, head="head"),
    "shard": dict(trunk=["body"], front=0.14, rear=-0.12, head="body", size=0.55),
    "geode": dict(trunk=["body"], front=0.19, rear=-0.29, head="head", size=1.05),
    "spore": dict(trunk=["bag"], front=0.17, rear=-0.20, head="bag"),
    "manta": dict(trunk=["body"], front=0.24, rear=-0.20, head="head"),
}
WALKERS = [k for k in BODIES if k not in ("spore", "manta")]

IVORY, DUSK = (0.80, 0.62, 0.36), (0.13, 0.060, 0.035)
IRON, DARK_IRON, BRIGHT = (0.042, 0.046, 0.060), (0.012, 0.013, 0.019), (0.80, 0.80, 0.82)
PALE, MINT = (0.70, 0.84, 0.56), (0.17, 0.44, 0.16)
GAS, RIB = (0.46, 0.30, 0.62), (0.075, 0.035, 0.11)

chance = random.Random(11)


def mixed(a, b, k):
    k = min(1, max(0, k))
    return tuple(x + (y - x) * k for x, y in zip(a, b))


class Piece:
    """Faces with a colour, and perhaps a place along a vein, for each corner."""

    def __init__(self):
        self.points, self.faces, self.colours, self.along, self.smooth, self.stuff = [], [], [], [], [], []

    def outward(self, first, way):
        """Turns the faces from number `first` on so that they look along `way(middle)`: the game doesn't
        draw their backs."""
        for i in range(first, len(self.faces)):
            p = [Vector(self.points[k]) for k in self.faces[i]]
            middle = sum(p, Vector()) / len(p)
            across = (p[2] - p[0]).cross(p[-1] - p[1]) if len(p) > 3 else (p[1] - p[0]).cross(p[2] - p[0])
            if across.dot(way(middle)) < 0:
                for each in (self.faces, self.colours, self.along):
                    each[i] = each[i][::-1]

    def grid(self, rows, colour, stuff, smooth=True, closed=False, along=None):
        """A sheet through rows of points. `colour(i, j)` is that of point j in row i."""
        base, wide = len(self.points), len(rows[0])
        self.points += [tuple(p) for row in rows for p in row]
        for i in range(len(rows) - 1):
            for j in range(wide if closed else wide - 1):
                corners = [(i, j), (i, (j + 1) % wide), (i + 1, (j + 1) % wide), (i + 1, j)]
                self.face([base + a * wide + b for a, b in corners], [colour(a, b) for a, b in corners], stuff, smooth, [along(a) if along else 0 for a, _ in corners])

    def face(self, corners, colours, stuff, smooth=False, along=None):
        self.faces.append(corners)
        self.colours.append(colours)
        self.along.append(along or [0] * len(corners))
        self.smooth.append(smooth)
        self.stuff.append(stuff)

    def fan(self, middle, ring, colour, stuff, smooth=False, inner=None):
        base = len(self.points)
        self.points += [tuple(middle), *(tuple(p) for p in ring)]
        n = len(ring)
        for i in range(n):
            self.face([base, base + 1 + i, base + 1 + (i + 1) % n], [inner or colour, colour, colour], stuff, smooth)

    def tube(self, points, radii, sides, colour, stuff, along=None, smooth=True, steps=4):
        """A tube on a curve through the points. `colour(k)` and `along(k)` are for k from 0 to 1 of its length."""
        p = [Vector(q) for q in points]
        p = [2 * p[0] - p[1], *p, 2 * p[-1] - p[-2]]
        way, size = [], []
        for n, (a, b, c, d) in enumerate(zip(p, p[1:], p[2:], p[3:])):
            for i in range(steps + (n == len(p) - 4)):
                t = i / steps
                way.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
                size.append(radii[n] * (1 - t) + radii[min(n + 1, len(radii) - 1)] * t)
        rows, side = [], None
        for i, at in enumerate(way):
            ahead = (way[min(i + 1, len(way) - 1)] - way[max(i - 1, 0)]).normalized()
            side = (ahead.orthogonal() if side is None else side - ahead * side.dot(ahead)).normalized()
            up = ahead.cross(side)
            rows.append([at + size[i] * (math.cos(TURN * k / sides) * side + math.sin(TURN * k / sides) * up) for k in range(sides)])
        last, first = len(rows) - 1, len(self.faces)
        self.grid(rows, lambda i, _: colour(i / last), stuff, smooth, True, (lambda i: along(i / last)) if along else None)
        self.outward(first, lambda p: p - min(way, key=lambda q: (q - p).length_squared))

    def egg(self, at, size, colour, stuff, turn=None, detail=(12, 8), lobes=0, deep=0.0):
        """`colour(up, round)`: from 1 at its top to -1. With `lobes` it is drawn in along so many ribs."""
        across, down = detail
        turn = turn or Quaternion()
        rows = []
        for i in range(down + 1):
            a = math.pi * i / down
            row = []
            for j in range(across):
                b = TURN * j / across
                r = 1 - deep * math.sin(a) * (0.5 + 0.5 * math.cos(b * lobes)) ** 3
                row.append(Vector(at) + turn @ Vector((size[0] * r * math.sin(a) * math.cos(b), size[1] * r * math.sin(a) * math.sin(b), size[2] * math.cos(a))))
            rows.append(row)
        first = len(self.faces)
        self.grid(rows, lambda i, j: colour(math.cos(math.pi * i / down), TURN * j / across), stuff, True, True)
        self.outward(first, lambda p: p - Vector(at))


TURN = 2 * math.pi


class Body:
    """A creature as it stands: how far its trunk reaches in each direction, and which bone is where."""

    def __init__(self, kind):
        self.kind, about = kind, BODIES[kind]
        self.size, self.head = about.get("size", 1.0), about["head"]
        self.front, self.rear = about["front"], about["rear"]
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{kind}.glb"))
        new = [o for o in bpy.data.objects if o not in before]
        trunk, self.carry = about["trunk"] + about.get("also", []), about["trunk"]
        corners, faces, self.owner, heads = [], [], [], []
        everything = ([], [])
        for o in (o for o in new if o.type == "MESH" and o.vertex_groups):
            names = {g.index: g.name for g in o.vertex_groups}
            own = [names[max(v.groups, key=lambda g: g.weight).group] for v in o.data.vertices]
            at = [o.matrix_world @ v.co for v in o.data.vertices]
            base, all_base = len(corners), len(everything[0])
            corners += at
            self.owner += own
            everything[0].extend(at)
            for p in o.data.polygons:
                everything[1].append([all_base + i for i in p.vertices])
                if all(own[i] in trunk for i in p.vertices):
                    faces.append([base + i for i in p.vertices])
            heads += [p for p, w in zip(at, own) if w == self.head]
        for o in new:
            bpy.data.objects.remove(o)
        self.corners = corners
        self.skin = BVHTree.FromPolygons(corners, faces)
        self.whole = everything
        inside = [p for p, w in zip(corners, self.owner) if w in trunk]
        self.rows = 25
        middle = []
        for i in range(self.rows):
            y = self.y(i / (self.rows - 1))
            z = sorted(p.z for p in inside if abs(p.y - y) < 0.04) or [0.15]
            middle.append(z[0] + 0.42 * (z[-1] - z[0]))
        self.middle = [sum(middle[max(0, i - 4) : i + 5]) / len(middle[max(0, i - 4) : i + 5]) for i in range(self.rows)]
        # how far it reaches, every so many degrees round its axis; then softened, so that no spike of it counts
        self.angles = range(-110, 111, 10)
        far = []
        for i in range(self.rows):
            row = []
            for a in self.angles:
                way = Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))
                axis = Vector((0, self.y(i / (self.rows - 1)), self.middle[i]))
                hit = self.skin.ray_cast(axis + way * 2, -way, 2)[0]
                row.append((hit - axis).length if hit else None)
            far.append(row)
        known = [x for row in far for x in row if x]
        usual = sum(known) / len(known)
        far = np.array([[x or usual * 0.7 for x in row] for row in far])
        for _ in range(3):
            wide = np.pad(far, 1, mode="edge")
            far = 0.4 * wide[1:-1, 1:-1] + 0.15 * (wide[:-2, 1:-1] + wide[2:, 1:-1] + wide[1:-1, :-2] + wide[1:-1, 2:])
        self.far = far
        self.width = float(far[:, abs(np.array(list(self.angles))) > 60].mean())
        crown = sorted(heads, key=lambda p: -p.z)[: max(1, len(heads) // 12)]
        self.top = sum(crown, Vector()) / len(crown)
        if self.head in self.carry:
            self.top = self.at(0.04, 0)

    def y(self, t):
        return self.front + (self.rear - self.front) * t

    def at(self, t, a, lift=0.0):
        """A point over its back: `t` from 0 in front to 1 behind, `a` in degrees from the top to a side."""
        i, j = np.clip(t, 0, 1) * (self.rows - 1), np.clip((a + 110) / 10, 0, len(self.angles) - 1)
        i0, j0 = min(int(i), self.rows - 2), min(int(j), len(self.angles) - 2)
        u, v = i - i0, j - j0
        f = self.far
        r = (f[i0, j0] * (1 - u) + f[i0 + 1, j0] * u) * (1 - v) + (f[i0, j0 + 1] * (1 - u) + f[i0 + 1, j0 + 1] * u) * v
        z = self.middle[i0] * (1 - u) + self.middle[i0 + 1] * u
        r = float(r) + lift
        return Vector((math.sin(math.radians(a)) * r, self.y(t), z + math.cos(math.radians(a)) * r))

    def out(self, t, a):
        """Straight away from its skin there."""
        along, across = self.at(t + 0.06, a) - self.at(t - 0.06, a), self.at(t, a + 9) - self.at(t, a - 9)
        n = along.cross(across).normalized()
        return n if n.dot(Vector((math.sin(math.radians(a)), 0, math.cos(math.radians(a))))) > 0 else -n

    def bone(self, p):
        near = min((i for i, w in enumerate(self.owner) if w in self.carry), key=lambda i: (self.corners[i] - p).length_squared)
        return self.owner[near]


class Dress:
    """All that one kind wears as one breed: pieces by the bone they hang on, and things used more than once."""

    def __init__(self, body, breed):
        self.body, self.breed, self.pieces, self.things = body, breed, {}, []

    def on(self, bone, part):
        return self.pieces.setdefault((bone, part), Piece())

    def at(self, t, a, part):
        return self.on(self.body.bone(self.body.at(t, a)), part)

    def thing(self, mesh, bone, part, place):
        self.things.append((mesh, bone, part, place))


def leader(d):
    """A crown of horns that is wider than its body, and a mane that burns."""
    b, k = d.body, d.body.size
    horn = lambda q: mixed(DUSK, IVORY, q * 2.2)
    crown = d.on(b.head, "horns")
    for s in (-1, 1):
        for out, up, back, long, thick in ((1.0, 0.75, 0.05, 0.42, 0.040), (0.72, 0.95, -0.55, 0.30, 0.030), (1.0, 0.25, 0.55, 0.22, 0.026)):
            way = Vector((s * out, back, up)).normalized()
            long, thick = long * k, thick * k
            root = b.top + Vector((s * 0.035 * k, -0.02 * k, -0.02 * k))
            # out to the side, and then its point turns up and in
            crown.tube([root - way * thick, root + way * long * 0.38, root + way * long * 0.72 + Vector((s * 0.02, 0.02, 0.05)) * k, root + way * long * 0.92 + Vector((-s * 0.03, 0.05, 0.16)) * k], [thick, thick * 0.92, thick * 0.6, 0.002], 7, horn, "horn")
    rows = 6
    for i in range(rows):
        t = 0.06 + 0.86 * i / (rows - 1)
        for a in (0, -34, 34) if i % 2 == 0 else (-18, 18, -56, 56):
            long = (0.27 - 0.13 * t) * (1.0 - 0.0035 * abs(a)) * k
            root, out = b.at(t, a), b.out(t, a)
            way = (out + Vector((0, -0.55, 0.25))).normalized()
            d.at(t, a, "horns").tube([root - out * 0.02 * k, root + way * long * 0.35], [0.026 * k, 0.017 * k], 5, horn, "horn", steps=1)
            d.at(t, a, "mane").tube([root + way * long * 0.30, root + way * long * 0.62, root + way * long + Vector((0, -0.05, 0)) * k], [0.0185 * k, 0.0125 * k, 0.001], 5, lambda q: mixed((1, 0.16, 0.005), (1, 0.50, 0.06), q), "mane", steps=2)


def slab(piece, b, t, a, long, wide, low, high, thick, point=0.25):
    """A thick plate of iron over the back, its rear edge raised over the next one."""
    outline = [(-0.78, 1.0), (0.78, 1.0), (1.0, 0.62), (0.96, -0.55), (0.5, -1.0 - point * 0.5), (0.0, -1.0 - point), (-0.5, -1.0 - point * 0.5), (-0.96, -0.55), (-1.0, 0.62)]

    def place(u, v, lift):
        rise = low + (high - low) * (0.5 - v / 2)
        return b.at(t - v * long, a + u * wide, rise + lift)

    first = len(piece.faces)
    tone = mixed(DARK_IRON, IRON, chance.uniform(0.55, 1.15))
    rings = [[place(u * k, v * k, h) for u, v in outline] for k, h in ((0.97, -thick * 0.6), (1.0, thick * 0.35), (0.86, thick))]
    piece.grid([rings[1], rings[0]], lambda *_: mixed(tone, DARK_IRON, 0.75), "iron", False, True)
    # a bright worn edge is what makes it iron
    piece.grid([rings[2], rings[1]], lambda i, _: mixed(BRIGHT, tone, 0.10 + 0.25 * i), "iron", False, True)
    middle = [place(u * 0.45, v * 0.45, thick * 1.05) for u, v in outline]
    piece.grid([middle, rings[2]], lambda i, _: tone if i else mixed(tone, BRIGHT, 0.12), "iron", False, True)
    piece.fan(place(0, 0, thick * 1.1), middle, mixed(tone, BRIGHT, 0.12), "iron")
    under = place(0, 0, -thick * 2)
    piece.outward(first, lambda p: p - under)


def plated(d):
    """Overlapping plates of iron, from the neck to the tail and down both sides."""
    b, k = d.body, d.body.size
    rows = 4
    for i in reversed(range(rows)):
        t = 0.08 + 0.84 * i / (rows - 1)
        bulge = 1.0 - 0.25 * abs(t - 0.45)
        for a, wide in ((-82, 30), (82, 30), (-42, 27), (42, 27), (0, 26)):
            lift = (0.030 if a == 0 else 0.018 if abs(a) < 50 else 0.008) * k
            slab(d.at(t, a, "plates"), b, t + 0.02 * (abs(a) > 20), a, 0.185, wide * bulge, lift, lift + 0.060 * k, 0.026 * k)
        # a stud on each of those beside the middle
        for a in (-42, 42):
            p, out = b.at(t - 0.02, a, 0.066 * k), b.out(t, a)
            d.at(t, a, "plates").egg(p, (0.021 * k,) * 3, lambda up, _: mixed(IRON, BRIGHT, 0.5 + up / 2), "iron", out.to_track_quat("Z", "Y"), (6, 4))
    # a shield over its brow
    brow = d.on(b.head, "plates")
    for s in (-1, 0, 1):
        at, wide = b.top + Vector((s * 0.062, 0.025 - 0.02 * abs(s), 0.018 - 0.022 * abs(s))) * k, 0.040 * k
        up = Vector((s * 0.55, 0.35, 1)).normalized()
        turn = up.to_track_quat("Z", "Y").to_matrix()
        shape = [(-0.8, 1.1), (0.8, 1.1), (1.0, 0.2), (0.6, -1.1), (-0.6, -1.1), (-1.0, 0.2)]
        ring = lambda q, h: [at + turn @ Vector((u * wide * q, v * wide * 1.3 * q, h * k)) for u, v in shape]
        first = len(brow.faces)
        brow.grid([ring(1.0, 0.0), ring(1.0, -0.03)], lambda *_: DARK_IRON, "iron", False, True)
        brow.grid([ring(0.78, 0.020), ring(1.0, 0.0)], lambda *_: mixed(BRIGHT, IRON, 0.2), "iron", False, True)
        brow.fan(at + up * 0.024 * k, ring(0.78, 0.020), IRON, "iron")
        brow.outward(first, lambda p: p - at + up * 0.06 * k)


def brooding(d):
    """Three rows of sacs, from the shoulders back; each row bursts at once."""
    b, k = d.body, d.body.size
    for n, (t, large) in enumerate(((0.12, 0.072), (0.47, 0.090), (0.86, 0.098))):
        places = ((0.0, 0, 1.12), (0.05, -50, 0.95), (0.05, 50, 0.95))
        for i, (behind, a, size) in enumerate(places):
            r = large * size * k
            at, out = b.at(t + behind, a), b.out(t + behind, a)
            way = (out + Vector((0, 0, 0.35))).normalized()
            turn = way.to_track_quat("Z", "Y") @ Quaternion((0, 0, 1), chance.uniform(0, TURN))
            place = Matrix.Translation(at + way * r * 0.45) @ turn.to_matrix().to_4x4() @ Matrix.Scale(r, 4)
            bone = b.bone(at)
            for thing in ("sac", "young", "torn"):
                d.thing(thing, bone, f"{thing}_{n}_{i}", place)


def mending(d):
    """Pale new skin, leaves that have just opened, and veins along which its light runs."""
    b, k = d.body, d.body.size
    green = lambda _: (1, 1, 1)

    def line(t0, t1, a0, a1, lift):
        """Never quite straight: it has grown."""
        return [b.at(t + 0.030 * math.sin(a * 0.085 + t * 9), a + 7 * math.sin(t * 13 + a * 0.02), lift * k) for q in (0, 0.33, 0.67, 1) for t, a in [(t0 + (t1 - t0) * q, a0 + (a1 - a0) * q)]]

    def vein(t0, t1, a0, a1, thick, begin):
        """Cut where the bone changes, so that it bends with the body."""
        parts = 4 if abs(t1 - t0) > 0.5 else 1
        for i in range(parts):
            q0, q1 = i / parts, (i + 1.06) / parts
            t = lambda q: t0 + (t1 - t0) * q
            a = lambda q: a0 + (a1 - a0) * q
            points = line(t(q0), t(q1), a(q0), a(q1), 0.012)
            reach = abs(t1 - t0) + abs(a1 - a0) / 110
            run = lambda q: begin + reach * (q0 + (q1 - q0) * q)
            r = [thick * k * (1 - 0.68 * (q0 + (q1 - q0) * q)) for q in (0, 0.33, 0.67, 1)]
            d.at(t((q0 + q1) / 2), a((q0 + q1) / 2), "veins").tube(points, r, 6, green, "vein", run, steps=2)

    vein(0.0, 1.0, 0, 0, 0.022, 0.0)
    for i in range(4):
        t = 0.10 + 0.24 * i
        for s in (-1, 1):
            vein(t, t + 0.14, 0, s * 84, 0.018, t)
            # it forks
            vein(t + 0.06, t - 0.03, s * 36, s * 76, 0.011, t + 0.3)
            # new skin on both sides of it
            for a, size in ((32, 0.058), (64, 0.048)):
                at, out = b.at(t + 0.06 + 0.11, s * a, -0.012 * k), b.out(t + 0.15, s * a)
                size *= k * chance.uniform(0.9, 1.1)
                d.at(t + 0.15, s * a, "growth").egg(at, (size, size * 0.92, 0.030 * k), lambda up, _: mixed(MINT, PALE, up * 0.9), "growth", out.to_track_quat("Z", "Y"), (10, 6))
            # and a leaf at its end
            t1, a1 = t + 0.13, s * (70 if i % 2 else 52)
            root, out = b.at(t1, a1), b.out(t1, a1)
            way = (out + Vector((s * 0.5, -0.35, 0.1))).normalized()
            across = way.cross(out + Vector((0, 0.3, 0))).normalized()
            long, wide = 0.135 * k, 0.046 * k
            shape = [(0.0, 0.12), (0.3, 0.8), (0.6, 1.0), (0.85, 0.55), (1.0, 0.02)]
            rows = [[root + way * long * v + out * 0.05 * k * math.sin(v * 2.4) + across * wide * w * u + out * abs(u) * wide * 0.35 for u in (-1, 0, 1)] for v, w in shape]
            leaf = d.at(t1, a1, "growth")
            first = len(leaf.faces)
            leaf.grid(rows, lambda i, j: mixed(MINT, PALE, i / 4 if j == 1 else 0.5 + i / 8), "growth")
            leaf.outward(first, lambda _: Vector((0, 0, 1)))
            first = len(leaf.faces)
            leaf.grid(rows, lambda *_: MINT, "growth")
            leaf.outward(first, lambda _: Vector((0, 0, -1)))
    for i, (t, a, turn) in enumerate(((0.30, -24, 0.5), (0.66, 27, -0.6), (0.10, 30, -0.3), (0.86, -26, 0.35), (0.50, 48, 0.9))):
        at, out = b.at(t, a, 0.016 * k), b.out(t, a)
        place = Matrix.Translation(at) @ (out.to_track_quat("Z", "Y") @ Quaternion((0, 0, 1), turn)).to_matrix().to_4x4() @ Matrix.Scale(0.085 * k, 4)
        d.thing("wound", b.bone(at), f"wound_{i}", place)


def drifter(d):
    """Bladders of gas that carry it, and sails as wide as it is long."""
    b = d.body
    high = 0.90 if b.kind == "manta" else 0.80
    skin = lambda up, r: mixed(mixed(GAS, (0.86, 0.72, 0.90), 0.1 + 0.8 * up), RIB, 0.95 * (0.5 + 0.5 * math.cos(r * 8)) ** 6)
    if b.kind == "manta":
        bags = [((0, 0.02, high + 0.20), (0.150, 0.215, 0.150)), ((0.165, -0.07, high + 0.13), (0.110, 0.170, 0.110)), ((-0.165, -0.07, high + 0.13), (0.110, 0.170, 0.110))]
    else:
        bags = [((0, -0.05, high + 0.33), (0.190, 0.190, 0.200)), ((0.225, 0.02, high + 0.17), (0.145, 0.150, 0.165)), ((-0.225, 0.02, high + 0.17), (0.145, 0.150, 0.165))]
    carry = b.carry[0]
    for i, (at, size) in enumerate(bags):
        turn = Quaternion((0, 1, 0), 0.35 * (at[0] > 0) - 0.35 * (at[0] < 0))
        if b.kind == "manta":
            # its ribs run from its nose to its tail
            turn = turn @ Quaternion((1, 0, 0), math.pi / 2)
            size = (size[0], size[2], size[1])
        bag = Piece()
        bag.egg((0, 0, 0), size, skin, "gas", turn, (24, 10), 8, 0.10)
        d.thing(bag, carry, f"bladder_{i}", Matrix.Translation(at))
    for n, s in ((0, 1), (1, -1)):
        root = Vector((s * (0.10 if b.kind == "manta" else 0.17), -0.06, high - 0.02))
        sail, fingers = Piece(), 6
        rows, span = [], 0.62 if b.kind == "manta" else 0.52
        ends = []
        for i in range(fingers):
            a = math.radians(38 - 118 * i / (fingers - 1))
            long = span * (1.0 - 0.10 * i + 0.04 * math.sin(i * 2))
            ends.append((a, long))
        fine = 4
        for r in range(5):
            q = 0.10 + 0.90 * r / 4
            row = []
            for i in range((fingers - 1) * fine + 1):
                f, part = divmod(i, fine)
                part /= fine
                (a0, l0), (a1, l1) = ends[f], ends[min(f + 1, fingers - 1)]
                a, long = a0 + (a1 - a0) * part, l0 + (l1 - l0) * part
                # hollow between its fingers, and its edge drawn in
                sag = math.sin(math.pi * part)
                long *= 1 - 0.13 * sag * q
                row.append(Vector((s * math.cos(a) * long * q, math.sin(a) * long * q, 0.12 * math.sin(q * 2.2) - 0.035 * sag * q)))
            rows.append(row)
        tone = lambda i, j: mixed(mixed(GAS, (0.24, 0.10, 0.36), 0.9 - 0.22 * i), RIB, 0.5 if j % fine == 0 else 0)
        sail.grid(rows, tone, "sail")
        for i in range(fingers):
            points = [Vector((0, 0, 0.0))] + [rows[r][i * fine] + Vector((0, 0, 0.004)) for r in (1, 2, 4)]
            sail.tube(points, [0.017, 0.013, 0.009, 0.003], 5, lambda q: mixed(RIB, IVORY, q * 0.8), "horn", steps=1)
        d.thing(sail, carry, f"sail_{n}", Matrix.Translation(root))


def sac():
    """Light within, and a skin round it."""
    p = Piece()
    p.egg((0, 0, 0), (0.80, 0.80, 0.86), lambda up, _: mixed((0.60, 0.10, 0.004), (1.0, 0.60, 0.10), 0.25 + 0.75 * up), "lit", None, (10, 6))
    p.egg((0, 0, 0), (1.0, 1.0, 1.08), lambda up, _: mixed((0.60, 0.16, 0.02), (0.95, 0.65, 0.20), 0.3 + 0.7 * up), "skin", None, (14, 7))
    p.tube([(0, 0, -0.9), (0, 0, -0.55), (0, 0, -0.30)], [1.0, 0.98, 0.80], 10, lambda q: mixed((0.10, 0.03, 0.04), (0.45, 0.13, 0.06), q), "growth", steps=1)
    return p


def young():
    """Curled up, with legs drawn in: only its outline is seen."""
    p, black = Piece(), (0.035, 0.008, 0.012)
    ring = [Vector((0.44 * math.cos(a), 0.44 * math.sin(a), 0.74)) for a in np.linspace(-0.4, 3.9, 5)]
    p.tube(ring, [0.22, 0.27, 0.24, 0.15, 0.05], 6, lambda _: black, "lit", steps=1)
    p.egg(ring[0] + Vector((-0.02, -0.10, 0)), (0.28, 0.26, 0.22), lambda *_: black, "lit", None, (6, 4))
    for i in range(4):
        a = 0.1 + i * 0.75
        way = Vector((math.cos(a), math.sin(a), 0))
        p.tube([way * 0.45 + Vector((0, 0, 0.78)), way * 0.72 + Vector((0, 0, 0.66)), way * 0.66 + Vector((0.12, -0.12, 0.60))], [0.07, 0.05, 0.02], 4, lambda _: black, "lit", steps=1)
    return p


def torn():
    """What is left of a sac: a ragged rim, wet inside."""
    p, n = Piece(), 11
    lip = [0.10 + 0.34 * abs(math.sin(i * 2.3 + 0.5)) for i in range(n)]
    ring = lambda r, z: [Vector((r * math.cos(TURN * i / n), r * math.sin(TURN * i / n), z(i))) for i in range(n)]
    skin, wet = (0.30, 0.10, 0.06), (0.30, 0.03, 0.02)
    p.grid([ring(1.08, lambda i: lip[i] - 0.45), ring(0.98, lambda _: -0.95)], lambda i, _: mixed((0.62, 0.30, 0.16), skin, i), "growth", True, True)
    p.outward(0, lambda q: Vector((q.x, q.y, 0)))
    first = len(p.faces)
    p.grid([ring(0.45, lambda _: -0.72), ring(1.08, lambda i: lip[i] - 0.45)], lambda i, _: mixed(wet, (0.50, 0.16, 0.09), i), "growth", True, True)
    p.fan((0, 0, -0.75), ring(0.45, lambda _: -0.72), wet, "growth", True)
    p.outward(first, lambda q: Vector((-q.x, -q.y, 0.3)))
    return p


def wound():
    """A gash, open to the raw flesh: the game closes it from its sides."""
    p, n = Piece(), 12
    ring = lambda k, z: [Vector((0.34 * k * math.sin(TURN * i / n) * (1 + 0.42 * math.sin(i * 2.6)), 1.15 * k**0.5 * math.cos(TURN * i / n), z)) for i in range(n)]
    p.grid([ring(0.62, 0.10), ring(1.0, 0.0)], lambda *_: (0.045, 0.0, 0.006), "lit", True, True)
    p.fan((0, 0, 0.06), ring(0.62, 0.10), (0.38, 0.0, 0.008), "lit", True, (0.85, 0.06, 0.03))
    p.outward(0, lambda q: Vector((q.x, q.y, 1)))
    return p


THINGS = {"sac": sac, "young": young, "torn": torn, "wound": wound}
STUFFS = {  # as it looks in the portraits; the game has its own (crates/game/src/dress.rs)
    "horn": dict(rough=0.45), "iron": dict(rough=0.38, metal=0.45), "growth": dict(rough=0.6), "gas": dict(rough=0.35),
    "sail": dict(rough=0.5, solid=0.9), "mane": dict(glow=1.2), "lit": dict(glow=0.8), "skin": dict(rough=0.2, glow=0.1, solid=0.35), "vein": dict(glow=0.9, tint=(0.03, 0.85, 0.10)),
}


def stuffs():
    for name, about in STUFFS.items():
        m = bpy.data.materials.new(name)
        m["alpha"] = True
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = nodes["Principled BSDF"]
        given = nodes.new("ShaderNodeVertexColor")
        for socket in ("Base Color", "Emission Color"):
            if "tint" in about:
                shader.inputs[socket].default_value = (*about["tint"], 1)
            else:
                links.new(given.outputs["Color"], shader.inputs[socket])
        shader.inputs["Emission Strength"].default_value = about.get("glow", 0)
        shader.inputs["Roughness"].default_value = about.get("rough", 0.5)
        shader.inputs["Metallic"].default_value = about.get("metal", 0)
        shader.inputs["Alpha"].default_value = about.get("solid", 1)
        if "solid" in about:
            m.surface_render_method = "BLENDED"


def shaded(piece, around):
    """Darker where little sky is seen. `around` is what stands in the way."""
    ways = [Vector((math.sin(a) * math.cos(b), math.sin(a) * math.sin(b), math.cos(a))) for a, n in ((0.0, 1), (0.6, 6), (1.15, 8)) for b in (TURN * i / n for i in range(n))]
    dark = []
    for p in piece.points:
        p = Vector(p)
        dark.append(sum(around.ray_cast(p + w * 0.012, w, 0.25)[0] is not None for w in ways) / len(ways))
    for face, colours, stuff in zip(piece.faces, piece.colours, piece.stuff):
        if stuff in ("horn", "iron", "growth"):
            colours[:] = [tuple(x * (1 - 0.62 * dark[i]) for x in c) for i, c in zip(face, colours)]


def mesh(name, piece):
    m = bpy.data.meshes.new(name)
    m.from_pydata(piece.points, [], piece.faces)
    used = list(dict.fromkeys(piece.stuff))
    for each in used:
        m.materials.append(bpy.data.materials[each])
    m.polygons.foreach_set("material_index", [used.index(s) for s in piece.stuff])
    m.polygons.foreach_set("use_smooth", piece.smooth)
    colour = m.color_attributes.new("colour", "FLOAT_COLOR", "CORNER")
    colour.data.foreach_set("color", [x for face in piece.colours for c in face for x in (*c, 1.0)])
    m.color_attributes.active_color = colour
    if "vein" in used:
        m.uv_layers.new(name="along").data.foreach_set("uv", [x for face in piece.along for u in face for x in (u, 0.5)])
    m.validate()
    return m


BREEDS = {"leader": (leader, WALKERS), "plated": (plated, WALKERS), "brooding": (brooding, WALKERS), "mending": (mending, WALKERS), "drifter": (drifter, ["spore", "manta"])}


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    stuffs()
    things = {name: mesh(name, make()) for name, make in THINGS.items()}
    made = []
    for kind in BODIES:
        body = Body(kind)
        for breed, (dress, whom) in BREEDS.items():
            if kind not in whom:
                continue
            chance.seed(11)
            d = Dress(body, breed)
            dress(d)
            points, faces = list(body.whole[0]), list(body.whole[1])
            for piece in d.pieces.values():
                base = len(points)
                points += [Vector(p) for p in piece.points]
                faces += [[base + i for i in f] for f in piece.faces]
            around = BVHTree.FromPolygons(points, faces)
            count = 0
            for (bone, part), piece in d.pieces.items():
                shaded(piece, around)
                o = bpy.data.objects.new(f"{kind}/{breed}/{bone}/{part}", mesh(f"{kind}/{breed}/{bone}/{part}", piece))
                bpy.context.collection.objects.link(o)
                made.append(o)
                count += triangles([o])
            for what, bone, part, place in d.things:
                name = f"{kind}/{breed}/{bone}/{part}"
                o = bpy.data.objects.new(name, things[what] if isinstance(what, str) else mesh(name, what))
                bpy.context.collection.objects.link(o)
                o.matrix_world = place
                made.append(o)
                if not part.startswith("torn"):
                    count += triangles([o])
            print(f"{kind} {breed}: {count} triangles in {len(d.pieces) + len(d.things)} pieces")
            assert count < 5000
    out = ROOT / "assets/models/alphas.glb"
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_vertex_color="ACTIVE", export_all_vertex_colors=False, export_animations=False)
    print(f"alphas: {triangles(made)} triangles in {len(made)} pieces, {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
