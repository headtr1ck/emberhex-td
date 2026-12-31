"""Where the creatures come from: a shaft down to the glowing deep, with teeth of horn and eggs round it.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/cave.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from shaft import *

EGGS = [
    (Vector(at), r, 0.0)
    for at, r in (((-0.34, -0.20, 0.00), 0.080), ((-0.45, -0.40, -0.14), 0.095), ((0.37, -0.26, -0.03), 0.090), ((0.50, -0.50, -0.24), 0.085), ((0.44, -0.40, -0.12), 0.065), ((-1.08, -0.72, 0.10), 0.100), ((-1.12, -0.90, 0.09), 0.075), ((1.10, -0.86, 0.10), 0.095), ((0.88, -0.34, 0.08), 0.075))
]


def build():
    lumps = []

    def put(part, stuff, bm):
        lumps.append((add(bm, stuff, smooth=True), part))

    cave(put, "rock", "horn")
    # what they have built grips the rock and creeps out over the ground
    for k, (x, y) in enumerate(((-0.62, -0.22), (0.64, -0.26), (-0.92, -0.62), (0.94, -0.70), (-0.98, -1.20), (0.98, -1.28))):
        d = Vector((x, (y + 0.8) * 0.9, 0)).normalized()
        foot = Vector((x * 0.80, y * 0.95, 0.30))
        put("root", "shell", cable([foot, foot + d * 0.20 + Vector((0, 0, 0.10)), foot + d * 0.42 - Vector((0, 0, 0.12)), foot + d * 0.60 - Vector((0, 0, 0.29))], [0.080, 0.075, 0.050, 0.014], 14, 8))
    for at, r, _ in EGGS:
        put("eggs", "flesh", lump(at, (r, r, r * 1.2)))
    return lumps


def ember(part, stuff, p):
    if part == "eggs":
        return 1.1 * young(p, EGGS, (0, 0, -0.2))
    return 0.60 * depth(p) * (1 + 0.9 * noise.noise(p * 5))


if __name__ == "__main__":
    make_still("cave", build, ember, budget=8000, height=0.0, distance=5.5, voxel=0.0115, veins={"rock": (5, 0.022, 0.45)})
