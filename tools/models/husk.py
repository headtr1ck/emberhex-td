"""The husk: a dead crawler that something else has moved into. Its shell has gone to chalk, its ember is
out, and glass grows from its back.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/husk.py
"""
import random
import runpy
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(12)


def more():
    lumps = []
    for y, z, x, long, thick, count in ((-0.190, 0.275, 0.030, 0.310, 0.046, 3), (-0.040, 0.260, -0.055, 0.210, 0.036, 3), (0.085, 0.245, 0.045, 0.130, 0.026, 2)):
        lumps += [(add(bm, "glass", smooth=True), "body") for bm in cluster(chance, (x, y, z), (x * 5, -0.35, 1), long, thick, count)]
    lumps += [(add(bm, "glass", smooth=True), "head") for bm in cluster(chance, (-0.045, 0.215, 0.180), (-0.55, 0.7, 1), 0.150, 0.024, 2)]
    return lumps


disguise.update(
    name="husk",
    more=more,
    light="rose",
    budget=2700,
    veins={"shell": (8, 0.05, 0.50)},
    tones={
        "shell": ((0.70, 0.66, 0.72), (0.42, 0.37, 0.47)),
        "flesh": ((0.030, 0.016, 0.034), (0.010, 0.005, 0.014)),
        "horn": ((0.62, 0.34, 0.52), (0.34, 0.12, 0.32)),
        "orange": ((1.0, 0.02, 0.22), (1.0, 0.06, 0.32)),
    },
)
runpy.run_path(str(Path(__file__).with_name("crawler.py")))
