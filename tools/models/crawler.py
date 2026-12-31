"""The crawler: a low, six-legged thing that glows between its plates with the ember it has eaten.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/crawler.py

One skin on a skeleton, with a `walk` that repeats and a `death`.
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(4)
SPINE = [(0, 0.190, 0.150), (0, 0.105, 0.180), (0, 0.000, 0.182), (0, -0.090, 0.196), (0, -0.200, 0.205), (0, -0.300, 0.172), (0, -0.365, 0.130)]
THICK = [0.052, 0.086, 0.074, 0.094, 0.112, 0.070, 0.012]


def leg(side, y, swing, lift):
    """Hip, knee, ankle and toe of a leg."""
    way = Matrix.Translation((side * 0.060, y, 0.150)) @ Matrix.Rotation(side * swing, 4, "Z")
    points = [(0, 0, 0), (0.150, 0, 0.082 + lift), (0.215, 0, -0.050), (0.272, 0, -0.150)]
    return [way @ Vector((side * a, b, c)) for a, b, c in points]


LEGS = [leg(s, y, w, h) for s in (1, -1) for y, w, h in ((0.105, 0.72, 0.004), (0.015, 0.05, 0.012), (-0.060, -0.62, 0.022))]


def plate(y, z, width, height, length, tip, seed):
    """A plate of shell that has grown: thick, uneven, ragged behind."""
    bm = bmesh.new()
    across, along = 60, 26
    turn = Matrix.Translation((0, y, z)) @ Matrix.Rotation(math.radians(tip), 4, "X")
    lean = chance.uniform(-0.12, 0.12)
    grid = []
    for depth in (0, 0.020):
        rows = []
        for j in range(along + 1):
            v = j / along
            row = []
            for i in range(across + 1):
                u = i / across * 2 - 1
                a = u * math.radians(88)
                p = Vector((u * 2.2, v * 1.3, seed * 5.1))
                size = 0.84 + 0.16 * math.sin(min(1, v / 0.7) * math.pi / 2) + 0.05 * v * v
                size += 0.07 * v * fold(a - lean, 0.26) + 0.05 * noise.noise(p * 1.7)
                # it thins out towards all its edges
                thin = min(1, (1 - abs(u)) * 7) * min(1, (1 - v) * 5 + 0.25)
                size -= depth * (0.35 + 0.65 * thin) / max(width, height)
                back = 0.030 * v**2 * (noise.noise(p * 3.3) + 0.9 * fold(a - lean, 0.35) - 0.8 * abs(u) ** 3)
                row.append(bm.verts.new(turn @ Vector((width * math.sin(a) * size, length * (0.5 - v) - back, height * math.cos(a) * size))))
            rows.append(row)
        grid.append(rows)
    top, under = grid
    for j in range(along):
        for i in range(across):
            bm.faces.new((top[j][i], top[j][i + 1], top[j + 1][i + 1], top[j + 1][i]))
            bm.faces.new((under[j][i], under[j + 1][i], under[j + 1][i + 1], under[j][i + 1]))
    rim = [(j, 0) for j in range(along)] + [(along, i) for i in range(across)] + [(j, across) for j in range(along, 0, -1)] + [(0, i) for i in range(across, 0, -1)]
    for (a, b), (c, d) in zip(rim, rim[1:] + rim[:1]):
        bm.faces.new((top[a][b], top[c][d], under[c][d], under[a][b]))
    return bm


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a soft body, pinched at the waist and heavy behind
    torso = cable(SPINE, THICK, 36, 14)
    torso.transform(Matrix.Diagonal((1.06, 1, 1, 1)))
    put("body", "flesh", torso)
    for y, z, w, h, l, tip, seed in (
        (0.110, 0.158, 0.118, 0.116, 0.150, 9, 1),
        (0.022, 0.160, 0.116, 0.112, 0.105, 2, 2),
        (-0.068, 0.166, 0.128, 0.128, 0.115, -2, 3),
        (-0.165, 0.172, 0.142, 0.148, 0.145, -4, 4),
        (-0.268, 0.160, 0.122, 0.128, 0.150, -14, 5),
    ):
        put("body", "shell", plate(y, z, w, h, l, tip, seed))
    # a few crooked spines along the back, none alike
    for y, z, long, lean in ((0.060, 0.286, 0.040, 0.010), (-0.020, 0.284, 0.052, -0.012), (-0.108, 0.302, 0.074, 0.008), (-0.190, 0.318, 0.062, -0.014), (-0.268, 0.274, 0.046, 0.010)):
        put("body", "horn", cable([(lean * 0.3, y, z - 0.022), (lean, y - long * 0.30, z + long * 0.45), (lean * 2.2, y - long * 0.95, z + long * 0.75)], [0.017, 0.010, 0.0022], 14, 8))
    # swellings under the skin
    for _ in range(16):
        y = chance.uniform(-0.28, 0.12)
        s = chance.choice((-1, 1))
        put("body", "flesh", lump((s * (0.082 - 0.05 * max(0, -y - 0.2)), y, chance.uniform(0.105, 0.145)), (chance.uniform(0.014, 0.026),) * 3))

    # the head hangs low, wider than it is high
    put("head", "flesh", lump((0, 0.225, 0.138), (0.066, 0.072, 0.046)))
    put("head", "shell", lump((0, 0.215, 0.158), (0.072, 0.078, 0.040)))
    put("head", "shell", cable([(0, 0.165, 0.190), (0.004, 0.225, 0.202), (0, 0.285, 0.166)], [0.020, 0.024, 0.010], 18, 8))
    for s in (-1, 1):
        put("head", "shell", cable([(s * 0.030, 0.185, 0.186), (s * 0.060, 0.235, 0.182), (s * 0.050, 0.285, 0.158)], [0.014, 0.017, 0.008], 14, 8))
        put("head", "horn", cable([(s * 0.052, 0.190, 0.178), (s * 0.092, 0.170, 0.205), (s * 0.112, 0.120 + s * 0.008, 0.226)], [0.017, 0.012, 0.002], 14, 8))
        for x, y, z, r in ((0.040, 0.232, 0.196, 0.0150), (0.058, 0.212, 0.184, 0.0110), (0.054, 0.266, 0.150, 0.0135), (0.034, 0.284, 0.148, 0.0100), (0.066, 0.246, 0.140, 0.0085), (0.046, 0.276, 0.132, 0.0070)):
            put("head", "orange", lump((s * x, y, z), (r, r, r)))
        n = 0 if s > 0 else 1
        put(f"jaw_{n}", "flesh", cable([(s * 0.040, 0.225, 0.118), (s * 0.066, 0.272, 0.104), (s * 0.058, 0.312, 0.096)], [0.020, 0.019, 0.013], 16, 8))
        put(f"jaw_{n}", "horn", cable([(s * 0.062, 0.290, 0.100), (s * 0.062, 0.350, 0.094), (s * 0.010, 0.395, 0.088)], [0.015, 0.013, 0.003], 14, 8))
        put(f"jaw_{n}", "horn", cable([(s * 0.052, 0.305, 0.096), (s * 0.026, 0.316, 0.090), (s * 0.012, 0.314, 0.086)], [0.008, 0.005, 0.0016], 10, 6))

    for i, (hip, knee, ankle, toe) in enumerate(LEGS):
        out = (knee - hip).normalized()
        up = Vector((0, 0, 1))
        bend = lambda: Vector((chance.uniform(-1, 1), chance.uniform(-1, 1), chance.uniform(-1, 1))) * 0.006
        put(f"thigh_{i}", "flesh", lump(hip + out * 0.012, (0.040, 0.034, 0.034)))
        put(f"thigh_{i}", "flesh", cable([hip, hip.lerp(knee, 0.45) + up * 0.012 + bend(), knee], [0.026, 0.025, 0.016], 18, 10))
        put(f"thigh_{i}", "shell", cable([hip.lerp(knee, 0.22) + up * 0.010, hip.lerp(knee, 0.55) + up * 0.020 + bend(), knee + up * 0.004], [0.018, 0.025, 0.014], 18, 10))
        put(f"shin_{i}", "shell", cable([knee, knee.lerp(ankle, 0.40) + out * 0.014 + bend(), ankle, toe], [0.0165, 0.023, 0.0125, 0.0035], 16, 10))
        put(f"shin_{i}", "horn", cable([ankle.lerp(toe, 0.35), ankle.lerp(toe, 0.75), toe], [0.0105, 0.0085, 0.0025], 12, 6))
        put(f"thigh_{i}", "horn", cable([knee - out * 0.008, knee + up * 0.022 + out * 0.004, knee + up * 0.046 - out * 0.006], [0.012, 0.008, 0.0018], 10, 6))
    return lumps


bones = {
    "chest": ((0, -0.010, 0.170), (0, 0.140, 0.170), None),
    "belly": ((0, -0.010, 0.170), (0, -0.330, 0.170), "chest"),
    "head": ((0, 0.150, 0.155), (0, 0.300, 0.145), "chest"),
    "jaw_0": ((0.040, 0.225, 0.118), (0.040, 0.350, 0.092), "head"),
    "jaw_1": ((-0.040, 0.225, 0.118), (-0.040, 0.350, 0.092), "head"),
}
for i, (hip, knee, ankle, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "chest")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    if part == "body":
        back = smooth_step(0.02, -0.11, p.y)
        return {"chest": 1 - back, "belly": back}
    return {part: 1.0}


def ember(part, stuff, p):
    """The skin glows where it shows between the plates, and faintly at the throat."""
    if stuff == "orange":
        return 1.0
    blotch = max(0.0, 0.25 + noise.noise(p * 26) + 0.5 * noise.noise(p * 60))
    if part == "body" and stuff == "flesh":
        return smooth_step(0.155, 0.205, p.z) * smooth_step(-0.33, -0.24, p.y) * (0.05 + 0.55 * blotch) * (0.45 + 0.55 * smooth_step(-0.12, 0.0, p.y))
    if part == "head" and stuff == "flesh":
        return 0.7 * blotch * smooth_step(0.268, 0.290, p.y) * smooth_step(0.030, 0.008, abs(p.x))
    return 0.0


STRIDE = 0.42


def body(t):
    turn = 2 * math.pi
    pose = {
        "chest": (turned((0, 1, 0), 0.035 * math.sin(turn * t)) @ turned((0, 0, 1), 0.045 * math.sin(turn * t)), (0, 0, 0.007 * math.sin(2 * turn * t))),
        "belly": (turned((0, 0, 1), -0.13 * math.sin(turn * t - 0.7)) @ turned((1, 0, 0), 0.05 * math.sin(2 * turn * t - 0.6)), (0, 0, 0)),
        "head": (turned((0, 0, 1), -0.11 * math.sin(turn * t + 0.5)) @ turned((1, 0, 0), 0.07 * math.sin(2 * turn * t + 0.8)), (0, 0, 0)),
    }
    for n, s in ((0, 1), (1, -1)):
        pose[f"jaw_{n}"] = (turned((0, 0, 1), -s * (0.10 + 0.16 * math.sin(turn * t + 1.0))), (0, 0, 0))
    return pose


def walk(t):
    """Three feet on the ground at any time: front and back of one side with the middle of the other."""
    pose = body(t)
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0 if i in (0, 2, 4) else 0.5) + (i % 3) * 0.04
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.135))
    return pose


def death(t):
    """It rears up, is thrown on its back, and its legs fold in."""
    rear = math.sin(math.pi * min(1, t / 0.45))
    pose = body(0)
    pose["chest"] = (turned((1, 0, 0), 0.45 * rear), (0, 0, 0.05 * rear))
    pose["head"] = (turned((1, 0, 0), 0.5 * rear), (0, 0, 0))
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe + Vector((0, 0, (0.16 if i % 3 == 0 else 0.02) * rear)))
    over = smooth_step(0.22, 0.68, t)
    twitch = 0.25 * math.sin(t * 34) * smooth_step(0.4, 0.6, t) * (1 - smooth_step(0.75, 0.97, t))
    end = {
        "chest": (turned((0, 0, 1), 0.35) @ turned((0, 1, 0), 2.75), (0.03, 0, 0.005)),
        "belly": (turned((1, 0, 0), -0.30) @ turned((0, 0, 1), 0.25), (0, 0, 0)),
        "head": (turned((1, 0, 0), 0.35) @ turned((0, 0, 1), -0.35), (0, 0, 0)),
        "jaw_0": (turned((0, 0, 1), -0.5), (0, 0, 0)),
        "jaw_1": (turned((0, 0, 1), 0.4), (0, 0, 0)),
    }
    for i in range(6):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", -0.35 - 0.12 * (i % 3) + twitch, 1.05 + 0.2 * (i % 2) - twitch)
    pose = blend(pose, end, lambda bone: smooth_step(0.35, 0.92, t) if "_" in bone else over)
    turn, shift, size = pose["chest"]
    pose["chest"] = (turn, shift + Vector((0, 0, 0.13 * math.sin(math.pi * over))), size)
    return pose


make_creature("crawler", build, bones, weigh, ember, walk, death, budget=2400, height=0.15, distance=1.75, walk_frames=16, death_frames=20, tones={"horn": ((0.52, 0.38, 0.31), (0.26, 0.16, 0.14))})
