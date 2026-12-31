"""Where the hollow ones come up: the ground has cracked open, and glass has grown out of the deep.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/rift.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from shaft import *


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    cave(put, "chalk", "glass")
    # crystals: the largest behind, like a hand that comes out of it
    for k, (x, y, long, thick) in enumerate(((0.0, -1.78, 1.10, 0.130), (-0.46, -1.66, 0.86, 0.110), (0.50, -1.68, 0.92, 0.112), (-0.92, -1.20, 0.72, 0.098), (0.94, -1.28, 0.70, 0.098), (-0.88, -0.66, 0.50, 0.078), (0.90, -0.72, 0.48, 0.078), (-0.62, -0.26, 0.32, 0.056), (0.64, -0.30, 0.30, 0.056))):
        d = Vector((x, (y + 0.8) * 0.8, 0)).normalized()
        put("glass", "glass", crystal((x, y, 0.10), d * 0.45 + Vector((0, 0, 1)), long, thick, 6, k))
        put("glass", "glass", crystal((x * 1.08, y - 0.03, 0.08), d * 1.0 + Vector((0, 0, 1)), long * 0.5, thick * 0.65, 6, k + 0.4))
    return lumps


def ember(part, stuff, p):
    if part in ("glass", "tooth"):
        return 0.6 * smooth_step(0.75, 0.05, p.z)
    return 0.75 * depth(p) * (1 + 0.5 * noise.noise(p * 11))


make_still("rift", build, ember, budget=8000, height=0.0, distance=5.5, voxel=0.0115, light="rose", tones={"chalk": ((0.34, 0.31, 0.37), (0.17, 0.14, 0.21))})
