"""The pulse turret, level 1: twin barrels on a turning head.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/pulse_turret.py

The game turns `head` and kicks `barrels` back along y.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

start()
flat = math.pi / 6

# the foot: a hexagonal plate with a glowing seam, bolted down at the corners
add(rings([(0, 0.44), (0.05, 0.44), (0.10, 0.37)], 6, flat), "hull", bevel=0.012)
add(rings([(0.10, 0.315), (0.125, 0.315)], 6, flat), "cyan")
add(rings([(0.125, 0.34), (0.17, 0.33), (0.30, 0.20)], 6, flat), "hull", bevel=0.012)
for i in range(6):
    a = flat + i * math.pi / 3
    add(box((0.15, 0.12, 0.11), (0, 0.405, 0.055)), "dark", bevel=0.012, matrix=Matrix.Rotation(a - math.pi / 2, 4, "Z"))
add(rings([(0.29, 0.15), (0.37, 0.15)], 32), "dark", bevel=0.01)

head = pivot("head", (0, 0, 0.37))
add(rings([(0, 0.19), (0.04, 0.21), (0.06, 0.21)], 32), "hull", head, bevel=0.008)
add(box((0.27, 0.40, 0.20), (0, -0.02, 0.16), taper=0.78), "hull", head, bevel=0.025)
add(box((0.15, 0.24, 0.05), (0, -0.05, 0.275), taper=0.7), "dark", head, bevel=0.012)
# cheeks
for x in (-1, 1):
    add(box((0.07, 0.30, 0.15), (x * 0.165, -0.03, 0.15), taper=0.8), "dark", head, bevel=0.018)
    add(box((0.012, 0.17, 0.025), (x * 0.203, -0.04, 0.165)), "cyan", head)
# the power cell at the back
add(rings([(-0.11, 0.065), (0.11, 0.065)], 32), "cyan", head, matrix=Matrix.Translation((0, -0.255, 0.16)) @ Matrix.Rotation(math.pi / 2, 4, "Y"))
for x in (-0.10, 0, 0.10):
    add(rings([(-0.018, 0.08), (0.018, 0.08)], 32), "dark", head, bevel=0.006, matrix=Matrix.Translation((x, -0.255, 0.16)) @ Matrix.Rotation(math.pi / 2, 4, "Y"))
# the eye it aims with
add(box((0.10, 0.02, 0.022), (0, 0.178, 0.215)), "cyan", head)

barrels = pivot("barrels", (0, 0.16, 0.13), head)
for x in (-0.062, 0.062):
    add(between((x, -0.02, 0), (x, 0.14, 0), 0.046, 0.042, 24), "dark", barrels, bevel=0.006)
    add(between((x, 0.14, 0), (x, 0.30, 0), 0.027, 0.027, 24), "hull", barrels)
    add(between((x, 0.175, 0), (x, 0.195, 0), 0.034, 0.034, 24), "cyan", barrels)
    add(between((x, 0.225, 0), (x, 0.245, 0), 0.034, 0.034, 24), "cyan", barrels)
    add(between((x, 0.29, 0), (x, 0.35, 0), 0.042, 0.036, 24), "dark", barrels, bevel=0.006)

finish("pulse_turret", height=0.32)
