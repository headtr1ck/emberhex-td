"""The siphon: a gnat as large as a man, four blades of glass for wings and a needle that drinks current.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/siphon.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(14)
MID = Vector((0, 0, 0.900))
WINGS = [  # which side, how far forward it points, where it starts
    (s, forward, MID + Vector((s * 0.040, y, 0.050)))
    for s in (1, -1)
    for forward, y in ((0.42, 0.045), (-0.50, -0.020))
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # chest and head of chalk; behind, a clear bag that holds what it has drunk
    put("body", "chalk", lump(MID + Vector((0, 0.020, 0.010)), (0.070, 0.090, 0.066)))
    put("body", "chalk", arch(MID + Vector((0, 0.030, 0.000)), 0.080, 0.086, 0.110, 4, 2, 84, thick=0.013))
    put("tail", "void", cable([MID + Vector(p) for p in ((0, -0.050, 0.005), (0, -0.120, 0.010), (0, -0.220, -0.015), (0, -0.320, -0.075), (0, -0.375, -0.130))], [0.026, 0.060, 0.078, 0.046, 0.008], 26, 14))
    for y, z, w, tip in ((-0.105, 0.008, 0.066, 0), (-0.180, -0.002, 0.082, -12), (-0.255, -0.032, 0.076, -24), (-0.322, -0.078, 0.052, -34)):
        put("tail", "chalk", arch(MID + Vector((0, y, z)), w, w, 0.032, tip, y * 30, 100, 0.5, 0.012))
    put("head", "chalk", lump(MID + Vector((0, 0.135, 0.000)), (0.048, 0.055, 0.046)))
    for s in (-1, 1):
        put("head", "rose", lump(MID + Vector((s * 0.040, 0.150, 0.016)), (0.026, 0.034, 0.028), -s * 0.3))
        put("head", "glass", crystal(MID + Vector((s * 0.018, 0.150, 0.038)), (s * 0.5, 0.75, 0.8), 0.105, 0.010, 5, 0, 0.7))
    # the needle: longer than the rest of its body
    put("needle", "chalk", cable([MID + Vector((0, 0.165, -0.020)), MID + Vector((0, 0.215, -0.075)), MID + Vector((0, 0.235, -0.150))], [0.028, 0.022, 0.013], 14, 8))
    put("needle", "glass", crystal(MID + Vector((0, 0.232, -0.130)), (0, 0.10, -1), 0.300, 0.015, 6, 0, 0.85))
    put("needle", "rose", lump(MID + Vector((0, 0.226, -0.120)), (0.020, 0.020, 0.024)))
    # wings: long blades, clear, with a chalk edge in front
    for n, (s, forward, root) in enumerate(WINGS):
        long = 0.440 if forward > 0 else 0.360

        def shape(u, v, s=s, forward=forward, root=root, long=long):
            # a blade: straight in front, notched behind
            wide = (0.082 if u * forward > 0 else 0.082 - 0.030 * ((v * 4) % 1)) * (1 - v) ** 0.55 * min(1, 0.35 + 4 * v)
            return root + Vector((s * v * long, v * long * forward + u * wide * (1 if forward > 0 else 1.1), 0.030 * v + 0.06 * v * v))
        put(f"wing_{n}", "glass", grown(shape, 16, 26, 0.010))
        front = 1 if forward > 0 else -1
        put(f"wing_{n}", "chalk", cable([Vector(shape(front * 0.9, v)) for v in (0.0, 0.35, 0.70, 0.97)], [0.016, 0.012, 0.009, 0.004], 10, 8))
    # thin legs that hang down, folded
    for i in range(6):
        s = 1 if i < 3 else -1
        y = 0.060 - 0.050 * (i % 3)
        put("body", "chalk", cable([MID + Vector((s * 0.040, y, -0.040)), MID + Vector((s * 0.100, y - 0.010, -0.075)), MID + Vector((s * 0.085, y - 0.060, -0.175)), MID + Vector((s * 0.095, y - 0.110, -0.235))], [0.011, 0.009, 0.007, 0.003], 10, 8))
    return lumps


def off(*p):
    return tuple(MID + Vector(p))


bones = {
    "body": (off(0, -0.050, 0), off(0, 0.100, 0), None),
    "head": (off(0, 0.095, 0), off(0, 0.190, 0), "body"),
    "needle": (off(0, 0.170, -0.020), off(0, 0.235, -0.160), "head"),
    "tail_0": (off(0, -0.050, 0.005), off(0, -0.200, -0.010), "body"),
    "tail_1": (off(0, -0.200, -0.010), off(0, -0.375, -0.130), "tail_0"),
}
for n, (s, forward, root) in enumerate(WINGS):
    bones[f"wing_{n}"] = (tuple(root), tuple(root + Vector((s * 0.3, 0, 0))), "body")


def weigh(part, p):
    if part == "tail":
        k = smooth_step(-0.14, -0.26, p.y)
        return {"tail_0": 1 - k, "tail_1": k}
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff == "rose":
        return 1.2
    if part == "tail" and stuff == "void":
        return 1.05 + 0.5 * noise.noise(p * 26)
    if part.startswith("wing") and stuff == "glass":
        return 0.40 * smooth_step(0.24, 0.05, abs(p.x))
    return 0.0


def walk(t):
    """Two strokes of its wings a cycle, the hind pair a little behind the front pair."""
    turn = 2 * math.pi
    pose = {
        "body": (turned((1, 0, 0), -0.10 + 0.04 * math.sin(turn * t)), (0, 0, 0.022 * math.sin(turn * t))),
        "head": (turned((1, 0, 0), 0.08 * math.sin(turn * t + 1)), (0, 0, 0)),
        "needle": (turned((1, 0, 0), 0.07 * math.sin(turn * t + 2)), (0, 0, 0)),
        "tail_0": (turned((1, 0, 0), 0.10 * math.sin(turn * t - 0.8)), (0, 0, 0)),
        "tail_1": (turned((1, 0, 0), 0.16 * math.sin(turn * t - 1.6)), (0, 0, 0)),
    }
    for n, (s, forward, _) in enumerate(WINGS):
        beat = math.sin(2 * turn * t + (0 if forward > 0 else 1.1))
        pose[f"wing_{n}"] = (turned((0, 1, 0), -s * (0.12 + 0.62 * beat)) @ turned((1, 0, 0), 0.20 * math.cos(2 * turn * t + (0 if forward > 0 else 1.1))), (0, 0, 0))
    return pose


def death(t):
    """The wings lock, it spins down needle first and ends on its back."""
    fall = min(1, t / 0.72) ** 2
    over = smooth_step(0.10, 0.80, t)
    knock = 0.05 * math.sin(math.pi * min(1, max(0, (t - 0.72) / 0.2)))
    pose = {
        "body": (turned((0, 0, 1), 3.6 * over) @ turned((0, 1, 0), 2.75 * over) @ turned((1, 0, 0), -0.6 * math.sin(math.pi * over)), (0.05 * over, 0, -(MID.z - 0.085) * fall + knock)),
        "needle": (turned((1, 0, 0), 0.9 * over), (0, 0, 0)),
        "tail_0": (turned((1, 0, 0), -0.25 * over), (0, 0, 0)),
        "tail_1": (turned((1, 0, 0), 0.60 * over), (0, 0, 0)),
    }
    for n, (s, forward, _) in enumerate(WINGS):
        up = 0.9 * math.sin(math.pi * min(1, t / 0.75)) + 0.10
        pose[f"wing_{n}"] = (turned((0, 1, 0), -s * (up - 0.22 * over)) @ turned((0, 0, 1), s * (0.25 if n % 2 else -0.2) * over), (0, 0, 0))
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("siphon", build, bones, weigh, ember, walk, death, budget=2600, height=0.86, distance=1.9, walk_frames=12, death_frames=22, voxel=0.0036, uneven=0.25, light="rose")
