"""Where the hollow ones come up: the ground has cracked like an egg, and glass has grown out round the hole.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/rift.py
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(8)


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    # slabs of chalk, tipped outwards round the hole
    for k in range(9):
        a = 2 * math.pi * k / 9 + chance.uniform(-0.1, 0.1)
        d = Vector((math.cos(a), math.sin(a), 0))
        put("rim", "chalk", crystal(d * 0.37 + Vector((0, 0, -0.03)), d * 0.75 + Vector((0, 0, 1)), chance.uniform(0.20, 0.32), 0.150, 4, a, 0.75))
        put("rim", "chalk", boulder(d * 0.50 + Vector((0, 0, 0.02)), (0.13, 0.13, 0.075), k, 9, a))
    put("hole", "void", lump((0, 0, 0.020), (0.37, 0.37, 0.075), detail=(40, 20)))
    # the largest crystals behind, like a hand that comes out of it
    for k, (a, long, thick) in enumerate(((1.57, 0.78, 0.090), (2.35, 0.60, 0.075), (0.80, 0.64, 0.078), (3.10, 0.42, 0.062), (0.05, 0.46, 0.064), (3.95, 0.30, 0.050), (5.45, 0.28, 0.048))):
        d = Vector((math.cos(a), math.sin(a), 0))
        put("glass", "glass", crystal(d * 0.33, d * 0.38 + Vector((0, 0, 1)), long, thick, 6, k))
        put("glass", "glass", crystal(d * 0.41, d * 0.95 + Vector((0, 0, 1)), long * 0.5, thick * 0.65, 6, k + 0.4))
    return lumps


def ember(part, stuff, p):
    r = math.hypot(p.x, p.y)
    if part == "hole":
        return 0.7 + 1.3 * smooth_step(0.26, 0.04, r) + 0.4 * noise.noise(p * 14)
    if part == "glass":
        return 0.75 * smooth_step(0.40, 0.04, p.z)
    return 0.45 * smooth_step(0.40, 0.28, r) * smooth_step(0.22, 0.05, p.z)


make_still("rift", build, ember, budget=3600, height=0.22, distance=2.5, voxel=0.0050, light="rose")
