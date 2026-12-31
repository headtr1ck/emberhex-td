"""The mender: carries a glowing organ on its back that closes the wounds of the others.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/mender.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(9)
ORGAN = Vector((0, -0.045, 0.275))
LEGS = [
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.050, 0.110, 0.110), (0.115, 0.165, 0.135), (0.140, 0.205, 0.004)),
        ((0.060, 0.010, 0.110), (0.150, 0.015, 0.140), (0.185, 0.020, 0.004)),
        ((0.055, -0.100, 0.110), (0.130, -0.155, 0.135), (0.160, -0.205, 0.004)),
    )
]
FRONDS = [[Vector((s * x, y, z)) for x, y, z in ((0.030, 0.215, 0.165), (0.090, 0.270, 0.300), (0.190, 0.250, 0.370))] for s in (1, -1)]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a meek, rounded body
    put("body", "flesh", cable([(0, 0.170, 0.120), (0, 0.090, 0.128), (0, -0.030, 0.130), (0, -0.140, 0.124), (0, -0.240, 0.100)], [0.045, 0.074, 0.088, 0.076, 0.012], 32, 12))
    for y, z, w, h, l, tip, n in ((0.120, 0.112, 0.082, 0.082, 0.090, 10, 1), (-0.165, 0.110, 0.088, 0.082, 0.085, -10, 2), (-0.225, 0.098, 0.066, 0.056, 0.080, -16, 3)):
        put("body", "shell", arch((0, y, z), w, h, l, tip, n, 86, thick=0.016))
    for s in (-1, 1):  # a collar round the organ
        put("body", "shell", cable([(s * 0.060, 0.085, 0.170), (s * 0.105, 0.010, 0.175), (s * 0.108, -0.080, 0.172), (s * 0.060, -0.150, 0.170)], [0.018, 0.026, 0.026, 0.018], 14, 8))
    # the organ: a cross of light in a dark cup, held by four plates between its arms
    for d in (Vector((1, 0, 0)), Vector((0, 1, 0))):
        put("organ", "flesh", cable([ORGAN - d * 0.105, ORGAN + Vector((0, 0, 0.010)), ORGAN + d * 0.105], [0.040, 0.047, 0.040], 24, 10))
        for s in (-1, 1):
            put("organ", "flesh", lump(ORGAN + d * s * 0.105, 0.043))
    put("organ", "shell", lump(ORGAN + Vector((0, 0, -0.055)), (0.135, 0.135, 0.055), detail=(32, 20)))
    put("organ", "flesh", cable([ORGAN + Vector((0, 0, -0.130)), ORGAN + Vector((0, 0, -0.070))], [0.060, 0.050], 20, 6))
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        d = Vector((math.sin(a), math.cos(a), 0))
        put("organ", "shell", lump(ORGAN + d * 0.098 + Vector((0, 0, -0.012)), (0.041, 0.041, 0.046)))
        put("organ", "horn", cable([ORGAN + d * 0.110, ORGAN + d * 0.118 + Vector((0, 0, 0.050)), ORGAN + d * 0.090 + Vector((0, 0, 0.082))], [0.017, 0.012, 0.004], 12, 8))
    # a small head without jaws, and two feelers that end in light
    put("head", "flesh", lump((0, 0.215, 0.125), (0.048, 0.055, 0.040)))
    put("head", "shell", lump((0, 0.212, 0.143), (0.053, 0.058, 0.032)))
    for n, s in ((0, 1), (1, -1)):
        put("head", "green", lump((s * 0.036, 0.250, 0.128), (0.013, 0.012, 0.013)))
        points = FRONDS[n]
        put(f"frond_{n}", "shell", cable(points, [0.013, 0.010, 0.0065], 12, 12))
        put(f"frond_{n}", "green", lump(points[2], (0.019, 0.019, 0.017)))
        for k in range(1, 5):  # combs along them
            q = points[1].lerp(points[2], k / 5) + Vector((0, 0, 0.006))
            put(f"frond_{n}", "shell", cable([q, q + Vector((s * 0.004, 0.030, -0.028))], [0.0065, 0.0040], 8, 4))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.021, bulge=1.0, spur=0, claw=0.3)
    return lumps


bones = {
    "body": ((0, -0.02, 0.120), (0, 0.150, 0.120), None),
    "head": ((0, 0.165, 0.125), (0, 0.270, 0.125), "body"),
    "organ": (tuple(ORGAN + Vector((0, 0, -0.110))), tuple(ORGAN + Vector((0, 0, 0.060))), "body"),
}
for n, points in enumerate(FRONDS):
    bones[f"frond_{n}"] = (tuple(points[0]), tuple(points[1]), "head")
    bones[f"tip_{n}"] = (tuple(points[1]), tuple(points[2]), f"frond_{n}")
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    if part.startswith("frond"):
        far = smooth_step(0.065, 0.115, abs(p.x))
        return {part: 1 - far, f"tip_{part[-1]}": far}
    return {part: 1.0}


def ember(part, stuff, p):
    if part == "body" and stuff == "flesh":
        return smooth_step(0.130, 0.190, p.z) * (0.10 + 0.9 * max(0, 0.35 + noise.noise(p * 24)))
    if part == "organ" and stuff == "flesh":
        vessel = smooth_step(0.0, 0.08, abs(noise.noise(p * 20)))
        x, y = abs(p.x - ORGAN.x), abs(p.y - ORGAN.y)
        deep = smooth_step(0.048, 0.012, min(x, y)) * smooth_step(0.150, 0.105, max(x, y))  # brightest along its middle
        return (0.20 + 0.55 * deep) * (0.45 + 0.55 * vessel) * smooth_step(0.13, 0.22, p.z)
    return 0.0


STRIDE = 0.22


def walk(t):
    """A quick, careful patter; the organ throbs and sways, the feelers search."""
    turn = 2 * math.pi
    throb = max(0, math.sin(turn * t)) ** 2
    pose = {
        "body": (turned((0, 1, 0), 0.03 * math.sin(turn * t)) @ turned((0, 0, 1), 0.04 * math.sin(turn * t)), (0, 0, 0.007 * math.sin(2 * turn * t))),
        "head": (turned((0, 0, 1), 0.16 * math.sin(turn * t + 0.6)) @ turned((1, 0, 0), 0.06 * math.sin(turn * t)), (0, 0, 0)),
        "organ": (turned((0, 1, 0), -0.07 * math.sin(turn * t - 0.5)) @ turned((1, 0, 0), 0.05 * math.sin(2 * turn * t - 0.8)), (0, 0, 0.006 * throb), (0.94 + 0.27 * throb, 0.94 + 0.27 * throb, 0.96 + 0.16 * throb)),
    }
    for n, s in ((0, 1), (1, -1)):
        pose[f"frond_{n}"] = (turned((1, 0, 0), 0.16 * math.sin(turn * t + n * 1.8)) @ turned((0, 1, 0), s * 0.06 * math.sin(turn * t)), (0, 0, 0))
        pose[f"tip_{n}"] = (turned((1, 0, 0), 0.24 * math.sin(turn * t + n * 1.8 - 0.9)), (0, 0, 0))
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0 if i in (0, 2, 4) else 0.5) + (i % 3) * 0.05
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.045))
    return pose


def death(t):
    """The organ flares up, collapses, and the mender folds up under it."""
    down = smooth_step(0.15, 0.65, t)
    flare = math.sin(math.pi * min(1, t / 0.4))
    gone = smooth_step(0.35, 0.85, t)
    size = 1 + 0.35 * flare - 0.55 * gone
    pose = {
        "body": (turned((0, 1, 0), 0.38 * down) @ turned((1, 0, 0), 0.12 * flare), (0.02 * down, 0, -0.052 * down + 0.02 * flare)),
        "head": (turned((1, 0, 0), 0.4 * flare - 0.45 * down) @ turned((0, 0, 1), 0.4 * down), (0, 0, 0)),
        "organ": (turned((0, 1, 0), 0.55 * gone) @ turned((1, 0, 0), 0.2 * gone), (0, 0, -0.03 * gone), (size, size, size - 0.12 * gone)),
    }
    for n, s in ((0, 1), (1, -1)):
        pose[f"frond_{n}"] = (turned((1, 0, 0), 0.4 * flare - 0.55 * smooth_step(0.3, 0.95, t)) @ turned((0, 1, 0), s * 0.1 * down), (0, 0, 0))
        pose[f"tip_{n}"] = (turned((1, 0, 0), -0.5 * gone), (0, 0, 0))
    end = dict(pose)
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe + Vector((0.03 * (1 if toe.x > 0 else -1), 0, 0.015)) * down)
        curl(bones, end, f"thigh_{i}", f"shin_{i}", 0.05 + 0.1 * (i % 2), 1.0)
    return blend(pose, end, smooth_step(0.45, 0.95, t))


make_creature("mender", build, bones, weigh, ember, walk, death, budget=2300, height=0.17, distance=1.6, walk_frames=18, death_frames=20, voxel=0.0033, uneven=0.7, light="green")
