"""The skitterer: a dart of a body slung between long legs, made to run.

It is small, and on a phone its legs are thin as hairs: so its shell is as bright as amber, not dark like that of the
others, and it glows from above. Otherwise nobody sees it on dark ground.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/skitterer.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(11)
LEGS = [  # hip, knee, toe
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (
        ((0.026, 0.085, 0.150), (0.120, 0.200, 0.268), (0.185, 0.365, 0.004)),
        ((0.030, 0.045, 0.152), (0.190, 0.050, 0.292), (0.360, 0.060, 0.004)),
        ((0.026, 0.005, 0.152), (0.165, -0.130, 0.300), (0.290, -0.340, 0.004)),
    )
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # a narrow body, its tail drawn out to a point
    put("chest", "flesh", cable([(0, 0.130, 0.150), (0, 0.070, 0.158), (0, 0.000, 0.156), (0, -0.040, 0.158)], [0.034, 0.052, 0.044, 0.026], 24, 12))
    put("belly", "flesh", cable([(0, -0.030, 0.158), (0, -0.090, 0.172), (0, -0.160, 0.184), (0, -0.230, 0.190)], [0.025, 0.052, 0.038, 0.009], 24, 12))
    for y, z, w, h, l, tip, n in ((0.085, 0.152, 0.064, 0.068, 0.088, 6, 1), (0.020, 0.152, 0.061, 0.066, 0.078, 0, 2)):
        put("chest", "shell", arch((0, y, z), w, h, l, tip, n, 80, thick=0.012))
    for y, z, w, h, l, tip, n in ((-0.070, 0.162, 0.061, 0.072, 0.070, -8, 3), (-0.125, 0.170, 0.057, 0.066, 0.066, -9, 4), (-0.180, 0.178, 0.043, 0.049, 0.070, -8, 5)):
        put("belly", "shell", arch((0, y, z), w, h, l, tip, n, 80, thick=0.012))
    # two long bristles that trail behind
    for n, s in ((0, 1), (1, -1)):
        put("belly", "horn", cable([(s * 0.010, -0.205, 0.188), (s * 0.022, -0.235, 0.205), (s * 0.036, -0.268, 0.214)], [0.009, 0.006, 0.0035], 12, 10))
    # a head like a wedge, all eyes and jaws
    put("head", "shell", cable([(0, 0.120, 0.156), (0, 0.160, 0.158), (0, 0.215, 0.138)], [0.031, 0.045, 0.012], 20, 10))
    for s in (-1, 1):
        put("head", "orange", lump((s * 0.031, 0.174, 0.180), (0.021, 0.034, 0.018), -s * 0.3))
        put("head", "horn", cable([(s * 0.014, 0.190, 0.140), (s * 0.034, 0.235, 0.132), (s * 0.008, 0.278, 0.122)], [0.011, 0.0095, 0.004], 12, 8))
        put("head", "shell", cable([(s * 0.018, 0.150, 0.176), (s * 0.052, 0.110, 0.200), (s * 0.085, 0.040, 0.215)], [0.010, 0.007, 0.0035], 12, 8))
    for i, points in enumerate(LEGS):
        limb(put, chance, i, *points, thick=0.0215, bulge=0.9, spur=0.9, claw=0.35)
    return lumps


bones = {
    "chest": ((0, 0.000, 0.155), (0, 0.120, 0.155), None),
    "belly": ((0, -0.030, 0.158), (0, -0.220, 0.185), "chest"),
    "head": ((0, 0.120, 0.155), (0, 0.220, 0.145), "chest"),
}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "chest")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    """It burns what it eats at once: the belly, the knees and the shins glow."""
    blotch = 0.5 + noise.noise(p * 40)
    if stuff == "flesh" and part in ("belly", "chest"):
        return smooth_step(0.150, 0.180, p.z) * (0.10 + 0.5 * blotch) * smooth_step(-0.22, -0.05, p.y)
    if stuff == "shell" and part in ("belly", "chest"):
        # the seams between its plates
        return 0.9 * smooth_step(0.006, 0.0, min(abs(p.y - y) for y in (0.042, -0.018, -0.092, -0.150)))
    if part.startswith("shin"):
        return 1.1 * smooth_step(0.20, 0.10, p.z) * smooth_step(0.02, 0.06, p.z) * smooth_step(0.35, 0.6, blotch)
    if part.startswith("thigh"):
        return 0.8 * smooth_step(0.235, 0.27, p.z) * smooth_step(0.3, 0.6, blotch)
    return 0.0


STRIDE = 0.62


def walk(t):
    """Three legs and three legs, with long reaches; for a moment none of them touches the ground."""
    turn = 2 * math.pi
    pose = {
        "chest": (turned((1, 0, 0), -0.10 + 0.11 * math.sin(2 * turn * t)) @ turned((0, 0, 1), 0.07 * math.sin(turn * t)), (0, 0, -0.010 + 0.026 * math.sin(2 * turn * t + 0.6))),
        "belly": (turned((0, 0, 1), -0.20 * math.sin(turn * t - 0.6)) @ turned((1, 0, 0), 0.10 * math.sin(2 * turn * t - 1.0)), (0, 0, 0)),
        "head": (turned((0, 0, 1), -0.09 * math.sin(turn * t)) @ turned((1, 0, 0), -0.06 * math.sin(2 * turn * t)), (0, 0, 0)),
    }
    for i, (*_, toe) in enumerate(LEGS):
        at = t + (0 if i in (0, 2, 4) else 0.5) + (i % 3) * 0.05
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(at, toe, STRIDE, 0.10, 0.42))
    return pose


def death(t):
    """It trips over its own legs, goes head over heels and ends as a crumpled knot on its back."""
    pose = {"chest": (turned((1, 0, 0), -0.5 * smooth_step(0, 0.2, t)), (0, 0, -0.06 * smooth_step(0, 0.2, t)))}
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, toe)
    over = smooth_step(0.08, 0.62, t)
    twitch = 0.3 * math.sin(t * 40) * smooth_step(0.4, 0.6, t) * (1 - smooth_step(0.7, 0.95, t))
    end = {
        "belly": (turned((1, 0, 0), -0.5) @ turned((0, 0, 1), 0.4), (0, 0, 0)),
        "head": (turned((1, 0, 0), -0.6), (0, 0, 0)),
    }
    for i in range(6):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", -0.15 - 0.2 * (i % 3) + twitch, 1.5 + 0.25 * (i % 2) - twitch)
    pose = blend(pose, end, lambda bone: smooth_step(0.15, 0.85, t) if "_" in bone else over)
    start = -0.5 * smooth_step(0, 0.2, t) * (1 - over)
    pose["chest"] = (turned((0, 0, 1), 0.5 * over) @ turned((1, 0, 0), start - (math.pi + 0.15) * over), (0, 0.10 * over, -0.102 * over + 0.16 * math.sin(math.pi * over)))
    return pose


make_creature("skitterer", build, bones, weigh, ember, walk, death, budget=1700, height=0.13, distance=1.6, walk_frames=10, death_frames=18, voxel=0.0030, uneven=0.6, tones={"shell": ((0.60, 0.25, 0.06), (0.34, 0.12, 0.03)), "horn": ((0.74, 0.54, 0.38), (0.44, 0.26, 0.17))})
