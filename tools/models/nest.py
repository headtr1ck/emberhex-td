"""The nest the creatures come out of: a mound of what they chewed, full of holes, with eggs round it.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/nest.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(47)
MOUTH = Vector((0, 0.10, 0.42))  # the great hole on top, tipped forward
HOLES = [(Vector((-0.33, 0.16, 0.20)), 0.075), (Vector((0.35, 0.05, 0.22)), 0.085), (Vector((-0.24, -0.27, 0.27)), 0.070), (Vector((0.20, -0.34, 0.21)), 0.080), (Vector((0.05, 0.42, 0.12)), 0.095), (Vector((-0.03, -0.36, 0.17)), 0.085)]
EGGS = []
for k in range(13):
    a = k * 2.39996 + 0.5
    r = 0.47 + 0.07 * math.sin(k * 5.1)
    EGGS.append((Vector((r * math.cos(a), r * math.sin(a), 0.045 + 0.02 * (k % 3))), chance.uniform(0.065, 0.095), chance.uniform(0, 6.28)))


def ring(at, way, r, thick, n=10, rough=0.15):
    """A swollen lip round a hole."""
    q = Vector(way).normalized().to_track_quat("Z", "Y")
    points = [Vector(at) + q @ Vector((r * math.cos(a), r * math.sin(a), thick * rough * chance.uniform(-3, 3))) for a in (2 * math.pi * i / n for i in range(n))]
    return cable(points + points[:1], [thick * chance.uniform(0.8, 1.3) for _ in points] + [thick], 14, 6)


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # the mound, hollow on top
    bm = rings([(0.0, 0.56), (0.05, 0.54), (0.14, 0.46), (0.25, 0.37), (0.36, 0.30), (0.43, 0.260), (0.455, 0.220), (0.40, 0.185), (0.28, 0.160), (0.16, 0.10)], 72)
    for v in bm.verts:
        a = math.atan2(v.co.y, v.co.x)
        k = 1 + 0.10 * math.sin(a * 3 + 1) + 0.06 * math.sin(a * 7 + v.co.z * 9)
        v.co.x, v.co.y = v.co.x * k, v.co.y * k + 0.22 * max(0, v.co.z - 0.05) * 0.6
    put("mound", "shell", bm)
    put("mouth", "flesh", lump(MOUTH + Vector((0, -0.02, -0.17)), (0.195, 0.195, 0.090)))
    put("mound", "shell", ring(MOUTH + Vector((0, -0.01, 0.02)), (0, 0.15, 1), 0.240, 0.040, 15))
    # great hooked spines close over the mouth
    for k in range(9):
        a = 2 * math.pi * (k + 0.25) / 9  # (none in the middle in front: it looked like an eye)
        d = Vector((math.cos(a), math.sin(a), 0))
        long = chance.uniform(0.85, 1.25)
        foot = MOUTH + d * 0.255 + Vector((0, 0, -0.03))
        put("mound", "shell", cable([foot - Vector((0, 0, 0.06)), foot + d * 0.055 + Vector((0, 0, 0.12 * long)), foot - d * 0.015 + Vector((0, 0, 0.245 * long))], [0.052, 0.036, 0.020], 14, 8))
        put("mound", "horn", cable([foot + d * 0.045 + Vector((0, 0, 0.17 * long)), foot - d * 0.020 + Vector((0, 0, 0.255 * long)), foot - d * 0.095 + Vector((0, 0, 0.300 * long))], [0.028, 0.020, 0.005], 12, 8))
    # smaller holes in its sides, with something warm behind
    for at, r in HOLES:
        way = Vector((at.x, at.y, 0.12))
        put("mound", "shell", ring(at + way.normalized() * 0.055, way, r * 1.15, r * 0.42, 9))
        put("hole", "flesh", lump(at + way.normalized() * 0.018, r * 0.98))
    # roots that hold on to the ground
    for k in range(11):
        a = 2 * math.pi * k / 11 + chance.uniform(-0.15, 0.15)
        d = Vector((math.cos(a), math.sin(a), 0))
        side = Vector((-d.y, d.x, 0)) * chance.uniform(-0.09, 0.09)
        r = 0.60 + chance.uniform(-0.05, 0.02)
        put("mound", "shell", cable([d * 0.30 + Vector((0, 0, 0.30)), d * 0.43 + side * 0.5 + Vector((0, 0, 0.150)), d * 0.53 + side + Vector((0, 0, 0.045)), d * r + side * 1.6 + Vector((0, 0, 0.008))], [0.055, 0.052, 0.036, 0.010], 14, 8))
    for at, r, _ in EGGS:
        put("eggs", "flesh", lump(at, (r, r, r * 1.15)))
    return lumps


def ember(part, stuff, p):
    if part == "eggs":
        return 1.2 * young(p, EGGS, (0, 0, -0.2))
    if part == "mouth":
        d = math.hypot(p.x, p.y - MOUTH.y)
        return 0.9 * smooth_step(0.03, 0.17, d) + 0.2 * noise.noise(p * 18)
    if part == "hole":
        at, r = min(HOLES, key=lambda h: (h[0] - p).length)
        out = Vector((at.x, at.y, 0.12)).normalized()
        q = p - at
        return 0.15 + 1.3 * smooth_step(0.95, 0.2, (q - out * q.dot(out)).length / r)
    if part == "mound" and stuff == "shell":  # the light of the mouth on its inside
        d = math.hypot(p.x, p.y - MOUTH.y)
        return 0.5 * smooth_step(0.24, 0.15, d) * smooth_step(0.46, 0.30, p.z) * smooth_step(0.10, 0.2, p.z)
    return 0.0


make_still("nest", build, ember, budget=5000, height=0.22, distance=2.5, voxel=0.0050)
