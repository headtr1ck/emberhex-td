"""The manta: broad armoured wings swept back, a barbed tail; it flies fast and straight.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/manta.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(13)
Z = 0.90
SPAN = 0.50


def front(x):
    """Where the front edge of the wing is, x from the middle."""
    x = abs(x) / SPAN
    return 0.27 - 0.10 * smooth_step(0.0, 0.35, x) - 0.42 * x**1.7


def back(x):
    x = abs(x) / SPAN
    return -0.21 + 0.13 * math.sin(math.pi * min(1, x * 1.15)) - 0.14 * x**3


def bend(x):
    x = abs(x) / SPAN
    return 0.055 * math.sin(math.pi * 0.62 * x) - 0.02 * x


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # the wing: one skin from tip to tip
    def skin(u, v):
        x = u * SPAN
        a, b = front(x), back(x)
        return Vector((x, a + (b - a) * v, Z + bend(x) + 0.030 * math.sin(math.pi * min(1, v * 1.3)) * (1 - abs(u))))
    put("wing", "flesh", grown(skin, 120, 40, 0.026))
    # plates on it, each lying over the next one outwards
    for s in (-1, 1):
        for n, (a, b) in enumerate(((0.02, 0.36), (0.30, 0.60), (0.54, 0.80), (0.75, 1.0))):
            def shape(u, v, s=s, n=n, a=a, b=b):
                w = (u + 1) / 2
                x = (a + (b - a) * w) * SPAN
                p = Vector((x * 9, v * 2.2, n * 3 + s * 7))
                f, k = front(x) + 0.012, back(x)
                k = f + (k - f) * (0.86 - 0.30 * w + 0.16 * noise.noise(p * 1.4))
                return Vector((s * x, f + (k - f) * v - 0.02 * w * v, Z + bend(x) + 0.012 + 0.030 * math.sin(math.pi * min(1, v * 1.3)) * (1 - x / SPAN) + 0.022 * w + 0.010 * noise.noise(p)))
            put("wing", "shell", grown(shape, 40, 30, 0.020))
        # the front edge is a horny blade
        edge = [Vector((s * x * SPAN, front(x * SPAN) + 0.010, Z + bend(x * SPAN) + 0.004)) for x in (0.16, 0.35, 0.55, 0.75, 0.90, 1.0)]
        edge.append(edge[-1] + Vector((s * 0.015, -0.070, 0.010)))
        put("wing", "horn", cable(edge, [0.018, 0.019, 0.017, 0.014, 0.011, 0.008, 0.004], 14, 8))
        # horns that lead the way, and eyes beside them
        put("head", "shell", cable([(s * 0.055, 0.215, Z), (s * 0.085, 0.300, Z - 0.004), (s * 0.058, 0.385, Z - 0.022)], [0.030, 0.021, 0.006], 16, 10))
        put("head", "orange", lump((s * 0.060, 0.262, Z + 0.030), (0.016, 0.024, 0.012), -s * 0.3))
    # the body, a ridge between the wings
    put("body", "flesh", cable([(0, 0.265, Z), (0, 0.170, Z + 0.008), (0, 0.020, Z + 0.012), (0, -0.130, Z + 0.006), (0, -0.230, Z)], [0.030, 0.062, 0.070, 0.048, 0.022], 28, 12))
    for y, w, h, l, n in ((0.190, 0.066, 0.070, 0.130, 1), (0.090, 0.074, 0.084, 0.120, 2), (-0.010, 0.072, 0.080, 0.120, 3), (-0.105, 0.058, 0.064, 0.110, 4), (-0.190, 0.040, 0.044, 0.100, 5)):
        put("body", "shell", arch((0, y, Z + 0.004), w, h, l, 4 - 2 * n, n, 74, thick=0.016))
        put("body", "horn", thorn((0, y - 0.02, Z + h - 0.002), (0, -0.8, 1), 0.045 + 0.006 * (n % 2), 0.014, 0.4))
    put("head", "flesh", lump((0, 0.262, Z - 0.004), (0.058, 0.040, 0.026)))
    # the tail
    tail = [(0, -0.200, Z), (0, -0.300, Z + 0.004), (0, -0.400, Z + 0.012), (0, -0.500, Z + 0.022)]
    put("tail", "shell", cable(tail, [0.026, 0.017, 0.012, 0.007], 14, 10))
    for s in (-1, 1):
        put("tail", "horn", cable([(0, -0.480, Z + 0.020), (s * 0.034, -0.510, Z + 0.024), (s * 0.046, -0.570, Z + 0.026)], [0.011, 0.009, 0.0035], 10, 6))
    return lumps


bones = {
    "body": ((0, 0.0, Z), (0, 0.220, Z), None),
    "head": ((0, 0.210, Z), (0, 0.330, Z), "body"),
    "tail_0": ((0, -0.200, Z), (0, -0.300, Z), "body"),
    "tail_1": ((0, -0.300, Z), (0, -0.400, Z + 0.01), "tail_0"),
    "tail_2": ((0, -0.400, Z + 0.01), (0, -0.520, Z + 0.02), "tail_1"),
}
JOINTS = (0.07, 0.21, 0.35)
for n, s in ((0, 1), (1, -1)):
    for i, x in enumerate(JOINTS):
        far = (*JOINTS, SPAN)[i + 1]
        bones[f"wing_{n}_{i}"] = ((s * x, 0.03 - 0.25 * x, Z + bend(x)), (s * far, 0.03 - 0.25 * far, Z + bend(far)), f"wing_{n}_{i - 1}" if i else "body")


def weigh(part, p):
    if part == "wing":
        n, x = (0 if p.x > 0 else 1), abs(p.x)
        k = [1 - smooth_step(j - 0.05, j + 0.05, x) for j in JOINTS]
        return {"body": k[0], f"wing_{n}_0": k[1] - k[0], f"wing_{n}_1": k[2] - k[1], f"wing_{n}_2": 1 - k[2]}
    if part == "tail":
        a, b = 1 - smooth_step(-0.33, -0.27, p.y), 1 - smooth_step(-0.43, -0.37, p.y)
        return {"tail_0": 1 - a, "tail_1": a - b, "tail_2": b}
    return {part: 1.0}


def ember(part, stuff, p):
    """It glows along the back of the wings, where the plates end, like something burning fuel."""
    blotch = max(0, 0.45 + noise.noise(p * 20))
    if part == "wing" and stuff == "flesh":
        near = smooth_step(0.13, 0.02, p.y - back(p.x))
        return near * (0.10 + 0.95 * blotch)
    if stuff == "flesh":
        return 0.8 * blotch
    return 0.0


def walk(t):
    """Wings beat from the shoulder out, the tail whips after."""
    turn = 2 * math.pi
    pose = {
        "body": (turned((1, 0, 0), -0.04 + 0.05 * math.sin(turn * t + 1.2)), (0, 0, -0.035 * math.sin(turn * t))),
        "head": (turned((1, 0, 0), -0.05 * math.sin(turn * t + 1.0)), (0, 0, 0)),
    }
    for i in range(3):
        pose[f"tail_{i}"] = (turned((1, 0, 0), 0.10 * math.sin(turn * t - 0.8 - 0.8 * i)) @ turned((0, 0, 1), 0.07 * math.sin(turn * t - i)), (0, 0, 0))
    for n, s in ((0, 1), (1, -1)):
        for i, (size, late) in enumerate(((0.30, 0.0), (0.26, 0.7), (0.30, 1.4))):
            w = turn * t - late
            pose[f"wing_{n}_{i}"] = (turned((0, 1, 0), -s * (size * math.sin(w) + 0.03)) @ turned((1, 0, 0), 0.10 * math.cos(w) * (i > 0)), (0, 0, 0))
    return pose


def death(t):
    """One wing gives out; it rolls over, drops and hits the ground with its wings broken."""
    fall = min(1.0, (t / 0.70) ** 2)
    hit = smooth_step(0.66, 0.90, t)
    roll = smooth_step(0.0, 0.70, t)
    bounce = 0.05 * math.sin(math.pi * min(1, max(0, (t - 0.70) / 0.2)))
    pose = {
        "body": (
            turned((0, 0, 1), -0.7 * roll) @ turned((0, 1, 0), 1.0 * math.sin(math.pi * roll) + 0.16 * hit) @ turned((1, 0, 0), -0.45 * math.sin(math.pi * min(1, t / 0.8))),
            (0.06 * roll, 0.12 * roll, -(Z - 0.062) * fall + bounce),
        ),
        "head": (turned((1, 0, 0), 0.25 * hit), (0, 0, 0)),
    }
    for i in range(3):
        pose[f"tail_{i}"] = (turned((1, 0, 0), -0.55 * math.sin(math.pi * roll) + 0.05 * hit) @ turned((0, 0, 1), 0.35 * hit), (0, 0, 0))
    up = math.sin(math.pi * min(1, t / 0.85))
    for n, s in ((0, 1), (1, -1)):
        rest = ((0.02, 0.10, -0.16), (-0.35, 0.75, -0.62))[n]  # what each joint ends at: one flat, one crumpled
        for i in range(3):
            pose[f"wing_{n}_{i}"] = (turned((0, 1, 0), -s * (0.55 * up * (1 - hit) + rest[i] * hit)) @ turned((0, 0, 1), -s * 0.12 * hit * i), (0, 0, 0))
    return blend(walk(0), pose, smooth_step(0, 0.15, t))


make_creature("manta", build, bones, weigh, ember, walk, death, budget=2200, height=0.86, distance=2.0, walk_frames=16, death_frames=22, voxel=0.0040, uneven=0.7)
