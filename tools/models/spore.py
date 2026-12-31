"""The spore: a bag of hot gas in a cage of dark ribs, drifting, with its tendrils trailing below.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/spore.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(5)
BAG = Vector((0, 0.03, 0.96))
SIZE = Vector((0.200, 0.215, 0.185))
TENDRILS = []
for k in range(6):
    a = 2 * math.pi * (k + 0.5) / 6 + chance.uniform(-0.2, 0.2)
    d = Vector((math.sin(a), math.cos(a), 0))
    long = chance.uniform(0.85, 1.15)
    TENDRILS.append([
        BAG + d * 0.060 + Vector((0, 0, -0.165)),
        BAG + d * 0.150 + Vector((0, -0.02, -0.165 - 0.120 * long)),
        BAG + d * 0.185 + Vector((0, -0.07, -0.165 - 0.250 * long)),
        BAG + d * 0.165 + Vector((0, -0.16, -0.165 - 0.370 * long)),
    ])


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    put("bag", "flesh", lump(BAG, SIZE, detail=(48, 32)))
    # lesser bladders grow out of it, all of one side
    for x, y, z, r in ((0.150, -0.110, -0.045, 0.082), (0.075, -0.185, -0.020, 0.066), (-0.150, -0.105, -0.075, 0.060), (0.185, 0.035, -0.085, 0.052)):
        put("bag", "flesh", lump(BAG + Vector((x, y, z)), r))
    # ribs, from the crown to the mouth
    for k in range(9):
        a = 2 * math.pi * k / 9 + chance.uniform(-0.12, 0.12)
        points, thick = [], []
        for i in range(9):
            b = -1.35 + 2.75 * i / 8
            w = a + 0.10 * math.sin(i * 1.3 + k)
            r = 1.01
            points.append(BAG + Vector((SIZE.x * r * math.cos(b) * math.sin(w), SIZE.y * r * math.cos(b) * math.cos(w), SIZE.z * r * math.sin(b))))
            thick.append(0.010 + 0.011 * smooth_step(2, 8, i) + chance.uniform(0, 0.003))
        put("bag", "shell", cable(points, thick, 12, 5))
    # a crown of plates
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.3
        out = Vector((math.sin(a), math.cos(a), 0))

        def shape(u, v, a=a, k=k):
            b = 1.60 - v * (0.72 + 0.16 * noise.noise(Vector((k * 3.1, u, 0))) - 0.25 * u * u)
            w = a + u * 0.62 * (1 - 0.35 * v)
            r = 1.05 + 0.05 * v
            return BAG + Vector((SIZE.x * r * math.cos(b) * math.sin(w), SIZE.y * r * math.cos(b) * math.cos(w), SIZE.z * r * math.sin(b)))
        put("bag", "shell", grown(shape, 24, 16, 0.016))
        put("bag", "horn", thorn(BAG + Vector((SIZE.x * 0.55 * out.x, SIZE.y * 0.55 * out.y, SIZE.z * 0.92)), out * 0.6 + Vector((0, 0, 1)), 0.055 * chance.uniform(0.7, 1.2), 0.014))
    # the mouth, and what hangs from it
    put("core", "flesh", lump(BAG + Vector((0, 0, -0.175)), (0.085, 0.088, 0.045)))
    ring = [BAG + Vector((0.092 * math.cos(a), 0.095 * math.sin(a), -0.160)) for a in (2 * math.pi * i / 8 for i in range(9))]
    put("core", "shell", cable(ring, 0.020, 12, 6))
    for n, points in enumerate(TENDRILS):
        put(f"tendril_{n}", "shell", cable(points, [0.021, 0.015, 0.011, 0.006], 12, 12))
        for q, r in ((points[2], 0.017), (points[3], 0.021)):
            put(f"tendril_{n}", "flesh", lump(q, r))
    return lumps


bones = {
    "core": (tuple(BAG + Vector((0, 0, -0.17))), tuple(BAG + Vector((0, 0, -0.05))), None),
    "bag": (tuple(BAG + Vector((0, 0, -0.14))), tuple(BAG + Vector((0, 0, 0.18))), "core"),
}
for n, points in enumerate(TENDRILS):
    for i in range(3):
        bones[f"tendril_{n}_{i}"] = (tuple(points[i]), tuple(points[i + 1]), f"tendril_{n}_{i - 1}" if i else "core")


def weigh(part, p):
    if not part.startswith("tendril"):
        return {part: 1.0}
    n = int(part[-1])
    a, b = TENDRILS[n][1].z, TENDRILS[n][2].z
    first = smooth_step(a - 0.03, a + 0.03, p.z)
    last = 1 - smooth_step(b - 0.03, b + 0.03, p.z)
    return {f"{part}_0": first, f"{part}_1": max(0.0, 1 - first - last), f"{part}_2": last}


def ember(part, stuff, p):
    if stuff == "flesh" and part == "bag":
        # brightest at the bottom, where the fire is, with dark spores floating in it
        low = 1 - smooth_step(-0.9, 0.9, (p.z - BAG.z) / SIZE.z)
        spots = smooth_step(0.10, 0.34, noise.noise(p * 24))
        cloud = 0.5 + noise.noise(p * 11) + 0.4 * noise.noise(p * 31)
        return (0.10 + 0.40 * low + 0.45 * max(0, cloud)) * (1 - 0.9 * spots)
    if stuff == "flesh" and part != "core":
        return 0.35 + 0.8 * max(0, noise.noise(p * 60) + 0.3)
    if stuff == "flesh":
        return 0.7
    return 0.0


def walk(t):
    """It breathes, bobs up and down, and its tendrils trail after."""
    turn = 2 * math.pi
    breath = math.sin(turn * 2 * t)
    pose = {
        "core": (turned((0, 1, 0), 0.10 * math.sin(turn * t)) @ turned((1, 0, 0), -0.08 + 0.05 * math.sin(turn * t + 1)), (0.015 * math.sin(turn * t + 0.5), 0, 0.045 * math.sin(turn * t))),
        "bag": (Quaternion(), (0, 0, 0), (1 + 0.08 * breath, 1 + 0.08 * breath, 1 - 0.09 * breath)),
    }
    for n, points in enumerate(TENDRILS):
        out = points[1] - BAG
        hinge = Vector((out.x, out.y, 0)).normalized().cross(Vector((0, 0, 1)))
        for i in range(3):
            w = turn * t - 0.9 * i - n * 0.5
            pose[f"tendril_{n}_{i}"] = (turned(hinge, (0.10 + 0.08 * i) * math.sin(w)) @ turned((1, 0, 0), -0.10 * math.cos(w)), (0, 0, 0))
    return pose


def death(t):
    """The bag swells, bursts and goes limp while it falls, and lies as a rag over its tendrils."""
    start = walk(0)
    fall = t * t if t < 0.8 else 0.64 + 0.36 * smooth_step(0.8, 0.9, t)
    fall = smooth_step(0.0, 1.0, min(1, fall / 0.92))
    swell = 0.20 * math.sin(math.pi * min(1, t / 0.24))
    limp = smooth_step(0.18, 0.92, t)
    flap = 0.10 * math.sin(t * 40) * limp * (1 - limp)
    pose = {
        "core": (turned((0, 0, 1), 1.6 * smooth_step(0.15, 0.95, t)) @ turned((0, 1, 0), 0.55 * math.sin(math.pi * limp) + 0.10 * limp), (0.06 * fall, -0.03 * fall, -(BAG.z - 0.17 - 0.045) * fall)),
        "bag": (turned((1, 0, 0), 0.25 * limp), (0, 0, 0), (1 + swell + 0.10 * limp + flap, 1 + swell + 0.14 * limp - flap, 1 + swell - 0.70 * limp)),
    }
    for n, points in enumerate(TENDRILS):
        out = points[1] - BAG
        hinge = Vector((out.x, out.y, 0)).normalized().cross(Vector((0, 0, 1)))
        up = 0.8 * math.sin(math.pi * min(1, t / 0.9))
        lie = smooth_step(0.6, 0.97, t)
        for i, flat in enumerate((0.92, 0.45, 0.05)):
            pose[f"tendril_{n}_{i}"] = (turned(hinge, (0.35 * up) * (1 - lie) + flat * lie), (0, 0, 0))
    return blend(start, pose, smooth_step(0, 0.12, t))


make_creature("spore", build, bones, weigh, ember, walk, death, budget=2100, height=0.80, distance=1.9, walk_frames=44, death_frames=22, voxel=0.0036, uneven=0.7)
