"""The geode: a boulder of chalk on four stumps, split open at the front and full of glass.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/geode.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(21)
BALL = Vector((0, -0.010, 0.285))
R = 0.245
LEGS = [  # hip, knee, foot
    [Vector((s * x, y, z)) for x, y, z in points]
    for s in (1, -1)
    for points in (((0.130, 0.105, 0.175), (0.235, 0.165, 0.150), (0.245, 0.195, 0.035)), ((0.130, -0.135, 0.175), (0.230, -0.180, 0.145), (0.240, -0.215, 0.035)))
]
# where it has burst open: forwards and up, a wide mouth
OPEN = Vector((0.10, 0.80, 0.85)).normalized()


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # one boulder with broad faces, its front struck off
    side = OPEN.orthogonal().normalized()
    bm = boulder((0, 0, 0), (R, R * 1.06, R * 0.90), 17, 26)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=OPEN * R * 0.60, plane_no=OPEN, clear_outer=True)
    bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary])
    bm.transform(Matrix.Translation(BALL))
    put("body", "chalk", bm)
    # the broken edge stands up round it like the shell of an egg, and there is light in the hole
    put("body", "void", lump(BALL + OPEN * R * 0.50, (R * 0.60, R * 0.60, R * 0.30)))
    for i in range(9):
        a = 2 * math.pi * i / 9 + chance.uniform(-0.1, 0.1)
        d = Quaternion(OPEN, a) @ side
        put("body", "chalk", crystal(BALL + d * R * 0.70 + OPEN * R * 0.42, OPEN + d * 0.42, R * chance.uniform(0.38, 0.60), 0.060, 4, a, 0.7))
    # ledges, so that it isn't too even
    for i, (x, y, z, r) in enumerate(((0.17, -0.10, 0.10, 0.085), (-0.18, -0.06, 0.06, 0.095), (0.02, -0.22, 0.05, 0.10), (0.14, 0.14, -0.08, 0.075), (-0.15, 0.13, -0.07, 0.080))):
        put("body", "chalk", boulder(BALL + Vector((x, y, z)), (r, r, r * 0.8), 30 + i, 7, i))
    # what grows in there
    for i in range(12):
        d = (OPEN + Quaternion(OPEN, i * 2.4) @ side * 0.17 * math.sqrt(i)).normalized()
        put("body", "glass", crystal(BALL + d * R * 0.45, d, R * (1.10 - 0.035 * i) * chance.uniform(0.85, 1.1), 0.040 - 0.0013 * i, 6, i * 0.7))
    # a blunt head below the mouth, with a brow, two eyes and tusks of glass
    face = Vector((0, 0.255, 0.215))
    put("head", "chalk", boulder(face, (0.105, 0.095, 0.075), 51, 12))
    put("head", "chalk", boulder(face + Vector((0, 0.035, 0.050)), (0.110, 0.080, 0.034), 52, 9))
    for s in (-1, 1):
        put("head", "void", lump(face + Vector((s * 0.052, 0.080, 0.008)), (0.034, 0.024, 0.022)))
        put("head", "rose", lump(face + Vector((s * 0.052, 0.094, 0.008)), (0.025, 0.018, 0.014), -s * 0.4))
        put("head", "glass", crystal(face + Vector((s * 0.070, 0.050, -0.030)), (s * 0.55, 1, 0.45), 0.130, 0.021, 5, 0, 0.7))
    # plates down its back
    for i, (y, z, w) in enumerate(((-0.130, 0.215, 0.095), (-0.215, 0.120, 0.105), (-0.250, 0.000, 0.095))):
        put("body", "chalk", crystal(BALL + Vector((0, y * 0.86, z * 0.86)), (0, y, z + 0.09), 0.110, w * 0.75, 4, math.pi / 4, 0.8))
    for i, (hip, knee, foot) in enumerate(LEGS):
        put(f"thigh_{i}", "void", cable([hip, hip.lerp(knee, 0.5), knee], [0.058, 0.052, 0.046], 16, 6))
        put(f"thigh_{i}", "chalk", boulder(hip.lerp(knee, 0.75) + Vector((0, 0, 0.020)), (0.066, 0.066, 0.056), 80 + i, 12, i))
        put(f"shin_{i}", "void", cable([knee, foot], [0.044, 0.050], 14, 4))
        put(f"shin_{i}", "chalk", boulder(foot + Vector((0, 0.008, 0.012)), (0.068, 0.076, 0.052), 90 + i, 12, i * 0.7))
    return lumps


bones = {"body": ((0, -0.100, 0.270), (0, 0.150, 0.290), None), "head": ((0, 0.180, 0.220), (0, 0.330, 0.215), "body")}
for i, (hip, knee, foot) in enumerate(LEGS):
    bones[f"thigh_{i}"] = (hip, knee, "body")
    bones[f"shin_{i}"] = (knee, foot, f"thigh_{i}")


def weigh(part, p):
    return {part: 1.0}


def ember(part, stuff, p):
    if stuff == "rose":
        return 1.3
    if part != "body":
        return 0.3 if stuff == "glass" else 0.0
    if stuff == "glass":  # brightest at the roots
        return 0.85 * smooth_step(R * 1.15, R * 0.55, (p - BALL).length)
    if stuff == "void":
        return 0.9
    return 0.0


STRIDE = 0.24


def walk(t):
    """It waddles, and rocks as if it might tip over."""
    turn = 2 * math.pi
    pose = {"body": (turned((0, 1, 0), 0.11 * math.sin(turn * t)) @ turned((0, 0, 1), 0.08 * math.cos(turn * t)) @ turned((1, 0, 0), 0.05 * math.sin(2 * turn * t)), (0.022 * math.sin(turn * t), 0, 0.014 * math.sin(2 * turn * t + 0.8))), "head": (turned((0, 0, 1), -0.16 * math.cos(turn * t)) @ turned((1, 0, 0), 0.10 * math.sin(2 * turn * t)), (0, 0, 0))}
    for i, (*_, foot) in enumerate(LEGS):
        reach(bones, pose, f"thigh_{i}", f"shin_{i}", foot, tread(t + {0: 0.0, 1: 0.5, 2: 0.5, 3: 0.0}[i], foot, STRIDE, 0.055, 0.6))
    return pose


def death(t):
    """It swells, its legs go from under it, and the boulder rolls half over and lies open."""
    swell = 0.10 * math.sin(math.pi * min(1, t / 0.3))
    down = smooth_step(0.12, 0.45, t)
    roll = smooth_step(0.30, 0.85, t)
    pose = {"body": (turned((0, 1, 0), 0.9 * roll) @ turned((1, 0, 0), -0.35 * roll), (0.13 * roll, 0, -0.070 * down + 0.02 * math.sin(math.pi * roll)), (1 + swell,) * 3), "head": (turned((1, 0, 0), -0.6 * roll) @ turned((0, 0, 1), 0.4 * roll), (0, 0.03 * roll, -0.02 * roll))}
    end = {}
    for i in range(4):
        curl(bones, end, f"thigh_{i}", f"shin_{i}", 0.75, 0.5)
    pose.update(blend({}, end, down))
    return blend(walk(0), pose, smooth_step(0, 0.12, t))


make_creature("geode", build, bones, weigh, ember, walk, death, budget=2800, height=0.24, distance=1.9, walk_frames=28, death_frames=22, voxel=0.0042, uneven=0.4, light="rose")
