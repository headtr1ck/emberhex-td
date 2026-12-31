"""The hollowed titan: the hive's greatest, killed and put on like a coat. Boss of the glass desert.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/hulk.py
"""
import random
import runpy
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

chance = random.Random(77)


def more():
    lumps = []
    for part, x, y, z, wx, wy, long, thick, count in (
        # one ridge of great blades down its back
        ("chest", 0.000, 0.330, 1.270, 0.10, 0.10, 0.620, 0.130, 1),
        ("chest", 0.010, 0.060, 1.220, -0.08, -0.25, 0.780, 0.150, 3),
        ("hips", 0.000, -0.240, 1.080, 0.08, -0.50, 0.660, 0.130, 3),
        ("hips", 0.000, -0.520, 0.980, -0.05, -0.85, 0.480, 0.105, 1),
        # and horns that have grown on over the old ones
        ("head", 0.240, 0.850, 1.060, 1.00, 0.55, 0.420, 0.070, 1),
        ("head", -0.240, 0.850, 1.060, -1.00, 0.55, 0.420, 0.070, 1),
        ("thigh_0", 0.500, 0.470, 0.760, 1.00, 0.10, 0.240, 0.048, 4),
        ("thigh_3", -0.420, -0.500, 0.700, -1.00, -0.20, 0.220, 0.044, 4),
    ):
        lumps += [(add(bm, "glass", smooth=True), part) for bm in cluster(chance, (x, y, z), (wx, wy, 1), long, thick, count)]
    return lumps


disguise.update(
    name="hulk",
    more=more,
    light="rose",
    budget=12000,
    veins={"shell": (6, 0.05, 0.50)},
    tones={
        "shell": ((0.70, 0.66, 0.72), (0.42, 0.37, 0.47)),
        "flesh": ((0.030, 0.016, 0.034), (0.010, 0.005, 0.014)),
        "horn": ((0.62, 0.34, 0.52), (0.34, 0.12, 0.32)),
        "orange": ((1.0, 0.02, 0.22), (1.0, 0.06, 0.32)),
    },
)
runpy.run_path(str(Path(__file__).with_name("titan.py")))
