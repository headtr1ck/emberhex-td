"""The shard: a splinter of glass that has learned to run, on four legs like needles.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/shard.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(3)
LEGS = [  # hip, knee, toe
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (((0.020, 0.030, 0.085), (0.095, 0.075, 0.150), (0.135, 0.130, 0.003)), ((0.020, -0.030, 0.085), (0.095, -0.080, 0.145), (0.130, -0.150, 0.003)))
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # one large crystal, thrown forward like a spear, with lesser ones behind
    put("body", "glass", crystal((0, -0.070, 0.085), (0, 1, 0.16), 0.290, 0.046, 6, 0.3, 0.45))
    put("body", "glass", crystal((0.010, -0.040, 0.105), (0.25, -0.75, 1), 0.150, 0.026, 6, 0.1))
    put("body", "glass", crystal((-0.022, -0.055, 0.095), (-0.5, -1, 0.75), 0.120, 0.021, 6, 0.6))
    put("body", "glass", crystal((0.026, -0.065, 0.088), (0.6, -1.1, 0.35), 0.095, 0.018, 6, 0.2))
    put("body", "void", lump((0, -0.005, 0.078), (0.036, 0.060, 0.026)))
    for s in (-1, 1):
        put("body", "rose", lump((s * 0.036, 0.090, 0.118), (0.014, 0.036, 0.013), -s * 0.2))
    for i, (hip, knee, toe) in enumerate(LEGS):
        put(f"thigh_{i}", "void", cable([hip, hip.lerp(knee, 0.5), knee], [0.0130, 0.0115, 0.0090], 12, 6))
        put(f"thigh_{i}", "glass", crystal(hip.lerp(knee, 0.3), knee - hip, (knee - hip).length * 0.75, 0.0150, 5, 0.4, 0.3))
        put(f"shin_{i}", "glass", crystal(knee, toe - knee, (toe - knee).length, 0.0125, 5, 0.2, 0.75))
        put(f"shin_{i}", "glass", crystal(knee, knee - toe + Vector((0, 0, 0.02)), 0.045, 0.0090, 5, 0.1, 0.6))
    return lumps


bones = {"body": ((0, -0.060, 0.090), (0, 0.120, 0.105), None)}
for i, (hip, knee, toe) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, toe, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff == "rose":
        return 1.2
    if stuff == "void" and part == "body":
        return 0.9
    if part == "body":  # light that is caught in the glass
        # (most of it in front, so that it is plain which way it goes)
        return 0.75 * smooth_step(0.02, 0.16, p.y) + 0.25 * smooth_step(0.2, 0.6, 0.5 + noise.noise(p * 22))
    return 0.0


STRIDE = 0.30


def walk(t):
    turn = 2 * math.pi
    pose = {"body": (turned((1, 0, 0), 0.10 * math.sin(2 * turn * t)) @ turned((0, 0, 1), 0.10 * math.sin(turn * t)), (0, 0, 0.012 * math.sin(2 * turn * t + 0.8)))}
    for i, (*_, toe) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", toe, tread(t + (0 if i in (0, 3) else 0.5), toe, STRIDE, 0.055, 0.5))
    return pose


def death(t):
    """Its legs give way and it drops on its side like the piece of glass it is."""
    down = smooth_step(0.05, 0.45, t)
    knock = 0.18 * math.sin(math.pi * min(1, max(0, (t - 0.45) / 0.25)))
    pose = {"body": (turned((0, 0, 1), 0.7 * down) @ turned((0, 1, 0), 1.5 * down - knock) @ turned((1, 0, 0), -0.15 * down), (0.02 * down, 0, -0.050 * down + 0.05 * math.sin(math.pi * down)))}
    end = {}
    for i in range(4):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", -0.5 + 0.3 * (i % 2), 0.9 + 0.3 * (i % 3))
    pose.update(blend({}, end, smooth_step(0.1, 0.6, t)))
    return blend(walk(0), pose, smooth_step(0, 0.15, t))


make_creature("shard", build, bones, weigh, ember, walk, death, budget=850, height=0.09, distance=1.2, walk_frames=8, death_frames=14, texture=256, voxel=0.0024, uneven=0.10, light="rose")
