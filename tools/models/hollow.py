"""The Hollow, the very last boss: an empty cathedral of chalk on six stilts, with a hungry star where a
heart should be.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/hollow.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(66)
HEART = Vector((0, 0.020, 0.980))
RIBS = 9
LEGS = [  # hip, knee, toe
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.200, 0.200, 0.760), (0.560, 0.560, 1.060), (0.640, 0.780, 0.010)),
        ((0.260, -0.020, 0.750), (0.760, -0.020, 1.120), (0.900, 0.000, 0.010)),
        ((0.200, -0.240, 0.760), (0.560, -0.580, 1.060), (0.640, -0.820, 0.010)),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a keel below, from which the ribs rise and close again at the top: a cage with nothing in it
    put("body", "chalk", boulder((0, -0.010, 0.690), (0.270, 0.300, 0.110), 3, 12))
    put("body", "void", lump((0, 0, 0.750), (0.230, 0.250, 0.060), detail=(32, 20)))
    put("body", "chalk", boulder((0, -0.080, 0.560), (0.120, 0.150, 0.130), 5, 10))
    for k in range(RIBS):
        a = 2 * math.pi * (k + 0.5) / RIBS - math.pi / 2  # (the widest gap looks forward)
        d = Vector((math.cos(a), math.sin(a), 0))
        w = chance.uniform(0.92, 1.08)
        points = [HEART + d * r * w + Vector((0, 0, z)) for r, z in ((0.200, -0.270), (0.335, -0.130), (0.360, 0.040), (0.275, 0.220), (0.110, 0.340))]
        put("body", "chalk", cable(points, [0.062, 0.050, 0.044, 0.044, 0.050], 14, 14))
        put("body", "glass", crystal(points[2] + d * 0.015, d + Vector((0, -0.2, 0.55)), chance.uniform(0.13, 0.22), 0.034, 6, k))
    # the star
    put("heart", "rose", lump(HEART, 0.105, detail=(24, 16)))
    for k in range(14):
        z = 1 - 2 * (k + 0.5) / 14
        a = k * 2.399963
        d = Vector((math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z))
        put("heart", "glass", crystal(HEART + d * 0.070, d, 0.125, 0.030, 5, k, 0.7))
    put("heart", "void", cable([HEART + Vector((0, 0, -0.10)), HEART + Vector((0.01, 0, -0.18)), HEART + Vector((0, 0, -0.26))], [0.022, 0.014, 0.030], 12, 6))
    # spires on top, the tallest behind
    for x, y, long, thick in ((0, -0.060, 0.620, 0.090), (0.120, 0.010, 0.430, 0.068), (-0.125, -0.010, 0.480, 0.072), (0.060, -0.160, 0.400, 0.062), (-0.070, -0.170, 0.360, 0.058), (0.030, 0.100, 0.300, 0.052), (-0.050, 0.090, 0.260, 0.046)):
        put("crown", "glass", crystal((x, y, 1.270), (x * 1.6, y * 1.4 - 0.12, 1), long, thick, 6, x * 9, 0.42))
    put("crown", "chalk", boulder((0, -0.030, 1.300), (0.190, 0.200, 0.070), 8, 11))
    # a mask before it, split down the middle, far too calm
    for s in (-1, 1):
        def half(u, v, s=s):
            u = (u + 1) / 2
            x = 0.012 + (0.165 - 0.090 * v**1.6) * u
            return Vector((s * x, 0.480 - 0.42 * x * x / 0.03 * 0.10 - 0.10 * u * u + 0.02 * math.sin(v * 3), 1.235 + 0.05 * u - 0.430 * v + s * 0.012))
        put("mask", "chalk", grown(half, 26, 34, 0.030))
        put("mask", "void", lump((s * 0.075, 0.478, 1.090), (0.044, 0.020, 0.024), -s * 0.35))
        put("mask", "rose", lump((s * 0.075, 0.490, 1.090), (0.028, 0.016, 0.012), -s * 0.35))
        put("mask", "glass", crystal((s * 0.120, 0.420, 1.250), (s * 0.55, 0.10, 1), 0.240, 0.032, 6, s, 0.6))
        put("mask", "glass", crystal((s * 0.055, 0.440, 1.265), (s * 0.18, 0.15, 1), 0.300, 0.034, 6, s, 0.6))
        put("body", "chalk", cable([(s * 0.130, 0.260, 1.180), (s * 0.150, 0.360, 1.190), (s * 0.090, 0.430, 1.150)], [0.026, 0.020, 0.018], 12, 6))
    # six legs like the piers of a bridge
    for i, (hip, knee, toe) in enumerate(LEGS):
        out = Vector((knee.x - hip.x, knee.y - hip.y, 0)).normalized()
        put(f"thigh_{i}", "void", cable([hip, hip.lerp(knee, 0.5), knee], [0.070, 0.056, 0.044], 18, 8))
        put(f"thigh_{i}", "chalk", cable([hip.lerp(knee, 0.12) + Vector((0, 0, 0.035)), hip.lerp(knee, 0.55) + Vector((0, 0, 0.050)), knee + Vector((0, 0, 0.020))], [0.052, 0.062, 0.044], 18, 10))
        put(f"shin_{i}", "chalk", cable([knee, knee.lerp(toe, 0.25) + out * 0.040, knee.lerp(toe, 0.65) + out * 0.020, toe], [0.052, 0.066, 0.038, 0.006], 18, 14))
        put(f"shin_{i}", "void", cable([knee.lerp(toe, 0.15) - out * 0.03, knee.lerp(toe, 0.6) - out * 0.012], [0.030, 0.020], 10, 4))
        put(f"shin_{i}", "glass", crystal(knee - Vector((0, 0, 0.02)), out * 0.5 + Vector((0, 0, 1)), 0.300, 0.044, 6, i, 0.55))
        put(f"shin_{i}", "glass", crystal(knee + out * 0.02, out + Vector((0, 0, 0.5)), 0.170, 0.032, 6, i, 0.55))
    return lumps


bones = {
    "body": ((0, -0.100, 0.720), (0, 0.200, 0.720), None),
    "heart": (tuple(HEART + Vector((0, 0, -0.18))), tuple(HEART), "body"),
    "crown": ((0, -0.030, 1.270), (0, -0.030, 1.600), "body"),
    "mask": ((0, 0.350, 1.180), (0, 0.480, 1.100), "body"),
}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff == "rose":
        return 1.6
    if part == "heart":
        return 1.1 * smooth_step(0.24, 0.10, (p - HEART).length)
    if stuff == "void" and part == "body":
        return 0.8
    if stuff == "void" and part.startswith(("thigh", "shin")):
        return 0.6 * max(0, 0.3 + noise.noise(p * 12))
    if stuff == "glass" and part == "crown":
        return 0.80 * smooth_step(1.62, 1.30, p.z)
    if stuff == "glass":
        return 0.25
    if stuff == "chalk" and part == "body":  # the ribs are lit from inside
        inside = smooth_step(0.36, 0.28, math.hypot(p.x - HEART.x, p.y - HEART.y))
        return 0.45 * inside * smooth_step(0.76, 0.82, p.z)
    return 0.0


STRIDE = 0.60


def walk(t):
    """Wave after wave of long legs, while what they carry hardly moves."""
    turn = 2 * math.pi
    beat = 1 + 0.24 * math.sin(2 * turn * t)
    pose = {
        "body": (turned((0, 1, 0), 0.030 * math.sin(turn * t)) @ turned((1, 0, 0), 0.022 * math.sin(2 * turn * t)), (0.020 * math.sin(turn * t), 0, 0.030 * math.sin(2 * turn * t + 0.5))),
        "heart": (turned((0, 0, 1), 0.5 * math.sin(turn * t)), (0, 0, 0.018 * math.sin(2 * turn * t)), (beat, beat, beat)),
        "crown": (turned((0, 0, 1), 0.05 * math.sin(turn * t - 0.8)), (0, 0, 0)),
        "mask": (turned((0, 0, 1), 0.16 * math.sin(turn * t - 0.5)) @ turned((1, 0, 0), 0.07 * math.sin(2 * turn * t - 0.7)), (0, 0, 0)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(t + {0: 0.0, 1: 0.66, 2: 0.33, 3: 0.5, 4: 0.16, 5: 0.83}[i], toe, STRIDE, 0.36, 0.66))
    return pose


def death(t):
    """The star flares and goes out; the legs slide from under it one side first, and all of it comes down."""
    flare = math.sin(math.pi * min(1, t / 0.35))
    down = smooth_step(0.25, 0.70, t)
    tip = smooth_step(0.40, 0.88, t)
    thud = 0.045 * math.sin(math.pi * min(1, max(0, (t - 0.70) / 0.18)))
    size = max(0.15, 1 + 0.9 * flare - 0.85 * smooth_step(0.30, 0.50, t))
    pose = {
        "body": (turned((0, 1, 0), 0.34 * tip) @ turned((1, 0, 0), 0.14 * flare * (1 - down) - 0.16 * tip), (0.06 * tip, 0.04 * tip, 0.06 * flare * (1 - down) - 0.440 * down + thud)),
        "heart": (Quaternion(), (0, 0, 0), (size, size, size)),
        "crown": (turned((0, 1, 0), 0.42 * tip) @ turned((1, 0, 0), 0.22 * tip), (0.05 * tip, 0, -0.03 * tip)),
        "mask": (turned((1, 0, 0), 0.30 * flare * (1 - down) - 0.75 * tip), (0, 0.05 * tip, -0.16 * tip)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        out = Vector((toe.x * 0.42, toe.y * 0.32, 0)) * down
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe + out)
    return blend(walk(0), pose, smooth_step(0, 0.10, t))


make_creature("hollow", build, bones, weigh, ember, walk, death, budget=11500, height=0.80, distance=4.6, walk_frames=56, death_frames=23, texture=1024, voxel=0.0080, uneven=0.6, light="rose")
