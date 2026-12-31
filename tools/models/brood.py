"""The brood: a mother that drags a sack of young behind her, so full that it is about to burst.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/brood.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(17)
SACK = Vector((0, -0.170, 0.255))
SIZE = Vector((0.225, 0.265, 0.205))
EGGS = []  # where each of the young lies, how large it is, and which way up
for k in range(26):
    z = 1 - 2 * (k + 0.5) / 26
    a = k * 2.39996 + chance.uniform(-0.2, 0.2)
    r = math.sqrt(1 - z * z)
    d = Vector((r * math.cos(a), r * math.sin(a), z))
    if d.z < -0.75 or (d.y > 0.80):
        continue
    EGGS.append((SACK + Vector((d.x * SIZE.x, d.y * SIZE.y, d.z * SIZE.z)) * 0.80, chance.uniform(0.072, 0.100), chance.uniform(0, 6.28)))
LEGS = [
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.055, 0.235, 0.150), (0.165, 0.330, 0.225), (0.215, 0.435, 0.008)),
        ((0.065, 0.170, 0.150), (0.245, 0.215, 0.255), (0.365, 0.245, 0.008)),
        ((0.060, 0.105, 0.150), (0.265, 0.060, 0.265), (0.400, -0.020, 0.008)),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a small, hard front
    put("chest", "flesh", cable([(0, 0.270, 0.140), (0, 0.190, 0.155), (0, 0.090, 0.165), (0, 0.030, 0.185)], [0.045, 0.076, 0.070, 0.060], 28, 12))
    for y, z, w, h, l, tip, n in ((0.215, 0.140, 0.088, 0.092, 0.105, 8, 1), (0.135, 0.145, 0.090, 0.098, 0.105, -4, 2)):
        put("chest", "shell", arch((0, y, z), w, h, l, tip, n, 84, thick=0.018))
    put("head", "flesh", lump((0, 0.300, 0.130), (0.056, 0.056, 0.042)))
    put("head", "shell", lump((0, 0.292, 0.150), (0.062, 0.062, 0.036)))
    for s in (-1, 1):
        put("head", "orange", lump((s * 0.042, 0.338, 0.140), (0.014, 0.012, 0.012)))
        put("head", "horn", cable([(s * 0.036, 0.330, 0.110), (s * 0.052, 0.380, 0.095), (s * 0.012, 0.415, 0.088)], [0.015, 0.012, 0.004], 12, 8))
    # the sack, tight over what is in it
    put("sack", "flesh", lump(SACK, SIZE * 0.86, detail=(48, 32)))
    for at, r, _ in EGGS:
        put("sack", "flesh", lump(at, (r, r, r)))
    # what is left of her back plates has been pushed apart by it
    for k, (a, long, wide) in enumerate(((0.0, 1.25, 0.30), (0.95, 0.95, 0.20), (-0.95, 1.0, 0.20))):
        def shape(u, v, a=a, k=k, long=long, wide=wide):
            b = -0.15 + long * v  # from the front over the top
            w = a + u * wide * (1 - 0.75 * v * v)
            r = 1.10 + 0.03 * v + 0.04 * noise.noise(Vector((u * 2, v * 3, k * 4.0)))
            d = Vector((math.sin(w) * math.cos(b - 0.35 * abs(a)), math.cos(b) * (1 if abs(a) < 0.5 else 0.9), 0))
            d.z = math.sqrt(max(0.02, 1 - d.x**2 - d.y**2)) if b > -0.6 else 0.3
            return SACK + Vector((d.x * SIZE.x, d.y * SIZE.y, d.z * SIZE.z)) * r
        put("sack", "shell", grown(shape, 24, 30, 0.020))
    for k in range(5):  # cords that hold it together
        a = -1.1 + k * 0.55 + chance.uniform(-0.1, 0.1)
        points = []
        for i in range(8):
            b = 0.10 + i * 0.40
            points.append(SACK + Vector((math.sin(a) * math.sin(b) * SIZE.x, math.cos(b) * SIZE.y, math.cos(a) * math.sin(b) * SIZE.z)) * 1.09)
        put("sack", "shell", cable(points, [0.018, 0.015, 0.013, 0.012, 0.012, 0.013, 0.014, 0.012], 10, 6))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.026, bulge=1.0, spur=1.0, claw=0.3)
    return lumps


bones = {
    "chest": ((0, 0.050, 0.155), (0, 0.250, 0.155), None),
    "head": ((0, 0.260, 0.140), (0, 0.380, 0.120), "chest"),
    "sack": ((0, 0.040, 0.180), (0, -0.420, 0.180), "chest"),
}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "chest")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    """The sack is lit from within, and the young show in it, curled up and dark."""
    if part == "sack" and stuff == "flesh":
        return young(p, EGGS, SACK)
    if part == "chest" and stuff == "flesh":
        return 0.6 * max(0, 0.4 + noise.noise(p * 24)) * smooth_step(0.14, 0.2, p.z)
    return 0.0


STRIDE = 0.22


def walk(t):
    """She pulls, the sack comes after with a jerk and wobbles."""
    turn = 2 * math.pi
    beat = math.sin(2 * turn * t - 0.9)
    pose = {
        "chest": (turned((1, 0, 0), -0.03 + 0.04 * math.sin(2 * turn * t)) @ turned((0, 0, 1), 0.06 * math.sin(turn * t)), (0, 0.010 * math.sin(2 * turn * t), 0.006 * math.sin(2 * turn * t + 0.6))),
        "head": (turned((1, 0, 0), 0.12 * math.sin(2 * turn * t + 0.8)) @ turned((0, 0, 1), -0.08 * math.sin(turn * t)), (0, 0, 0)),
        "sack": (turned((0, 0, 1), -0.13 * math.sin(turn * t - 0.7)) @ turned((0, 1, 0), 0.09 * math.sin(turn * t - 1.2)), (0, 0, 0), (1 + 0.035 * beat, 1 - 0.045 * beat, 1 + 0.040 * beat)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0 if i in (0, 2, 4) else 0.5) + (i % 3) * 0.06
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.07, 0.62))
    return pose


def death(t):
    """The sack swells, shakes, bursts and lies empty; she is thrown forward by it."""
    swell = smooth_step(0.0, 0.34, t)
    burst = smooth_step(0.36, 0.56, t)
    shake = 0.10 * math.sin(t * 60) * swell * (1 - burst)
    down = smooth_step(0.34, 0.68, t)
    pose = {
        "chest": (turned((1, 0, 0), 0.10 * swell * (1 - down) - 0.18 * math.sin(math.pi * down) - 0.04 * down) @ turned((0, 1, 0), 0.35 * down), (0, 0.06 * down, 0.02 * swell * (1 - down) - 0.080 * down + 0.05 * math.sin(math.pi * down))),
        "head": (turned((1, 0, 0), 0.45 * swell * (1 - down) - 0.30 * down) @ turned((0, 0, 1), 0.5 * down), (0, 0, 0)),
        "sack": (
            turned((0, 1, 0), shake - 0.35 * down) @ turned((1, 0, 0), 0.06 * down),
            (0, 0, -0.020 * down),
            (1 + 0.26 * swell + shake * 0.4 - 0.52 * burst + 0.35 * math.sin(math.pi * burst), 1 + 0.20 * swell - 0.50 * burst + 0.25 * math.sin(math.pi * burst), 1 + 0.26 * swell - 0.98 * burst),
        ),
    }
    end = dict(pose)
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe + Vector((0.03 * (1 if toe.x > 0 else -1), 0.03, 0)) * down)
        curl(bones, end, f"thigh_{i}", f"shin_{i}", 0.35 + 0.15 * (i % 2), 1.5 + 0.2 * (i % 3))
    return blend(blend(walk(0), pose, smooth_step(0, 0.1, t)), end, smooth_step(0.5, 0.95, t))


make_creature("brood", build, bones, weigh, ember, walk, death, budget=3200, height=0.20, distance=2.1, walk_frames=26, death_frames=22, voxel=0.0042, uneven=0.7)
