"""The bio lab: where Dr. Nwosu examines the dead, and where research is chosen.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/room_bio.py [-- look | show | draft]

All light is calculated by Cycles once and lies in the textures: the game shows them as they are. So
what is baked is the finished picture, highlights rolled off. `look` only makes a picture of the scene
as it is built, without baking; `show` some of the finished file, as the game will show it, with her and
some of the dead on the table; `draft` bakes with few samples.

It is a hall of the ship like the one next door: a gate to the violet dusk, orange girders, and what was
brought in hangs from them. All creatures, their pieces, the turret and the nest are the game's own models.
It is built as on a stage: x to the right as one sees it, y away from who is looking, z up. She stands
in front on the right; behind her on the left one of the dead lies on the heavy table. At the end
everything is turned round, so that she faces +y like all models of the game. In metres.
"""
import random
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import alphas
from kit import *

chance = random.Random(41)
NAME = "room_bio"
SCRATCH = ROOT / "target/scratch"
FPS, LOOP = 24, 480  # twenty seconds
SHE, TURN = Vector((0.47, -3.75, 0)), -8  # where she stands, and how far she is turned to her table
EYE, DOWN = Vector((0.28, -5.95, 1.62)), 9.0  # the camera: where it is, and how many degrees it looks down
NEAR, NEAR_DOWN = Vector((0.36, -5.05, 1.60)), 7.0
ROUND = Matrix.Rotation(math.pi, 4, "Z")
SIZES = (2048, 2048)
TABLE = Vector((-0.10, -0.35, 1.02))  # the middle of what the dead lie on
TILT = 18  # it leans towards us, so that one sees them from above
STAND = Matrix.Translation(SHE) @ Matrix.Rotation(math.radians(180 + TURN), 4, "Z")
DECK = Matrix.Translation(TABLE) @ Matrix.Rotation(math.radians(TILT), 4, "X")
BENCH, HEAD = 1.26, 104  # how long they are shown there, and where their heads point: to the left, and a little to us
ON_TABLE = DECK @ Matrix.Translation((0.02, 0, 0.004)) @ Matrix.Rotation(math.radians(HEAD), 4, "Z") @ Matrix.Scale(BENCH, 4)

stuff = {}  # the materials, by name
moving = {}  # what moves by itself: its empty, by name


def seen_at(u, v, deep):
    """The place that is seen on a phone at u, v (from the left and from the top, 0 to 1), so far in front of the camera."""
    k = math.tan(math.radians(22.5)) * 2 * deep
    right, up, c, s = (u - 0.5) * k * 412 / 915, (0.5 - v) * k, math.cos(math.radians(DOWN)), math.sin(math.radians(DOWN))
    return EYE + Vector((right, deep * c + up * s, up * c - deep * s))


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
        links.new(node("ShaderNodeMapRange", face, 0.0, 0.50, strength, strength * edge).outputs[0], show.inputs[1])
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




# ── the moon outside ──


def dusk():
    """What is seen through the gate: the canyon of hexagons that is seen next door too, here with nests and the moon.
    A picture, made in a scene of its own."""
    file = SCRATCH / "dusk.png"
    if file.exists() and not wanted("dusk"):
        return bpy.data.images.load(str(file))
    scene = bpy.data.scenes.new("outside")
    luck = random.Random(11)

    def ground(name, colour, shine=None):
        """Rock that sinks into the violet haze the further away it is."""
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        shader = nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = (*colour, 1)
        shader.inputs["Roughness"].default_value = 0.85
        far = nodes.new("ShaderNodeCameraData")
        fog = nodes.new("ShaderNodeMapRange")
        fog.interpolation_type = "SMOOTHSTEP"
        for i, v in enumerate((15, 170, 0.0, 0.85)):
            fog.inputs[i + 1].default_value = v
        links.new(far.outputs["View Distance"], fog.inputs[0])
        haze = nodes.new("ShaderNodeEmission")
        haze.inputs[0].default_value, haze.inputs[1].default_value = (0.34, 0.12, 0.40, 1), 0.75
        mix = nodes.new("ShaderNodeMixShader")
        links.new(fog.outputs[0], mix.inputs[0])
        links.new(shader.outputs[0], mix.inputs[1])
        links.new(haze.outputs[0], mix.inputs[2])
        links.new(mix.outputs[0], nodes["Material Output"].inputs[0])
        if shine:
            shader.inputs["Emission Color"].default_value = (*shine, 1)
            shader.inputs["Emission Strength"].default_value = 1.5
        return m

    stone = [ground("stone", (0.080, 0.050, 0.105)), ground("stone", (0.055, 0.034, 0.075)), ground("ember", (0.02, 0.01, 0.01), (1.0, 0.22, 0.02))]
    lit = []

    def column(x, y, top, size, material, taper=0.97):
        bm = rings([(-30, size), (top - 0.12 * size, size * taper), (top, size * taper * 0.90)], 6, math.pi / 6)
        for f in bm.faces:
            f.smooth = False
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        mesh = bpy.data.meshes.new("column")
        bm.to_mesh(mesh)
        bm.free()
        mesh.materials.append(material)
        o = bpy.data.objects.new("column", mesh)
        o.location = (x, y, 0)
        scene.collection.objects.link(o)

    hills = noise.noise
    for j in range(0, 86):
        for i in range(-46, 47):
            x, y = (i + (j % 2) / 2) * 2.0, 8 + j * 1.74
            if abs(x) > 8 + y * 0.62:
                continue
            path = math.sin(y * 0.055) * 9 - 0.5
            off = abs(x - path)
            high = min(1, max(0, (off - 5) / 9))
            h = -15.5 + high * (6.5 + 5.0 * hills(Vector((x * 0.05, y * 0.05, 3)))) + 1.6 * hills(Vector((x * 0.21, y * 0.21, 0))) + luck.random() * 0.9
            if high > 0.9 and hills(Vector((x * 0.09, y * 0.09, 9))) > 0.30:
                h += 4 + 9 * (hills(Vector((x * 0.09, y * 0.09, 9))) - 0.30) * 3
            glows = high < 0.75 and luck.random() < 0.075
            column(x, y, h - (0.5 if glows else 0), 1.13, stone[2] if glows else luck.choice(stone[:2]))
            if glows and y < 90:
                lit.append((x, y, h + 1.2))
    for x, y, h, r_ in ((-19, 62, 15, 5.2), (-30, 78, 10, 7), (24, 60, 12.5, 4.4), (22, 72, 13, 5.5), (-3.5, 105, 9, 6), (31, 95, 17, 8), (-7, 120, 7, 8), (-52, 110, 18, 9), (-10.5, 44, -3, 3.6), (22, 45, 0, 5.0), (13, 118, 12, 7), (47, 120, 16, 9)):  # towers of rock
        size = 0.62 + 0.10 * r_
        n = int(r_ / size) + 1
        lean = luck.uniform(-0.5, 0.5)
        for j in range(-n, n + 1):
            for i in range(-n, n + 1):
                dx, dy = (i + (j % 2) / 2) * size * 1.73, j * size * 1.5
                far = math.hypot(dx * 0.85 - lean * r_ * 0.4, dy) / (r_ * 1.25)
                if far < 1:  # steep at the top, a skirt of rubble at the foot
                    fall = min(1, far * (1.0 + 0.5 * hills(Vector((dx * 0.35, dy * 0.35, x)))))
                    column(x + dx, y + dy, -13 + (h + 13) * (1 - fall) ** 1.55 + luck.uniform(-0.9, 0.9), size, luck.choice(stone[:2]), 0.95)
    for x, y, z, size, way in ((5.0, 57, -4.2, 8.5, 20), (15.4, 72, -3.4, 10.0, 130), (-7.5, 62, -8.0, 9.0, 250)):  # nests of the Hive, each on a hill
        for j in range(-9, 10):
            for i in range(-9, 10):
                dx, dy = (i + (j % 2) / 2) * 1.38, j * 1.2
                far = math.hypot(dx, dy)
                if far < 11:
                    column(x + dx, y + dy, z + 0.5 - max(0, far - size * 0.52) * 1.9 + luck.uniform(-0.5, 0.3), 0.79, luck.choice(stone[:2]), 0.95)
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models/nest.glb"))
        for o in set(bpy.data.objects) - before:
            for c in list(o.users_collection):
                c.objects.unlink(o)
            if o.type == "MESH":
                scene.collection.objects.link(o)
                o.parent = None
                o.matrix_world = Matrix.Translation((x, y, z)) @ Matrix.Rotation(math.radians(way), 4, "Z") @ Matrix.Scale(size, 4)
                lit.insert(0, (x, y - 0.8 * size, z + 0.3 * size))
                for m in o.data.materials:  # the haze lies over them too
                    m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 2.2
                    last = m.node_tree.nodes["Material Output"].inputs[0]
                    haze, mix = m.node_tree.nodes.new("ShaderNodeEmission"), m.node_tree.nodes.new("ShaderNodeMixShader")
                    haze.inputs[0].default_value, haze.inputs[1].default_value, mix.inputs[0].default_value = (0.34, 0.12, 0.40, 1), 0.75, 0.14
                    m.node_tree.links.new(last.links[0].from_socket, mix.inputs[1])
                    m.node_tree.links.new(haze.outputs[0], mix.inputs[2])
                    m.node_tree.links.new(mix.outputs[0], last)
    m = bpy.data.materials.new("moon")
    m.use_nodes = True
    nodes, links, node = nodes_of(m)
    nodes.remove(nodes["Principled BSDF"])
    seas = node("ShaderNodeTexNoise", node("ShaderNodeTexCoord").outputs["Object"], None, 0.022, 5).outputs["Fac"]
    tone = node("ShaderNodeValToRGB", seas)
    tone.color_ramp.elements[0].position, tone.color_ramp.elements[0].color = 0.40, (0.46, 0.33, 0.66, 1)
    tone.color_ramp.elements[1].position, tone.color_ramp.elements[1].color = 0.62, (0.88, 0.74, 0.98, 1)
    links.new(node("ShaderNodeEmission", tone.outputs[0], 0.95).outputs[0], nodes["Material Output"].inputs[0])
    mesh = bpy.data.meshes.new("moon")
    bm = lump((0, 0, 0), 70, detail=(48, 32))
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(m)
    o = bpy.data.objects.new("moon", mesh)
    o.location = (30, 800, 150)
    scene.collection.objects.link(o)
    for p in lit[:90]:
        data = bpy.data.lights.new("ember", "POINT")
        data.energy, data.color, data.shadow_soft_size = 260, (1.0, 0.25, 0.04), 0.5
        o = bpy.data.objects.new("ember", data)
        o.location = p
        scene.collection.objects.link(o)
    for colour, power, size, way in (((1.0, 0.36, 0.42), 3.4, 4, (0.75, 0.55, -0.22)), ((0.42, 0.40, 1.0), 0.8, 30, (-0.5, 0.35, -0.8))):
        data = bpy.data.lights.new("sun", "SUN")
        data.energy, data.color, data.angle = power, colour, math.radians(size)
        o = bpy.data.objects.new("sun", data)
        o.rotation_euler = Vector(way).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(o)
    # the sky: a band of rose at the horizon, violet above it, streaks of cloud, a few stars
    scene.world = bpy.data.worlds.new("dusk")
    scene.world.use_nodes = True
    nodes, links = scene.world.node_tree.nodes, scene.world.node_tree.links
    way = nodes.new("ShaderNodeTexCoord").outputs["Generated"]
    split = nodes.new("ShaderNodeSeparateXYZ")
    links.new(way, split.inputs[0])
    flat = nodes.new("ShaderNodeVectorMath")
    flat.operation = "MULTIPLY"
    flat.inputs[1].default_value = (1.6, 1.6, 9)
    links.new(way, flat.inputs[0])
    cloud = nodes.new("ShaderNodeTexNoise")
    cloud.inputs["Scale"].default_value, cloud.inputs["Detail"].default_value, cloud.inputs["Distortion"].default_value = 1.9, 8, 0.5
    links.new(flat.outputs[0], cloud.inputs["Vector"])
    bend = nodes.new("ShaderNodeMath")
    bend.operation = "MULTIPLY_ADD"
    bend.inputs[1].default_value = -0.38
    links.new(cloud.outputs["Fac"], bend.inputs[0])
    links.new(split.outputs[2], bend.inputs[2])
    ramp = nodes.new("ShaderNodeValToRGB")
    links.new(bend.outputs[0], ramp.inputs[0])
    span = ramp.color_ramp.elements
    span[0].position, span[0].color = 0.0, (0.80, 0.27, 0.42, 1)
    span[1].position, span[1].color = 0.42, (0.030, 0.018, 0.095, 1)
    for at_, colour in ((0.045, (0.52, 0.15, 0.46, 1)), (0.13, (0.24, 0.075, 0.38, 1)), (0.25, (0.095, 0.038, 0.22, 1))):
        span.new(at_).color = colour
    lift = nodes.new("ShaderNodeMath")
    lift.operation = "ADD"
    lift.inputs[1].default_value = 0.17
    links.new(bend.outputs[0], lift.inputs[0])
    links.new(lift.outputs[0], ramp.inputs[0])
    links.new(ramp.outputs[0], nodes["Background"].inputs[0])
    nodes["Background"].inputs[1].default_value = 0.85
    camera = bpy.data.objects.new("c", bpy.data.cameras.new("c"))
    camera.data.sensor_fit, camera.data.angle = "HORIZONTAL", math.radians(52)
    camera.rotation_euler = (math.radians(90 - 7), 0, 0)
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.engine = "CYCLES"
    scene.cycles.device = "GPU"
    scene.cycles.samples, scene.cycles.use_denoising = 96, True
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x, scene.render.resolution_y = 1300, 1200
    scene.render.filepath = str(file)
    use_graphics_card()
    bpy.ops.render.render(write_still=True, scene=scene.name)
    for o in list(scene.collection.objects):
        bpy.data.objects.remove(o)
    bpy.data.scenes.remove(scene)
    return bpy.data.images.load(str(file))


def materials():
    stuff.clear()
    surface("wall", (0.085, 0.105, 0.145), (0.062, 0.080, 0.115), (0.30, 0.33, 0.36), 0.35, 0.48, 3, 0.10)
    surface("panel", (0.130, 0.165, 0.205), (0.095, 0.125, 0.165), (0.42, 0.46, 0.50), 0.3, 0.44, 4, 0.08)
    surface("dark", (0.022, 0.026, 0.034), (0.013, 0.016, 0.022), (0.17, 0.19, 0.21), 0.4, 0.42, 9, 0.12)
    surface("navy", (0.040, 0.050, 0.078), (0.026, 0.033, 0.054), (0.27, 0.29, 0.34), 0.45, 0.42, 7, 0.12)
    surface("paint", (0.700, 0.200, 0.020), (0.480, 0.120, 0.012), (0.34, 0.31, 0.28), 0.15, 0.42, 6, 0.10)
    surface("yellow", (0.660, 0.360, 0.030), (0.420, 0.210, 0.020), (0.16, 0.15, 0.13), 0.1, 0.42, 9, 0.06)
    surface("copper", (0.70, 0.29, 0.12), (0.40, 0.15, 0.07), (0.85, 0.50, 0.28), 1.0, 0.34, 14, 0.05)
    surface("rubber", (0.014, 0.015, 0.018), None, None, 0.0, 0.60, 12, 0.2)
    surface("steel", (0.40, 0.43, 0.46), (0.29, 0.32, 0.35), (0.75, 0.77, 0.78), 0.95, 0.32, 5, 0.06, (1, 10, 10))
    surface("iron", (0.105, 0.112, 0.125), (0.060, 0.065, 0.075), (0.46, 0.46, 0.46), 0.85, 0.40, 12, 0.12)
    surface("top", (0.27, 0.31, 0.34), (0.21, 0.245, 0.275), (0.60, 0.64, 0.66), 0.4, 0.34, 7, 0.03)
    surface("floor", (0.066, 0.076, 0.096), (0.040, 0.047, 0.062), (0.20, 0.21, 0.22), 0.5, 0.34, 4, 0.10, patchy=0.8)
    surface("wood", (0.235, 0.105, 0.045), (0.125, 0.050, 0.022), (0.42, 0.24, 0.13), 0.0, 0.42, 5, 0.2, (1.5, 16, 16))
    surface("brass", (0.66, 0.42, 0.15), (0.42, 0.25, 0.09), (0.92, 0.72, 0.38), 1.0, 0.26, 8, 0.05)
    surface("enamel", (0.030, 0.150, 0.100), (0.022, 0.115, 0.078), (0.30, 0.30, 0.26), 0.0, 0.18, 8, 0.02, coat=0.8)
    surface("cream", (0.62, 0.55, 0.42), (0.52, 0.45, 0.33), None, 0.0, 0.22, 8, 0.02, coat=0.6)
    surface("cloth", (0.46, 0.44, 0.38), (0.36, 0.345, 0.30), None, 0.0, 0.9, 40, 0.5)
    surface("rope", (0.30, 0.20, 0.10), (0.17, 0.11, 0.05), None, 0.0, 0.9, 60, 0.6)
    surface("leather", (0.170, 0.045, 0.028), (0.090, 0.024, 0.016), (0.36, 0.18, 0.11), 0.0, 0.5, 18, 0.4)
    surface("tea", (0.10, 0.028, 0.006), None, None, 0.0, 0.08, 5, 0)
    surface("notes", (1, 1, 1), rough=0.8, relief=0, dirt=0.3, picture=paint_notes().image("notes"))
    shining("strip", (0.50, 0.86, 1.0), 2.4)
    shining("lampy", (1.0, 0.42, 0.06), 1.5)
    shining("bulb", (1.0, 0.80, 0.52), 5.0)
    shining("sky", (0.62, 0.80, 1.0), 3.2)
    shining("amber", (1.0, 0.34, 0.05), 2.4)
    shining("red", (1.0, 0.06, 0.03), 2.0)
    shining("beam", (0.60, 0.95, 1.0), 6.0)
    shining("outside", (1, 1, 1), 0.50, dusk())
    for name, kind, words in SCREENS:
        shining(name, (1, 1, 1), 1.5, paint_anatomy(kind, *words).image(name))
    for name, (low, high) in LIQUIDS.items():
        shining(name, high, 1.0, rising=(low, 0.75, 1.95), edge=0.12)
        shining("flask " + name, tuple(1.4 * x for x in low), 1.0, edge=0.45)
    glowing_ember()
    flesh()
    slab()


LIQUIDS = {"green": ((0.040, 0.270, 0.040), (0.002, 0.026, 0.014)), "violet": ((0.150, 0.036, 0.400), (0.016, 0.004, 0.066)), "honey": ((0.440, 0.120, 0.008), (0.060, 0.012, 0.001))}
SCREENS = [("screen_a", "magmite", ("one heart", "it beats when they sing")), ("screen_b", "manta", ("wings", "folded for 800 years")), ("screen_c", "burrower", ("40 rings", "one for each winter"))]


def flesh():
    """What is inside them: soft and lit from within, amber, rose and violet, as the ember goes through it."""
    m = shining("flesh", (1, 1, 1), 1.0)
    nodes, links, node = nodes_of(m)
    where = node("ShaderNodeTexCoord").outputs["Object"]
    cloud = node("ShaderNodeTexNoise", where, None, 11.0, 3).outputs["Fac"]
    ramp = node("ShaderNodeValToRGB", cloud)
    e = ramp.color_ramp.elements
    e[0].position, e[0].color = 0.30, (0.22, 0.035, 0.26, 1)
    e[1].position, e[1].color = 0.72, (1.0, 0.46, 0.06, 1)
    e.new(0.44).color = (0.62, 0.07, 0.20, 1)
    e.new(0.56).color = (0.95, 0.22, 0.06, 1)
    face = node("ShaderNodeLayerWeight", 0.4).outputs["Facing"]
    show = next(x for x in nodes if x.type == "EMISSION")
    links.new(ramp.outputs[0], show.inputs[0])
    links.new(node("ShaderNodeMapRange", face, 0.0, 0.9, 1.15, 0.35).outputs[0], show.inputs[1])


def slab():
    """The top of the table: steel with a scale and gutters, and what has run from the dead, which still glows."""
    wide, deep = 1.72, 0.94
    w, h = 1376, 752
    s = Sheet(w, h, (0.29, 0.33, 0.38))
    rng = np.random.default_rng(3)
    s.a *= (0.88 + 0.12 * soft(rng.random((h, 1, 1)), 1) * 2 - 0.06)  # brushed
    s.a *= 0.84 + 0.32 * soft(rng.random((h, w, 1)), 26)[..., :1] * 1.0
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    # gutters: from all sides towards the front, with a light edge below
    lines = [[(70, 66), (w - 70, 66), (w - 70, h - 66), (70, h - 66), (70, 66)]] + [[(w * k / 6, 66), (w * k / 6, h - 66)] for k in (1, 2, 4, 5)]
    s.line([[(a + 3, b + 4) for a, b in l] for l in lines], 7, (0.70, 0.76, 0.80))
    s.line(lines, 9, (0.10, 0.12, 0.15))
    marks = [[(100 + 14 * k, 22), (100 + 14 * k, 36 if k % 5 else 50)] for k in range(85)]
    s.line(marks, 2.2, (0.10, 0.12, 0.14))
    for k in range(0, 9):
        s.text(104 + k * 140, 56, str(k * 20), 24, (0.10, 0.12, 0.14))
    for _ in range(60):  # scratches
        a, b, t = rng.uniform(0, w), rng.uniform(0, h), rng.uniform(-0.5, 0.5)
        l = rng.uniform(20, 150)
        s.line([[(a, b), (a + l * math.cos(t), b + l * math.sin(t))]], 1.1, (0.62, 0.68, 0.72))
    # what has run out: pools round where they lie, and how it found its way to the front
    f = np.zeros((h, w), np.float32)
    for cx, cy, r in ((250, 470, 78), (330, 560, 58), (560, 600, 92), (690, 575, 70), (860, 610, 64), (1010, 520, 84), (1100, 420, 46), (430, 300, 60), (930, 250, 52), (180, 380, 34), (760, 640, 40), (1180, 560, 26), (120, 560, 22)):
        f += np.exp(-(((x - cx) / r) ** 2 + ((y - cy) / (r * 0.62)) ** 2))
    runs = [[(560, 610), (566, 650), (558, h - 66)], [(1010, 530), (1016, 610), (1008, h - 66)], [(330, 570), (322, 630), (330, h - 66)], [(330, h - 66), (1008, h - 66)], [(690, 600), (694, h - 66)]]
    f += soft(s.cover(runs, [15, 13, 12, 13, 10])[..., None], 3)[..., 0] * 0.9
    f += 0.10 * (soft(rng.random((h, w, 1)), 9)[..., 0] - 0.5) * 6 * (f > 0.05)
    pool = np.clip((f - 0.42) / 0.05, 0, 1)
    rim = np.clip((f - 0.36) / 0.05, 0, 1) - pool
    heat = np.clip((f - 0.42) / 0.75, 0, 1)
    colour = np.stack([0.52 + 0.48 * heat, 0.115 + 0.38 * heat**1.4, 0.005 + 0.06 * heat**2], 2)
    shine = np.clip((np.roll(f, 5, 0) - f) * 5 - 0.10, 0, 1) * pool
    s.a *= 1 - 0.55 * np.clip(rim, 0, 1)[..., None]
    s.a = s.a * (1 - pool[..., None]) + pool[..., None] * colour + shine[..., None] * np.array((0.5, 0.45, 0.3))
    glow = Sheet(w, h)
    glow.a = (pool[..., None] * colour * np.array((1.0, 0.75, 0.6)) + 0.30 * soft(pool[..., None], 30) * np.array((0.40, 0.10, 0.005))).astype(np.float32)
    m = surface("slab", (1, 1, 1), rough=0.36, patchy=0.4, relief=0, dirt=0.0, metal=0.25, coat=0.25, picture=s.image("slab"))
    nodes, links, node = nodes_of(m)
    shader = nodes["Principled BSDF"]
    links.new(node("ShaderNodeTexImage", node("ShaderNodeUVMap", uv_map="UVMap").outputs[0], image=glow.image("slab_glow")).outputs["Color"], shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = 0.62
    m["size"] = (wide, deep)


def paint_anatomy(kind, head, words):
    """A creature as the machine sees it: all of it at once, the more there is behind each other the brighter; its
    bones, and the ember where it is warm."""
    w, h = 640, 480
    s = Sheet(w, h, (0.008, 0.034, 0.052))
    net = [[(x, 0), (x, h)] for x in range(0, w, 40)] + [[(0, y), (w, y)] for y in range(0, h, 40)]
    s.line(net, 1.2, (0.022, 0.085, 0.110))
    mesh, rods = creature(kind)
    turn = (Matrix.Rotation(math.radians(-62), 3, "X") @ Matrix.Rotation(math.radians(64), 3, "Z")).inverted().transposed()
    turn = Matrix.Rotation(math.radians(-58), 3, "X") @ Matrix.Rotation(math.radians(58), 3, "Z")
    flat = np.array([turn @ v.co for v in mesh.vertices])
    c, size = (flat.min(0) + flat.max(0)) / 2, np.ptp(flat, axis=0)
    k = min(w * 0.80 / size[0], h * 0.66 / size[1])

    def put_at(p):
        q = turn @ Vector(p)
        return (w / 2 + (q.x - c[0]) * k, h * 0.54 - (q.y - c[1]) * k)

    layers = np.zeros((h, w), np.float32)
    flat2 = np.stack([w / 2 + (flat[:, 0] - c[0]) * k, h * 0.54 - (flat[:, 1] - c[1]) * k], 1)
    for f in mesh.polygons:
        pts = flat2[list(f.vertices)]
        side = min(1.0, 1.15 - abs((turn @ f.normal).z))
        for a, b, d in ((pts[0], pts[i], pts[i + 1]) for i in range(1, len(pts) - 1)):
            x0, y0 = np.floor(np.minimum(np.minimum(a, b), d)).astype(int)
            x1, y1 = np.ceil(np.maximum(np.maximum(a, b), d)).astype(int) + 1
            yy, xx = np.mgrid[y0:y1, x0:x1] + 0.5
            area = (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0])
            if abs(area) < 1e-6:
                continue
            u = ((xx - a[0]) * (d[1] - a[1]) - (yy - a[1]) * (d[0] - a[0])) / area
            v = ((b[0] - a[0]) * (yy - a[1]) - (b[1] - a[1]) * (xx - a[0])) / area
            layers[y0:y1, x0:x1] += ((u >= 0) & (v >= 0) & (u + v <= 1)) * (0.05 + 0.30 * side**3)
    layers = soft(layers[..., None], 1)[..., 0]
    s.a += np.clip(1 - np.exp(-layers * 1.1), 0, 1)[..., None] * np.array((0.16, 0.86, 0.95), np.float32)
    bones = [[put_at(a), put_at(b)] for _, a, b in rods]
    s.line(bones, 4.0, (0.86, 1.0, 1.0), 4)
    for name, a, b in rods:
        if name in ("chest", "belly", "body", "hips", "head", "spine_2", "spine_4", "spine_6"):
            x, y = put_at((Vector(a) + Vector(b)) / 2)
            s.disc(x, y, 26, (0.60, 0.20, 0.02), 30, True)
            s.disc(x, y, 8, (1.0, 0.66, 0.24), 6, True)
    s.text(26, 48, head, 34, (0.75, 1.0, 1.0), True)
    s.text(26, 76, words, 22, (0.32, 0.72, 0.80))
    pulse = [(26 + i * 6, 446 - 26 * math.exp(-(((i % 24 - 9) / 1.3) ** 2)) + 14 * math.exp(-(((i % 24 - 12) / 1.2) ** 2))) for i in range(98)]
    s.line([pulse], 2.6, (1.0, 0.52, 0.12), 3)
    s.line([[(8, 8), (w - 8, 8), (w - 8, h - 8), (8, h - 8), (8, 8)]], 2, (0.10, 0.42, 0.50))
    return s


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


# ── the hall ──

HIGH = 4.7
LEFT, RIGHT, BACK, FRONT = -4.7, 3.6, 9.6, -7.0
GATE = (-3.95, -0.30, 3.75)  # its sides and its upper edge


def bar(a, b, size, material, deep=None, part=None):
    """A straight bar with square corners from a to b."""
    a, b = Vector(a), Vector(b)
    q = (b - a).to_track_quat("Y", "Z").to_matrix().to_4x4()
    return put(material, box((size, (b - a).length, deep or size)), Matrix.Translation((a + b) / 2) @ q, part=part)


def truss(a, b, high, wide, material, thick=0.05, bay=0.5):
    """A girder of bars: four long ones and what holds them together."""
    a, b = Vector(a), Vector(b)
    side = (b - a).normalized().cross(Vector((0, 0, 1))).normalized() * wide / 2
    up = Vector((0, 0, high))
    m = max(1, round((b - a).length / 1.3))
    for s in (-1, 1):
        for h in (0, 1):
            for i in range(m):  # (in pieces, so that they find room in the pictures)
                bar(a.lerp(b, i / m) + side * s + up * h, a.lerp(b, (i + 1) / m) + side * s + up * h, thick * 1.5, material)
    n = max(2, round((b - a).length / bay))
    for i in range(n):
        p, q = a.lerp(b, i / n), a.lerp(b, (i + 1) / n)
        for s in (-1, 1):
            bar(p + side * s + up * (i % 2), q + side * s + up * ((i + 1) % 2), thick, material)
        bar(p - side, p + side, thick * 0.8, material)


def frame(points, y0, y1, wide, material):
    """A strip along a line of (x, z) points, `wide` outwards from it, from y0 (front) to y1."""
    line = [Vector(p) for p in points]
    grown = []
    for i, p in enumerate(line):
        d = [(line[k + 1] - line[k]).normalized() for k in (i - 1, i) if 0 <= k < len(line) - 1]
        n = [Vector((-v.y, v.x)) for v in d]
        m = sum(n, Vector((0, 0))).normalized()
        grown.append(p + m * wide / m.dot(n[0]))
    bm = bmesh.new()
    rows = [[bm.verts.new((p.x, y, p.y)) for p in l] for l, y in ((grown, y0), (line, y0), (line, y1), (grown, y1))]
    for a, b in zip(rows, rows[1:] + rows[:1]):
        for i in range(len(line) - 1):
            bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return picture(material, bm)


def dark(points, r, sides=6, name="rubber", steps=6):
    put(name, cable([Vector(p) for p in points], r, sides, steps), smooth=True)


def hall():
    """Floor, walls and roof, and the gate."""
    for i in range(9):
        for j in range(17):
            put("floor", box((0.985, 0.985, 0.04)), at(LEFT + 0.4 + i, FRONT + 0.5 + j, -0.02), bevel=0.008)
    for x in (-2.7, 1.95):
        for j in range(12):
            bar((x, -5 + j * 1.2, 0.002), (x, -3.85 + j * 1.2, 0.002), 0.08, "yellow", 0.006)
    # side walls: plates between columns
    for x, s in ((LEFT, 1), (RIGHT, -1)):
        put("dark", box((0.1, 17, HIGH + 0.4)), at(x - s * 0.16, 1.4, HIGH / 2))
        for i in range(11):
            for j in range(4):
                put("wall" if (i + j) % 4 else "panel", box((0.07, 1.42, 1.10)), at(x - s * (0.03 if (i + j) % 3 else 0.06), FRONT + 0.8 + i * 1.5, 0.60 + j * 1.15), bevel=0.012)
        for y in (-1.6, 1.4, 4.4, 7.4):
            put("navy", box((0.34, 0.42, HIGH)), at(x + s * 0.16, y, HIGH / 2), bevel=0.03)
            put("paint", box((0.05, 0.20, 1.2)), at(x + s * 0.34, y, 1.9), bevel=0.012)
            put("lampy", box((0.03, 0.05, 0.5)), at(x + s * 0.36, y, 3.0))
            bar((x + s * 0.2, y, HIGH - 1.3), (x + s * 1.3, y, HIGH - 0.2), 0.22, "navy")
    # the wall behind, beside the gate and over it
    g0, g1, top = GATE
    y = BACK
    for x0, x1, z0, z1 in ((LEFT, g0 - 0.3, 0, HIGH), (g1 + 0.3, RIGHT, 0, HIGH), (g0 - 0.3, g1 + 0.3, top + 0.25, HIGH)):
        put("dark", box((x1 - x0, 0.2, z1 - z0)), at((x0 + x1) / 2, y + 0.45, (z0 + z1) / 2))
        n, k = max(1, round((x1 - x0) / 0.62)), max(1, round((z1 - z0) / 0.72))
        for i in range(n):
            for j in range(k):
                w, h = (x1 - x0) / n, (z1 - z0) / k
                put("panel" if (i * 3 + j) % 5 == 0 else "wall", box((w - 0.03, 0.10, h - 0.03)), at(x0 + (i + 0.5) * w, y + 0.28 - 0.05 * ((i * 5 + j * 3) % 4 == 0), z0 + (j + 0.5) * h), bevel=0.012)
    c = 0.75
    line = [(g0, 0), (g0, top - c), (g0 + c, top), (g1 - c, top), (g1, top - c), (g1, 0)]
    frame(line, y - 0.10, y + 0.75, 0.38, "navy")
    frame(line, y - 0.20, y - 0.02, 0.15, "panel")
    outer = [(p[0] + s * 0.26, p[1] + h * 0.26) for p, s, h in zip(line, (-1, -1, -0.45, 0.45, 1, 1), (0, 0.45, 1, 1, 0.45, 0))]
    frame(outer, y - 0.26, y, 0.13, "paint")
    for (xa, za), (xb, zb) in zip(line, line[1:]):
        a, b = Vector((xa, y - 0.215, za)), Vector((xb, y - 0.215, zb))
        n = Vector((-(b - a).z, 0, (b - a).x)).normalized() * 0.075
        bar(a.lerp(b, 0.12) + n, a.lerp(b, 0.88) + n, 0.030, "lampy", 0.03)
    put("iron", box((g1 - g0 + 0.7, 0.8, 0.12)), at((g0 + g1) / 2, y + 0.35, 0.02))
    for k in (0.55, 0.9):
        put("yellow", between((g0, y + 0.6, k), (g1, y + 0.6, k), 0.022, 0.022, 6))
    for i in range(6):
        put("yellow", between((g0 + (g1 - g0) * i / 5, y + 0.6, 0), (g0 + (g1 - g0) * i / 5, y + 0.6, 0.9), 0.02, 0.02, 6))
    for i in range(8):
        for j in range(8):
            picture("outside", quad(14 / 8, 13 / 8, at(-4.3 - 7 + (i + 0.5) * 14 / 8, 24, -0.15 - 6.5 + (j + 0.5) * 13 / 8), ((i / 8, j / 8), ((i + 1) / 8, (j + 1) / 8))))
    # right of the gate: ribs, pipes, a gallery with what has been kept
    for x in (0.55, 2.05, 3.3):
        put("navy", box((0.30, 0.50, HIGH)), at(x, y - 0.02, HIGH / 2), bevel=0.03)
        put("panel", box((0.14, 0.05, HIGH - 0.9)), at(x, y - 0.29, HIGH / 2 - 0.2), bevel=0.012)
        put("lampy", box((0.05, 0.03, 0.55)), at(x, y - 0.33, 3.55))
    for x, r, name in ((0.86, 0.075, "copper"), (1.06, 0.045, "iron"), (1.72, 0.060, "paint"), (2.55, 0.10, "panel")):
        for z in (0, 1.2, 2.4, 3.6):
            put(name, between((x, y + 0.02, z), (x, y + 0.02, min(HIGH, z + 1.2)), r, r, 12), smooth="round")
            put("dark", between((x, y + 0.02, z + 0.02), (x, y + 0.02, z + 0.10), r * 1.35, r * 1.35, 12), smooth="round")
    # the roof: frames, and glass between them
    for y in (-1.6, 1.4, 4.4, 7.4, 9.2):
        for i in range(6):
            x = LEFT + (i + 0.5) * (RIGHT - LEFT) / 6
            put("navy", box(((RIGHT - LEFT) / 6, 0.12, 0.34)), at(x, y, HIGH - 0.17))
            put("panel", box(((RIGHT - LEFT) / 6, 0.36, 0.08)), at(x, y, HIGH - 0.36))
    for j, y in enumerate((-0.1, 2.9, 5.9, 8.3)):
        long = 2.8 if j < 3 else 1.7
        for i in range(6):
            x, w = LEFT + (i + 0.5) * (RIGHT - LEFT) / 6, (RIGHT - LEFT) / 6
            if i in (1, 3, 4):
                put("sky", box((w - 0.24, long - 0.2, 0.03)), at(x, y, HIGH + 0.10))
                for k in range(1, 4):
                    put("navy", box((w, 0.05, 0.08)), at(x, y - long / 2 + long * k / 4, HIGH + 0.04))
                for s in (-1, 1):
                    put("navy", box((0.14, long, 0.20)), at(x + s * (w / 2 - 0.06), y, HIGH + 0.02))
            else:
                put("wall", box((w - 0.04, long - 0.06, 0.08)), at(x, y, HIGH + 0.04), bevel=0.012)
    put("dark", box((RIGHT - LEFT + 1, 17.5, 0.1)), at((LEFT + RIGHT) / 2, 1.4, HIGH + 0.3))


# ── what hangs from the girders ──

CRANE, CRANE_2 = 4.8, 7.7  # where they are


def hook(p, part, size=1.0):
    """A yellow block with its hook; `p` is where things hang, in the measure of the part."""
    put("yellow", box((0.17 * size, 0.10 * size, 0.24 * size)), at(p.x, p.y, p.z + 0.26 * size), bevel=0.02 * size, part=part)
    put("iron", between((p.x - 0.10 * size, p.y, p.z + 0.30 * size), (p.x + 0.10 * size, p.y, p.z + 0.30 * size), 0.05 * size, 0.05 * size, 12), smooth="round", part=part)
    put("steel", cable([(p.x, p.y, p.z + 0.15 * size), (p.x, p.y, p.z + 0.08 * size), (p.x + 0.055 * size, p.y, p.z + 0.03 * size), (p.x + 0.02 * size, p.y, p.z - 0.025 * size), (p.x - 0.05 * size, p.y, p.z + 0.01 * size)], 0.016 * size, 6, 4), smooth=True, part=part)


def round_body(mesh, along, width=0.05):
    """The line that a rope takes round a body across the axis x at `along`."""
    pts = sorted({(round(v.co.y, 3), round(v.co.z, 3)) for v in mesh.vertices if abs(v.co.x - along) < width})
    if len(pts) < 4:
        return []

    def half(ps):
        out = []
        for p in ps:
            while len(out) > 1 and (out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) - (out[-1][1] - out[-2][1]) * (p[0] - out[-2][0]) <= 0:
                out.pop()
            out.append(p)
        return out

    return half(pts), half(pts[::-1])


def hung(name, mesh, where, top, ropes=(), thick=0.014):
    """Hangs a mesh that lies round its own middle, along x, at `where` from `top` by loops of rope at `ropes`."""
    p = moves(name, top)
    d = where - top
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    mesh.transform(Matrix.Translation(d))
    mesh.update()
    o.parent, o["part"] = moving[p], p
    drop = Vector((d.x, d.y, min(0, d.z) * 0.42))
    for along in ropes:
        loops = round_body(mesh, d.x + along)
        if not loops:
            continue
        under = [Vector((d.x + along, y * 1.0, z)) for y, z in loops[0]]
        middle = Vector((d.x + along, sum(q.y for q in under) / len(under), sum(q.z for q in under) / len(under) + 0.1))
        under = [q + (q - middle).normalized() * thick * 0.7 for q in under]
        line = [drop, *under, drop]
        for a, b in zip(line, line[1:]):
            put("rope", between(a, b, thick, thick, 6), part=p, smooth="round")
    hook(drop, p, 0.5 if thick < 0.01 else 1.0)
    for s in (-1, 1):
        put("iron", between((drop.x + s * 0.05, drop.y, drop.z + 0.38), (s * 0.05, 0, 0), 0.008, 0.008, 5), part=p)
    return p


def sized(mesh, long, turn, axis=1):
    """Makes a mesh `long` along its own axis (1: from tail to head), its middle in the origin, and turns it."""
    c = np.array([v.co for v in mesh.vertices])
    lo, hi = c.min(0), c.max(0)
    mesh.transform(turn @ Matrix.Scale(long / (hi - lo)[axis], 4) @ Matrix.Translation(-Vector((lo + hi) / 2)))
    mesh.update()
    return mesh


def lit(mesh, glow):
    for m in mesh.materials:
        if m.node_tree and "Principled BSDF" in m.node_tree.nodes and "own glow" not in m:
            m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = glow
    return mesh


def closed(mesh):
    """Closes what was cut off with what is inside them."""
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=0.0005)
    made = bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)["faces"]
    mesh.materials.append(bpy.data.materials["flesh"])
    for f in made:
        f.material_index = len(mesh.materials) - 1
    bm.to_mesh(mesh)
    bm.free()
    return mesh


def cranes():
    truss((LEFT + 0.3, CRANE, 3.86), (RIGHT - 0.3, CRANE, 3.86), 0.34, 0.36, "paint")
    truss((LEFT + 0.3, CRANE_2, 4.24), (RIGHT - 0.3, CRANE_2, 4.24), 0.32, 0.36, "paint")
    # the huge one with the horns
    where = seen_at(0.285, 0.185, 10.8)
    top = Vector((where.x + 0.05, CRANE, 3.78))
    where.y = CRANE
    mesh = lit(creature("shellback", None, "walk", 0.2, "leader")[0], 1.1)
    hung("alpha", sized(mesh, 2.05, Matrix.Rotation(math.radians(5), 4, "Y") @ Matrix.Rotation(math.radians(-112), 4, "Z")), where, top, (-0.53, 0.40))
    # two arms of a titan
    for n, (u, v, deep, limb, turn, long) in enumerate(((0.565, 0.150, 10.8, "0", 150, 1.02), (0.655, 0.142, 10.8, "1", 215, 0.92))):
        where = seen_at(u, v, deep)
        where.y = CRANE
        mesh, _ = creature("titan", (f"thigh_{limb}", f"shin_{limb}", f"foot_{limb}"), "walk", 0.35)
        mesh = sized(closed(lit(mesh, 1.0)), long, Matrix.Rotation(math.radians(turn), 4, "Z"), 2)
        p = moves(f"arm_{n}", (where.x, CRANE, 3.82))
        d = where - moving[p].location
        mesh.transform(Matrix.Translation(d))
        o = bpy.data.objects.new(p, mesh)
        bpy.context.collection.objects.link(o)
        o.parent, o["part"] = moving[p], p
        c = np.array([v.co for v in mesh.vertices])
        z = c[:, 2].max()
        upper = c[c[:, 2] > z - 0.16]
        m = Vector(upper.mean(0))
        put("iron", rings([(z - 0.15, np.ptp(upper[:, 0]) * 0.56), (z - 0.09, np.ptp(upper[:, 0]) * 0.58)], 16), at(m.x, m.y, 0), part=p, smooth="round")
        for s in (-1, 1):
            put("iron", between((m.x + s * np.ptp(upper[:, 0]) * 0.5, m.y, z - 0.1), (0, 0, z + 0.10), 0.012, 0.012, 5), part=p)
        put("iron", between((0, 0, z + 0.08), (0, 0, 0), 0.010, 0.010, 5), part=p)
    # a small one
    where = seen_at(0.728, 0.165, 10.8)
    where.y = CRANE
    mesh = lit(creature("crawler", None, "walk", 0.6)[0], 1.0)
    hung("small", sized(mesh, 0.50, Matrix.Rotation(math.radians(65), 4, "Z")), where, Vector((where.x, CRANE, 3.82)), (-0.07, 0.08), 0.007)
    # trolleys
    for name in ("alpha", "arm_0", "arm_1", "small"):
        x, y, z = moving[name].location
        k = 1.0 if name == "alpha" else 0.6
        put("iron", box((0.52 * k, 0.50, 0.16)), at(x, y, z + 0.06), bevel=0.02)
        put("yellow", box((0.40 * k, 0.54, 0.07)), at(x, y, z + 0.07), bevel=0.01)
        for s in (-1, 1):
            put("steel", between((x + s * 0.2 * k, y - 0.29, z + 0.10), (x + s * 0.2 * k, y + 0.29, z + 0.10), 0.055, 0.055, 12), smooth="round")
    # cables that sag under the roof
    for a, b, low in (((-3.5, 2.6, 4.5), (2.8, 2.9, 4.3), 0.75), ((-2.2, 5.4, 4.5), (3.2, 5.0, 4.4), 0.6), ((-0.4, 1.2, 4.6), (3.0, 1.6, 4.2), 0.8)):
        a, b = Vector(a), Vector(b)
        dark([a, a.lerp(b, 0.3) - Vector((0, 0, low * 0.8)), a.lerp(b, 0.55) - Vector((0, 0, low)), a.lerp(b, 0.8) - Vector((0, 0, low * 0.6)), b], 0.020)


# ── what stands in it ──


def creature(name, parts=None, clip="walk", when=0.0, dress=None):
    """One of the game's creatures in a moment of an animation, as one still mesh with its own textures. `parts`
    are the bones whose skin is wanted; `dress` is what it wears as an alpha."""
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
    for m in mesh.materials:
        for n in m.node_tree.nodes:  # (which of its textures' coordinates are meant)
            if n.type == "TEX_IMAGE" and not n.inputs[0].links:
                m.node_tree.links.new(m.node_tree.nodes.new("ShaderNodeUVMap").outputs[0], n.inputs[0])
    mesh.uv_layers[0].name = "UVMap"
    for m in mesh.materials:
        for n in m.node_tree.nodes:
            if n.type in ("UVMAP", "NORMAL_MAP"):
                n.uv_map = "UVMap"
    if dress:
        o = bpy.data.objects.new(name, mesh)
        scene.collection.objects.link(o)
        worn = []
        for words, piece in dresses(name, dress):
            bone = frame.pose.bones[words[2]]
            piece.data.transform(frame.matrix_world @ bone.matrix @ bone.bone.matrix_local.inverted() @ frame.matrix_world.inverted() @ piece.matrix_world)
            piece.matrix_world = Matrix()
            worn.append(piece)
        o = joined([o, *worn], name)
        mesh = o.data
        bpy.data.objects.remove(o)
    for o in new:
        bpy.data.objects.remove(o)
    scene.frame_set(0)
    return mesh, rods


def dresses(kind, breed, sort=("horns", "mane", "plates")):
    """Pieces of what alphas wear, each with the words of its name: whose, which breed, on which bone, what."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models/alphas.glb"))
    if "horn" not in stuff:
        alphas.stuffs()
        for m in [m for m in bpy.data.materials if "alpha" in m]:
            stuff[m.name.split(".")[0]] = m
            m["own glow"] = True
            m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value *= 0.5
            m.node_tree.nodes["Principled BSDF"].inputs["Alpha"].default_value = 1.0
            for n in m.node_tree.nodes:
                if n.type == "VERTEX_COLOR":
                    n.layer_name = "colour"
    out = []
    for o in set(bpy.data.objects) - before:
        words = o.name.split("/")
        if o.type != "MESH" or words[:2] != [kind, breed] or not words[3].startswith(sort):
            bpy.data.objects.remove(o)
            continue
        for slot in o.material_slots:
            slot.material = stuff[slot.material.name.split(".")[0]]
        if o.data.color_attributes:
            o.data.color_attributes[0].name = "colour"
        for layer in list(o.data.uv_layers)[1:]:
            o.data.uv_layers.remove(layer)
        if o.data.uv_layers:
            o.data.uv_layers[0].name = "UVMap"
        out.append((words, o))
    return out


def tower(name, level):
    """A turret as the game shows it at a level, as one mesh, on its own foot."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    bpy.context.view_layer.update()
    new = [o for o in bpy.data.objects if o not in before]
    kept = []
    for o in [o for o in new if o.type == "MESH"]:
        over, up = "", o
        while up:
            over, up = over + " " + up.name.split(".")[0], up.parent
        wants = [level >= int(n) for n in re.findall(r"(?<!un)level_(\d)", over)] + [level < int(n) for n in re.findall(r"until_(\d)", over)]
        wants += [False for _ in re.findall(r"(form|path)_\d|end_\d_\d", over)]
        if all(wants) and "spin" not in over:  # (that is its lightning)
            o.data = o.data.copy()
            o.data.transform(o.matrix_world)
            kept.append(o)
    for o in kept:
        o.parent = None
        o.matrix_world = Matrix()
        while len(o.data.uv_layers) > 1:
            o.data.uv_layers.remove(o.data.uv_layers[-1])
        o.data.uv_layers[0].name = "UVMap"
    one = joined(kept, name)
    mesh = one.data
    for o in list(bpy.data.objects):
        if o not in before:
            bpy.data.objects.remove(o)
    return mesh


def set_down(name, mesh, place, long=None, turn=0.0, tilt=0.0, sink=0.0, glow=1.0, axis=1):
    """Puts a mesh on something, on its lowest point."""
    lit(mesh, glow)
    r = Matrix.Rotation(math.radians(turn), 4, "Z") @ Matrix.Rotation(math.radians(tilt), 4, "X")
    if long:
        sized(mesh, long, r, axis)
    else:
        mesh.transform(r)
    low = min(v.co.z for v in mesh.vertices)
    mesh.transform(place @ Matrix.Translation((0, 0, -low - sink)))
    mesh.update()
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    o["part"] = ""
    return o


def specimen(name, mesh, turn, part, long, glow=1.0, axis=1):
    """Lets one of them float in a glass, `long` along its own axis."""
    lit(mesh, glow)
    sized(mesh, long, turn, axis)
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    o.parent = moving[part]
    o["part"] = part
    return o


TANKS = {  # where, radius, where the liquid begins and ends, what it is
    "geode": ((1.42, 1.30), 0.43, 0.62, 2.24, "green"),
    "siphon": ((0.66, 6.6), 0.29, 0.95, 2.55, "violet"),
    "young": ((1.26, 6.8), 0.29, 0.95, 2.55, "honey"),
    "spore": ((-2.35, 2.3), 0.40, 0.62, 2.50, "green"),
    "shard": ((2.42, 3.4), 0.30, 0.80, 2.40, "violet"),
}


def tanks():
    """Tall glasses in which things float. Only the back of the liquid is solid; the glass comes later."""
    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        here = at(x, y, 0)
        n = 28 if r > 0.35 else 20
        k = r / 0.27
        foot = [(0.0, r * 1.30), (0.10, r * 1.30), (0.14, r * 1.18), (z0 - 0.16 * k, r * 1.18), (z0 - 0.12 * k, r * 1.26), (z0 - 0.03 * k, r * 1.26), (z0, r * 1.04)]
        put("navy", rings(foot, n), here, bevel=0.006, smooth="round")
        put("lampy", rings([(z0 - 0.085 * k, r * 1.275), (z0 - 0.065 * k, r * 1.275)], n), here)
        head = [(z1, r * 1.04), (z1 + 0.03 * k, r * 1.14), (z1 + 0.13 * k, r * 1.14), (z1 + 0.16 * k, r * 1.02), (z1 + 0.22 * k, r * 0.92), (z1 + 0.24 * k, r * 0.4)]
        put("navy", rings(head, n), here, smooth="round")
        for q in (0.045, 0.115):
            put("steel", rings([(z1 + (q - 0.01) * k, r * 1.155), (z1 + (q + 0.01) * k, r * 1.155)], n), here, smooth="round")
        way = math.atan2(EYE.y - y, EYE.x - x)
        for a in (-0.5, 0.35):
            put("amber" if a < 0 else "strip", box((0.012, 0.16 * k, 0.035 * k)), here @ Matrix.Rotation(way + a, 4, "Z") @ Matrix.Translation((r * 1.145, 0, z1 + 0.08 * k)))
        for a in range(0, 360, 60):
            q = Vector((r * 1.12 * math.cos(math.radians(a + 20)), r * 1.12 * math.sin(math.radians(a + 20)), 0))
            if a not in (240, 300):
                put("steel", between((x + q.x, y + q.y, z0), (x + q.x, y + q.y, z1), 0.012, 0.012, 6), smooth="round")
        for a in (0.9, 2.3):
            c, s = math.cos(a), math.sin(a)
            if name == "geode":  # (they would run through what is written at the top of the screen)
                dark([(x + r * 0.5 * c, y + r * 0.5 * s, z1 + 0.2 * k), (x + r * 0.6 * c, y + r * 0.9 * s, z1 + 0.46), (x + r * c, y + 1.2, z1 + 0.42), (x + r * 1.4 * c, y + 3.0, z1 + 0.30)], 0.026 * k, 8, "dark" if a < 2 else "copper")
                continue
            dark([(x + r * 0.5 * c, y + r * 0.5 * s, z1 + 0.2 * k), (x + r * 0.7 * c, y + r * 0.7 * s, z1 + 0.42), (x + r * 1.5 * c, y + r * 1.6 * s + 0.2, z1 + 0.34), (x + r * 2.2 * c, y + 0.9, HIGH - 0.1)], 0.026 * k, 8, "dark" if a < 2 else "copper")
        # the back half, seen from inside
        bm = bmesh.new()
        m = 20
        rows = [[bm.verts.new((r * 0.97 * math.cos(a), r * 0.97 * math.sin(a), z)) for a in [math.radians(-12 + 204 * i / m) for i in range(m + 1)]] for z in [z0 + (z1 - z0) * q for q in (0, 0.25, 0.5, 0.75, 1)]]
        for a, b in zip(rows, rows[1:]):
            for i in range(m):
                bm.faces.new((a[i + 1], a[i], b[i], b[i + 1]))
        bm.transform(here @ Matrix.Rotation(way + math.radians(90), 4, "Z"))
        picture(liquid, bm).data.shade_smooth()
    # what floats in them
    for name, clip, when, height, long, turn in (
        ("geode", "walk", 0.1, 1.76, 0.66, at(0, 0, 0, 228, -16)),
        ("siphon", "walk", 0.3, 1.95, 0.66, at(0, 0, 0, 150, 62)),
        ("young", "death", 0.5, 1.92, 0.34, at(0, 0, 0, 120, 50)),
        ("spore", "walk", 0.2, 1.75, 0.60, at(0, 0, 0, 160, 12)),
        ("shard", "walk", 0.2, 1.75, 0.42, at(0, 0, 0, 200, 60)),
    ):
        (x, y), *_ = TANKS[name]
        mesh, _ = creature("swarmling" if name == "young" else name, None, clip, when)
        specimen(name, mesh, turn, moves(f"float_{name}", (x, y, height)), long, 1.7 if name == "geode" else 1.2)


def bench(x0, x1, y0, y1, high):
    """A steel table with a shelf."""
    x, y, w, d = (x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0
    put("top", box((w, d, 0.045)), at(x, y, high - 0.022), bevel=0.010)
    put("iron", box((w - 0.08, d - 0.08, 0.10)), at(x, y, high - 0.09), bevel=0.01)
    put("iron", box((w - 0.08, d - 0.06, 0.03)), at(x, y, 0.28), bevel=0.006)
    for sx in (-1, 1):
        for sy in (-1, 1):
            put("iron", box((0.07, 0.07, high - 0.1)), at(x + sx * (w / 2 - 0.08), y + sy * (d / 2 - 0.08), (high - 0.1) / 2), bevel=0.01)


def from_alphas(kind, breed, sort):
    """The meshes of single pieces of what alphas wear."""
    out = []
    for _, o in sorted(dresses(kind, breed, (sort,)), key=lambda p: p[1].name):
        mesh = o.data.copy()
        mesh.transform(o.matrix_world)
        out.append(mesh)
        bpy.data.objects.remove(o)
    return out


def flask(place, sort, r, h, neck=0.35):
    """A flask on something; its glass comes later."""
    put("flask " + sort, rings([(0.004, r * 0.80), (0.03 * h, r * 0.95), (0.20 * h, r * 0.97), (0.42 * h, r * 0.66), (0.44 * h, r * 0.05)], 16), place, smooth="round")
    flasks.append((place.copy(), r, h, neck))


def monitor(name, place, wide, part=None):
    high = wide * 0.75
    put("dark", box((wide + 0.05, 0.035, high + 0.05)), place @ at(0, 0.020, 0), bevel=0.012, part=part)
    put("panel", box((wide * 0.5, 0.05, high * 0.5)), place @ at(0, 0.055, 0), bevel=0.012, part=part)
    picture(name, quad(wide, high, place @ at(0, 0.001, 0)), part)


flasks = []  # place, radius, height, neck


def guns_and_tables():
    """The turret that keeps watch at the gate, and tables with what is being looked at."""
    x, y, _ = seen_at(0.455, 0.40, 13.0)
    set_down("pulse", tower("pulse", 3), at(x, y, 0), None, 62, glow=0.8).data.transform(at(x, y, 0) @ Matrix.Scale(2.0, 4) @ at(-x, -y, 0))
    put("iron", rings([(0.0, 1.10), (0.05, 1.06)], 6), at(x, y, 0), bevel=0.01)
    # behind the big table: pieces of shells
    bench(-1.35, 0.55, 2.35, 3.15, 0.98)
    set_down("shell", closed(creature("shellback", ("band_1", "band_2", "band_3"))[0]), at(-0.62, 2.7, 0.98), 0.62, 60, 14, 0.02)
    set_down("rings", closed(creature("burrower", ("spine_3", "spine_4", "spine_5"))[0]), at(0.12, 2.7, 0.98), 0.60, 105, 0, 0.02)
    for n, mesh in enumerate(from_alphas("crawler", "brooding", "sac_")[:3]):
        set_down("sack", mesh, at(-1.20 + 0.17 * n, 2.50 + 0.08 * (n % 2), 0.98), 0.15, 40 * n, axis=0)
    # on the left, seen on wide screens: flasks, a screen, a gland that still glows
    bench(-2.35, -1.45, -0.55, 1.35, 0.92)
    monitor("screen_b", at(-2.0, 0.75, 1.36, 28), 0.50)
    put("iron", box((0.05, 0.05, 0.28)), at(-1.99, 0.80, 1.05))
    for px, py, sort, r, h in ((-1.60, 0.95, "violet", 0.085, 0.24), (-1.62, 0.62, "honey", 0.070, 0.20), (-1.78, 0.40, "green", 0.060, 0.26), (-2.10, 0.30, "violet", 0.055, 0.17), (-1.60, 0.20, "honey", 0.050, 0.15)):
        flask(at(px, py, 0.92), sort, r, h)
    set_down("gland", closed(creature("mender", ("organ",))[0]), at(-1.85, 0.0, 0.92), 0.17, 30, glow=1.6)
    for n, mesh in enumerate(from_alphas("crawler", "brooding", "torn_")[:4]):
        set_down("torn", mesh, at(-2.15 + 0.17 * n, -0.30 + 0.06 * (n % 2), 0.92), 0.13, 70 * n, axis=0)
    # and on the right: the microscope, another screen, a piece of a husk
    bench(1.75, 2.75, -1.10, 0.35, 0.92)
    monitor("screen_c", at(2.30, 0.10, 1.32, -24), 0.52)
    put("iron", box((0.05, 0.05, 0.26)), at(2.31, 0.15, 1.04))
    microscope(at(1.93, -0.15, 0.92, -20) @ Matrix.Scale(1.4, 4))
    set_down("husk", closed(creature("husk", ("belly",))[0]), at(2.30, -0.60, 0.92), 0.30, 120)
    for px, py, sort, r, h in ((1.90, -0.70, "green", 0.055, 0.20), (2.62, -0.30, "honey", 0.060, 0.18), (1.95, -0.92, "violet", 0.045, 0.15)):
        flask(at(px, py, 0.92), sort, r, h)
    # cases
    for x, y, z, s, turn in ((2.75, 5.6, 0, 0.62, 12), (2.70, 5.6, 0.62, 0.46, -8), (3.0, 4.6, 0, 0.52, 4), (-3.0, 4.9, 0, 0.66, 9), (-3.1, 5.0, 0.66, 0.42, -14), (-0.35, 6.2, 0, 0.55, 10)):
        put("panel", box((s * 1.2, s, s)), at(x, y, z + s / 2, turn), bevel=0.02)
        for q in (-0.35, 0.35):
            put("paint", box((0.07, s + 0.012, s + 0.012)), at(x, y, z + s / 2, turn) @ at(q * s * 1.2, 0, 0), bevel=0.008)
    # cables on the floor
    for pts in ([(-2.6, 2.0, 0.02), (-1.9, 0.9, 0.02), (-1.3, 0.3, 0.02), (-0.5, -0.2, 0.02)], [(1.3, 1.0, 0.02), (1.2, 0.2, 0.02), (0.6, -0.1, 0.02), (0.1, -0.3, 0.02)], [(2.4, -1.2, 0.02), (1.7, -1.9, 0.02), (0.9, -1.4, 0.02), (0.3, -0.7, 0.02)], [(-1.9, -0.8, 0.02), (-1.5, -1.7, 0.02), (-0.9, -1.3, 0.02), (-0.4, -0.7, 0.02)]):
        dark(pts, 0.026, 8)


def microscope(place):
    put("dark", box((0.13, 0.18, 0.022), (0, 0, 0.011)), place, bevel=0.006)
    put("cream", profile([(0.075, 0.02), (0.085, 0.20), (0.05, 0.27), (-0.01, 0.285), (-0.01, 0.255), (0.035, 0.235), (0.045, 0.18), (0.035, 0.02)], 0.045), place, bevel=0.006)
    put("steel", box((0.11, 0.10, 0.008), (0, -0.015, 0.105)), place, bevel=0.002)
    put("dark", between((0, -0.015, 0.255), (0, -0.015, 0.145), 0.022, 0.012, 14), place, smooth="round")
    put("steel", between((0, -0.015, 0.150), (0, -0.015, 0.125), 0.008, 0.006, 10), place, smooth="round")
    put("dark", between((0, 0.0, 0.27), (0, -0.075, 0.355), 0.015, 0.018, 14), place, smooth="round")


# ── the table ──

LEDGE = DECK @ Vector((0, -0.60, 0))
LEDGE = Vector((LEDGE.x, LEDGE.y - 0.070, LEDGE.z - 0.005))


def link(place, r=0.020, thick=0.0055):
    bm = bmesh.new()
    n, k = 8, 4
    loops = []
    for i in range(n):
        a = math.tau * i / n
        c = Vector((math.cos(a) * r * 1.45, math.sin(a) * r, 0))
        way = Vector((math.cos(a), math.sin(a), 0))
        loops.append([bm.verts.new(c + way * thick * math.cos(b) + Vector((0, 0, thick * math.sin(b)))) for b in (math.tau * (q + 0.5) / k for q in range(k))])
    for i in range(n):
        for q in range(k):
            bm.faces.new((loops[i][q], loops[(i + 1) % n][q], loops[(i + 1) % n][(q + 1) % k], loops[i][(q + 1) % k]))
    put("steel", bm, place, smooth="round")


def table():
    """What they lie on: a slab of steel on a heavy foot. It leans towards us. Cuffs and chains run along its edges."""
    wide, deep = stuff["slab"]["size"]
    put("navy", box((wide + 0.10, deep + 0.10, 0.10), (0, 0, -0.078)), DECK, bevel=0.030, segments=2)
    put("steel", box((wide + 0.14, deep + 0.14, 0.050), (0, 0, -0.030)), DECK, bevel=0.018, segments=2)
    picture("slab", quad(wide, deep, DECK @ at(0, 0, 0, 0, -90)))
    for s in (-1, 1):  # a raised edge
        put("steel", box((wide + 0.12, 0.040, 0.030), (0, s * (deep / 2 + 0.040), 0.006)), DECK, bevel=0.008)
        put("steel", box((0.040, deep + 0.06, 0.030), (s * (wide / 2 + 0.040), 0, 0.006)), DECK, bevel=0.008)
        for e in (-1, 1):
            put("paint", box((0.13, 0.13, 0.13), (e * (wide / 2 + 0.02), s * (deep / 2 + 0.02), -0.040)), DECK, bevel=0.020)
            put("steel", rings([(0.022, 0.028), (0.034, 0.024)], 6), DECK @ at(e * (wide / 2 + 0.02), s * (deep / 2 + 0.02), 0), bevel=0.003)
        for x in (-0.55, 0.0, 0.55):
            put("iron", box((0.16, 0.035, 0.12), (x, s * (deep / 2 + 0.075), -0.045)), DECK, bevel=0.008)
    # cuffs at the edges, open or shut, with their chains
    for n, (cx, cy, turn, way) in enumerate(((-0.62, -0.40, 0, 0.3), (-0.20, -0.41, 0, -0.2), (0.24, -0.40, 0, 0.25), (0.62, -0.38, 0, 0.5), (-0.66, 0.40, 180, -0.3), (-0.22, 0.41, 180, 0.2), (0.24, 0.41, 180, -0.2), (0.64, 0.39, 180, -0.4))):
        c = DECK @ at(cx, cy, 0, turn)
        put("iron", box((0.120, 0.075, 0.040), (0, -0.010, 0.020)), c, bevel=0.010)
        put("steel", box((0.050, 0.030, 0.030), (0.0, 0.026, 0.050)), c, bevel=0.005)
        open_ = 40 if n % 3 == 0 else 0
        r, thick = 0.050, 0.030
        for a0, a1 in ((-90, 88), (92 + open_ * 0, 270)):  # two halves of a ring, standing
            bm = bmesh.new()
            rows = []
            for i in range(8):
                a = math.radians(a0 + (a1 - a0) * i / 7)
                rows.append([bm.verts.new((q * math.cos(a), w, 0.075 + q * math.sin(a))) for q, w in ((r, -thick / 2), (r + 0.011, -thick / 2), (r + 0.011, thick / 2), (r, thick / 2))])
            for a, b in zip(rows, rows[1:]):
                for i in range(4):
                    bm.faces.new((a[i], a[(i + 1) % 4], b[(i + 1) % 4], b[i]))
            bm.faces.new(rows[0])
            bm.faces.new(rows[-1][::-1])
            bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
            lean = Matrix.Translation((0, 0, 0.025)) @ Matrix.Rotation(math.radians(open_ if a0 > 0 else 0), 4, "Y") @ Matrix.Translation((0, 0, -0.025))
            put("steel", bm, c @ at(0, 0.030, 0.012, 12) @ lean, smooth="round")
        put("amber", box((0.026, 0.006, 0.010), (0.034, -0.048, 0.026)), c)
        for i in range(7):
            put_at = Vector((0.03 + 0.012 * i + 0.02 * math.sin(i * 1.1 + n), 0.050 + 0.026 * i, 0.010))
            link(c @ at(*put_at, 90 - 40 * way, 0, 90 if i % 2 else 10))
    # the ledge in front, level again, where her things lie
    x, y, z = LEDGE
    put("wood", box((1.70, 0.20, 0.034), (x, y, z - 0.017)), bevel=0.008)
    put("brass", box((1.72, 0.016, 0.016), (x, y - 0.104, z - 0.017)), bevel=0.003)
    put("navy", box((1.64, 0.12, 0.07), (x, y + 0.05, z - 0.070)), bevel=0.012)
    put("strip", box((1.56, 0.008, 0.016), (x, y - 0.014, z - 0.075)))
    # what carries it
    x, y, z = TABLE
    put("navy", box((0.95, 0.60, 0.52), (x, y + 0.02, 0.50)), bevel=0.05, segments=2)
    for s in (-1, 1):
        put("panel", box((0.36, 0.03, 0.36), (x + s * 0.22, y - 0.290, 0.50)), bevel=0.012)
        put("paint", box((0.18, 0.03, 0.022), (x + s * 0.22, y - 0.312, 0.60)), bevel=0.004)
        put("steel", between((x + s * 0.55, y + 0.10, 0.30), (x + s * 0.55, y + 0.24, z), 0.040, 0.040, 14), smooth="round")
        put("iron", between((x + s * 0.55, y + 0.08, 0.15), (x + s * 0.55, y + 0.17, 0.62), 0.060, 0.060, 14), smooth="round")
    put("navy", box((1.40, 0.92, 0.20), (x, y, 0.12)), bevel=0.05, segments=2)
    put("lampy", box((1.20, 0.006, 0.016), (x, y - 0.462, 0.14)))
    # the screen beside her, on its arm
    m = Matrix.Translation(seen_at(0.575, 0.290, 6.5)) @ at(0, 0, 0, 10, 4)
    monitor("screen_a", m, 0.34)
    p = m.translation
    put("iron", between(p + Vector((0, 0.09, -0.02)), (p.x + 0.12, p.y + 0.20, 1.10), 0.018, 0.018, 8), smooth="round")
    put("iron", between((p.x + 0.12, p.y + 0.20, 1.10), (p.x + 0.12, p.y + 0.20, 0.0), 0.024, 0.030, 10), smooth="round")
    for x, z, turn, words in ((-0.13, -0.165, 5, "sleep!"), (0.10, -0.170, -6, "listen|again")):
        name = "label " + words
        surface(name, (1, 1, 1), rough=0.9, relief=0, dirt=0.2, picture=paint_label(words).image(name))
        picture(name, quad(0.110, 0.080, m @ at(x, -0.006, z, 0, 8, turn)))


ARM = [Vector(p) for p in ((-0.92, 0.42, 1.25), (-0.86, 0.34, 1.96), (-0.36, -0.16, 2.02), (-0.33, -0.21, 1.86))]  # shoulder, elbow, wrist, tip


def robot():
    """A small arm over the table, with a fine light that cuts. All of it turns on its foot, a little."""
    p = moves("arm", ARM[0])
    s, e, w, t = [q - ARM[0] for q in ARM]
    put("iron", between((ARM[0].x, ARM[0].y, 0.7), (ARM[0].x, ARM[0].y, 1.14), 0.075, 0.075, 16), smooth="round")
    put("iron", rings([(-0.10, 0.10), (-0.02, 0.10), (0.0, 0.085), (0.04, 0.085)], 18), bevel=0.006, part=p, smooth="round")

    def limb(a, b, thick, thin):
        q = (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4()
        long = (b - a).length
        put("yellow", rings([(0.0, thick * 0.85), (0.06, thick), (long * 0.55, thick * 0.80), (long - 0.05, thin), (long, thin * 0.8)], 8), Matrix.Translation(a) @ q, bevel=0.004, part=p, smooth="round")
        put("dark", rings([(long * 0.38, thick * 0.90), (long * 0.44, thick * 0.88)], 8), Matrix.Translation(a) @ q, part=p)

    side = Vector(((w - e).y, -(w - e).x, 0)).normalized()
    limb(s, e, 0.048, 0.034)
    limb(e, w, 0.037, 0.025)
    for q, r in ((s + Vector((0, 0, 0.05)), 0.056), (e, 0.048), (w, 0.036)):
        put("iron", between(q - side * r * 0.95, q + side * r * 0.95, r, r, 16), part=p, smooth="round")
        put("paint", between(q - side * r * 1.05, q + side * r * 1.05, r * 0.6, r * 0.6, 12), part=p, smooth="round")
    put("steel", between(w, w.lerp(t, 0.55), 0.026, 0.022, 12), part=p, smooth="round")
    put("strip", between(w.lerp(t, 0.55), w.lerp(t, 0.62), 0.024, 0.024, 12), part=p)
    put("steel", between(w.lerp(t, 0.62), t, 0.018, 0.006, 12), part=p, smooth="round")
    put("rubber", cable([s + Vector((0.05, 0.04, 0)), s.lerp(e, 0.5) + Vector((0.09, 0.05, 0)), e + Vector((0.02, 0.05, 0.10)), e.lerp(w, 0.5) + Vector((0, 0, 0.12)), w + Vector((0, 0.02, 0.06))], 0.010, 6, 5), part=p, smooth=True)


def inside(name, bright, deep, strength=1.0):
    """Something soft that light goes through: bright where it is turned to us, deep in colour at its sides and in its folds."""
    m = shining(name, bright, strength)
    nodes, links, node = nodes_of(m)
    face = node("ShaderNodeLayerWeight", 0.45).outputs["Facing"]
    corner = node("ShaderNodeAmbientOcclusion", None, 0.045, samples=8).outputs["AO"]
    cloud = node("ShaderNodeTexNoise", node("ShaderNodeTexCoord").outputs["Object"], None, 40.0, 3).outputs["Fac"]
    side = node("ShaderNodeMapRange", face, 0.05, 0.70, 1.0, 0.0).outputs[0]
    k = node("ShaderNodeMath", node("ShaderNodeMath", side, node("ShaderNodeMapRange", corner, 0.25, 0.85, 0.0, 1.0).outputs[0], operation="MULTIPLY").outputs[0], node("ShaderNodeMapRange", cloud, 0.3, 0.7, 0.55, 1.1).outputs[0], operation="MULTIPLY").outputs[0]
    n = node("ShaderNodeMix", data_type="RGBA")
    links.new(k, n.inputs[0])
    n.inputs[6].default_value, n.inputs[7].default_value = (*deep, 1), (*bright, 1)
    links.new(n.outputs[2], next(x for x in nodes if x.type == "EMISSION").inputs[0])
    return m


def cut():
    """Where she has opened one of them: soft folds, and the ember that still glows between them. It is a thing of its
    own that lies on a back, made for a creature 1 long whose head is at +y: `CUTS` says where on whose."""
    inside("fold amber", (1.0, 0.40, 0.035), (0.30, 0.040, 0.004), 0.80)
    inside("fold rose", (0.72, 0.150, 0.230), (0.160, 0.012, 0.070), 0.55)
    inside("fold violet", (0.36, 0.130, 0.66), (0.070, 0.010, 0.140), 0.62)
    inside("fold deep", (0.30, 0.030, 0.020), (0.060, 0.004, 0.030), 0.6)
    surface("hide", (0.060, 0.034, 0.066), (0.034, 0.019, 0.040), None, 0.1, 0.40, 30, 0.3)
    p = moves("cut", (0, 0, 0))
    long, wide = 0.170, 0.088  # half of it
    n = 40
    luck = random.Random(5)
    ragged = [1 + 0.10 * math.sin(3 * math.tau * i / n + 1) + 0.05 * luck.uniform(-1, 1) for i in range(n)]

    def ring(k, z, rough=1.0):
        return [Vector((wide * k * math.cos(math.tau * i / n) * (1 + (ragged[i] - 1) * rough), long * k * math.sin(math.tau * i / n) * (1 + (ragged[i] - 1) * rough), z)) for i in range(n)]

    def skin(name, sections):
        bm = bmesh.new()
        rows = [[bm.verts.new(q) for q in row] for row in sections]
        for a, b in zip(rows, rows[1:]):
            for i in range(n):
                bm.faces.new((a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]))
        o = picture(name, bm, p)
        o.data.shade_smooth()

    # the hide, that rises to the edge of the cut, and its bright edge
    skin("hide", [ring(1.42, -0.060, 0.4), ring(1.36, -0.010, 0.6), ring(1.22, 0.026), ring(1.09, 0.042), ring(1.04, 0.043)])
    skin("fold amber", [ring(1.04, 0.043), ring(0.99, 0.040), ring(0.95, 0.030)])
    skin("fold rose", [ring(0.95, 0.030), ring(0.88, 0.012), ring(0.80, 0.004)])
    bm = bmesh.new()
    bm.faces.new([bm.verts.new(q) for q in ring(0.84, 0.006)])
    picture("fold deep", bm, p)

    def fold(name, points, thick):
        put(name, cable([Vector(q) for q in points], thick, 10, 5), part=p, smooth=True)

    # folds that lie to and fro, a row of sacks, and threads across
    line = []
    for i in range(13):
        y = -0.125 + 0.0135 * i
        half = 0.62 * wide * math.sqrt(max(0.05, 1 - (y / long) ** 2))
        line.append((0.018 + (half * 0.62 if i % 2 else -half * 0.70), y, 0.020 + 0.006 * math.sin(i * 1.9)))
    fold("fold rose", line, 0.0125)
    fold("fold violet", [(-0.052, -0.070, 0.016), (-0.062, -0.010, 0.022), (-0.054, 0.045, 0.024), (-0.034, 0.092, 0.020), (0.006, 0.128, 0.016)], 0.0150)
    fold("fold violet", [(0.060, -0.040, 0.014), (0.064, 0.020, 0.020), (0.046, 0.075, 0.020), (0.022, 0.110, 0.018)], 0.0120)
    for x, y, z, size, name in ((0.004, 0.066, 0.020, 0.030, "fold amber"), (0.034, 0.045, 0.018, 0.020, "fold amber"), (-0.022, 0.094, 0.016, 0.019, "fold amber"), (-0.030, 0.052, 0.018, 0.017, "fold rose"), (0.020, -0.128, 0.012, 0.018, "fold amber"), (-0.034, -0.105, 0.012, 0.016, "fold violet")):
        put(name, lump((x, y, z), (size, size * 1.2, size * 0.85), detail=(14, 10)), part=p, smooth=True)
    for x, y in ((-0.35, -0.60), (0.55, -0.15), (-0.75, 0.20), (0.50, 0.55), (0.05, 0.84), (0.10, -0.86)):
        a = Vector((x * wide * 1.02, y * long * 1.02, 0.038))
        fold("fold amber", [a, a.lerp(Vector((0, y * long * 0.5, 0.044)), 0.5), Vector((-x * wide * 0.3, y * long * 0.6, 0.026))], 0.0028)
    # what was folded back: plates of its hide, held by small clamps
    for side, y, turn, size in ((-1, -0.078, -8, 0.75), (-1, 0.004, 4, 0.9), (-1, 0.086, 22, 0.7), (1, -0.084, 12, 0.7), (1, -0.004, -3, 0.85), (1, 0.078, -20, 0.75)):
        root = Vector((side * wide * 1.02 * math.sqrt(1 - (y / long) ** 2), y, 0.040))
        m = Matrix.Translation(root) @ Matrix.Rotation(math.radians(turn if side > 0 else 180 + turn), 4, "Z") @ Matrix.Rotation(math.radians(-24), 4, "Y") @ Matrix.Scale(size, 4)
        for z, name in ((0.0, "fold rose"), (-0.006, "hide")):
            shape = [(0, -0.036), (0.030, -0.034), (0.052, -0.012), (0.056, 0.008), (0.036, 0.030), (0, 0.036)]
            bm = bmesh.new()
            top = [bm.verts.new((x, yy, z + 0.10 * x)) for x, yy in shape]
            low = [bm.verts.new((x, yy, z - 0.006 + 0.10 * x)) for x, yy in shape]
            bm.faces.new(top)
            bm.faces.new(low[::-1])
            for i in range(6):
                bm.faces.new((top[i], low[i], low[(i + 1) % 6], top[(i + 1) % 6]))
            put(name, bm, m, bevel=0.002, part=p)
    # (made wide and high, so that it was easy to lay out; what lies on a back is narrow and flat)
    for o in [o for o in bpy.data.objects if o.parent == moving[p]]:
        o.data.transform(Matrix.Diagonal((0.66, 1.0, 0.60, 1.0)))


# On whose back it lies, and how: turned, where, how large, as in `LIES`. It doesn't suit what is flat or made of stones.
CUTS = {
    "skitterer": ((0.947, -0.03, -0.321, 0.0), (-0.03, -0.1, 0.083), 0.62),
    "spore": ((0.998, 0.049, -0.04, 0.0), (-0.05, 0, 0.093), 1),
    "mender": ((0.992, -0.098, -0.077, 0.0), (-0.06, -0.1, 0.173), 0.85),
    "crawler": ((0.956, -0.046, -0.289, 0.0), (-0.07, -0.1, 0.232), 0.95),
    "shellback": ((0.982, 0.044, -0.185, 0.0), (-0.13, -0.05, 0.353), 1.05),
    "brood": ((0.929, 0.105, -0.354, 0.0), (-0.05, -0.2, 0.072), 0.75),
    "burrower": ((0.991, 0.1, -0.092, 0.0), (-0.06, -0.02, 0.189), 0.8),
}


def opened(name, place, thing):
    """Lays the cut on the back of one of the dead, if it can be done with that one."""
    turn, where, size = CUTS.get(name, ((1, 0, 0, 0), (0, 0, -9), 1))
    thing.matrix_world = place @ Matrix.Translation(where) @ Quaternion(turn).to_matrix().to_4x4() @ Matrix.Scale(size, 4)


def small_things():
    """What lies at the edge of the table: her notebook, her tools, tea, and what she means to give back."""
    y, z = LEDGE.y - 0.010, LEDGE.z
    x0 = LEDGE.x
    larger = Matrix.Scale(1.45, 4)
    # the notebook, and a pencil on it
    place = at(x0 + 0.02, y, z, -9) @ larger
    put("leather", box((0.215, 0.150, 0.008), (0, 0, 0.004)), place, bevel=0.002)
    picture("notes", quad(0.205, 0.142, place @ at(0, 0, 0.0095, 0, -90)))
    put("brass", between((0.02, -0.045, 0.0145), (0.10, 0.030, 0.0145), 0.0035, 0.0035, 6), place)
    # the ember she means to give back: on a cloth, in a dish
    place = at(x0 - 0.34, y, z, 6) @ larger
    put("cloth", box((0.20, 0.125, 0.004), (0, 0, 0.002)), place, bevel=0.001)
    put("brass", rings([(0.004, 0.036), (0.008, 0.050), (0.022, 0.060), (0.024, 0.058), (0.012, 0.046), (0.0105, 0.010)], 24), place, smooth="round")
    for px, py, way in ((-0.018, 0.008, (-0.5, 0.2, 0.5)), (0.016, 0.012, (0.4, 0.3, 0.6)), (0.004, -0.020, (0.2, -0.7, 0.5))):
        put("ember", crystal((px, py, 0.016), way, 0.036, 0.011, 6, 0.4), place)
    name = "label give back"
    surface(name, (1, 1, 1), rough=0.8, relief=0, dirt=0.2, picture=paint_label("to give|back").image(name))
    picture(name, quad(0.070, 0.042, place @ at(0.090, -0.040, 0.0235, -8, -28)))
    # on the left a small glass with a skitterer, and her tools
    jar = at(x0 - 0.66, y + 0.03, z)
    put("iron", rings([(0, 0.078), (0.022, 0.078), (0.028, 0.070)], 20), jar, smooth="round")
    put("iron", rings([(0.215, 0.072), (0.222, 0.080), (0.250, 0.080), (0.256, 0.066)], 20), jar, smooth="round")
    put("steel", cable([(-0.035, 0, 0.255), (-0.030, 0, 0.280), (0.030, 0, 0.280), (0.035, 0, 0.255)], 0.005, 6, 4), jar, smooth=True)
    bm = bmesh.new()
    rows = [[bm.verts.new((0.068 * math.cos(a), 0.068 * math.sin(a), h)) for a in [math.radians(-10 + 200 * i / 12) for i in range(13)]] for h in (0.028, 0.215)]
    for i in range(12):
        bm.faces.new((rows[0][i + 1], rows[0][i], rows[1][i], rows[1][i + 1]))
    bm.transform(jar)
    picture("flask green", bm).data.shade_smooth()
    set_down("skitterer", creature("skitterer", None, "walk", 0.4)[0], jar @ at(0, -0.005, 0.075), 0.125, 215, 40)
    jars.append((jar.copy(), 0.070, 0.028, 0.215))
    place = at(x0 + 0.42, y, z, 4) @ larger
    put("steel", box((0.24, 0.115, 0.006), (0, 0, 0.004)), place, bevel=0.002)
    for n, (long, name) in enumerate(((0.17, "steel"), (0.15, "brass"), (0.18, "steel"), (0.13, "paint"))):
        q = place @ at(-0.09 + 0.055 * n, 0, 0.012, 80 + 5 * n)
        put(name, between((-0.05, 0, 0), (0.01, 0, 0), 0.0055, 0.0045, 8), q, smooth="round")
        put("steel", between((0.01, 0, 0), (long * 0.33, 0, 0), 0.003, 0.0012, 6), q)
    # her tea
    place = at(x0 + 0.72, y + 0.010, z, 35) @ larger
    put("cream", rings([(0.0, 0.050), (0.004, 0.062), (0.009, 0.064), (0.010, 0.060), (0.006, 0.040)], 24), place, smooth="round")
    put("enamel", rings([(0.008, 0.026), (0.014, 0.033), (0.050, 0.039), (0.082, 0.040), (0.082, 0.0365), (0.070, 0.036), (0.069, 0.004)], 24), place, smooth="round")
    put("tea", rings([(0.066, 0.0358), (0.0705, 0.0358)], 24), place)
    put("enamel", cable([(0.037, 0, 0.068), (0.062, 0, 0.066), (0.062, 0, 0.034), (0.036, 0, 0.026)], 0.0045, 8, 5), place, smooth=True)


jars = []  # place, radius, from where to where the glass goes


def lights():
    """What lights the room while it is baked."""

    def light(kind, where, watts, colour, size=0.1, to=None, spread=180, high=None):
        data = bpy.data.lights.new("light", kind)
        data.energy, data.color = watts, colour
        if kind == "AREA":
            data.shape, data.size, data.spread = "RECTANGLE" if high else "DISK", size, math.radians(spread)
            if high:
                data.size_y = high
        else:
            data.shadow_soft_size = size
        if kind == "SPOT":
            data.spot_size, data.spot_blend = math.radians(spread), 0.7
        o = bpy.data.objects.new("light", data)
        bpy.context.collection.objects.link(o)
        o.location, o.visible_camera = where, False
        if to:
            o.rotation_euler = (Vector(to) - Vector(where)).to_track_quat("-Z", "Y").to_euler()

    warm, cool, dusk_, ember = (1.0, 0.74, 0.48), (0.55, 0.75, 1.0), (0.72, 0.30, 1.0), (1.0, 0.36, 0.08)
    tints = {"green": (0.30, 1.0, 0.36), "violet": (0.55, 0.22, 1.0), "honey": (1.0, 0.45, 0.10)}
    # daylight through the glass, dusk through the gate
    for y, k in ((-0.1, 0.35), (2.9, 0.7), (5.9, 1.0), (8.3, 0.8)):
        for i in (1, 3, 4):
            light("AREA", (LEFT + (i + 0.5) * (RIGHT - LEFT) / 6, y, HIGH - 0.42), 20 * k, cool, 1.1, (LEFT + (i + 0.5) * (RIGHT - LEFT) / 6, y, 0), 150, 2.4)
    light("AREA", (-2.1, 10.3, 2.0), 115, dusk_, 3.4, (-0.6, 3.0, 1.2), 170, 3.2)
    light("AREA", (-2.1, 10.2, 0.6), 70, (1.0, 0.36, 0.40), 3.4, (-1.5, 5.0, 1.2), 170, 0.7)
    # warm lamps: on what hangs, on the table, on the turret, on the wall
    a = moving["alpha"].location
    light("SPOT", (a.x + 1.7, 1.8, 4.1), 165, warm, 0.10, (a.x, CRANE, 2.45), 50)
    light("SPOT", (a.x - 1.5, 2.6, 1.2), 24, (1.0, 0.50, 0.25), 0.2, (a.x, CRANE, 2.3), 60)
    light("SPOT", (1.5, 1.6, 4.1), 120, warm, 0.10, (0.95, CRANE, 2.9), 46)
    light("AREA", (-0.25, -1.55, 3.0), 34, (1.0, 0.92, 0.80), 0.5, TABLE, 100)
    light("AREA", (-1.6, -0.6, 2.6), 7, (0.55, 0.80, 1.0), 0.5, TABLE, 100)
    light("POINT", (-0.15, -0.55, 1.42), 3.0, ember, 0.25)
    x, y, _ = seen_at(0.455, 0.40, 13.0)
    light("SPOT", (x + 0.8, y - 3.2, 3.6), 60, warm, 0.1, (x, y, 1.2), 50)
    light("POINT", (x, y - 1.1, 1.9), 3, (0.30, 0.70, 1.0), 0.3)
    for x in (0.55, 2.05, 3.3):
        light("POINT", (x, BACK - 0.7, 3.5), 26, ember, 0.15)
    light("SPOT", (1.6, 6.6, 4.2), 90, (0.55, 0.75, 1.0), 0.2, (1.7, BACK, 2.2), 110)
    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        k = (r / 0.42) ** 1.5
        light("POINT", (x, y - 0.05, z0 + (z1 - z0) * 0.22), 7 * k, tints[liquid], r * 0.5)
        light("POINT", (x, y - r * 0.55, z1 - 0.12), 5 * k, tints[liquid], r * 0.4)
        light("POINT", (x - 0.1, y - r - 0.35, z0 + (z1 - z0) * 0.55), 5 * k, tints[liquid], 0.2)
    light("AREA", seen_at(0.575, 0.290, 6.3), 3, (0.3, 0.9, 1.0), 0.3, (0.3, -3, 1.2))
    light("AREA", (-1.7, 0.6, 2.6), 40, cool, 0.6, (-1.9, 0.4, 0.9), 110)
    light("AREA", (2.2, -0.5, 2.6), 40, warm, 0.6, (2.2, -0.4, 0.9), 110)
    light("AREA", (-0.5, 2.4, 2.1), 26, warm, 0.7, (-0.4, 2.7, 0.9), 120)
    # a cold rest of light, so that nothing is quite black
    light("AREA", (1.6, -5.4, 3.4), 30, (0.45, 0.62, 0.95), 1.8, (0, 0, 0.8))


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
# How each of them has to be put on the table so that it lies there on its belly: how it is turned (a quaternion: w, x,
# y, z), where its origin comes to be (to its right, ahead, up), both in the measure of `bench`, and how much larger
# or smaller than 1 long it is shown. (These are Blender's axes. In the game's: x, z, -y, for both.)
LIES = {
    "swarmling": ((0.094, 0.301, -0.944, -0.102), (0.092, -0.104, 0.185), 0.85),
    "shard": ((0.668, 0.285, -0.62, -0.298), (0.103, -0.016, 0.152), 0.75),
    "skitterer": ((0.157, -0.956, -0.244, -0.04), (-0.086, 0.102, 0.159), 0.95),
    "spore": ((0.695, -0.049, -0.122, -0.707), (0.022, 0.187, -0.166), 0.85),
    "mender": ((0.982, 0.0, -0.189, 0.0), (0.085, -0.166, -0.056), 1.05),
    "crawler": ((0.164, 0.197, -0.95, -0.176), (0.127, -0.025, 0.296), 1.05),
    "wraith": ((0.898, 0.067, 0.033, -0.434), (-0.158, 0.139, 0.022), 0.85),
    "husk": ((0.164, 0.197, -0.95, -0.176), (0.119, -0.018, 0.256), 0.95),
    "geode": ((0.887, 0.157, -0.428, -0.076), (0.087, 0.031, -0.033), 0.75),
    "magmite": ((0.994, 0.072, -0.08, 0.002), (0.031, -0.081, 0.0), 0.82),
    "warden": ((0.862, 0.443, -0.22, 0.113), (0.017, -0.016, -0.015), 0.7),
    "shellback": ((0.099, 0.124, -0.987, -0.012), (0.153, 0.045, 0.413), 0.86),
    "manta": ((0.936, -0.027, -0.075, 0.342), (0.038, -0.086, -0.044), 1.0),
    "brood": ((0.982, 0.071, -0.174, -0.006), (0.054, -0.033, -0.066), 1.25),
    "siphon": ((0.044, -0.955, -0.223, 0.189), (0.021, -0.112, 0.197), 1.1),
    "burrower": ((0.921, 0.096, -0.371, 0.069), (0.125, -0.115, -0.077), 1.15),
    "queen": ((0.974, 0.007, -0.151, -0.169), (-0.043, 0.12, -0.056), 1.05),
    "titan": ((0.952, 0.024, -0.305, -0.008), (0.07, -0.035, -0.058), 0.82),
    "hulk": ((0.952, 0.024, -0.305, -0.008), (0.071, -0.038, -0.069), 0.8),
    "hollow": ((0.982, 0.079, -0.169, -0.014), (0.047, 0.015, -0.149), 0.8),
}


def lying(name, place):
    """One of the dead as the game lays it on the table: at the end of `death`, 1 long before the scale of `bench`."""
    mesh, _ = creature(name, None, "death", 1.0)
    for m in mesh.materials:
        m.node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 0.8
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    turn, where, size = LIES.get(name, ((1, 0, 0, 0), (0, 0, 0), 1))
    o.matrix_world = place @ Matrix.Translation(where) @ Quaternion(turn).to_matrix().to_4x4() @ Matrix.Scale(size / LENGTH[name], 4)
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
    for known in (moving, stuff, flasks, jars):
        known.clear()
    materials()
    hall()
    cranes()
    tanks()
    guns_and_tables()
    table()
    robot()
    small_things()
    cut()
    opened("crawler", ON_TABLE, moving["cut"])
    lights()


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
}


def paint_effects():
    """Everything one can see through lies on one sheet: white, and coloured by the corners it hangs on."""
    rgb, a = np.ones((FX // 4, FX, 3), np.float32), np.zeros((FX // 4, FX), np.float32)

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
    a[where] = np.clip(0.02 + 0.52 * side**9 + shine * np.clip(np.minimum(v, 1 - v) * 9, 0, 1) * (0.75 + 0.25 * np.cos(v * 9)), 0, 1)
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

    i = bpy.data.images.new("effects", FX, FX // 4, alpha=True)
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
        self.faces.append((range(start, start + len(corners)), [((x0 + (x1 - x0) * u) / FX, 1 - (y1 + (y0 - y1) * v) / (FX // 4)) for u, v in uvs], colours))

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


def shade():
    """The shade of whatever lies on the table: dark as far as a body reaches, and a soft edge that is seen around it."""
    v = Veil("shade")
    rows = ((0.0, 0.88), (0.62, 0.86), (0.76, 0.62), (0.88, 0.24), (1.0, 0.0))  # how far out, how dark
    n = 20
    for (r0, dark0), (r1, dark1) in zip(rows, rows[1:]):
        for i in range(n):
            a, b = (2 * math.pi * k / n for k in (i, i + 1))
            corners = [(0.40 * r * math.cos(t), 0.60 * r * math.sin(t), 0.0) for r, t in ((r0, a), (r1, a), (r1, b), (r0, b))]
            colours = [(0.012, 0.007, 0.014, d) for d in (dark0, dark1, dark1, dark0)]
            v.face(corners[1:] if r0 == 0 else corners, [(0, 0)] * (3 if r0 == 0 else 4), colours[1:] if r0 == 0 else colours, ON_TABLE)
    return v.done()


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
    tints = {"green": (0.78, 1.0, 0.80, 1.0), "violet": (0.90, 0.80, 1.0, 1.0), "honey": (1.0, 0.86, 0.62, 1.0)}
    glows = {"green": (0.25, 1.0, 0.35), "violet": (0.50, 0.24, 1.0), "honey": (1.0, 0.45, 0.10)}

    def towards_us(x, y):
        return math.degrees(math.atan2(EYE.x - x, y - EYE.y))

    for name, ((x, y), r, z0, z1, liquid) in TANKS.items():
        v = Veil(f"glass_{name}")
        glass(v, at(x, y, 0, towards_us(x, y)), r, z0, z1, tints[liquid], 14)
        # light that hangs in the air before it
        v.card(r * 4.2, (z1 - z0) * 1.5, at(x, y - r - 0.04, (z0 + z1) / 2, towards_us(x, y)), (*glows[liquid], 0.045))
        v.done()
    v = Veil("glass_small")
    for place, r, h, neck in flasks:
        p = place.translation
        turn = at(p.x, p.y, p.z, towards_us(p.x, p.y))
        for z0, z1, a, b in ((0.0, 0.5 * h, 1.0, 1.0), (0.5 * h, 0.66 * h, 1.0, neck), (0.66 * h, h, neck, neck)):
            for i in range(6):
                q = [math.radians(-172 + 164 * k / 6) for k in (i, i + 1)]
                u = [0.5 + 0.5 * math.cos(k) for k in q]
                v.face([(r * a * math.cos(q[0]), r * a * math.sin(q[0]), z0), (r * a * math.cos(q[1]), r * a * math.sin(q[1]), z0), (r * b * math.cos(q[1]), r * b * math.sin(q[1]), z1), (r * b * math.cos(q[0]), r * b * math.sin(q[0]), z1)], [(u[0], 0), (u[1], 0), (u[1], 1), (u[0], 1)], (0.86, 0.96, 1.0, 0.9), turn, "glass")
    for place, r, z0, z1 in jars:
        p = place.translation
        glass(v, at(p.x, p.y, p.z, towards_us(p.x, p.y)), r, z0, z1, (0.86, 1.0, 0.88, 1.0), 8)
        v.card(r * 3.6, 0.34, at(p.x, p.y - r - 0.01, p.z + 0.12), (0.25, 1.0, 0.35, 0.22))
    v.done()
    v = Veil("halos")
    for x in (0.55, 2.05, 3.3):
        v.card(1.1, 1.4, at(x, BACK - 0.42, 3.55), (1.0, 0.45, 0.10, 0.34))
    x, y, _ = seen_at(0.455, 0.40, 13.0)
    v.card(2.6, 2.6, at(x, y - 1.3, 2.1), (0.25, 0.70, 1.0, 0.20))
    m = seen_at(0.575, 0.290, 6.35)
    v.card(0.80, 0.62, at(*m), (0.20, 0.80, 1.0, 0.20))
    v.done()
    # the evening that falls in through the gate, and the day through the roof
    v = Veil("shafts")
    for x, wide, aside, thick in ((-3.0, 1.5, 0.9, 0.10), (-1.9, 1.7, 1.2, 0.12), (-0.9, 1.1, 1.3, 0.09)):
        a, b = Vector((x, 9.2, 3.6)), Vector((x + aside, 4.4, 0.4))
        v.face([(b.x - wide * 0.9, b.y, b.z), (b.x + wide * 0.9, b.y, b.z), (a.x + wide / 2, a.y, a.z), (a.x - wide / 2, a.y, a.z)], [(0, 0), (1, 0), (1, 1), (0, 1)], (0.70, 0.36, 1.0, thick), None, "mist")
    for x, y, wide, thick in ((0.25, 5.9, 1.7, 0.16), (1.6, 5.9, 1.7, 0.18), (1.6, 2.9, 1.5, 0.13)):
        v.face([(x - wide * 0.8, y - 0.9, 0.6), (x + wide * 0.8, y - 0.9, 0.6), (x + wide / 2, y, HIGH), (x - wide / 2, y, HIGH)], [(0, 0), (1, 0), (1, 1), (0, 1)], (0.60, 0.80, 1.0, thick), None, "mist")
    v.done()
    bubbles()
    # the light with which the arm cuts: fine, and it goes as deep as whatever lies there lets it
    v = Veil("arm_light", "arm")
    t = ARM[3] - ARM[0]
    for wide, thick, colour in ((0.006, 1.0, (0.92, 1.0, 1.0)), (0.022, 0.22, (0.35, 0.90, 1.0))):
        for k in (0, 90):
            q = Matrix.Translation(t) @ Matrix.Rotation(math.radians(k), 4, "Z")
            v.face([(-wide / 2, 0, -0.90), (wide / 2, 0, -0.90), (wide / 2, 0, 0), (-wide / 2, 0, 0)], [(0, 0)] * 4, [(*colour, thick * 0.9)] * 2 + [(*colour, thick * 0.6)] * 2, q)
    v.card(0.22, 0.22, Matrix.Translation(t + Vector((0, -0.03, 0))), (0.45, 0.95, 1.0, 0.80))
    v.done()
    shade()
    # the light that comes out of the cut
    v = Veil("cut_light", "cut")
    v.card(0.42, 0.56, Matrix.Translation((0, 0, 0.055)) @ Matrix.Rotation(math.radians(-90), 4, "X"), (1.0, 0.42, 0.10, 0.34))
    v.done()
    # steam: over the tea, from the pipes, over the floor
    for n in range(2):
        p = moves(f"steam_{n}", (LEDGE.x + 0.72 + 0.006 * n, LEDGE.y, LEDGE.z + 0.12))
        v = Veil(p, p)
        v.card(0.085, 0.22, at(0, 0, 0.11), (0.85, 0.95, 0.95, 0.20), "mist")
        v.done()
    for n, (x, y, z, wide, high, thick) in enumerate(((-0.9, 6.4, 0.9, 3.4, 1.5, 0.17), (1.5, 7.6, 1.1, 3.0, 1.7, 0.16), (-2.6, 1.6, 0.45, 2.6, 0.9, 0.14))):
        p = moves(f"fog_{n}", (x, y, z))
        v = Veil(p, p)
        v.card(wide, high, Matrix(), (0.34, 0.26, 0.60, thick))
        v.card(wide * 0.7, high * 0.7, at(0.4, -0.05, 0.25), (0.34, 0.36, 0.62, thick))
        v.done()
    # the air between what hangs there and the table
    v = Veil("air")
    for u, vv, deep, wide, high, thick in ((0.24, 0.24, 8.6, 3.0, 2.3, 0.30), (0.40, 0.30, 7.6, 2.8, 1.5, 0.20), (0.62, 0.20, 8.9, 2.2, 1.9, 0.18)):
        v.card(wide, high, at(*seen_at(u, vv, deep)), (0.085, 0.060, 0.190, thick * 1.5))
    v.done()
    # sparks of ember that drift in from outside
    for n in range(6):
        p = moves(f"spark_{n}", (-1.5, 8, 2))
        v = Veil(p, p)
        for k in range(4):
            s = chance.uniform(0.020, 0.045)
            q = at(chance.uniform(-0.7, 0.7), chance.uniform(-0.3, 0.3), chance.uniform(-0.6, 0.6))
            v.card(s * 3.4, s * 3.4, q, (1.0, 0.32, 0.05, 0.55))
            v.card(s, s, q @ at(0, -0.01, 0), (1.0, 0.75, 0.35, 1.0))
        v.done()
    # it still runs from the table, a drop now and then
    for n, x in enumerate((-0.42, 0.40)):
        p = moves(f"drop_{n}", DECK @ Vector((x, -0.53, -0.03)))
        v = Veil(p, p)
        v.card(0.055, 0.055, Matrix(), (1.0, 0.40, 0.05, 0.55))
        v.card(0.018, 0.030, at(0, -0.004, 0), (1.0, 0.75, 0.28, 1.0))
        v.done()


def bubbles():
    for name, count in BUBBLES.items():
        (x, y), r, z0, z1, liquid = TANKS[name]
        for n in range(count):
            p = moves(f"bubbles_{name}_{n}", (x, y, z0))
            v = Veil(p, p)
            for k in range(5):
                size = chance.uniform(0.016, 0.044) * r / 0.3
                v.card(size, size, at(chance.uniform(-0.62, 0.62) * r, chance.uniform(-0.7, -0.3) * r, chance.uniform(0, 0.16) * r / 0.2), {"green": (0.80, 1.0, 0.80, 0.85), "violet": (0.90, 0.75, 1.0, 0.85), "honey": (1.0, 0.85, 0.55, 0.85)}[liquid], "bubble")
            v.done()


BUBBLES = {"geode": 6, "siphon": 3, "young": 3, "spore": 3}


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


def animate():
    turn = 2 * math.pi

    def sway(name, rounds, *swings):
        """Swings of an angle about an axis, each at its own time; all of them come back at the end."""
        steps = 12 * rounds
        keys = []
        for i in range(steps + 1):
            q = Quaternion()
            for axis, angle, late in swings:
                q = Quaternion(axis, math.radians(angle) * math.sin(turn * i * rounds / steps + late)) @ q
            keys.append((LOOP * i // steps, q))
        track(name, "rotation_quaternion", keys)

    sway("alpha", 2, ((0, 0, 1), 2.6, 0.0), ((1, 0, 0), 0.7, 1.0), ((0, 1, 0), 0.5, 2.0))
    sway("arm_0", 3, ((0, 0, 1), 5.0, 0.4), ((0, 1, 0), 0.8, 1.0))
    sway("arm_1", 2, ((0, 0, 1), 6.0, 2.4), ((0, 1, 0), 0.7, 0.0))
    sway("small", 3, ((0, 0, 1), 7.0, 1.4), ((1, 0, 0), 0.8, 0.5))
    track("arm", "rotation_quaternion", [(f, Quaternion((0, 0, 1), math.radians(a))) for f, a in ((0, -9), (40, -9), (110, 4), (150, 4), (215, 14), (280, 14), (345, 0), (375, 0), (445, -9), (LOOP, -9))])
    for name, rounds, angle, bob in (("geode", 1, 0.24, 0.030), ("siphon", 1, 0.26, 0.030), ("young", 2, 0.22, 0.014), ("spore", 1, 0.25, 0.03), ("shard", 1, 0.25, 0.03)):
        name = f"float_{name}"
        home, steps = moving[name].location.copy(), 12 * rounds
        track(name, "location", [(LOOP * i // steps, home + Vector((0, 0, bob * math.sin(turn * i * rounds / steps)))) for i in range(steps + 1)])
        track(name, "rotation_quaternion", [(LOOP * i // steps, Quaternion((0, 0, 1), angle * math.sin(turn * i * rounds / steps + 0.9)) @ Quaternion((0, 1, 0), 0.05 * math.sin(turn * i * rounds / steps))) for i in range(steps + 1)])
    for name, count in BUBBLES.items():
        (x, yy), r, z0, z1, _ = TANKS[name]
        for n in range(count):
            rises(f"bubbles_{name}_{n}", (x, yy, z0 + 0.01), z1 - z0 - 0.05 - 0.16 * r / 0.2, LOOP * n // count + 17, 230 - 12 * n, 0.05 * r)
    for n in range(2):
        rises(f"steam_{n}", moving[f"steam_{n}"].location.copy(), 0.07, 40 + n * LOOP // 2, 220, 0.006)
        rises(f"drop_{n}", moving[f"drop_{n}"].location.copy(), -0.55, 90 + 210 * n, 26)
    for n, wide in enumerate((0.35, -0.30, 0.25)):
        home = moving[f"fog_{n}"].location.copy()
        track(f"fog_{n}", "location", [(LOOP * i // 8, home + Vector((wide * math.sin(turn * i / 8), 0, 0.05 * math.cos(turn * i / 8)))) for i in range(9)])
    for n in range(6):
        rises(f"spark_{n}", (-3.2 + 0.55 * n, 7.6 - 0.5 * (n % 3), 0.7 + 0.2 * (n % 2)), 1.9, n * LOOP // 6, 380, 0.22)
    # one animation of all of them
    for name, o in moving.items():
        if not o.animation_data:
            continue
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
    "outside": 0.95, "green": 0.16, "violet": 0.16, "honey": 0.16, "flask": 0.4, "floor": 0.30, "wall": 0.50, "panel": 0.55, "top": 0.45, "dark": 0.45, "rubber": 0.35, "slab": 0.85, "screen": 1.25,
    "label": 1.7, "notes": 1.4, "ember": 1.0, "brass": 0.9, "navy": 0.5, "paint": 0.6, "yellow": 0.6, "enamel": 1.0, "cream": 0.8, "wood": 0.75, "steel": 0.65, "iron": 0.5, "strip": 0.25, "lampy": 0.25,
    "amber": 0.25, "sky": 0.15, "baked": 0.95, "flesh": 0.7, "horn": 0.7, "mane": 0.5, "rope": 0.5,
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


def trim(o):
    """Takes away the back of what moves only a little, and says how fine the rest should be."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    fine = bm.faces.layers.float.new("fine")
    detail = [next((k for name, k in DETAIL.items() if m.name.startswith(name)), 0.6) for m in o.data.materials]
    world, gone = o.matrix_world, []
    for f in bm.faces:
        p, normal = world @ f.calc_center_median(), world.to_3x3() @ f.normal
        if o["part"] != "cut" and max(normal.dot((eye - p).normalized()) for eye in (EYE, NEAR)) < -0.36:
            gone.append(f)
        else:
            f[fine] = max(25.0, seen(EYE, DOWN, p, (EYE - p).normalized()), 0.6 * seen(NEAR, NEAR_DOWN, p, (NEAR - p).normalized())) * detail[f.material_index] * 0.8
    n = len(bm.faces)
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    print(f"{o.name}: {len(gone)} of {n} faces are never seen")
    bm.to_mesh(o.data)
    bm.free()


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
    (Vector((-0.25, -5.20, 2.25)), (1.0, 0.86, 0.72), 72),
    (Vector((-0.55, -1.45, 2.25)), (1.0, 0.92, 0.82), 120),
    (Vector((1.30, -2.85, 1.95)), (0.36, 1.0, 0.46), 44),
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
    build()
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
            if a.name != "colour":  # (of what alphas wear)
                o.data.color_attributes.remove(a)
    parts = {}
    for o in solid:
        parts.setdefault(o["part"], []).append(o)
    still = joined(parts.pop(""), "room_0")
    others = [joined(group, f"{name}_solid") for name, group in parts.items()]
    print("built:", triangles([still, *others]), "triangles, and", triangles(veils), "of what one can see through")
    cull(still, others)
    for o in others:
        trim(o)
    for o in veils:
        o.hide_render = True
    sheets = bake_room([still, *others], 96 if wanted("draft") else SAMPLES)
    meshes = [bpy.data.objects["room_0"], *others, bpy.data.objects["room_1"]]
    made = [developed(n, a) for n, a in enumerate(sheets)]
    for o in meshes:
        o.data.materials.clear()
        o.data.materials.append(made[1] if o.name == "room_1" else made[0])
        o.data.uv_layers.remove(o.data.uv_layers["UVMap"])
        for name in ("fine", "sheet", "colour"):
            if name in o.data.attributes:
                o.data.attributes.remove(o.data.attributes[name])
    for o in veils:
        o.hide_render = False
    for o in [o for o in bpy.data.objects if o.type in ("LIGHT", "CAMERA")]:
        bpy.data.objects.remove(o)
    animate()
    root = pivot("room")
    moving["cut"].matrix_world = ROUND @ moving["cut"].matrix_world
    for o in [o for o in bpy.data.objects if o.parent is None and o not in (root, moving["cut"])]:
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
        opened(name, room["bench"].matrix_world, room["cut"])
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
