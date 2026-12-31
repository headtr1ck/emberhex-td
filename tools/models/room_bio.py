"""The bio lab: where Dr. Nwosu examines the dead, and where research is chosen.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/room_bio.py [-- look | show | draft]

All light is calculated by Cycles once and lies in the textures: the game shows them as they are. So
what is baked is the finished picture, highlights rolled off. `look` only makes a picture of the scene
as it is built, without baking; `show` one of the finished file, as the game will show it, with a grey
figure and dead creatures on the table; `draft` bakes with few samples.

It is built as on a stage: x to the right as one sees it, y away from who is looking, z up. She stands
in front on the right; behind her on the left one of the dead lies on the table, before the window, as
in a chapel. At the end everything is turned round, so that she faces +y like all models of the game.
In metres.
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(41)
NAME = "room_bio"
SCRATCH = ROOT / "target/scratch"
FPS, LOOP = 24, 480  # twenty seconds
SHE, TURN = Vector((0.43, -3.75, 0)), -8  # where she stands, and how far she is turned to her table
EYE, DOWN = Vector((0.28, -5.95, 1.71)), 14.6  # the camera: where it is, and how many degrees it looks down
NEAR, NEAR_DOWN = Vector((0.36, -5.05, 1.61)), 12.4
ROUND = Matrix.Rotation(math.pi, 4, "Z")
SIZES = (2048, 2048)
TABLE = Vector((0, -0.75, 0.82))  # the middle of what the dead lie on
TILT = 26  # it leans towards us, so that one sees them from above
STAND = Matrix.Translation(SHE) @ Matrix.Rotation(math.radians(180 + TURN), 4, "Z")
DECK = Matrix.Translation(TABLE) @ Matrix.Rotation(math.radians(TILT), 4, "X")
BENCH, HEAD = 1.18, 100  # how long they are shown there, and where their heads point: to the left, and a little to us
ON_TABLE = DECK @ Matrix.Translation((0, 0, 0.004)) @ Matrix.Rotation(math.radians(HEAD), 4, "Z") @ Matrix.Scale(BENCH, 4)

stuff = {}  # the materials, by name
moving = {}  # what moves by itself: its empty, by name


# ── painting ──


def soft(a, width):
    """Blurs a picture (of height x width x channels), by three passes of a box."""
    w = max(1, int(round(width)))
    for _ in range(3):
        for axis in (0, 1):
            p = np.concatenate([np.repeat(np.take(a, [0], axis), w, axis), a, np.repeat(np.take(a, [-1], axis), w, axis)], axis)
            c = np.cumsum(p, axis)
            n = a.shape[axis]
            hi = np.take(c, np.arange(n) + 2 * w, axis)
            lo = np.take(c, np.arange(n) - 1, axis, mode="clip") if w == 0 else np.concatenate([np.zeros_like(np.take(c, [0], axis)), np.take(c, np.arange(n - 1), axis)], axis)
            a = (hi - lo) / (2 * w + 1)
    return a


class Sheet:
    """Something to draw on: colours from 0 to 1 as one sees them, the origin at the top left."""

    def __init__(self, wide, high, colour=(0, 0, 0)):
        self.wide, self.high = wide, high
        self.a = np.ones((high, wide, 3), np.float32) * np.array(colour, np.float32)

    def ink(self, cover, colour, add=False):
        cover = np.clip(cover, 0, 1)[..., None]
        self.a = self.a + cover * np.array(colour, np.float32) if add else self.a * (1 - cover) + cover * np.array(colour, np.float32)

    def cover(self, lines, width):
        """How much of each point lies under these lines, each a list of points. `width` may be one for each line."""
        out = np.zeros((self.high, self.wide), np.float32)
        for n, line in enumerate(lines):
            w = width[n] if isinstance(width, (list, tuple)) else width
            for (ax, ay), (bx, by) in zip(line, line[1:]):
                x0, x1 = int(max(0, min(ax, bx) - w - 2)), int(min(self.wide, max(ax, bx) + w + 3))
                y0, y1 = int(max(0, min(ay, by) - w - 2)), int(min(self.high, max(ay, by) + w + 3))
                if x0 >= x1 or y0 >= y1:
                    continue
                y, x = np.mgrid[y0:y1, x0:x1].astype(np.float32)
                dx, dy = bx - ax, by - ay
                t = np.clip(((x - ax) * dx + (y - ay) * dy) / max(1e-6, dx * dx + dy * dy), 0, 1)
                d = np.hypot(x - ax - t * dx, y - ay - t * dy)
                out[y0:y1, x0:x1] = np.maximum(out[y0:y1, x0:x1], np.clip(w / 2 + 0.5 - d, 0, 1))
        return out

    def line(self, lines, width, colour, glow=0, add=False):
        c = self.cover(lines, width)
        if glow:
            self.ink(soft(c[..., None], glow)[..., 0] * 1.6, [x * 0.55 for x in colour], True)
        self.ink(c, colour, add)

    def disc(self, x, y, r, colour, edge=1.0, add=False):
        yy, xx = np.mgrid[0 : self.high, 0 : self.wide]
        self.ink(np.clip((r - np.hypot(xx - x, yy - y)) / edge + 0.5, 0, 1), colour, add)

    def text(self, x, y, words, size, colour, bold=False):
        import blf
        import imbuf

        font = blf.load(str(ROOT / "assets/fonts" / f"ChakraPetch-{'Bold' if bold else 'Medium'}.ttf"))
        im = imbuf.new((self.wide, self.high))
        blf.size(font, size)
        blf.color(font, 1, 1, 1, 1)
        blf.position(font, x, self.high - y, 0)
        with blf.bind_imbuf(font, im):
            blf.draw_buffer(font, words)
        SCRATCH.mkdir(parents=True, exist_ok=True)
        path = str(SCRATCH / "words.png")
        imbuf.write(im, filepath=path)
        i = bpy.data.images.load(path)
        a = np.array(i.pixels[:], np.float32).reshape(self.high, self.wide, 4)[::-1, :, 3]
        bpy.data.images.remove(i)
        self.ink(a, colour)

    def image(self, name):
        i = bpy.data.images.new(name, self.wide, self.high)
        a = np.concatenate([np.clip(self.a, 0, 1), np.ones((self.high, self.wide, 1), np.float32)], 2)[::-1]
        i.pixels.foreach_set(a.astype(np.float32).ravel())
        i.pack()
        return i


# her handwriting: each letter in a box 4 wide and 8 high, the line it stands on at 6
LETTERS = {
    "a": "3,3 1,3 0,5 1,6 3,5 3,3 3,6 4,6", "b": "0,0 0,6 2,6 3,4 2,3 0,4", "c": "3,3 1,3 0,5 1,6 3,6", "d": "3,0 3,6 1,6 0,4 1,3 3,3",
    "e": "0,5 3,4 2,3 1,3 0,5 1,6 3,6", "f": "3,0 2,0 1,2 1,6|0,3 3,3", "g": "3,3 1,3 0,5 1,6 3,5 3,3 3,7 1,8 0,7", "h": "0,0 0,6|0,4 2,3 3,4 3,6",
    "i": "1,3 1,6|1,1 1,1.4", "k": "0,0 0,6|3,3 0,5 3,6", "l": "1,0 1,5 2,6", "m": "0,6 0,3|0,4 1,3 2,4 2,6|2,4 3,3 4,4 4,6",
    "n": "0,3 0,6|0,4 2,3 3,4 3,6", "o": "2,3 0,4 1,6 3,5 2,3", "p": "0,3 0,8|0,4 2,3 3,4 2,6 0,5", "q": "3,3 1,3 0,5 1,6 3,5|3,3 3,8", "r": "0,3 0,6|0,4 2,3 3,3",
    "s": "3,3 1,3 1,4 3,5 2,6 0,6", "t": "1,1 1,5 2,6 3,6|0,3 3,3", "u": "0,3 0,5 1,6 3,5 3,3 3,6", "v": "0,3 1,6 3,3", "w": "0,3 1,6 2,4 3,6 4,3",
    "x": "0,3 3,6|3,3 0,6", "y": "0,3 1,5 3,3|3,3 1,8 0,8", "z": "0,3 3,3 0,6 3,6", "0": "2,0 0,2 0,5 2,6 3,4 3,1 2,0", "1": "0,2 2,0 2,6", "2": "0,1 2,0 3,2 0,6 3,6",
    "3": "0,0 3,0 1,3 3,4 2,6 0,6", "4": "2,0 0,4 3,4|2,2 2,6", "7": "0,0 3,0 1,6", "8": "2,3 0,2 1,0 3,1 2,3 0,5 2,6 3,5 2,3", "9": "3,2 1,3 0,1 2,0 3,2 2,6",
    "?": "0,1 1,0 3,1 1,3 1,4|1,6 1,6.3", ".": "1,6 1,6.3", ",": "1,6 0,7", "-": "0,4 3,4", "'": "1,0 1,1", "!": "1,0 1,4|1,6 1,6.3",
}


def written(words, x, y, size):
    """Strokes for words written by hand, `size` high."""
    k, out = size / 8, []
    for letter in words:
        if letter in LETTERS:
            for stroke in LETTERS[letter].split("|"):
                points = [tuple(map(float, p.split(","))) for p in stroke.split()]
                out.append([(x + (px + chance.uniform(-0.25, 0.25) - (py - 6) * 0.14) * k, y + (py + chance.uniform(-0.25, 0.25)) * k) for px, py in points])
            x += 4.6 * k * (0.75 if letter in "il.,'!" else 1.15 if letter in "mw" else 1)
        else:
            x += 3.2 * k
    return out


def paint_label(words):
    s = Sheet(160, 96, (0.86, 0.80, 0.66))
    s.a *= 1 - 0.10 * np.random.default_rng(len(words)).random((96, 160, 1))
    s.line([[(3, 3), (157, 3), (157, 93), (3, 93), (3, 3)]], 2, (0.55, 0.30, 0.16))
    lines = words.split("|")
    size = min(44, 150 / max(len(l) for l in lines) / 4.6 * 8)
    top = 48 - size * 0.5 * len(lines) + size * 0.05
    for n, l in enumerate(lines):
        s.line(written(l, 80 - len(l) * size / 8 * 2.2, top + n * size, size), 3.4, (0.10, 0.09, 0.16))
    return s


def paint_notes():
    """Her notebook, open: a drawing of a crawler from above, and what she thinks of it."""
    s = Sheet(640, 448, (0.88, 0.83, 0.71))
    shade = np.abs(np.arange(640) - 320) / 320
    s.a *= (0.62 + 0.38 * np.clip(shade * 7, 0, 1))[None, :, None]
    for y in range(52, 440, 26):
        s.line([[(20, y), (300, y)], [(340, y), (620, y)]], 1, (0.70, 0.72, 0.70))
    ink = (0.09, 0.10, 0.22)
    body = [[(165 + math.cos(a / 12 * 6.283) * 26, 170 + math.sin(a / 12 * 6.283) * 40) for a in range(13)], [(165 + math.cos(a / 12 * 6.283) * 18, 116 + math.sin(a / 12 * 6.283) * 17) for a in range(13)]]
    for side in (-1, 1):
        for n, (dy, up) in enumerate(((-26, -50), (0, 4), (24, 58))):
            body.append([(165 + side * 24, 168 + dy), (165 + side * 66, 158 + dy + up * 0.45), (165 + side * 98, 184 + dy + up)])
        body.append([(165 + side * 10, 102), (165 + side * 17, 82), (165 + side * 5, 74)])
    s.line(body, 2.6, ink)
    s.line([[(165, 150), (165, 192)], [(165, 160), (150, 172)], [(165, 168), (181, 182)]], 4, (0.92, 0.36, 0.05))
    s.line([[(196, 246), (232, 236), (262, 252), (240, 270), (206, 262), (196, 246)]], 2.2, (0.75, 0.15, 0.10))
    s.line(written("the same limp!", 40, 290, 28), 2.4, ink)
    s.line(written("four of them", 40, 330, 24), 2.2, ink)
    for n, words in enumerate(("not a stomach.", "a memory", "", "when it dies another", "eats it and knows", "the way.", "", "who are we burning?")):
        s.line(written(words, 352, 40 + n * 44, 24 if n != 7 else 30), 2.3 if n != 7 else 3, ink if n != 7 else (0.65, 0.12, 0.08))
    return s


def paint_screen():
    """What she found in the ember: the nerves, and the way up the canyon that they remember."""
    w, h = 1024, 768
    s = Sheet(w, h, (0.010, 0.050, 0.058))
    y, x = np.mgrid[0:h, 0:w]
    s.a += (0.055 * np.exp(-(((x - 420) / 420) ** 2 + ((y - 400) / 300) ** 2)))[..., None] * np.array((0.2, 1.0, 0.95))
    # hexes, as on every map of the station
    r, net = 34, []
    for row in range(-1, 16):
        for col in range(-1, 19):
            cx, cy = (col + 0.5 * (row % 2)) * r * math.sqrt(3), row * r * 1.5
            net.append([(cx + r * math.cos(math.radians(30 + 60 * k)), cy + r * math.sin(math.radians(30 + 60 * k))) for k in range(4)])
    s.line(net, 1.2, (0.03, 0.13, 0.14))
    rng = random.Random(6)
    # nerves: a tree that branches from below
    lines, widths, ends = [], [], []

    def branch(px, py, angle, long, wide):
        points = [(px, py)]
        for _ in range(5):
            angle += rng.uniform(-0.26, 0.26)
            px, py = px + math.cos(angle) * long / 5, py - math.sin(angle) * long / 5
            points.append((px, py))
        lines.append(points)
        widths.append(wide)
        if long > 26:
            for turn in (rng.uniform(0.25, 0.75), -rng.uniform(0.25, 0.75)):
                branch(px, py, angle + turn, long * rng.uniform(0.66, 0.84), max(1.2, wide * 0.68))
        else:
            ends.append((px, py))

    for angle in (0.55, 1.15, 1.75, 2.45):
        branch(455, 640, angle, 128, 8)
    s.line(lines, widths, (0.16, 0.86, 0.80), glow=9)
    for ex, ey in ends[::2]:
        s.disc(ex, ey, 3.2, (0.75, 1.0, 0.95), 1.5)
    for radius, light in ((60, 0.10), (34, 0.22), (15, 0.9)):
        s.disc(455, 640, radius, (light * 0.4, light, light * 0.95), radius * 0.5, True)
    # the way: between two walls, seen from ten centimetres above the ground
    s.line([way(-26)], 3, (0.42, 0.17, 0.03))
    s.line([way(26)], 3, (0.42, 0.17, 0.03))
    s.line([way(0)], 6, (1.0, 0.46, 0.08), glow=10)
    for k in range(0, 41, 8):
        px, py = way(0)[k]
        s.disc(px, py, 10, (1.0, 0.72, 0.30), 2)
        s.disc(px, py, 5, (0.05, 0.06, 0.06), 2)
    teal, orange = (0.45, 0.95, 0.90), (1.0, 0.62, 0.25)
    s.text(40, 66, "EMBER 14", 46, teal, True)
    s.text(40, 104, "one pattern, over and over", 27, (0.30, 0.66, 0.63))
    s.text(752, 706, "the way up", 32, orange, True)
    s.text(752, 738, "10 cm above ground", 23, (0.72, 0.42, 0.16))
    s.line([[(18, 150), (18, 18), (150, 18)], [(w - 18, h - 150), (w - 18, h - 18), (w - 150, h - 18)]], 4, teal)
    beat = [(40 + 3 * k, 724 - (34 * math.exp(-(((k % 32) - 14) / 1.6) ** 2) - 18 * math.exp(-(((k % 32) - 18) / 1.8) ** 2))) for k in range(100)]
    s.line([beat], 3, orange, glow=5)
    s.ink(np.where(y % 4 < 1, 0.18, 0.0), (0, 0, 0))
    return s


def way(aside):
    """The canyon as it winds over the screen, in the screen's points."""
    points = [(860, 640), (760, 560), (850, 470), (720, 400), (800, 300), (930, 250), (860, 150), (700, 130), (610, 66)]
    points = [2 * Vector(points[0]) - Vector(points[1]), *map(Vector, points), 2 * Vector(points[-1]) - Vector(points[-2])]
    out = []
    for a, b, c, d in zip(points, points[1:], points[2:], points[3:]):
        for i in range(5):
            t = i / 5
            p = 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
            v = 0.5 * ((c - a) + 2 * (2 * a - 5 * b + 4 * c - d) * t + 3 * (3 * b - a - 3 * c + d) * t**2)
            v.normalize()
            out.append((p.x - v.y * aside, p.y + v.x * aside))
    out.append((points[-2].x, points[-2].y))
    return out


def paint_marsh():
    """Far away outside: the violet sky of this moon at dusk, the planet it goes round, walls of the canyon, and fog."""
    w = h = 1024
    y, x = np.mgrid[0:h, 0:w] / h
    s = Sheet(w, h)
    tones = [(0.0, (0.090, 0.045, 0.215)), (0.25, (0.200, 0.095, 0.390)), (0.45, (0.440, 0.200, 0.560)), (0.60, (0.760, 0.390, 0.560)), (0.70, (0.400, 0.520, 0.520)), (0.85, (0.140, 0.460, 0.400)), (1.0, (0.06, 0.30, 0.27))]
    for k in range(3):
        s.a[..., k] = np.interp(y, [t for t, _ in tones], [c[k] for _, c in tones])
    rng = np.random.default_rng(3)
    for _ in range(90):
        s.disc(rng.uniform(0, w), rng.uniform(0, 0.42 * h), rng.uniform(0.6, 1.5), (0.85, 0.80, 1.0), 1.2)
    for n in range(7):  # clouds, drawn out
        cx, cy, long = rng.uniform(0.2, 0.8), rng.uniform(0.30, 0.56), rng.uniform(0.10, 0.22)
        s.ink(0.45 * np.exp(-(((x - cx) / long) ** 2 + ((y - cy - 0.012 * np.sin(x * 40 + n)) / 0.013) ** 2)), (0.85, 0.45, 0.66))
    mx, my, r = 0.500 * w, 0.325 * h, 62
    s.a += np.exp(-(((x * w - mx) ** 2 + (y * h - my) ** 2) / (2.1 * r) ** 2))[..., None] * np.array((0.34, 0.20, 0.46))
    s.disc(mx, my, r, (0.90, 0.78, 0.98), 2)
    face = np.hypot(x * w - mx, y * h - my) < r - 0.5
    for cx, cy, cr in ((-22, -12, 15), (14, 20, 19), (22, -24, 9), (-10, 30, 8), (-36, 14, 7), (4, -40, 6), (0, -6, 6)):
        d = np.hypot(x * w - mx - cx, y * h - my - cy)
        s.ink(np.clip((cr - d) / 3 + 0.5, 0, 1) * 0.40 * face, (0.62, 0.46, 0.78))
    s.ink(np.clip((np.hypot(x * w - mx + 26, y * h - my + 16) - r * 0.98) / 22, 0, 1) * 0.62 * face, (0.34, 0.20, 0.52))
    for base, tall, tone in ((0.60, 0.20, (0.36, 0.20, 0.46)), (0.66, 0.20, (0.19, 0.14, 0.32))):
        edge, start = [], 0.0
        while start < 1.05:  # walls broken into steps, as basalt breaks
            wide = rng.uniform(0.018, 0.055)
            far = abs(start + wide / 2 - 0.47) * 2.6
            edge += [base - tall * (0.10 + far**1.2) * rng.uniform(0.6, 1.2)] * int(wide * w)
            start += wide
        edge = np.array(edge[:w])[None, :]
        s.ink(np.clip((y - edge) * h, 0, 1) * np.clip((0.80 - y) / 0.14, 0, 1), tone)
    return s


# ── materials ──


def nodes_of(m):
    nodes, links = m.node_tree.nodes, m.node_tree.links

    def node(kind, *inputs, **settings):
        n = nodes.new(kind)
        for k, v in settings.items():
            setattr(n, k, v)
        for i, v in enumerate(inputs):
            if v is None:
                continue
            if isinstance(v, bpy.types.NodeSocket):
                links.new(v, n.inputs[i])
            else:
                n.inputs[i].default_value = v
        return n

    return nodes, links, node


def surface(name, colour, other=None, worn=None, metal=0.0, rough=0.5, grain=6, relief=0.1, scratch=(1, 1, 1), dirt=0.55, coat=0.0, picture=None, patchy=1.0):
    """Something solid: two tones, worn edges, dirt in its corners. `scratch` stretches its grain, as in brushed steel or wood."""
    m = stuff[name] = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links, node = nodes_of(m)
    shader = nodes["Principled BSDF"]
    where = node("ShaderNodeVectorMath", node("ShaderNodeTexCoord").outputs["Object"], scratch, operation="MULTIPLY").outputs[0]

    def noisy(scale, detail=5):
        return node("ShaderNodeTexNoise", where, None, scale, detail).outputs["Fac"]

    def remap(v, a, b, c, d):
        return node("ShaderNodeMapRange", v, a, b, c, d).outputs[0]

    def mix(f, a, b, how="MIX"):
        n = node("ShaderNodeMix", data_type="RGBA", blend_type=how)
        for v, socket in ((f, n.inputs[0]), (a, n.inputs[6]), (b, n.inputs[7])):
            if isinstance(v, bpy.types.NodeSocket):
                links.new(v, socket)
            else:
                socket.default_value = (*v, 1) if isinstance(v, tuple) else v
        return n.outputs[2]

    if picture:
        tone = node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="UVMap").outputs[0], image=picture).outputs["Color"]
    else:
        tone = mix(remap(noisy(grain), 0.35, 0.65, 0, 1), colour, other or tuple(c * 0.72 for c in colour))
    if worn:
        soften = node("ShaderNodeBevel", 0.006, samples=6)
        flat = node("ShaderNodeVectorMath", soften.outputs[0], node("ShaderNodeNewGeometry").outputs["Normal"], operation="DOT_PRODUCT").outputs["Value"]
        edge = node("ShaderNodeMath", remap(flat, 0.985, 0.90, 0, 1), remap(noisy(26), 0.40, 0.58, 0.12, 1), operation="MULTIPLY").outputs[0]
        tone = mix(edge, tone, worn)
        links.new(soften.outputs[0], shader.inputs["Normal"])
    if dirt:
        corner = node("ShaderNodeAmbientOcclusion", None, 0.10, samples=6).outputs["AO"]
        tone = mix(1.0, tone, mix(remap(corner, 0.35, 0.95, 0, 1), (1 - dirt, 1 - dirt, 1 - dirt * 0.95), (1.0, 1.0, 1.0)), "MULTIPLY")
    links.new(tone, shader.inputs["Base Color"])
    links.new(remap(noisy(grain * 2.7), 0.3, 0.7, max(0.03, rough - 0.10 * patchy), min(1, rough + 0.14 * patchy)), shader.inputs["Roughness"])
    shader.inputs["Metallic"].default_value = metal
    shader.inputs["Coat Weight"].default_value = coat
    if relief:
        bump = node("ShaderNodeBump")
        bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = relief, 0.004
        links.new(noisy(grain * 4), bump.inputs["Height"])
        if worn:
            links.new(soften.outputs[0], bump.inputs["Normal"])
        links.new(bump.outputs[0], shader.inputs["Normal"])
    return m


def shining(name, colour, strength=1.0, picture=None, rising=None, edge=None):
    """Something that gives light. `rising`: from this colour at the first height to `colour` at the second.
    `edge`: how much of it is left where it is seen from the side, as at the sides of a glass."""
    m = stuff[name] = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links, node = nodes_of(m)
    nodes.remove(nodes["Principled BSDF"])
    show = node("ShaderNodeEmission", (*colour, 1), strength)
    if picture:
        links.new(node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="UVMap").outputs[0], image=picture).outputs["Color"], show.inputs[0])
    if rising:
        low, a, b = rising
        z = node("ShaderNodeSeparateXYZ", node("ShaderNodeNewGeometry").outputs["Position"]).outputs[2]
        n = node("ShaderNodeMix", data_type="RGBA")
        links.new(node("ShaderNodeMapRange", z, a, b, 0, 1).outputs[0], n.inputs[0])
        n.inputs[6].default_value, n.inputs[7].default_value = (*low, 1), (*colour, 1)
        links.new(n.outputs[2], show.inputs[0])
    if edge is not None:
        face = node("ShaderNodeLayerWeight", 0.5).outputs["Facing"]
        links.new(node("ShaderNodeMapRange", face, 0.10, 0.75, strength, strength * edge).outputs[0], show.inputs[1])
    links.new(show.outputs[0], nodes["Material Output"].inputs[0])
    return m


def glowing_ember():
    """Ember: glass with something lit in it, brighter where it is thick."""
    m = shining("ember", (1.0, 0.25, 0.02), 1.0)
    nodes, links, node = nodes_of(m)
    where = node("ShaderNodeTexCoord").outputs["Object"]
    lines = node("ShaderNodeTexVoronoi", where, None, 55.0, feature="DISTANCE_TO_EDGE").outputs["Distance"]
    face = node("ShaderNodeLayerWeight", 0.35).outputs["Facing"]
    n = node("ShaderNodeMix", data_type="RGBA")
    links.new(node("ShaderNodeMapRange", lines, 0.0, 0.16, 1, 0).outputs[0], n.inputs[0])
    n.inputs[6].default_value, n.inputs[7].default_value = (0.55, 0.070, 0.0, 1), (1.0, 0.36, 0.03, 1)
    show = next(x for x in nodes if x.type == "EMISSION")
    links.new(n.outputs[2], show.inputs[0])
    links.new(node("ShaderNodeMapRange", face, 0.0, 0.8, 1.5, 0.62).outputs[0], show.inputs[1])


def outside():
    """What stands in the fog outside: the further away, the more it is fog."""
    m = shining("marsh", (1, 1, 1), 1.0)
    nodes, links, node = nodes_of(m)
    p = node("ShaderNodeSeparateXYZ", node("ShaderNodeNewGeometry").outputs["Position"])
    n = node("ShaderNodeMix", data_type="RGBA")
    links.new(node("ShaderNodeMapRange", p.outputs[1], 3.0, 7.6, 0.0, 0.9).outputs[0], n.inputs[0])
    n.inputs[6].default_value, n.inputs[7].default_value = (0.006, 0.014, 0.024, 1), (0.070, 0.150, 0.170, 1)
    links.new(n.outputs[2], next(x for x in nodes if x.type == "EMISSION").inputs[0])


def materials():
    stuff.clear()
    surface("wall", (0.030, 0.110, 0.125), (0.018, 0.075, 0.092), (0.30, 0.46, 0.45), 0.25, 0.46, 3, 0.10)
    surface("panel", (0.130, 0.330, 0.310), (0.090, 0.255, 0.245), (0.50, 0.62, 0.58), 0.1, 0.42, 4, 0.08)
    surface("dark", (0.020, 0.028, 0.032), (0.012, 0.017, 0.020), (0.16, 0.19, 0.19), 0.4, 0.40, 9, 0.12)
    surface("navy", (0.030, 0.036, 0.085), (0.018, 0.022, 0.058), (0.24, 0.27, 0.42), 0.35, 0.40, 7, 0.12)
    surface("paint", (0.640, 0.190, 0.020), (0.480, 0.125, 0.014), (0.50, 0.42, 0.34), 0.15, 0.40, 6, 0.10)
    surface("rubber", (0.012, 0.014, 0.016), None, None, 0.0, 0.65, 12, 0.2)
    surface("steel", (0.44, 0.47, 0.47), (0.33, 0.36, 0.37), (0.75, 0.77, 0.76), 0.95, 0.30, 5, 0.06, (1, 14, 14))
    surface("top", (0.36, 0.44, 0.42), (0.30, 0.38, 0.365), (0.60, 0.66, 0.64), 0.0, 0.26, 7, 0.03, coat=0.3)
    surface("floor", (0.030, 0.048, 0.052), (0.020, 0.034, 0.038), (0.13, 0.17, 0.17), 0.2, 0.26, 5, 0.06, patchy=0.6)
    surface("wood", (0.235, 0.105, 0.045), (0.125, 0.050, 0.022), (0.42, 0.24, 0.13), 0.0, 0.42, 5, 0.2, (1.5, 16, 16))
    surface("brass", (0.66, 0.42, 0.15), (0.42, 0.25, 0.09), (0.92, 0.72, 0.38), 1.0, 0.26, 8, 0.05)
    surface("enamel", (0.030, 0.150, 0.100), (0.022, 0.115, 0.078), (0.30, 0.30, 0.26), 0.0, 0.18, 8, 0.02, coat=0.8)
    surface("cream", (0.62, 0.55, 0.42), (0.52, 0.45, 0.33), None, 0.0, 0.22, 8, 0.02, coat=0.6)
    surface("cloth", (0.46, 0.44, 0.38), (0.36, 0.345, 0.30), None, 0.0, 0.9, 40, 0.5)
    surface("leather", (0.170, 0.045, 0.028), (0.090, 0.024, 0.016), (0.36, 0.18, 0.11), 0.0, 0.5, 18, 0.4)
    surface("tea", (0.10, 0.028, 0.006), None, None, 0.0, 0.08, 5, 0)
    surface("soil", (0.045, 0.026, 0.016), (0.018, 0.010, 0.007), None, 0.0, 0.95, 30, 1.0)
    surface("leaf", (0.090, 0.260, 0.050), (0.040, 0.150, 0.040), None, 0.0, 0.38, 14, 0.2, dirt=0.4)
    surface("ivory", (0.42, 0.36, 0.27), (0.26, 0.20, 0.14), (0.62, 0.55, 0.44), 0.0, 0.5, 14, 0.3)
    surface("vials", (0.05, 0.30, 0.27), (0.03, 0.20, 0.20), (0.5, 0.8, 0.75), 0.0, 0.08, 8, 0, coat=1.0)
    surface("notes", (1, 1, 1), rough=0.8, relief=0, dirt=0.3, picture=paint_notes().image("notes"))
    shining("lamp", (1.0, 0.93, 0.80), 3.2)
    shining("bulb", (1.0, 0.62, 0.24), 7.0)
    shining("strip", (0.42, 1.0, 0.88), 2.6)
    shining("violet", (0.52, 0.20, 1.0), 5.5)
    shining("amber", (1.0, 0.34, 0.05), 2.4)
    shining("red", (1.0, 0.06, 0.03), 2.0)
    shining("screen", (1, 1, 1), 1.5, paint_screen().image("screen"))
    shining("far", (1, 1, 1), 1.1, paint_marsh().image("far"))
    shining("liquid", (0.004, 0.060, 0.062), 1.0, rising=((0.016, 0.330, 0.270), 0.80, 1.85), edge=0.22)
    shining("honey", (0.110, 0.034, 0.005), 1.0, rising=((0.62, 0.17, 0.012), 1.00, 1.66), edge=0.30)
    glowing_ember()
    outside()
    slab()


def slab():
    """What the dead lie on: frosted glass, lit softly from below, with a scale round its edge."""
    wide, deep = 1.90, 0.94
    s = Sheet(1360, 672, (0.13, 0.42, 0.40))
    y, x = np.mgrid[0:672, 0:1360]
    middle = np.exp(-(((x - 680) / 430) ** 2 + ((y - 336) / 230) ** 2) * 1.2)
    s.a *= (0.62 + 0.75 * middle)[..., None]
    marks = [[(40 + 10 * k, 18), (40 + 10 * k, 32 if k % 10 else 50)] for k in range(129)] + [[(40 + 10 * k, 654), (40 + 10 * k, 640 if k % 10 else 622)] for k in range(129)]
    s.line(marks, 1.6, (0.62, 0.95, 0.90))
    s.line([[(30, 12), (1330, 12), (1330, 660), (30, 660), (30, 12)]], 2, (0.45, 0.85, 0.80))
    s.line([[(680 + k * 200, 60), (680 + k * 200, 612)] for k in range(-3, 4)] + [[(40, 336), (1320, 336)]], 1, (0.30, 0.62, 0.59))
    for k in range(0, 13):
        s.text(34 + k * 100, 78, str(k * 10), 22, (0.62, 0.95, 0.90))
    m = surface("slab", (1, 1, 1), rough=0.24, patchy=0.15, relief=0, dirt=0.0, coat=0.5, picture=(i := s.image("slab")))
    nodes, links, node = nodes_of(m)
    shader = nodes["Principled BSDF"]
    links.new(node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="UVMap").outputs[0], image=i).outputs["Color"], shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = 0.62
    m["size"] = (wide, deep)


# ── putting things in their place ──


def put(name, bm, at=None, bevel=0.0, smooth=False, part=None, segments=1):
    """Puts a shape into the room. A `part` is one of `moving`: it is made round that empty's own middle."""
    bpy.data.materials[name]  # (so that a wrong name says so here)
    o = add(bm, name, moving[part] if part else None, bevel=bevel, smooth=smooth, matrix=at, segments=segments)
    o["part"] = part or ""
    shape = bmesh.new()
    shape.from_mesh(o.data)
    if shape.calc_volume(signed=True) < 0:  # (now and then a shape comes out of the bevel inside out)
        bmesh.ops.reverse_faces(shape, faces=shape.faces[:])
        shape.to_mesh(o.data)
    shape.free()
    return o


def moves(name, at):
    moving[name] = pivot(name, at)
    return name


def quad(wide, high, at, uv=((0, 0), (1, 1))):
    """A flat picture, facing -y, its middle at the origin of `at`."""
    bm = bmesh.new()
    corners = [bm.verts.new((x * wide / 2, 0, z * high / 2)) for x, z in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    f = bm.faces.new(corners)
    layer = bm.loops.layers.uv.new("UVMap")
    (u0, v0), (u1, v1) = uv
    for l, (u, v) in zip(f.loops, ((u0, v0), (u1, v0), (u1, v1), (u0, v1))):
        l[layer].uv = (u, v)
    bm.transform(at)
    return bm


def picture(name, bm, part=None):
    """Like `put`, for what has a picture on it: its corners stay in their order, so that it faces the right way."""
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(bpy.data.materials[name])
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = moving[part] if part else None
    o["part"] = part or ""
    return o


def at(x, y, z, turn=0.0, tilt=0.0, roll=0.0):
    return Matrix.Translation((x, y, z)) @ Matrix.Rotation(math.radians(turn), 4, "Z") @ Matrix.Rotation(math.radians(tilt), 4, "X") @ Matrix.Rotation(math.radians(roll), 4, "Y")


class Wall:
    """A wall from a to b, as seen from inside with a on the left: along it, out of it into the room, up."""

    def __init__(self, a, b):
        self.a, self.b = Vector((*a, 0)), Vector((*b, 0))
        self.long = (self.b - self.a).length
        x = (self.b - self.a).normalized()
        self.turn = math.degrees(math.atan2(x.y, x.x))

    def __call__(self, along, out, z, turn=0.0):
        return at(self.a.x, self.a.y, 0, self.turn) @ Matrix.Translation((along, -out, z)) @ Matrix.Rotation(math.radians(turn), 4, "Z")


HALF = 0.66
BACK = Wall((-HALF, 2.75), (HALF, 2.75))
LEFT = Wall((-2.05, 1.72), (-HALF, 2.75))
RIGHT = Wall((HALF, 2.75), (2.05, 1.72))
FLANKS = [Wall((-2.65, -0.2), (-2.05, 1.72)), Wall((2.05, 1.72), (2.65, -0.2)), Wall((-2.65, -7.2), (-2.65, -0.2)), Wall((2.65, -0.2), (2.65, -7.2)), Wall((2.65, -7.2), (-2.65, -7.2))]
HIGH = 2.95


def shell():
    """Floor, walls, ribs and ceiling."""
    r = 0.30
    for row in range(-16, 7):
        for col in range(-6, 7):
            x, y = (col + 0.5 * (row % 2)) * r * math.sqrt(3), row * r * 1.5
            if abs(x) < 2.9 and y < 3.0:
                put("floor", rings([(-0.05, r * 0.975), (0.0, r * 0.975)], 6, math.pi / 6), at(x, y, 0), bevel=0.006)
    put("rubber", box((6, 11, 0.02), (0, -2.2, -0.05)))
    put("dark", box((6, 11, 0.05), (0, -2.2, HIGH + 0.03)))
    for wall in (LEFT, RIGHT, *FLANKS):
        put("dark", box((wall.long + 0.1, 0.06, HIGH + 0.1), (0, 0, 0)), wall(wall.long / 2, -0.09, HIGH / 2))
        n = max(1, round(wall.long / 0.72))
        w = wall.long / n
        for k in range(n):
            for z0, z1, name in ((0.02, 0.16, "dark"), (0.18, 0.92, "wall"), (0.94, 1.90, "wall"), (1.92, 2.62, "panel"), (2.64, HIGH, "dark")):
                put(name, box((w - 0.018, 0.05, z1 - z0), (0, 0, 0)), wall((k + 0.5) * w, -0.03, (z0 + z1) / 2), bevel=0.010)
    for x, y, turn in ((-HALF, 2.75, 18), (HALF, 2.75, -18), (-2.05, 1.72, 54), (2.05, 1.72, -54), (-2.65, -0.2, 81), (2.65, -0.2, -81)):
        rib = at(x, y, 0, turn)
        put("navy", box((0.17, 0.20, HIGH), (0, 0, HIGH / 2)), rib, bevel=0.022)
        for z0, z1 in ((0.98, 1.36), (1.42, 2.20), (2.26, 2.62)):
            put("paint", box((0.085, 0.030, z1 - z0), (0, -0.105, (z0 + z1) / 2)), rib, bevel=0.010)
        for z in (1.39, 2.23):
            put("amber", box((0.060, 0.012, 0.022), (0, -0.106, z)), rib)
        put("navy", between((x, y - 0.08, HIGH - 0.10), (x * 0.25, 0.2, HIGH - 0.02), 0.075, 0.075, 6))
    # what runs under the ceiling
    for x, r, name in ((-1.02, 0.060, "steel"), (-0.86, 0.035, "brass"), (1.05, 0.075, "panel"), (1.24, 0.030, "dark")):
        put(name, between((x, -7, HIGH - 0.14), (x, 2.1, HIGH - 0.14), r, r, 12), smooth="round")
        for y in (-1.2, 0.2, 1.5):
            put("dark", between((x, y, HIGH - 0.14), (x, y + 0.05, HIGH - 0.14), r * 1.35, r * 1.35, 12), smooth="round")
    for s, y in ((-1, 1.45), (1, 1.45)):
        put("dark", box((0.62, 0.16, 0.05), (0, 0, 0)), at(s * 1.25, y, 2.74, -s * 36), bevel=0.01)
        put("strip", box((0.56, 0.09, 0.012), (0, 0, 0)), at(s * 1.25, y, 2.712, -s * 36))


def girder():
    """A girder across the room, which carries the lamp."""
    y, low, high, deep = -0.10, 2.36, 2.54, 0.16
    for z in (low, high):
        for dy in (0, deep):
            put("paint", box((5.2, 0.034, 0.034), (0, y + dy, z)), bevel=0.005)
    n = 24
    for k in range(n):
        x0, x1 = -2.6 + 5.2 * k / n, -2.6 + 5.2 * (k + 1) / n
        for dy in (0, deep):
            put("paint", between((x0, y + dy, low if k % 2 else high), (x1, y + dy, high if k % 2 else low), 0.011, 0.011, 6))


OPEN, SILL, SHOULDER = 0.46, 1.00, 2.30  # the window: half its width, where it begins, where its point begins
TIP = SHOULDER + OPEN * math.tan(math.radians(30))


def window():
    """The place behind her: a pointed window on the marsh, leaded in hexes, a few of them coloured."""
    y = 2.75
    outline = [(-OPEN, SILL), (OPEN, SILL), (OPEN, SHOULDER), (0, TIP), (-OPEN, SHOULDER)]
    # the wall round it
    grown = [(-HALF, 0), (HALF, 0), (HALF, HIGH), (0, HIGH), (-HALF, HIGH)]
    bm = bmesh.new()
    loops = [[bm.verts.new((px, yy, pz)) for px, pz in points] for yy, points in ((y, grown), (y, outline), (y + 0.24, outline))]
    for a, b in zip(loops, loops[1:]):
        for i in range(5):
            j = (i + 1) % 5
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.normal_update()
    if next(iter(bm.faces)).normal.y > 0:
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
    picture("wall", bm)
    for wide, deep, name, out in ((0.105, 0.13, "navy", 0.050), (0.042, 0.045, "brass", 0.125)):
        c = [Vector(p) for p in outline]
        for a, b in zip(c, c[1:] + c[:1]):
            way = (b - a).normalized()
            side = Vector((way.y, -way.x)) * (wide / 2 if name == "navy" else 0.052)
            p, q = a + side - way * wide * 0.35, b + side + way * wide * 0.35
            m = Matrix.Translation(((p.x + q.x) / 2, y - out, (p.y + q.y) / 2)) @ Matrix.Rotation(-math.atan2(way.y, way.x), 4, "Y")
            put(name, box(((q - p).length, deep, wide)), m, bevel=0.008)
    # lead
    def inside(p):
        return abs(p.x) <= OPEN + 1e-4 and SILL <= p.y <= SHOULDER + (OPEN - abs(p.x)) * math.tan(math.radians(30)) + 1e-4

    r, bars = OPEN / 1.5 / math.sqrt(3) * 1.0, set()
    r = OPEN * 2 / 3 / math.sqrt(3)
    for row in range(-1, 5):
        for col in range(-3, 4):
            c = Vector(((col + 0.5 * (row % 2)) * r * math.sqrt(3), 1.98 + row * r * 1.5))
            corners = [c + r * Vector((math.cos(math.radians(30 + 60 * k)), math.sin(math.radians(30 + 60 * k)))) for k in range(6)]
            for a, b in zip(corners, corners[1:] + corners[:1]):
                bars.add(tuple(sorted(((round(a.x, 3), round(a.y, 3)), (round(b.x, 3), round(b.y, 3))))))
    for a, b in sorted(bars):
        a, b = Vector(a), Vector(b)
        if not inside(a) and not inside(b):
            continue
        for _ in range(8):  # (cut where it leaves the window)
            a = a if inside(a) else a.lerp(b, 0.2)
            b = b if inside(b) else b.lerp(a, 0.2)
        put("dark", between((a.x, y + 0.13, a.y), (b.x, y + 0.13, b.y), 0.013, 0.013, 6))
    for x in (-OPEN / 3, OPEN / 3):
        put("dark", between((x, y + 0.13, SILL), (x, y + 0.13, 1.98 - r * 1.5 - r * 0.45), 0.013, 0.013, 6))
    put("wood", box((1.12, 0.30, 0.035), (0, y + 0.02, SILL - 0.012)), bevel=0.008)
    # outside
    picture("far", quad(5.4, 5.4, at(-0.10, 8.4, 1.75)))
    rng = random.Random(9)
    for n in range(46):  # hexagonal columns, as everywhere on this moon
        d = rng.uniform(4.6, 7.8)
        x = rng.uniform(-0.40, 0.40) * d
        near = abs(x) / d / 0.40
        h = 0.10 + 1.25 * near**2.2 * rng.uniform(0.5, 1.2)
        put("marsh", rings([(-1.5, 0.30), (h, 0.30), (h + 0.02, 0.26)], 6, rng.uniform(0, 1)), at(x, d, 0.35))
    for n in range(16):  # reeds with heavy heads
        d = rng.uniform(3.5, 6.0)
        x = rng.choice((-1, 1)) * rng.uniform(0.09, 0.22) * d * 0.75
        tall, lean = rng.uniform(1.2, 2.2), rng.uniform(-0.25, 0.25)
        put("marsh", cable([(x, d, -0.4), (x + lean * 0.3, d, tall * 0.55), (x + lean, d, tall), (x + lean * 1.8, d, tall + 0.02)], [0.020, 0.014, 0.010, 0.006], 5, 4), smooth=True)
        put("marsh", lump((x + lean * 1.8, d, tall - 0.05), (0.035, 0.035, 0.085), detail=(8, 6)), smooth=True)


def counters():
    """The worktop along the back, with cupboards under it."""
    for wall, a, b in ((LEFT, 0.0, LEFT.long), (BACK, 0.0, BACK.long), (RIGHT, 0.0, RIGHT.long)):
        long = b - a
        put("panel", box((long, 0.40, 0.80)), wall((a + b) / 2, 0.20, 0.50))
        n = max(1, round(long / 0.44))
        for k in range(n):
            put("panel", box((long / n - 0.014, 0.022, 0.74)), wall(a + (k + 0.5) * long / n, 0.41, 0.50), bevel=0.006)
            put("steel", box((0.14, 0.018, 0.014)), wall(a + (k + 0.5) * long / n, 0.435, 0.80))
        put("top", box((long + 0.16, 0.46, 0.035)), wall((a + b) / 2, 0.22, 0.925), bevel=0.008)
        put("strip", box((long - 0.10, 0.006, 0.010)), wall((a + b) / 2, 0.447, 0.895))


def jar(place, r, h, words, part=None):
    """A piece of ember in a jar with its label. What is glass comes later, see `effects`."""
    put("wood", rings([(h, r * 0.94), (h + 0.018, r * 0.98)], 14), place, bevel=0.003, smooth="round")
    put("dark", rings([(-0.0, r * 0.96), (0.007, r)], 14), place)
    way = Vector((chance.uniform(-0.3, 0.3), chance.uniform(-0.2, 0.2), 1))
    for bm in cluster(chance, (0, 0, 0.012), way, h * chance.uniform(0.50, 0.72), r * 0.40, chance.choice((3, 4, 4)), 0.55):
        put("ember", bm, place)
    turn = chance.uniform(-8, 8)
    sheet = paint_label(words).image("label " + words)
    name = "label " + words
    surface(name, (1, 1, 1), rough=0.8, relief=0, dirt=0.2, picture=sheet)
    bm = bmesh.new()  # it is glued round the front
    layer, n, high = bm.loops.layers.uv.new("UVMap"), 4, r * 0.82
    rows = [[bm.verts.new((r * 1.02 * math.sin(a), -r * 1.02 * math.cos(a), h * 0.34 + z * high / 2)) for a in [math.radians(turn - 40 + 80 * i / n) for i in range(n + 1)]] for z in (-1, 1)]
    for i in range(n):
        f = bm.faces.new((rows[0][i], rows[0][i + 1], rows[1][i + 1], rows[1][i]))
        for l, uv in zip(f.loops, ((i / n, 0), ((i + 1) / n, 0), ((i + 1) / n, 1), (i / n, 1))):
            l[layer].uv = uv
    bm.transform(place)
    picture(name, bm)
    jars.append((place, r, h))


jars = []
WORDS = ["canyon", "the limp", "her?", "4 days|old", "800|years", "wings", "home?", "mother", "rain", "the way|up", "drill", "young", "ice", "not|ours", "k. 7", "a voice", "fire", "first|one", "deep", "sleep?", "a sun", "who?"]


def shelves():
    """Shelves of ember to the left of the window, like candles in a church; and some on the sill."""
    words = iter(WORDS)
    for n, z in enumerate((1.14, 1.48, 1.82, 2.16)):
        put("wood", box((0.98, 0.19, 0.022)), LEFT(LEFT.long - 0.60, 0.13, z), bevel=0.004)
        put("brass", between((0, 0, 0), (0.94, 0, 0), 0.004, 0.004, 6), LEFT(LEFT.long - 1.07, 0.225, z + 0.030))
        s = LEFT.long - 0.19
        for k in range(5):
            r = chance.uniform(0.054, 0.064)
            if (n, k) in ((1, 3), (3, 2)):  # a gap: she has taken one out
                s -= 0.10
                continue
            jar(LEFT(s, 0.135, z + 0.011, chance.uniform(-15, 15)), r, chance.uniform(0.17, 0.225), next(words))
            s -= r * 2 + chance.uniform(0.055, 0.075)
    for s in (0.13, 1.07):
        put("dark", box((0.02, 0.03, 1.12)), LEFT(LEFT.long - s, 0.035, 1.66))
    for x, r, h, words in ((-0.37, 0.058, 0.19, "her song"), (-0.225, 0.050, 0.15, "for|them"), (-0.07, 0.060, 0.21, "to give|back"), (0.075, 0.048, 0.14, "young"), (0.215, 0.058, 0.18, "a name?"), (0.36, 0.052, 0.20, "for|them")):
        jar(at(x, 2.66 + chance.uniform(-0.02, 0.02), SILL + 0.006), r, h, words)


def creature(name, parts=None, clip="walk", when=0.0):
    """One of the game's creatures in a moment of an animation, as one still mesh with its own textures. `parts`
    are the bones whose skin is wanted."""
    before = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    new = [o for o in bpy.data.objects if o not in before[0]]
    frame = next(o for o in new if o.type == "ARMATURE")
    body = next(o for o in new if o.type == "MESH" and o.find_armature())
    for track in frame.animation_data.nla_tracks:
        track.mute = True
    action = next(a for a in bpy.data.actions if a not in before[1] and a.name.startswith(clip))
    frame.animation_data.action = action
    frame.animation_data.action_slot = action.slots[0]
    scene = bpy.context.scene
    scene.frame_set(round(action.frame_range[0] + when * (action.frame_range[1] - action.frame_range[0])))
    mesh = bpy.data.meshes.new_from_object(body.evaluated_get(bpy.context.evaluated_depsgraph_get()), preserve_all_data_layers=True, depsgraph=bpy.context.evaluated_depsgraph_get())
    mesh.transform(body.matrix_world)
    rods = [(b.name, frame.matrix_world @ b.head, frame.matrix_world @ b.tail) for b in frame.pose.bones]
    if parts:
        wanted = {g.index for g in body.vertex_groups if g.name.startswith(parts)}
        weight = [sum(g.weight for g in v.groups if g.group in wanted) for v in body.data.vertices]
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bm.verts.ensure_lookup_table()
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if weight[v.index] < 0.45], context="VERTS")
        bm.to_mesh(mesh)
        bm.free()
    for o in new:
        bpy.data.objects.remove(o)
    scene.frame_set(0)
    for m in mesh.materials:
        for n in m.node_tree.nodes:  # (which of its textures' coordinates are meant)
            if n.type == "TEX_IMAGE" and not n.inputs[0].links:
                m.node_tree.links.new(m.node_tree.nodes.new("ShaderNodeUVMap").outputs[0], n.inputs[0])
        for n in [n for n in m.node_tree.nodes if n.type == "UVMAP"]:
            n.uv_map = mesh.uv_layers[0].name
    mesh.uv_layers[0].name = "UVMap"
    for m in mesh.materials:
        for n in m.node_tree.nodes:
            if n.type in ("UVMAP", "NORMAL_MAP"):
                n.uv_map = "UVMap"
    return mesh, rods


def specimen(name, mesh, matrix, part, long, glow=0.35):
    """Puts one of them, or a piece, into the room: `long` from end to end, and upright before `matrix` turns it."""
    c = np.array([v.co for v in mesh.vertices])
    c -= (c.min(0) + c.max(0)) / 2
    axes = np.linalg.eigh(np.cov(c.T))[1].T  # the thinnest first, and the longest last
    c = c @ np.array([axes[1], axes[0], axes[2]]).T
    if np.linalg.det(np.array([axes[1], axes[0], axes[2]])) < 0:
        c[:, 0] *= -1
    c *= long / np.ptp(c[:, 2])
    c -= (c.min(0) + c.max(0)) / 2
    mesh.vertices.foreach_set("co", c.astype(np.float32).ravel())
    mesh.transform(matrix)
    mesh.update()
    for m in mesh.materials:
        m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = glow
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = moving[part]
    o["part"] = part
    return o


TANKS = {  # where, radius, where the liquid begins and ends, what it is
    "wing": ((-0.765, 0.98), 0.265, 0.62, 2.16, "liquid"),
    "shell": ((-1.52, 0.55), 0.270, 0.62, 1.96, "liquid"),
    "egg": ((-0.52, 2.18), 0.125, 1.05, 1.60, "honey"),
}


def tanks():
    """Tall glasses in which things float. Only the back of the liquid is solid; the glass comes later."""
    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        here = at(x, y, 0)
        n = 28 if liquid == "liquid" else 18
        k = r / 0.2
        foot = [(0.0 if z0 < 0.9 else 0.943, r * 1.22), (z0 - 0.10 * k, r * 1.22), (z0 - 0.075 * k, r * 1.10), (z0 - 0.02 * k, r * 1.10), (z0, r * 1.02)]
        put("dark" if liquid == "liquid" else "brass", rings(foot, n), here, bevel=0.006, smooth="round")
        put("strip" if liquid == "liquid" else "amber", rings([(z0 - 0.064 * k, r * 1.115), (z0 - 0.050 * k, r * 1.115)], n), here)
        head = [(z1, r * 1.03), (z1 + 0.03 * k, r * 1.10), (z1 + 0.10 * k, r * 1.10), (z1 + 0.13 * k, r * 0.92), (z1 + 0.19 * k, r * 0.88), (z1 + 0.20 * k, r * 0.5)]
        put("dark" if liquid == "liquid" else "brass", rings(head, n), here, smooth="round")
        if liquid == "liquid":
            put("steel", rings([(z1 + 0.055 * k, r * 1.115), (z1 + 0.075 * k, r * 1.115)], n), here, smooth="round")
            for a in (0.5, 2.1, 3.6):
                put("rubber", cable([(x + r * 0.5 * math.cos(a), y + r * 0.5 * math.sin(a), z1 + 0.17), (x + r * 0.7 * math.cos(a), y + r * 0.7 * math.sin(a), z1 + 0.42), (x + 0.10 * math.cos(a), y + 0.45, HIGH - 0.12)], 0.013, 8, 6), smooth=True)
            for a in range(0, 360, 60):
                put("steel", between((x + r * 1.14 * math.cos(math.radians(a + 30)), y + r * 1.14 * math.sin(math.radians(a + 30)), z0 - 0.09), (x + r * 1.14 * math.cos(math.radians(a + 30)), y + r * 1.14 * math.sin(math.radians(a + 30)), z0 - 0.02), 0.011, 0.011, 6))
        # the back half, seen from inside
        bm = bmesh.new()
        m = 20
        rows = [[bm.verts.new((r * 0.97 * math.cos(a), r * 0.97 * math.sin(a), z)) for a in [math.radians(-12 + 204 * i / m) for i in range(m + 1)]] for z in (z0, z0 + (z1 - z0) * 0.33, z0 + (z1 - z0) * 0.66, z1)]
        for a, b in zip(rows, rows[1:]):
            for i in range(m):
                bm.faces.new((a[i + 1], a[i], b[i], b[i + 1]))
        bm.transform(here)
        picture(liquid, bm).data.shade_smooth()
    # what floats in them
    mesh, _ = creature("manta", ("wing_0",))
    (x, y), *_ = TANKS["wing"]
    specimen("wing", mesh, at(0, 0, 0, 14, 0, 187), moves("float_wing", (x, y, 1.42)), 1.04, 0.55)
    mesh, _ = creature("shellback", ("band",))
    (x, y), *_ = TANKS["shell"]
    specimen("shell", mesh, at(0, 0, 0, 205, 12, 0), moves("float_shell", (x, y, 1.36)), 0.60, 0.6)
    mesh, _ = creature("swarmling", None, "death", 0.55)
    (x, y), *_ = TANKS["egg"]
    specimen("young", mesh, at(0, 0, 0, 60, 20, 25), moves("float_egg", (x, y, 1.33)), 0.195, 0.9)


SCREEN = (1.13, 0.8475)


def screen():
    """The wall screen, on the right; its middle and its matrix are used again for the light that walks on it."""
    m = RIGHT(0.72, 0.12, 2.09) @ Matrix.Rotation(math.radians(-6), 4, "X")
    put("navy", box((1.24, 0.070, 0.97), (0, 0.045, 0)), m, bevel=0.024)
    put("steel", box((1.165, 0.014, 0.890), (0, 0.008, 0)), m, bevel=0.004)
    picture("screen", quad(*SCREEN, m @ Matrix.Translation((0, -0.002, 0))))
    for dx in (-0.61, 0.61):
        put("paint", box((0.055, 0.095, 0.34), (dx, 0.040, 0)), m, bevel=0.012)
    put("dark", box((0.16, 0.12, 0.20), (0, 0.08, 0)), m, bevel=0.01)
    put("rubber", cable([m @ Vector((0.3, 0.05, 0.36)), m @ Vector((0.34, 0.06, 0.50)), m @ Vector((0.30, 0.05, 0.86))], 0.012, 8), smooth=True)
    # notes she has stuck to its frame
    for x, z, turn, words in ((-0.46, -0.50, 5, "ask|tally"), (0.30, -0.51, -6, "sleep!"), (0.45, -0.50, 4, "listen|again")):
        name = "label " + words
        surface(name, (1, 1, 1), rough=0.9, relief=0, dirt=0.2, picture=paint_label(words).image(name))
        picture(name, quad(0.135, 0.10, m @ at(x, -0.012, z, 0, 12, turn)))
    return m


HOLO = Vector((1.15, 0.35, 1.10))


def stand():
    """To her right: plants from the hold under violet light, and above them the hologram."""
    x, y, top = HOLO
    for dx in (-0.19, 0.19):
        for dy in (-0.13, 0.13):
            put("dark", between((x + dx, y + dy, 0), (x + dx, y + dy, top - 0.02), 0.010, 0.010, 8), smooth="round")
    for z in (0.30, 0.66):
        put("panel", box((0.44, 0.32, 0.022), (x, y, z)), bevel=0.005)
    put("dark", box((0.46, 0.34, 0.045), (x, y, top - 0.025)), bevel=0.010)
    put("violet", box((0.36, 0.05, 0.012), (x, y - 0.06, top - 0.052)))
    # the projector
    put("steel", rings([(0, 0.155), (0.016, 0.155), (0.024, 0.140)], 32), at(x, y, top), smooth="round")
    put("strip", rings([(0.016, 0.128), (0.027, 0.128)], 32), at(x, y, top))
    put("dark", rings([(0.018, 0.112), (0.031, 0.108)], 32), at(x, y, top), smooth="round")
    put("strip", rings([(0.028, 0.040), (0.036, 0.034)], 20), at(x, y, top))
    # the tray and what grows in it
    put("steel", box((0.38, 0.24, 0.065), (x, y - 0.01, 0.705)), bevel=0.008)
    put("soil", box((0.355, 0.215, 0.02), (x, y - 0.01, 0.732)))
    for n in range(9):
        px, py = x - 0.15 + 0.0375 * n + chance.uniform(-0.01, 0.01), y - 0.01 + chance.uniform(-0.07, 0.07)
        for k in range(chance.choice((4, 5, 6))):
            a, long = chance.uniform(0, 6.28), chance.uniform(0.09, 0.20)
            leaf(px, py, 0.74, a, long, chance.uniform(0.25, 0.8))
    for n, z in enumerate((0.345, 0.345, 0.345)):
        put("cream", rings([(0, 0.05), (0.10, 0.06)], 12), at(x - 0.13 + 0.13 * n, y, z - 0.03), bevel=0.003)


def leaf(x, y, z, way, long, lean):
    """A leaf on its stalk: folded along its middle and bent over."""
    out, side = Vector((math.cos(way), math.sin(way), 0)), Vector((-math.sin(way), math.cos(way), 0))
    bm = bmesh.new()
    rows, n = [], 5
    for i in range(n + 1):
        t = i / n
        p = Vector((x, y, z)) + out * long * lean * t**1.4 + Vector((0, 0, long * (t - 0.42 * lean * t**3)))
        w = long * 0.17 * (math.sin(math.pi * min(1, max(0, t - 0.12) / 0.88) ** 0.8) if t > 0.12 else 0.0) + 0.0015
        rows.append([bm.verts.new(p - side * w + Vector((0, 0, w * 0.35))), bm.verts.new(p), bm.verts.new(p + side * w + Vector((0, 0, w * 0.35)))])
    for a, b in zip(rows, rows[1:]):
        for i in range(2):
            bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    for turned_over in (False, True):
        side = bm.copy()
        side.normal_update()
        if turned_over:
            bmesh.ops.reverse_faces(side, faces=side.faces[:])
        picture("leaf", side).data.shade_smooth()
    bm.free()


LEDGE = DECK @ Vector((0, -0.60, 0))
LEDGE = Vector((0, LEDGE.y - 0.085, LEDGE.z + 0.010))


def table():
    """What they lie on. It leans towards us and is lit from below, so that nothing on it is in the dark."""
    wide, deep = stuff["slab"]["size"]
    put("navy", box((2.16, 1.16, 0.090), (0, 0, -0.085)), DECK, bevel=0.026, segments=2)
    put("panel", box((2.20, 1.20, 0.030), (0, 0, -0.032)), DECK, bevel=0.010)
    put("top", box((wide + 0.10, deep + 0.09, 0.022), (0, 0, -0.012)), DECK, bevel=0.006)
    picture("slab", quad(wide, deep, DECK @ at(0, 0, 0, 0, -90)))
    for s in (-1, 1):
        put("steel", box((2.12, 0.034, 0.026), (0, s * 0.545, 0.006)), DECK, bevel=0.005)
        for e in (-1, 1):
            put("paint", box((0.085, 0.100, 0.085), (e * 1.055, s * 0.545, 0.010)), DECK, bevel=0.014)
        put("strip", box((0.010, 0.94, 0.014), (s * 1.103, 0, -0.050)), DECK)
    # the tray in which they lie: a padded rim, and clamps that can be pushed up to any of them
    wide, deep = 0.80, 0.405
    corner = 0.16
    edge = []
    for sx, sy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for k in range(6):
            a = math.radians(a0 + 18 * k)
            edge.append(Vector((sx * (wide - corner) + corner * math.cos(a), sy * (deep - corner) + corner * math.sin(a))))
    n = len(edge)
    middles = [(edge[k] - edge[k - 1]).normalized() + (edge[(k + 1) % n] - edge[k]).normalized() for k in range(n)]
    outward = [Vector((m.y, -m.x)).normalized() for m in middles]
    for name, section in (("navy", ((0.0, 0.0), (0.004, 0.044), (0.020, 0.060), (0.044, 0.056), (0.056, 0.036), (0.058, 0.0))), ("brass", ((0.024, 0.0615), (0.028, 0.066), (0.038, 0.064), (0.040, 0.0585)))):
        bm = bmesh.new()
        loops = [[bm.verts.new((*(q + o * d), h)) for q, o in zip(edge, outward)] for d, h in section]
        for a, b in zip(loops, loops[1:]):
            for k in range(n):
                bm.faces.new((a[k], a[(k + 1) % n], b[(k + 1) % n], b[k]))
        bm.normal_update()
        if sum(f.normal.z for f in bm.faces) < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
        bm.transform(DECK)
        picture(name, bm).data.shade_smooth()
    for cx, cy, turn in ((-0.42, -deep, 0), (0.20, -deep, 0), (-0.42, deep, 180), (0.20, deep, 180), (-wide, 0.0, -90), (wide, 0.0, 90)):
        c = DECK @ at(cx, cy, 0, turn)
        put("paint", box((0.110, 0.085, 0.050), (0, -0.045, 0.062)), c, bevel=0.012)
        put("steel", box((0.064, 0.120, 0.024), (0, 0.020, 0.082)), c, bevel=0.006)
        put("rubber", box((0.090, 0.030, 0.060), (0, 0.085, 0.066)), c, bevel=0.012)
        put("amber", box((0.034, 0.004, 0.012), (0, -0.089, 0.062)), c)
    # the ledge in front, level again, where her things lie
    x, y, z = LEDGE
    put("wood", box((2.10, 0.20, 0.034), (x, y, z - 0.017)), bevel=0.008)
    put("brass", box((2.12, 0.016, 0.016), (x, y - 0.104, z - 0.017)), bevel=0.003)
    put("navy", box((2.04, 0.12, 0.07), (x, y + 0.05, z - 0.070)), bevel=0.012)
    put("strip", box((1.96, 0.008, 0.016), (x, y - 0.014, z - 0.075)))
    # what carries it
    x, y, z = TABLE
    put("panel", box((1.10, 0.62, 0.46), (x, y + 0.02, 0.36)), bevel=0.03)
    for k in (-1, 0, 1):
        put("panel", box((0.34, 0.03, 0.36), (x + k * 0.36, y - 0.300, 0.36)), bevel=0.010)
        put("paint", box((0.16, 0.03, 0.022), (x + k * 0.36, y - 0.322, 0.47)), bevel=0.004)
    for s in (-1, 1):
        put("steel", between((x + s * 0.40, y + 0.12, 0.50), (x + s * 0.40, y + 0.26, 0.82), 0.045, 0.045, 14), smooth="round")
    put("navy", box((1.34, 0.86, 0.14), (x, y, 0.09)), bevel=0.03)
    put("strip", box((1.20, 0.006, 0.014), (x, y - 0.432, 0.13)))


GATE = 0.60


def scanner():
    """It glides along the rail behind them, and looks through them with a thin sheet of light, see `effects`."""
    p = moves("scanner", DECK @ Vector((-0.86, 0, 0)))
    moving[p].rotation_euler = (math.radians(TILT), 0, 0)
    put("navy", box((0.150, 0.080, 0.080), (0, 0.550, 0.050)), bevel=0.014, part=p)
    put("paint", box((0.052, 0.040, GATE - 0.10), (0, 0.560, GATE / 2 + 0.03)), bevel=0.010, part=p)
    put("navy", box((0.120, 0.120, 0.090), (0, 0.530, GATE)), bevel=0.020, part=p)
    put("strip", box((0.020, 0.012, 0.064), (0, 0.467, GATE)), part=p)
    put("amber", box((0.050, 0.008, 0.014), (0, 0.468, GATE - 0.034)), part=p)


RING = Vector((0.33, -0.58, 2.235))


def lamp():
    """The ring lamp over the table, on an arm that hangs from the ceiling."""
    way = (Vector((-0.10, -1.08, 0.80)) - RING).normalized()
    m = Matrix.Translation(RING) @ way.to_track_quat("Z", "Y").to_matrix().to_4x4() @ Matrix.Scale(0.86, 4)

    def ring(name, sections, sides=48):
        bm = bmesh.new()
        loops = [[bm.verts.new((r * math.cos(2 * math.pi * i / sides), r * math.sin(2 * math.pi * i / sides), z)) for i in range(sides)] for r, z in sections]
        for a, b in zip(loops, loops[1:] + loops[:1]):
            for i in range(sides):
                bm.faces.new((a[i], a[(i + 1) % sides], b[(i + 1) % sides], b[i]))
        put(name, bm, m, smooth="round")

    ring("cream", [(0.172, 0.010), (0.166, -0.020), (0.182, -0.045), (0.222, -0.045), (0.240, -0.020), (0.235, 0.010)])
    ring("lamp", [(0.182, 0.006), (0.226, 0.006), (0.223, 0.014), (0.185, 0.014)])
    put("steel", between((-0.19, 0, -0.030), (0.19, 0, -0.030), 0.012, 0.012, 8), m, smooth="round")
    put("dark", rings([(-0.075, 0.030), (-0.060, 0.045), (-0.020, 0.045), (-0.006, 0.036)], 20), m, bevel=0.004, smooth="round")
    put("brass", rings([(-0.006, 0.030), (0.006, 0.026)], 20), m, smooth="round")
    hub = m @ Vector((0, 0, -0.07))
    elbow, shoulder = Vector((0.52, -0.34, 2.34)), Vector((0.50, -0.02, 2.42))
    for a, b, r in ((hub, elbow, 0.024), (elbow, shoulder, 0.030)):
        put("cream", between(a, b, r, r, 12), smooth="round")
    side = Vector((0.0, 0.032, 0.02))
    put("steel", between(hub.lerp(elbow, 0.15) + side, hub.lerp(elbow, 0.8) + side, 0.006, 0.006, 8), smooth="round")
    for p in (hub, elbow):
        put("dark", between(p - Vector((0, 0.035, 0)), p + Vector((0, 0.035, 0)), 0.034, 0.034, 16), smooth="round", bevel=0.004)
    put("navy", box((0.20, 0.24, 0.12), (0, 0.04, 0.07)), Matrix.Translation(shoulder), bevel=0.02)
    put("rubber", cable([hub + Vector((0, 0, 0.02)), hub.lerp(elbow, 0.4) + Vector((0, 0, -0.07)), elbow, elbow.lerp(shoulder, 0.5) + Vector((-0.07, 0, -0.03)), shoulder], 0.007, 8, 6), smooth=True)


def small_things():
    """What twelve years in one room leave behind."""
    y, z = LEDGE.y - 0.010, LEDGE.z
    larger = Matrix.Scale(1.45, 4)
    # the notebook, and a pencil on it
    place = at(-0.02, y, z, -9) @ larger
    put("leather", box((0.215, 0.150, 0.008), (0, 0, 0.004)), place, bevel=0.002)
    picture("notes", quad(0.205, 0.142, place @ at(0, 0, 0.0095, 0, -90)))
    put("brass", between((0.02, -0.045, 0.0145), (0.10, 0.030, 0.0145), 0.0035, 0.0035, 6), place)
    # the ember she means to give back: on a cloth, in a dish
    place = at(-0.40, y, z, 6) @ larger
    put("cloth", box((0.20, 0.125, 0.004), (0, 0, 0.002)), place, bevel=0.001)
    put("brass", rings([(0.004, 0.036), (0.008, 0.050), (0.022, 0.060), (0.024, 0.058), (0.012, 0.046), (0.0105, 0.010)], 24), place, smooth="round")
    for px, py, way in ((-0.018, 0.008, (-0.5, 0.2, 0.5)), (0.016, 0.012, (0.4, 0.3, 0.6)), (0.004, -0.020, (0.2, -0.7, 0.5))):
        put("ember", crystal((px, py, 0.016), way, 0.036, 0.011, 6, 0.4), place)
    name = "label give back"
    surface(name, (1, 1, 1), rough=0.8, relief=0, dirt=0.2, picture=paint_label("to give|back").image(name))
    picture(name, quad(0.070, 0.042, place @ at(0.090, -0.040, 0.0235, -8, -28)))
    # vials in a rack
    place = at(-0.72, y + 0.010, z, 0) @ larger
    put("steel", box((0.17, 0.045, 0.010), (0, 0, 0.005)), place, bevel=0.002)
    put("steel", box((0.17, 0.045, 0.006), (0, 0, 0.050)), place, bevel=0.002)
    for k in range(6):
        p = (-0.068 + 0.027 * k, 0, 0)
        put("ember" if k in (1, 4) else "vials", rings([(0.012, 0.007), (0.016, 0.009), (0.066 - 0.006 * (k % 3), 0.009)], 10), place @ Matrix.Translation(p), smooth="round")
        put("cream", rings([(0.066, 0.0095), (0.078, 0.0095)], 10), place @ Matrix.Translation(p), smooth="round")
    # her tea
    place = at(0.27, y + 0.010, z, 35) @ larger
    put("cream", rings([(0.0, 0.050), (0.004, 0.062), (0.009, 0.064), (0.010, 0.060), (0.006, 0.040)], 24), place, smooth="round")
    put("enamel", rings([(0.008, 0.026), (0.014, 0.033), (0.050, 0.039), (0.082, 0.040), (0.082, 0.0365), (0.070, 0.036), (0.069, 0.004)], 24), place, smooth="round")
    put("tea", rings([(0.066, 0.0358), (0.0705, 0.0358)], 24), place)
    put("enamel", cable([(0.037, 0, 0.068), (0.062, 0, 0.066), (0.062, 0, 0.034), (0.036, 0, 0.026)], 0.0045, 8, 5), place, smooth=True)
    # behind her on the right: the old lamp and the microscope
    place = RIGHT(0.20, 0.25, 0.943) @ larger
    put("brass", rings([(0, 0.070), (0.012, 0.072), (0.022, 0.030), (0.030, 0.010)], 24), place, smooth="round")
    put("brass", cable([(0, 0, 0.02), (0, 0.02, 0.18), (0.0, 0.0, 0.31), (0.05, -0.05, 0.37)], 0.007, 8, 6), place, smooth=True)
    shade = place @ at(0.07, -0.07, 0.345, 40, 0, 26)
    put("enamel", rings([(0.045, 0.012), (0.040, 0.026), (0.020, 0.040), (-0.055, 0.082), (-0.057, 0.079), (0.012, 0.036)], 24), shade, smooth="round")
    put("bulb", lump((0, 0, -0.028), 0.024, detail=(12, 8)), shade, smooth=True)
    place = LEFT(LEFT.long - 0.60, 0.26, 0.943, 28) @ larger
    put("dark", box((0.13, 0.18, 0.022), (0, 0, 0.011)), place, bevel=0.006)
    put("cream", profile([(0.075, 0.02), (0.085, 0.20), (0.05, 0.27), (-0.01, 0.285), (-0.01, 0.255), (0.035, 0.235), (0.045, 0.18), (0.035, 0.02)], 0.045), place, bevel=0.006)
    put("steel", box((0.11, 0.10, 0.008), (0, -0.015, 0.105)), place, bevel=0.002)
    put("dark", between((0, -0.015, 0.255), (0, -0.015, 0.145), 0.022, 0.012, 14), place, smooth="round")
    put("steel", between((0, -0.015, 0.150), (0, -0.015, 0.125), 0.008, 0.006, 10), place, smooth="round")
    put("dark", between((0, 0.0, 0.27), (0, -0.075, 0.355), 0.015, 0.018, 14), place, smooth="round")
    put("steel", between((-0.045, 0.06, 0.09), (0.045, 0.06, 0.09), 0.018, 0.018, 14), place, smooth="round")
    # sample trays, left of the window; a drawing of the winged one by the shelves
    for n in range(3):
        put("steel", box((0.22, 0.15, 0.018), (0, 0, 0)), LEFT(LEFT.long - 0.98, 0.24, 0.953 + 0.021 * n, 4 * n - 5), bevel=0.004)
    put("leather", box((0.17, 0.12, 0.03), (0, 0, 0)), LEFT(LEFT.long - 1.30, 0.22, 0.958, 12), bevel=0.004)
    put("enamel", box((0.16, 0.115, 0.022), (0, 0, 0)), LEFT(LEFT.long - 1.30, 0.22, 0.985, -4), bevel=0.004)


def lights():
    """What lights the room while it is baked."""

    def light(kind, where, watts, colour, size=0.1, to=None, spread=180):
        data = bpy.data.lights.new("light", kind)
        data.energy, data.color = watts, colour
        if kind == "AREA":
            data.shape, data.size, data.spread = "DISK", size, math.radians(spread)
        else:
            data.shadow_soft_size = size
        if kind == "SPOT":
            data.spot_size, data.spot_blend = math.radians(spread), 0.7
        o = bpy.data.objects.new("light", data)
        bpy.context.collection.objects.link(o)
        o.location = where
        if to:
            o.rotation_euler = (Vector(to) - Vector(where)).to_track_quat("-Z", "Y").to_euler()
        return o

    teal, warm, ember, violet = (0.36, 1.0, 0.86), (1.0, 0.90, 0.76), (1.0, 0.30, 0.05), (0.45, 0.20, 1.0)
    light("AREA", RING + Vector((-0.05, -0.05, -0.03)), 34, warm, 0.40, (-0.1, -0.85, 0.8), 130)
    light("AREA", (-0.75, -1.30, 2.60), 26, warm, 0.40, (-0.15, -0.80, 0.8), 110)
    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        light("POINT", (x, y - 0.02, z0 + (z1 - z0) * 0.25), 5 if liquid == "liquid" else 0.5, teal if liquid == "liquid" else ember, r * 0.5)
        if liquid == "liquid":
            light("POINT", (x, y - r - 0.12, 1.2), 1.6, teal, 0.15)
    for z in (1.14, 1.48, 1.82, 2.16):
        for s in (0.28, 0.62, 0.95):
            light("POINT", LEFT(LEFT.long - s, 0.27, z + 0.10).translation, 0.32, ember, 0.05)
    for x in (-0.36, -0.12, 0.12, 0.36):
        light("POINT", (x, 2.54, SILL + 0.10), 0.45, ember, 0.04)
    light("AREA", (0.1, 3.5, 2.3), 75, (0.62, 0.36, 1.0), 0.9, (-0.1, -0.4, 0.5))
    m = RIGHT(0.72, 0.20, 2.09)
    light("AREA", m.translation, 5, (0.3, 0.95, 0.9), 0.7, m @ Vector((0, -1, -0.3)))
    light("AREA", (HOLO.x, HOLO.y - 0.05, HOLO.z - 0.07), 5.0, violet, 0.22, (HOLO.x, HOLO.y - 0.05, 0))
    light("POINT", (HOLO.x, HOLO.y, HOLO.z + 0.20), 1.0, teal, 0.10)
    light("POINT", (RIGHT(0.20, 0.25, 0.943) @ Matrix.Scale(1.45, 4) @ at(0.07, -0.07, 0.345, 40, 0, 26) @ Vector((0, 0, -0.06))), 1.6, (1.0, 0.55, 0.20), 0.03)
    for x, y in ((-1.3, 1.3), (1.3, 1.3)):
        light("SPOT", (x, y, 2.68), 26, (0.62, 1.0, 0.92), 0.12, (x * 0.93, y + 0.35, 0.9), 110)
    # a cold rest of light from the rest of the station, so that nothing is quite black
    light("AREA", (1.6, -5.4, 2.6), 40, (0.40, 0.62, 0.85), 1.6, (0, 0, 0.8))
    light("AREA", (-1.9, -3.4, 2.7), 30, (0.45, 0.85, 0.85), 1.0, (-0.3, 0, 0.6))


# ── a first look ──


def camera(name, where, down):
    data = bpy.data.cameras.new(name)
    data.sensor_fit, data.angle = "VERTICAL", math.radians(45)
    data.clip_start = 0.05
    o = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(o)
    o.matrix_world = Matrix.Translation(where) @ Matrix.Rotation(math.radians(90 - down), 4, "X")
    return o


def figure(turn=Matrix()):
    """A grey woman of 1.70 m in a lab coat, to see the room with somebody in it."""
    for name, colour in (("skin", (0.16, 0.075, 0.045)), ("coat", (0.52, 0.52, 0.49)), ("suit", (0.030, 0.095, 0.060)), ("hair", (0.012, 0.009, 0.009))):
        if name not in bpy.data.materials:
            m = bpy.data.materials.new(name)
            m.use_nodes = True
            m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*colour, 1)
            m.node_tree.nodes["Principled BSDF"].inputs["Roughness"].default_value = 0.6

    def oval(sections, sides=28):
        bm = bmesh.new()
        loops = [[bm.verts.new((rx * math.cos(2 * math.pi * i / sides), cy + ry * math.sin(2 * math.pi * i / sides), z)) for i in range(sides)] for z, rx, ry, cy in sections]
        for a, b in zip(loops, loops[1:]):
            for i in range(sides):
                bm.faces.new((a[i], a[(i + 1) % sides], b[(i + 1) % sides], b[i]))
        return bm

    out = [
        add(oval([(0.45, 0.20, 0.15, 0), (0.80, 0.185, 0.14, 0), (1.05, 0.150, 0.115, 0), (1.25, 0.175, 0.125, 0), (1.38, 0.185, 0.105, 0), (1.44, 0.120, 0.085, 0), (1.47, 0.062, 0.062, 0)]), "coat", smooth=True, matrix=turn),
        add(oval([(1.42, 0.055, 0.055, 0), (1.50, 0.050, 0.052, 0)]), "skin", smooth=True, matrix=turn),
        add(lump((0, -0.01, 1.585), (0.074, 0.092, 0.112)), "skin", smooth=True, matrix=turn),
        add(lump((0, 0.022, 1.625), (0.088, 0.100, 0.092)), "hair", smooth=True, matrix=turn),
        add(lump((0, 0.080, 1.690), (0.052, 0.050, 0.045)), "hair", smooth=True, matrix=turn),
        add(lump((0, -0.085, 1.36), (0.050, 0.030, 0.080)), "suit", smooth=True, matrix=turn),
    ]
    for s in (-1, 1):
        out.append(add(cable([(s * 0.17, 0, 1.39), (s * 0.235, 0.0, 1.16), (s * 0.20, -0.16, 1.02)], [0.052, 0.044, 0.036], 14, 8), "coat", smooth=True, matrix=turn))
        out.append(add(lump((s * 0.185, -0.22, 1.00), (0.034, 0.055, 0.022)), "skin", smooth=True, matrix=turn))
    return out


def person(place, move="talk", when=0.3):
    """Dr. Nwosu herself, if she has been made; else somebody grey."""
    path = next((p for p in (ROOT / "assets/models/nwosu.glb", SCRATCH / "nwosu.glb") if p.exists()), None)
    if not path:
        return figure(place @ ROUND)
    before = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(path))
    root = bpy.data.objects.new("person", None)
    bpy.context.collection.objects.link(root)
    for o in set(bpy.data.objects) - before[0] - {root}:
        if o.parent is None:
            o.parent = root
        if o.type == "ARMATURE":
            for track in o.animation_data.nla_tracks:
                track.mute = True
            action = next(a for a in bpy.data.actions if a not in before[1] and a.name.startswith(move))
            o.animation_data.action = action
            o.animation_data.action_slot = action.slots[0]
    root.matrix_world = place


LENGTH = {  # how long each is as it was made, as the game has it (`length` in station.rs)
    "swarmling": 0.3, "shard": 0.3, "skitterer": 0.5, "spore": 0.6, "mender": 0.6, "crawler": 0.7, "wraith": 0.7, "husk": 0.7, "geode": 0.7, "magmite": 0.8, "warden": 0.8,
    "shellback": 0.9, "manta": 0.9, "brood": 0.9, "siphon": 1.0, "burrower": 1.6, "queen": 1.7, "titan": 2.0, "hulk": 2.0, "hollow": 2.0,
}
# How each of them has to be put on the table so that it lies on it and in its middle, all in the measure of `bench`:
# how far to its right, ahead and up (x, y, z of Blender), how many degrees it is turned about the vertical, and how
# much larger or smaller than 1 long it is shown. (In the game's axes: x, z = -y, y = z.)
LIES = {
    "swarmling": (0.03, -0.13, 0.01, 0, 0.85), "shard": (0.0, 0.01, 0.09, 0, 0.72), "skitterer": (-0.02, -0.17, 0.08, 0, 0.95), "spore": (-0.2, 0.07, 0.05, -25, 0.78),
    "mender": (-0.01, -0.15, -0.03, 0, 1.0), "crawler": (-0.01, -0.0, -0.03, 0, 1.0), "wraith": (-0.14, 0.02, 0.03, -20, 0.85), "husk": (-0.02, -0.01, 0.02, 0, 1.0),
    "geode": (-0.09, -0.01, 0.02, 0, 0.72), "magmite": (0.01, -0.1, 0.01, 0, 0.86), "warden": (-0.2, -0.22, 0.0, -15, 0.74), "shellback": (-0.09, 0.02, -0.1, 0, 0.86),
    "manta": (0.08, 0.01, -0.04, 0, 1.05), "brood": (-0.04, -0.05, -0.07, 0, 1.25), "siphon": (-0.07, 0.12, 0.04, 0, 1.2), "burrower": (-0.04, -0.14, -0.02, 0, 1.2),
    "queen": (-0.09, 0.08, -0.01, 0, 1.1), "titan": (0.01, -0.04, -0.02, 0, 0.86), "hulk": (0.01, -0.05, -0.02, 0, 0.84), "hollow": (-0.02, -0.02, -0.09, 0, 0.8),
}


def lying(name, place):
    """One of the dead as the game lays it on the table: at the end of `death`, 1 long before the scale of `bench`."""
    mesh, _ = creature(name, None, "death", 1.0)
    for m in mesh.materials:
        m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 0.8
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    aside, ahead, up, turn, size = LIES.get(name, (0, 0, 0, 0, 1))
    o.matrix_world = place @ Matrix.Translation((aside, ahead, up)) @ Matrix.Rotation(math.radians(turn), 4, "Z") @ Matrix.Scale(size / LENGTH[name], 4)
    return o


def shoot(file, eye, size, samples, panel=True):
    scene = bpy.context.scene
    scene.camera = eye
    scene.render.resolution_x, scene.render.resolution_y = size
    scene.cycles.samples = samples
    path = SCRATCH / f"{file}.png"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    if panel:  # the lower part, which the game's buttons cover
        i = bpy.data.images.load(str(path))
        w, h = i.size
        a = np.array(i.pixels[:], np.float32).reshape(h, w, 4)
        a[: int(h * 0.45), :, :3] = a[: int(h * 0.45), :, :3] * 0.12 + 0.10
        i.pixels.foreach_set(a.ravel())
        i.save()
        bpy.data.images.remove(i)


def settle(look="AgX"):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    use_graphics_card()
    scene.cycles.use_denoising = True
    scene.cycles.sample_clamp_indirect = 6
    scene.view_settings.view_transform = look
    if look == "AgX":
        scene.view_settings.look = "AgX - Medium High Contrast"
    scene.view_settings.exposure = EXPOSURE if look == "AgX" else 0.0
    scene.world = scene.world or bpy.data.worlds.new("world")
    scene.world.use_nodes = True
    scene.world.node_tree.nodes["Background"].inputs[0].default_value = (0, 0, 0, 1)


EXPOSURE = 0.4


def build():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    materials()
    moving.clear()
    jars.clear()
    shell()
    window()
    girder()
    counters()
    shelves()
    tanks()
    m = screen()
    stand()
    table()
    scanner()
    lamp()
    small_things()
    lights()
    return m


# ── what is not solid: glass, halos, bubbles, the hologram ──

FX = 1024
PLACES = {  # where each lies on its sheet: left, top, right, bottom
    "halo": (0, 0, 256, 256),
    "glass": (256, 0, 512, 256),
    "sheet": (512, 0, 640, 256),
    "full": (656, 16, 688, 48),
    "bubble": (704, 0, 768, 64),
    "cone": (768, 0, 1024, 256),
    "mist": (640, 64, 768, 256),
    "left": (0, 256, 512, 1024),
    "right": (512, 256, 1024, 1024),
}


def paint_effects():
    """Everything one can see through lies on one sheet: white, and coloured by the corners it hangs on. Only
    what stands out of focus in front, at the edges, has colours of its own."""
    rgb, a = np.ones((FX, FX, 3), np.float32), np.zeros((FX, FX), np.float32)

    def field(name):
        x0, y0, x1, y1 = PLACES[name]
        y, x = np.mgrid[y0:y1, x0:x1].astype(np.float32)
        return (slice(y0, y1), slice(x0, x1)), (x - x0 + 0.5) / (x1 - x0), (y - y0 + 0.5) / (y1 - y0)

    where, u, v = field("halo")
    r = np.hypot(u - 0.5, v - 0.5) * 2
    a[where] = np.clip(1 - r, 0, 1) ** 2.2 * 0.95
    where, u, v = field("glass")
    side = np.abs(u - 0.5) * 2
    shine = 0.55 * np.exp(-(((u - 0.20) / 0.030) ** 2)) + 0.18 * np.exp(-(((u - 0.29) / 0.012) ** 2)) + 0.30 * np.exp(-(((u - 0.84) / 0.018) ** 2))
    a[where] = np.clip(0.02 + 0.30 * side**9 + shine * np.clip(np.minimum(v, 1 - v) * 9, 0, 1) * (0.75 + 0.25 * np.cos(v * 9)), 0, 1)
    where, u, v = field("sheet")
    a[where] = np.clip(0.30 + 0.70 * v**2, 0, 1) * (0.85 + 0.15 * np.sin(v * 150))
    where, u, v = field("full")
    a[where[0].start - 12 : where[0].stop + 12, where[1].start - 12 : where[1].stop + 12] = 1
    where, u, v = field("bubble")
    r = np.hypot(u - 0.5, v - 0.5) * 2
    a[where] = np.clip(np.exp(-(((r - 0.72) / 0.13) ** 2)) * (0.6 - 0.4 * (v - 0.5) * 2) + 0.12 * (r < 0.7) + np.exp(-(((u - 0.36) ** 2 + (v - 0.34) ** 2) / 0.007)), 0, 1)
    where, u, v = field("cone")
    a[where] = v**1.6 * np.clip((0.5 - np.abs(u - 0.5)) * 7, 0, 1) * (0.72 + 0.28 * np.sin(v * 190))
    where, u, v = field("mist")
    a[where] = np.exp(-(((u - 0.5 - 0.12 * np.sin(v * 7)) / 0.13) ** 2)) * np.sin(np.pi * v) ** 1.5

    # in front, out of focus: leaves on the left, on the right a stand with a flask in which something glows
    s = Sheet(512, 768, (0, 0, 0))
    cover = np.zeros((768, 512), np.float32)
    rng = random.Random(12)
    for n in range(13):
        x, y, way, long = rng.uniform(-40, 170), 800, rng.uniform(-0.35, 0.55), rng.uniform(300, 640)
        line = []
        for i in range(9):
            t = i / 8
            line.append((x + way * long * t**1.5 * 0.9, y - long * (t - 0.22 * t**3)))
        for k, (p, q) in enumerate(zip(line, line[1:])):
            w = 6 + 64 * math.sin(math.pi * min(1, (k + 0.6) / 8.2)) ** 0.9
            c = s.cover([[p, q]], w)
            light = 0.35 + 0.65 * k / 8 * rng.uniform(0.6, 1.0)
            s.ink(c, (0.020 * light, 0.110 * light, 0.085 * light))
            cover = np.maximum(cover, c)
            s.ink(s.cover([[(p[0] + w * 0.36, p[1]), (q[0] + w * 0.36, q[1])]], 7) * 0.7 * light, (0.10, 0.42, 0.36))
    here = PLACES["left"]
    rgb[here[1] : here[3], here[0] : here[2]] = soft(s.a, 7) / np.maximum(soft(cover[..., None], 7), 0.02)
    fade = np.clip((768 - np.arange(768)) / 160, 0, 1)[:, None]
    a[here[1] : here[3], here[0] : here[2]] = soft(cover[..., None], 7)[..., 0] * np.clip((512 - np.arange(512)) / 60, 0, 1)[None, :] * fade
    s = Sheet(512, 768, (0, 0, 0))
    cover = np.zeros((768, 512), np.float32)
    for lines, w, colour in (
        ([[(300, 780), (300, 60)]], 26, (0.03, 0.05, 0.055)),
        ([[(310, 780), (310, 60)]], 5, (0.20, 0.34, 0.33)),
        ([[(150, 300), (330, 300)]], 20, (0.035, 0.06, 0.06)),
        ([[(150, 294), (330, 294)]], 4, (0.22, 0.38, 0.36)),
        ([[(200, 230), (200, 330)]], 54, (0.05, 0.10, 0.10)),
        ([[(200, 440), (200, 446)]], 190, (0.10, 0.060, 0.030)),
        ([[(200, 480), (200, 484)]], 120, (0.75, 0.24, 0.035)),
        ([[(196, 490), (208, 480)]], 50, (1.0, 0.55, 0.16)),
        ([[(130, 400), (150, 372), (178, 358)]], 7, (0.45, 0.70, 0.66)),
        ([[(120, 620), (420, 620)]], 30, (0.03, 0.05, 0.05)),
        ([[(120, 610), (420, 610)]], 5, (0.20, 0.34, 0.33)),
    ):
        c = s.cover(lines, w)
        s.ink(c, colour)
        cover = np.maximum(cover, c)
    here = PLACES["right"]
    rgb[here[1] : here[3], here[0] : here[2]] = soft(s.a, 7) / np.maximum(soft(cover[..., None], 7), 0.02)
    a[here[1] : here[3], here[0] : here[2]] = soft(cover[..., None], 7)[..., 0] * fade * np.clip(np.arange(768) / 90, 0, 1)[:, None]
    i = bpy.data.images.new("effects", FX, FX, alpha=True)
    i.alpha_mode = "STRAIGHT"
    i.pixels.foreach_set(np.concatenate([np.clip(rgb, 0, 1), np.clip(a, 0, 1)[..., None]], 2)[::-1].astype(np.float32).ravel())
    i.file_format = "PNG"
    i.pack()
    return i


def effects_material():
    m = bpy.data.materials.new("effects")
    m.use_nodes = True
    m.surface_render_method = "BLENDED"
    nodes, links, node = nodes_of(m)
    nodes.remove(nodes["Principled BSDF"])
    t = node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="UVMap").outputs[0], image=paint_effects())
    c = node("ShaderNodeVertexColor", layer_name="Color")
    tint = node("ShaderNodeMix", data_type="RGBA", blend_type="MULTIPLY")
    tint.inputs[0].default_value = 1.0
    links.new(t.outputs[0], tint.inputs[6])
    links.new(c.outputs[0], tint.inputs[7])
    thick = node("ShaderNodeMath", t.outputs[1], c.outputs[1], operation="MULTIPLY").outputs[0]
    show = node("ShaderNodeEmission", tint.outputs[2], 1.0)
    links.new(node("ShaderNodeMixShader", thick, node("ShaderNodeBsdfTransparent").outputs[0], show.outputs[0]).outputs[0], nodes["Material Output"].inputs[0])
    return m


class Veil:
    """Collects faces of what one can see through; each piece becomes one mesh."""

    def __init__(self, name, part=None):
        self.name, self.part, self.points, self.faces = name, part, [], []

    def face(self, corners, uvs, colours, place=None, mean="full"):
        x0, y0, x1, y1 = PLACES[mean]
        if mean == "full":
            x0, y0, x1, y1 = (x0 + x1) / 2, (y0 + y1) / 2, (x0 + x1) / 2, (y0 + y1) / 2
        else:
            x0, y0, x1, y1 = x0 + 1.5, y0 + 1.5, x1 - 1.5, y1 - 1.5
        colours = [colours] * len(corners) if not isinstance(colours, list) else colours
        start = len(self.points)
        self.points += [tuple(place @ Vector(c) if place else c) for c in corners]
        self.faces.append((range(start, start + len(corners)), [((x0 + (x1 - x0) * u) / FX, 1 - (y1 + (y0 - y1) * v) / FX) for u, v in uvs], colours))

    def card(self, wide, high, place, colour, mean="halo"):
        self.face([(-wide / 2, 0, -high / 2), (wide / 2, 0, -high / 2), (wide / 2, 0, high / 2), (-wide / 2, 0, high / 2)], [(0, 0), (1, 0), (1, 1), (0, 1)], colour, place, mean)

    def tube(self, a, b, r, colour, sides=3):
        a, b = Vector(a), Vector(b)
        q = (b - a).to_track_quat("Z", "Y")
        ring = [q @ Vector((r * math.cos(2 * math.pi * i / sides), r * math.sin(2 * math.pi * i / sides), 0)) for i in range(sides)]
        for i in range(sides):
            j = (i + 1) % sides
            self.face([a + ring[i], a + ring[j], b + ring[j], b + ring[i]], [(0, 0)] * 4, colour)

    def done(self):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.points, [], [list(f) for f, _, _ in self.faces])
        uv, colour = mesh.uv_layers.new(name="UVMap"), mesh.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
        n = 0
        for _, uvs, colours in self.faces:
            for t, c in zip(uvs, colours):
                uv.data[n].uv, colour.data[n].color = t, c
                n += 1
        mesh.materials.append(bpy.data.materials["effects"])
        o = bpy.data.objects.new(self.name, mesh)
        bpy.context.collection.objects.link(o)
        o.parent = moving[self.part] if self.part else None
        o["part"], o["veil"] = self.part or "", 1
        return o


TEAL, AMBER = (0.30, 1.0, 0.88), (1.0, 0.36, 0.06)


def glass(v, place, r, z0, z1, colour, n=10):
    """The half of a glass that is towards us."""
    a = [math.radians(-172 + 164 * i / n) for i in range(n + 1)]
    for i in range(n):
        p, q = (r * math.cos(a[i]), r * math.sin(a[i])), (r * math.cos(a[i + 1]), r * math.sin(a[i + 1]))
        # (across the picture evenly, not round the glass)
        u0, u1 = 0.5 + 0.5 * math.cos(a[i]) / math.cos(math.radians(8)), 0.5 + 0.5 * math.cos(a[i + 1]) / math.cos(math.radians(8))
        v.face([(*p, z0), (*q, z0), (*q, z1), (*p, z1)], [(u0, 0), (u1, 0), (u1, 1), (u0, 1)], colour, place, "glass")


def effects():
    effects_material()
    # glasses
    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        v = Veil(f"glass_{name}")
        glass(v, at(x, y, 0, math.degrees(math.atan2(EYE.x - x, y - EYE.y))), r, z0, z1, (0.72, 1.0, 0.94, 1.0) if liquid == "liquid" else (1.0, 0.86, 0.60, 1.0), 14)
        v.done()
    v = Veil("glass_jars")
    for place, r, h in jars:
        x, y = place.translation.xy
        glass(v, Matrix.Translation(place.translation) @ Matrix.Rotation(math.atan2(EYE.x - x, y - EYE.y), 4, "Z"), r, 0.004, h, (1.0, 0.88, 0.72, 0.85), 8)
        v.card(r * 4.4, h * 1.7, Matrix.Translation(place.translation + Vector((0, 0.0, h * 0.42))), (1.0, 0.30, 0.04, 0.34))
    v.done()
    # each shelf swells and fades a little, as if it breathed
    for n, z in enumerate((1.14, 1.48, 1.82, 2.16)):
        p = moves(f"breath_{n}", LEFT(LEFT.long - 0.50, 0.24, z + 0.07).translation)
        v = Veil(p, p)
        v.card(0.90, 0.36, Matrix(), (1.0, 0.30, 0.04, 0.17))
        v.done()
    # light that hangs in the air: before the ring lamp, the tanks, the desk lamp, the plants
    v = Veil("halos")
    v.card(0.60, 0.60, Matrix.Translation(RING + Vector((0, -0.10, 0))), (1.0, 0.92, 0.78, 0.20))
    for name in ("wing", "shell"):
        (x, y), r, z0, z1, _ = TANKS[name]
        v.card(0.95, 0.75, at(x, y - r - 0.03, z0 + 0.08), (0.25, 1.0, 0.85, 0.16))
    v.card(0.60, 0.60, RIGHT(0.26, 0.46, 1.36), (1.0, 0.55, 0.20, 0.30))
    v.card(0.60, 0.40, at(HOLO.x, HOLO.y - 0.16, HOLO.z - 0.16), (0.50, 0.24, 1.0, 0.24))
    v.done()
    # the egg round the young one
    v = Veil("egg", "float_egg")
    n, m = 14, 8
    for j in range(m):
        for i in range(n):
            corner = []
            for a, b in ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)):
                th, ph = 2 * math.pi * a / n, math.pi * b / m
                corner.append(Vector((0.088 * math.sin(ph) * math.cos(th), 0.088 * math.sin(ph) * math.sin(th), -0.124 * math.cos(ph) * (1.0 + 0.10 * math.cos(ph)))))
            if sum(c.y for c in corner) <= 1e-6:  # (only what is towards us)
                tints = [(1.0, 0.50 - 0.18 * (abs(c.x) / 0.088) ** 2, 0.14, 0.26 + 0.55 * (abs(c.x) / 0.088) ** 3 + 0.25 * max(0, -c.z / 0.124) ** 2) for c in corner]
                v.face(corner, [(0, 0)] * 4, tints)
    v.done()
    bubbles()
    hologram()
    # the light by which the scanner sees: thin sheets from its eye to the table, and the line where they end
    v = Veil("scanner_light", "scanner")
    eye, low, d = Vector((0, 0.455, GATE)), 0.006, 0.46
    for lean, thick in ((-0.16, 0.30), (0.0, 0.22), (0.16, 0.30)):  # (one is seen on edge, the others from the side)
        a, b = Vector((lean * 0.55, d, low)), Vector((lean, -d, low))
        v.face([tuple(b), tuple(a), tuple(eye + Vector((0, 0, -0.03))), tuple(eye + Vector((0, 0, 0.03)))], [(0, 0), (1, 0), (1, 1), (0, 1)], (*TEAL, thick), None, "sheet")
        v.face([(a.x - 0.007, a.y, low), (b.x - 0.007, b.y, low), (b.x + 0.007, b.y, low), (a.x + 0.007, a.y, low)], [(0, 0)] * 4, (0.70, 1.0, 0.96, 0.70 if lean else 0.95))
    v.face([(-0.34, -d * 1.2, low - 0.002), (0.34, -d * 1.2, low - 0.002), (0.34, d * 1.2, low - 0.002), (-0.34, d * 1.2, low - 0.002)], [(0, 0), (1, 0), (1, 1), (0, 1)], (*TEAL, 0.50), None, "halo")
    v.card(0.34, 0.34, at(0, 0.44, GATE), (*TEAL, 0.60))
    v.done()
    # the shade of whatever lies on the table: it is lit from below, but not there
    v = Veil("shade")
    lie = ON_TABLE @ Matrix.Rotation(math.radians(90), 4, "Z") @ Matrix.Rotation(math.radians(-90), 4, "X")
    v.card(1.42, 0.92, lie, (0.0, 0.045, 0.055, 0.85))
    v.card(1.15, 0.58, lie @ Matrix.Translation((0, -0.001, 0)), (0.0, 0.016, 0.022, 0.95))
    v.done()
    # steam over the tea
    for n in range(2):
        p = moves(f"steam_{n}", (0.27 + 0.006 * n, LEDGE.y, LEDGE.z + 0.12))
        v = Veil(p, p)
        v.card(0.085, 0.22, at(0, 0, 0.11), (0.85, 0.95, 0.95, 0.20), "mist")
        v.done()
    # what walks along the way on the screen
    p = moves("walker", (0, 0, 0))
    v = Veil(p, p)
    v.card(0.085, 0.085, Matrix.Rotation(math.radians(RIGHT.turn), 4, "Z"), (1.0, 0.72, 0.30, 1.0))
    v.card(0.030, 0.030, Matrix.Rotation(math.radians(RIGHT.turn), 4, "Z") @ at(0, -0.002, 0), (1.0, 0.95, 0.80, 1.0))
    v.done()
    # outside: fog that moves, and now and then one of those that look for a new place
    for n, (y, z, wide, high, thick) in enumerate(((3.6, 1.25, 2.8, 0.70, 0.22), (5.2, 1.45, 4.0, 0.9, 0.26))):
        p = moves(f"fog_{n}", (0, y, z))
        v = Veil(p, p)
        v.card(wide, high, at(0.35, 0, 0), (0.30, 0.74, 0.60, thick))
        v.card(wide * 0.8, high * 0.7, at(-0.5, -0.02, -0.10), (0.34, 0.80, 0.64, thick))
        v.done()
    for n, size in enumerate((0.16, 0.10)):
        p = moves(f"drifter_{n}", (1.2, 4.9 + n * 0.9, 1.9))
        v = Veil(p, p)
        v.card(size * 1.9, size * 1.9, Matrix(), (1.0, 0.34, 0.06, 0.42))
        v.card(size * 0.62, size * 0.70, at(0, -0.01, 0), (1.0, 0.62, 0.22, 1.0))
        for k in (-1, 0, 1):
            v.face([(k * size * 0.10 - 0.003, 0, -size * 0.12), (k * size * 0.10 + 0.003, 0, -size * 0.12), (k * size * 0.17, 0, -size * (0.75 - 0.15 * abs(k)))], [(0, 0)] * 3, [(1.0, 0.36, 0.08, 0.7), (1.0, 0.36, 0.08, 0.7), (1.0, 0.36, 0.08, 0.0)])
        v.done()
    # moonlight that falls in through the window
    v = Veil("moonlight")
    for x, wide, aside, thick in ((-0.24, 0.62, -0.50, 0.30), (0.08, 0.50, -0.28, 0.24), (0.32, 0.42, -0.10, 0.18)):
        a, b = Vector((x, 2.58, 2.75)), Vector((x + aside, 0.60, 0.20))
        v.face([(b.x - wide * 0.9, b.y, b.z), (b.x + wide * 0.9, b.y, b.z), (a.x + wide / 2, a.y, a.z), (a.x - wide / 2, a.y, a.z)], [(0, 0), (1, 0), (1, 1), (0, 1)], (0.74, 0.55, 1.0, thick), None, "mist")
    v.done()
    # a few of the panes are coloured
    v = Veil("panes")
    r = OPEN * 2 / 3 / math.sqrt(3)
    for col, row, tint in ((-1, 0, (0.10, 0.80, 0.70)), (1, 0, (1.0, 0.45, 0.10)), (0, -1, (0.95, 0.30, 0.45)), (0, 2, (0.10, 0.80, 0.70))):
        c = Vector(((col + 0.5 * (row % 2)) * r * math.sqrt(3), 1.98 + row * r * 1.5))
        ring = [c + r * Vector((math.cos(math.radians(30 + 60 * k)), math.sin(math.radians(30 + 60 * k)))) for k in range(6)]
        ring = [(max(-OPEN, min(OPEN, p.x)), 2.875, min(p.y, SHOULDER + (OPEN - abs(p.x)) * math.tan(math.radians(30)))) for p in ring]
        v.face(ring, [(0, 0)] * 6, (*tint, 0.26))
    v.done()
    # in front of everything, out of focus
    v = Veil("front")
    v.card(0.30, 0.45, at(EYE.x - 0.205, -5.15, 1.475), (1, 1, 1, 1), "left")
    v.card(0.28, 0.42, at(EYE.x + 0.33, -5.15, 1.44), (1, 1, 1, 1), "right")
    v.done()


def bubbles():
    for name, count in (("wing", 4), ("shell", 4), ("egg", 2)):
        (x, y), r, z0, z1, _ = TANKS[name]
        for n in range(count):
            p = moves(f"bubbles_{name}_{n}", (x, y, z0))
            v = Veil(p, p)
            for k in range(5 if name != "egg" else 3):
                size = chance.uniform(0.010, 0.026) * (1 if name != "egg" else 0.42)
                v.card(size, size, at(chance.uniform(-0.62, 0.62) * r, chance.uniform(-0.7, -0.3) * r, chance.uniform(0, 0.16) * r / 0.2), (0.80, 1.0, 0.95, 0.80) if name != "egg" else (1.0, 0.85, 0.55, 0.8), "bubble")
            v.done()


def hologram():
    """A crawler in slices, as the scanner has seen it, with the bones that carry it and the ember by its nerves."""
    x, y, z = HOLO
    mesh, rods = creature("crawler")
    p = moves("hologram", (x, y, z + 0.31))
    v = Veil(p, p)
    k = 0.68
    middle = Vector((0, 0.02, 0.18))

    def here(q):
        return (Vector(q) - middle) * k

    for f in mesh.polygons:
        v.face([here(mesh.vertices[i].co) for i in f.vertices], [(0, 0)] * len(f.vertices), (*TEAL, 0.055))
    for n in range(13):
        bm = bmesh.new()
        bm.from_mesh(mesh)
        at_y = -0.34 + 0.72 * n / 12
        cut = bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, at_y, 0), plane_no=(0, 1, 0))["geom_cut"]
        for e in cut:
            if isinstance(e, bmesh.types.BMEdge) and e.calc_length() > 0.004:
                v.tube(here(e.verts[0].co), here(e.verts[1].co), 0.0012, (*TEAL, 0.50), 3)
        bm.free()
    for name, a, b in rods:
        a, b = here(a), here(b)
        long = (b - a).length
        thick = min(0.010, long * 0.10) * (1.5 if name in ("chest", "belly", "head") else 1)
        for t0, t1, r in ((0.02, 0.14, 1.5), (0.14, 0.86, 0.8), (0.86, 0.98, 1.4)):
            v.tube(a.lerp(b, t0), a.lerp(b, t1), thick * r * 0.8, (0.70, 1.0, 0.95, 0.85), 5)
    for q, size in (((0, 0.20, 0.20), 0.11), ((0, 0.05, 0.20), 0.14), ((0, -0.12, 0.21), 0.125)):
        for turn in (0, 60, 120):
            v.card(size, size, Matrix.Translation(here(q)) @ Matrix.Rotation(math.radians(turn), 4, "Z"), (1.0, 0.42, 0.08, 0.75))
    v.done()
    v = Veil("hologram_light")
    n = 10
    for i in range(n):
        a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        lo, hi = 0.10, 0.26
        v.face([(x + lo * math.cos(a), y + lo * math.sin(a), z + 0.03), (x + lo * math.cos(b), y + lo * math.sin(b), z + 0.03), (x + hi * math.cos(b), y + hi * math.sin(b), z + 0.52), (x + hi * math.cos(a), y + hi * math.sin(a), z + 0.52)], [(0.5, 0), (0.5, 0), (0.5, 1), (0.5, 1)], (*TEAL, 0.17), None, "cone")
    v.card(0.60, 0.42, at(x, y - 0.02, z + 0.10), (*TEAL, 0.24))
    v.done()


# ── how it moves ──


def track(name, path, keys, linear=False):
    """Keys of one value: frame and value. What it is at the end it must be at the beginning."""
    o = moving[name]
    if path == "rotation_quaternion":
        o.rotation_mode = "QUATERNION"
        for (_, a), (_, b) in zip(keys, keys[1:]):
            if a.dot(b) < 0:
                b.negate()
    for frame, value in keys:
        setattr(o, path, value)
        o.keyframe_insert(path, frame=frame)
    data = o.animation_data
    for layer in data.action.layers:
        for strip in layer.strips:
            for curve in strip.channelbag(data.action_slot).fcurves:
                if curve.data_path == path:
                    for k in curve.keyframe_points:
                        k.interpolation = "LINEAR" if linear else "BEZIER"
                        k.handle_left_type = k.handle_right_type = "AUTO_CLAMPED"


def rises(name, start, up, begin, long, sway=0.0):
    """It comes from nothing at `start`, rises by `up` in `long` frames from `begin` on, and is gone; then waits. It may
    begin in one round and end in the next."""
    start = Vector(start)
    where, size, n = {}, {}, 8

    def put_in(frame, place, scale):
        where[frame], size[frame] = place, scale

    def state(f):
        t = ((f - begin) % LOOP) / long
        if t >= 1:
            return start, 0.001
        return start + Vector((sway * math.sin(t * 9 + begin), 0, up * t)), max(0.001, min(1, t * 8, (1 - t) * 10))

    for i in range(n * 2 + 1):
        f = begin + long * i / (n * 2)
        put_in(round(f % LOOP), *(state(f) if i < n * 2 else (start + Vector((sway * math.sin(9 + begin), 0, up)), 0.001)))
    put_in(round(begin + long + 1) % LOOP, start, 0.001)
    put_in(0, *state(0))
    where[LOOP], size[LOOP] = where[0], size[0]
    track(name, "location", sorted(where.items()), True)
    track(name, "scale", [(f, (s, s, s)) for f, s in sorted(size.items())], True)


def animate(screen_at):
    turn = 2 * math.pi
    y, z = TABLE.y, TABLE.z
    track("scanner", "location", [(0, (-0.95, y, z)), (50, (-0.95, y, z)), (235, (0.95, y, z)), (285, (0.95, y, z)), (465, (-0.95, y, z)), (LOOP, (-0.95, y, z))])
    spin = [(LOOP * i // 8, Quaternion((0, 0, 1), turn * i / 8)) for i in range(9)]
    track("hologram", "rotation_quaternion", spin, True)
    for name, rounds, angle, bob in (("float_wing", 1, 0.20, 0.018), ("float_shell", 1, 0.26, 0.020), ("float_egg", 2, 0.18, 0.004)):
        home, steps = moving[name].location.copy(), 12 * rounds
        track(name, "location", [(LOOP * i // steps, home + Vector((0, 0, bob * math.sin(turn * i * rounds / steps)))) for i in range(steps + 1)])
        track(name, "rotation_quaternion", [(LOOP * i // steps, Quaternion((0, 0, 1), angle * math.sin(turn * i * rounds / steps + 0.9)) @ Quaternion((0, 1, 0), 0.05 * math.sin(turn * i * rounds / steps))) for i in range(steps + 1)])
    for n in range(4):
        beats = 4  # in twenty seconds: slow, like somebody asleep
        track(f"breath_{n}", "scale", [(LOOP * i // (beats * 2), (k := 1.0 + (0.16 if (i + n) % 2 else -0.14), k, k)) for i in range(beats * 2 + 1)])
    for name, count, long in (("wing", 4, 210), ("shell", 4, 240), ("egg", 2, 200)):
        (x, yy), r, z0, z1, _ = TANKS[name]
        for n in range(count):
            rises(f"bubbles_{name}_{n}", (x, yy, z0 + 0.01), z1 - z0 - 0.05 - 0.16 * r / 0.2, LOOP * n // count + 17, long - 12 * n, 0.05 * r)
    for n in range(2):
        rises(f"steam_{n}", moving[f"steam_{n}"].location.copy(), 0.07, 40 + n * LOOP // 2, 220, 0.006)
    points = way(0)
    keys, steps = [], len(points) - 1
    for i, (px, py) in enumerate(points):
        keys.append((60 + round(360 * i / steps), screen_at @ Vector(((px / 1024 - 0.5) * SCREEN[0], -0.012, (0.5 - py / 768) * SCREEN[1]))))
    track("walker", "location", [(0, keys[0][1]), *keys, (LOOP - 1, keys[-1][1]), (LOOP, keys[0][1])], True)
    small = (0.001,) * 3
    track("walker", "scale", [(0, small), (55, small), (75, (1, 1, 1)), (420, (1, 1, 1)), (445, small), (LOOP, small)], True)
    for n, wide in enumerate((0.16, -0.24)):
        home = moving[f"fog_{n}"].location.copy()
        track(f"fog_{n}", "location", [(LOOP * i // 8, home + Vector((wide * math.sin(turn * i / 8), 0, 0.03 * math.cos(turn * i / 8)))) for i in range(9)])
    for n, (begin, long, side) in enumerate(((20, 440, 1), (150, 300, -1))):
        home = moving[f"drifter_{n}"].location.copy()
        keys = [(begin + long * i // 10, Vector((side * (1.25 - 0.25 * i), home.y, home.z + 0.10 * math.sin(i * 1.3 + n) + 0.02 * i))) for i in range(11)]
        track(f"drifter_{n}", "location", [(0, keys[0][1]), *keys, (LOOP - 1, keys[-1][1]), (LOOP, keys[0][1])], True)
    # one animation of all of them
    for name, o in moving.items():
        action = o.animation_data.action
        slot = o.animation_data.action_slot
        t = o.animation_data.nla_tracks.new()
        t.name = "room"
        s = t.strips.new("room", 0, action)
        s.action_slot = slot
        o.animation_data.action = None
        action.name = f"room_{name}"
    bpy.context.scene.frame_start, bpy.context.scene.frame_end = 0, LOOP
    bpy.context.scene.frame_set(0)


# ── baking ──

SIGHT = 2856 / 2 / math.tan(math.radians(22.5))  # points of a phone for one metre, one metre away


# how much there is to see in what is made of it: what is smooth or foggy can do with few points
DETAIL = {
    "far": 0.36, "marsh": 0.40, "liquid": 0.16, "honey": 0.25, "floor": 0.40, "wall": 0.42, "panel": 0.45, "top": 0.55, "dark": 0.55, "rubber": 0.4, "slab": 0.85, "screen": 1.25,
    "label": 1.7, "notes": 1.5, "ember": 1.0, "brass": 0.9, "navy": 0.5, "paint": 0.7, "enamel": 1.0, "cream": 0.8, "leaf": 0.8, "wood": 0.75, "steel": 0.65, "strip": 0.3, "lamp": 0.3, "violet": 0.2, "amber": 0.3,
}


def seen(where, down, p, normal):
    """How many points of the phone a metre at p takes up, seen from a camera; less for what buttons or edges hide."""
    d = p - where
    c, s = math.cos(math.radians(down)), math.sin(math.radians(down))
    deep, up = d.y * c - d.z * s, d.y * s + d.z * c
    if deep < 0.05:
        return 0.0
    aside, height = abs(d.x / deep), up / deep / math.tan(math.radians(22.5))
    if aside > 0.75 or abs(height) > 1.12:
        return 0.0
    k = 1.0 if aside < 0.21 else 0.55 if aside < 0.34 else 0.30
    k *= 1.0 if height > -0.12 else 0.45 if height > -0.25 else 0.22
    slant = abs(d.normalized().dot(normal))
    return SIGHT / deep * k * (0.35 + 0.65 * math.sqrt(slant))


def cull(o, others):
    """Takes away what no camera can ever see, and says for each face that stays how fine it should be."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    whole = bm.copy()
    for other in others:  # what moves hides things only for a while: it is not asked
        pass
    tree = BVHTree.FromBMesh(whole)
    eyes = [(EYE + Vector(d), DOWN, 1.0) for d in ((0, 0, 0), (-0.45, 0, 0.1), (0.45, 0, 0.1), (0, 0.3, 0.25), (-0.2, 0, -0.25), (0.2, 0.2, -0.2))]
    eyes += [(NEAR + Vector(d), NEAR_DOWN, 0.62) for d in ((0, 0, 0), (-0.25, 0, 0.1), (0.25, 0, 0.1), (0, 0.1, -0.15))]
    fine = bm.faces.layers.float.new("fine")
    detail = [next((k for name, k in DETAIL.items() if m.name.startswith(name)), 0.6) for m in o.data.materials]
    gone = []
    for f in bm.faces:
        middle = f.calc_center_median()
        points = [middle] + [v.co.lerp(middle, 0.08) for v in f.verts]
        if f.calc_area() > 0.02:
            points += [v.co.lerp(middle, 0.5) for v in f.verts] + [a.co.lerp(b.co, 0.5).lerp(middle, 0.08) for a, b in zip(f.verts[:], f.verts[1:] + f.verts[:1])]
        best = 0.0
        for eye, down, weight in eyes:
            if f.normal.dot(eye - middle) <= 0:
                continue
            for p in points:
                k = seen(eye, down, p, f.normal) * weight
                if k <= best:
                    continue
                way_there = p + f.normal * 0.0008 - eye
                hit = tree.ray_cast(eye, way_there.normalized(), way_there.length - 0.0015)
                if hit[0] is None:
                    best = k
        if not best and f.calc_area() > 0.12 and any(f.normal.dot(eye - f.calc_center_median()) > 0 for eye in (EYE, NEAR)):
            best = 60.0  # (what is behind the gaps between other things: hardly seen, but not a hole)
        if best:
            f[fine] = best * detail[f.material_index]
        else:
            gone.append(f)
    n = len(bm.faces)
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    print(f"{o.name}: {len(gone)} of {n} faces are never seen")
    bm.to_mesh(o.data)
    bm.free()
    whole.free()


def islands(bm, uv):
    """The pieces into which the surface was cut to lay it flat."""
    left, out = set(bm.faces), []
    while left:
        piece, todo = [], [left.pop()]
        while todo:
            f = todo.pop()
            piece.append(f)
            for l in f.loops:
                for m in l.edge.link_loops:
                    if m.face in left and (m[uv].uv - l.link_loop_next[uv].uv).length < 1e-6 and (m.link_loop_next[uv].uv - l[uv].uv).length < 1e-6:
                        left.discard(m.face)
                        todo.append(m.face)
        out.append(piece)
    return out


def flatten(objects):
    """Lays everything flat, each piece as large as it is seen, and shares it out to the two sheets."""
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.data.uv_layers["UVMap"].active_render = True
        o.data.uv_layers.active = o.data.uv_layers.new(name="bake")
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0, area_weight=0.3)
    bpy.ops.object.mode_set(mode="OBJECT")
    pieces = []
    for o in objects:
        bm = bmesh.new()
        bm.from_mesh(o.data)
        uv, fine = bm.loops.layers.uv["bake"], bm.faces.layers.float.get("fine")
        sheet = bm.faces.layers.int.new("sheet")
        for piece in islands(bm, uv):
            solid = sum(f.calc_area() for f in piece)
            flat = 0.0
            for f in piece:
                c = [l[uv].uv for l in f.loops]
                flat += abs(sum(a.x * b.y - b.x * a.y for a, b in zip(c, c[1:] + c[:1]))) / 2
            want = sum((f[fine] if fine else o["fine"]) * f.calc_area() for f in piece) / max(solid, 1e-12)
            k = want * math.sqrt(solid / flat) / 2048 if flat > 1e-14 else 0.0
            corners = [l[uv] for f in piece for l in f.loops]
            c = np.array([l.uv for l in corners]) * k
            c -= c.min(0)
            for axis in (0, 1):  # what is very long, like a girder, would decide how small all the rest gets
                c[:, axis] *= min(1.0, 0.36 / max(1e-9, c[:, axis].max()))
            for l, at_uv in zip(corners, c):
                l.uv = at_uv
            pieces.append((want, solid * want**2, o, bm, [f.index for f in piece], sheet))
    pieces.sort(key=lambda p: -p[0])
    share = {}
    for want, area, o, bm, faces, _ in pieces:
        bm.faces.ensure_lookup_table()
        name = o.data.materials[bm.faces[faces[0]].material_index].name.split(" ")[0]
        share[name] = share.get(name, 0) + area / 2048**2
    print("which need most:", ", ".join(f"{k} {v:.2f}" for k, v in sorted(share.items(), key=lambda kv: -kv[1])[:12]))
    whole, sofar = sum(p[1] for p in pieces), 0.0
    print(f"{len(pieces)} pieces, {whole / 2048**2:.2f} sheets if a point were a point")
    for want, area, o, bm, faces, sheet in pieces:
        if o["part"] == "":
            bm.faces.ensure_lookup_table()
            for i in faces:
                bm.faces[i][sheet] = 0 if sofar < whole / 2 else 1
        sofar += area
    for o in objects:
        bm = next(p[3] for p in pieces if p[2] == o)
        bm.to_mesh(o.data)
    for bm in {id(p[3]): p[3] for p in pieces}.values():
        bm.free()
    # what stands still is one mesh for each sheet; what moves lies on the first
    still = next(o for o in objects if o["part"] == "")
    second = still.copy()
    second.data = still.data.copy()
    bpy.context.collection.objects.link(second)
    for o, keep in ((still, 0), (second, 1)):
        bm = bmesh.new()
        bm.from_mesh(o.data)
        sheet = bm.faces.layers.int["sheet"]
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[sheet] != keep], context="FACES")
        bm.to_mesh(o.data)
        bm.free()
    still.name, second.name = "room_0", "room_1"
    sheets = [[o for o in objects], [second]]
    for group in sheets:
        bpy.ops.object.select_all(action="DESELECT")
        for o in group:
            o.data.uv_layers.active = o.data.uv_layers["bake"]
            o.select_set(True)
        bpy.context.view_layer.objects.active = group[0]
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(udim_source="CLOSEST_UDIM", rotate=True, rotate_method="AXIS_ALIGNED", scale=True, margin_method="FRACTION", margin=0.0016, shape_method="CONVEX")
        bpy.ops.object.mode_set(mode="OBJECT")
        used = 0.0
        for o in group:
            uv = o.data.uv_layers["bake"].data
            for f in o.data.polygons:
                c = [uv[i].uv for i in f.loop_indices]
                used += abs(sum(a.x * b.y - b.x * a.y for a, b in zip(c, c[1:] + c[:1]))) / 2
        print(f"{group[0].name}: {used:.0%} of the sheet is used")
    return sheets


def denoised(light, colour, normal, size):
    """Takes the grain out of a baked picture, by Blender's own denoiser."""
    scene = bpy.data.scenes.new("denoise")
    tree = bpy.data.node_groups.new("denoise", "CompositorNodeTree")
    tree.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    scene.compositing_node_group = tree
    node = tree.nodes.new("CompositorNodeDenoise")
    for name, i in (("Image", light), ("Albedo", colour), ("Normal", normal)):
        t = tree.nodes.new("CompositorNodeImage")
        t.image = i
        tree.links.new(t.outputs[0], node.inputs[name])
    out = tree.nodes.new("NodeGroupOutput")
    tree.links.new(node.outputs[0], out.inputs[0])
    eye = bpy.data.objects.new("eye", bpy.data.cameras.new("eye"))
    scene.collection.objects.link(eye)
    scene.camera = eye
    scene.render.resolution_x = scene.render.resolution_y = size
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.render.image_settings.color_depth = "32"
    scene.view_settings.view_transform = "Standard"
    scene.render.filepath = str(SCRATCH / "denoised.exr")
    bpy.ops.render.render(write_still=True, scene=scene.name)
    bpy.data.scenes.remove(scene)
    i = bpy.data.images.load(str(SCRATCH / "denoised.exr"))
    a = np.array(i.pixels[:], np.float32).reshape(size, size, 4)
    bpy.data.images.remove(i)
    return a


def bake_room(objects, samples):
    """Bakes all of it, as it is seen from the camera (which matters for what shines), and returns the materials."""
    scene = bpy.context.scene
    settle()
    scene.cycles.use_denoising = False
    scene.cycles.max_bounces, scene.cycles.diffuse_bounces, scene.cycles.glossy_bounces = 6, 4, 3
    scene.camera = camera("eye", EYE, DOWN)
    scene.render.bake.view_from = "ACTIVE_CAMERA"
    out = []
    for n, group in enumerate(flatten(objects)):
        size = SIZES[n]

        def one(kind, samples, **more):
            image = bpy.data.images.new(f"{kind}_{n}", size, size, float_buffer=True, is_data=True)
            for m in {m for o in group for m in o.data.materials}:
                slot = m.node_tree.nodes.get("bake") or m.node_tree.nodes.new("ShaderNodeTexImage")
                slot.name, slot.image = "bake", image
                m.node_tree.nodes.active = slot
            bpy.ops.object.select_all(action="DESELECT")
            for o in group:
                o.data.uv_layers.active = o.data.uv_layers["bake"]
                o.select_set(True)
            bpy.context.view_layer.objects.active = group[0]
            scene.cycles.samples = samples
            for k, o in enumerate(group):  # one after the other onto the same picture
                bpy.ops.object.select_all(action="DESELECT")
                o.select_set(True)
                bpy.context.view_layer.objects.active = o
                bpy.ops.object.bake(type=kind, use_clear=k == 0, margin=6, margin_type="EXTEND", uv_layer="bake", **more)
            return image

        light = one("COMBINED", samples, pass_filter={"DIRECT", "INDIRECT", "DIFFUSE", "GLOSSY", "TRANSMISSION", "EMIT"})
        colour = one("DIFFUSE", 8, pass_filter={"COLOR"})
        normal = one("NORMAL", 4, normal_space="OBJECT")
        # (kept as they are measured, so that tones can be changed without baking again)
        a = np.array(normal.pixels[:], np.float32).reshape(size, size, 4)
        a[..., :3] = a[..., :3] * 2 - 1
        normal.pixels.foreach_set(a.ravel())
        clean = denoised(light, colour, normal, size)
        out.append(clean)
        for i in (light, colour, normal):
            bpy.data.images.remove(i)
    return out


def developed(n, a):
    """Rolls off the highlights, as a film would, and makes a material of it that shows it as it is."""
    size = a.shape[0]
    i = bpy.data.images.new(f"measured_{n}", size, size, float_buffer=True, is_data=False)
    i.colorspace_settings.name = "Linear Rec.709"
    a = np.concatenate([np.maximum(a[..., :3], 0), np.ones((size, size, 1), np.float32)], 2)
    i.pixels.foreach_set(a.astype(np.float32).ravel())
    scene = bpy.context.scene
    settle()
    scene.render.image_settings.file_format, scene.render.image_settings.quality = "JPEG", QUALITY
    scene.render.image_settings.color_mode = "RGB"
    path = SCRATCH / f"{NAME}_{n}.jpg"
    i.save_render(str(path), scene=scene)
    scene.render.image_settings.file_format = "PNG"
    bpy.data.images.remove(i)
    m = bpy.data.materials.new(f"{NAME}_{n}")
    m.use_nodes = True
    nodes, links, node = nodes_of(m)
    nodes.remove(nodes["Principled BSDF"])
    picture = bpy.data.images.load(str(path))
    picture.name = f"{NAME}_{n}"
    t = node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="bake").outputs[0], image=picture)
    links.new(node("ShaderNodeEmission", t.outputs[0], 1.0).outputs[0], nodes["Material Output"].inputs[0])
    print(f"sheet {n}: {path.stat().st_size // 1024} KB")
    return m


QUALITY = 93
SAMPLES = 400


# ── into the game ──

LAMPS = [  # where the game puts its lights: colour and watts
    (Vector((-0.25, -5.20, 2.35)), (1.0, 0.90, 0.78), 75),
    (Vector((-0.55, -1.75, 2.15)), (0.90, 1.0, 0.94), 115),
    (Vector((1.35, -2.90, 1.85)), (0.55, 0.38, 1.0), 45),
]


def points():
    def point(name, matrix, size=0.1, **more):
        o = bpy.data.objects.new(name, None)
        bpy.context.collection.objects.link(o)
        o.matrix_world = ROUND @ matrix
        o.empty_display_size = size
        for k, v in more.items():
            o[k] = v

    # (the exporter turns z into y; so that these two look along their own -z in the file, as a camera of the game
    # does, they are turned here by as much the other way)
    for name, where, down in (("camera", EYE, DOWN), ("camera_near", NEAR, NEAR_DOWN)):
        point(name, Matrix.Translation(where) @ Matrix.Rotation(math.radians(90 - down), 4, "X") @ Matrix.Rotation(math.radians(-90), 4, "X"))
    point("stand", STAND)
    point("bench", ON_TABLE)
    point("fx_0", DECK @ Matrix.Translation((-0.22, -0.05, 0.34)) @ ROUND)
    point("fx_1", DECK @ Matrix.Translation((0.28, 0.10, 0.26)) @ ROUND)
    for n, (where, (r, g, b), power) in enumerate(LAMPS):
        point(f"lamp_{n}", Matrix.Translation(where), r=r, g=g, b=b, power=float(power))


def finish():
    """Joins, bakes and exports."""
    m = build()
    effects()
    solid = [o for o in bpy.data.objects if o.type == "MESH" and "veil" not in o]
    veils = [o for o in bpy.data.objects if o.type == "MESH" and "veil" in o]
    for o in solid:
        if "UVMap" not in o.data.uv_layers:
            o.data.uv_layers.new(name="UVMap")
        for layer in list(o.data.uv_layers):
            if layer.name != "UVMap":
                o.data.uv_layers.remove(layer)
        for a in list(o.data.color_attributes):
            o.data.color_attributes.remove(a)
    parts = {}
    for o in solid:
        parts.setdefault(o["part"], []).append(o)
    still = joined(parts.pop(""), "room_0")
    others = [joined(group, f"{name}_solid") for name, group in parts.items()]
    for o in others:
        o["fine"] = SIGHT / (o.matrix_world.translation - EYE).length * (0.85 if o["part"] != "float_shell" else 0.5)
    print("built:", triangles([still, *others]), "triangles, and", triangles(veils), "of what one can see through")
    cull(still, others)
    for o in veils:
        o.hide_render = True
    sheets = bake_room([still, *others], 96 if wanted("draft") else SAMPLES)
    meshes = [bpy.data.objects["room_0"], *others, bpy.data.objects["room_1"]]
    made = [developed(n, a) for n, a in enumerate(sheets)]
    for o in meshes:
        o.data.materials.clear()
        o.data.materials.append(made[1] if o.name == "room_1" else made[0])
        o.data.uv_layers.remove(o.data.uv_layers["UVMap"])
        for name in ("fine", "sheet"):
            if name in o.data.attributes:
                o.data.attributes.remove(o.data.attributes[name])
    for o in veils:
        o.hide_render = False
    for o in [o for o in bpy.data.objects if o.type in ("LIGHT", "CAMERA")]:
        bpy.data.objects.remove(o)
    animate(m)
    root = pivot("room")
    for o in [o for o in bpy.data.objects if o.parent is None and o != root]:
        o.parent = root
        for k in list(o.keys()):
            del o[k]
    for o in bpy.data.objects:
        if o.type == "MESH":
            for k in list(o.keys()):
                del o[k]
    root.matrix_world = ROUND
    points()
    out = ROOT / "assets/models" / f"{NAME}.glb"
    bpy.context.scene.render.fps = FPS
    for m in (*made, bpy.data.materials["effects"]):  # what the exporter understands; that they are unlit is written in afterwards
        nodes, links, node = nodes_of(m)
        t = next(n for n in nodes if n.type == "TEX_IMAGE")
        shader = node("ShaderNodeBsdfPrincipled")
        links.new(t.outputs[0], shader.inputs["Base Color"])
        if m.name == "effects":
            links.new(t.outputs[1], shader.inputs["Alpha"])
        else:
            m.use_backface_culling = True
        links.new(shader.outputs[0], nodes["Material Output"].inputs[0])
    bpy.ops.export_scene.gltf(filepath=str(out), export_format="GLB", export_image_format="AUTO", export_extras=True, export_animation_mode="NLA_TRACKS", export_force_sampling=False, export_vertex_color="ACTIVE", export_apply=False)
    unlit(out)
    tell(out, meshes + veils)


def unlit(path):
    """Says in the file that its materials are shown as they are, whatever light there is."""
    data = path.read_bytes()
    size = int.from_bytes(data[12:16], "little")
    about, rest = json.loads(data[20 : 20 + size]), data[20 + size :]
    for m in about["materials"]:
        m["extensions"] = {"KHR_materials_unlit": {}}
        m["pbrMetallicRoughness"].update(metallicFactor=0.0, roughnessFactor=1.0)
    about["extensionsUsed"] = sorted({*about.get("extensionsUsed", []), "KHR_materials_unlit"})
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    path.write_bytes(data[:8] + (20 + len(text) + len(rest)).to_bytes(4, "little") + len(text).to_bytes(4, "little") + b"JSON" + text + rest)


def tell(out, objects):
    data = out.read_bytes()
    about = json.loads(data[20 : 20 + int.from_bytes(data[12:16], "little")])
    print(f"{NAME}: {len(data) / 1e6:.2f} MB, {triangles(objects)} triangles, {len(about['materials'])} materials, {sum(len(m['primitives']) for m in about['meshes'])} meshes")
    for m in about["materials"]:
        print("  ", m["name"], m.get("alphaMode", "OPAQUE"), list(m.get("extensions", {})), "both sides" if m.get("doubleSided") else "")
    print("   pictures:", [(i["name"], i["mimeType"], about["bufferViews"][i["bufferView"]]["byteLength"] // 1024) for i in about["images"]])
    for a in about["animations"]:
        print("   animation", a["name"], round(max(about["accessors"][s["input"]]["max"][0] for s in a["samplers"]), 2), "s,", len(a["channels"]), "channels")


def show(names=("crawler", "shellback", "manta", "swarmling", "spore", "burrower")):
    """The finished file as the game shows it: textures as they are, and only its lamps light her and the dead."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = FPS
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{NAME}.glb"))
    settle("Standard")
    bpy.context.scene.cycles.transparent_max_bounces = 24
    room = {o.name: o for o in bpy.data.objects}
    for o in room.values():
        if o.type == "MESH":  # it neither throws shadows nor gives light there
            o.visible_shadow = o.visible_diffuse = o.visible_glossy = o.visible_transmission = False
        if o.name.startswith("lamp_"):
            data = bpy.data.lights.new(o.name, "POINT")
            data.energy, data.color, data.shadow_soft_size = o["power"], (o["r"], o["g"], o["b"]), 0.05
            lit = bpy.data.objects.new(o.name + "_light", data)
            bpy.context.collection.objects.link(lit)
            lit.location = o.matrix_world.translation
    eyes = {}
    for name in ("camera", "camera_near"):
        eyes[name] = camera(name + "_eye", (0, 0, 0), 0)
        eyes[name].matrix_world = room[name].matrix_world @ Matrix.Rotation(math.radians(90), 4, "X")
    person(room["stand"].matrix_world)
    body = None
    for n, name in enumerate(names):
        if body:
            bpy.data.objects.remove(body)
        body = lying(name, room["bench"].matrix_world)
        bpy.context.scene.frame_set((130, 40, 330, 190, 90, 260)[n % 6])
        shoot(f"show_{name}", eyes["camera"], (824, 1830), 48)
        if n == 0:
            shoot("show_near", eyes["camera_near"], (824, 1830), 48)
            shoot("show_wide", eyes["camera"], (1373, 1830), 32, False)


def sheet():
    """All the pictures of `show` side by side."""
    def read(name):
        i = bpy.data.images.load(str(SCRATCH / f"{name}.png"))
        w, h = i.size
        return np.array(i.pixels[:], np.float32).reshape(h, w, 4)[::2, ::2]

    names = ["show_crawler", "show_near", "show_shellback", "show_manta", "show_swarmling", "show_spore", "show_burrower", "show_wide"]
    a = np.concatenate([read(n) for n in names], 1)
    i = bpy.data.images.new("sheet", a.shape[1], a.shape[0])
    i.pixels.foreach_set(a.ravel())
    i.filepath_raw, i.file_format = str(SCRATCH / "sheet_bio.png"), "PNG"
    i.save()


if __name__ == "__main__" and wanted("look"):
    build()
    if not wanted("plain"):
        effects()
    settle()
    bpy.context.scene.cycles.transparent_max_bounces = 24
    print("triangles", triangles([o for o in bpy.data.objects if o.type == "MESH"]))
    person(STAND)
    lying("crawler", ON_TABLE)
    eye = camera("eye", EYE, DOWN)
    shoot("look", eye, (824, 1830), 64)
    if wanted("near"):
        shoot("look_near", camera("near", NEAR, NEAR_DOWN), (824, 1830), 64)
    if wanted("wide"):
        shoot("look_wide", eye, (1373, 1830), 48, False)
elif __name__ == "__main__":
    if not wanted("show"):
        finish()
    show()
    if wanted("sheet"):
        sheet()
