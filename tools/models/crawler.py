"""The crawler: a low, six-legged beetle that glows between its shell plates.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/crawler.py

The game moves `leg_0` to `leg_5` (left front to back, then right) and `head`.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *

start()
body = pivot("body", (0, 0, 0.17))

# what glows inside, seen in the gaps between the plates
add(dome((0.150, 0.265, 0.128), (0, -0.03, 0), cut=-0.7), "orange", body, smooth=True)
add(dome((0.145, 0.27, 0.10), (0, -0.03, -0.02), cut=-0.9), "flesh", body, smooth=True)
# overlapping plates, largest in the middle, each tipped up a little at the back
for y, w, l, h, tip in ((0.135, 0.150, 0.095, 0.125, 6), (0.015, 0.185, 0.095, 0.160, 3), (-0.110, 0.175, 0.090, 0.150, -4), (-0.225, 0.130, 0.085, 0.110, -12)):
    plate = dome((w, l, h), (0, 0, 0), cut=0.02)
    add(plate, "shell", body, smooth=True, matrix=Matrix.Translation((0, y, 0.0)) @ Matrix.Rotation(math.radians(tip), 4, "X"))
    # a row of spines along the back
    add(between((0, y - 0.02, h * 0.93), (0, y - 0.075, h * 1.32), 0.020, 0.002, 12), "shell", body)

head = pivot("head", (0, 0.20, -0.01), body)
add(dome((0.095, 0.10, 0.075), (0, 0.03, 0), cut=-0.5), "shell", head, smooth=True)
for x in (-1, 1):
    add(dome((0.021, 0.021, 0.021), (x * 0.050, 0.108, 0.026), cut=-1, detail=(20, 14)), "orange", head, smooth=True)
    add(dome((0.012, 0.012, 0.012), (x * 0.078, 0.080, 0.038), cut=-1, detail=(16, 10)), "orange", head, smooth=True)
    # jaws
    add(between((x * 0.055, 0.10, -0.02), (x * 0.075, 0.175, -0.035), 0.020, 0.014, 14), "flesh", head)
    add(between((x * 0.075, 0.172, -0.035), (x * 0.022, 0.235, -0.045), 0.015, 0.002, 14), "shell", head)

n = 0
for x in (-1, 1):
    for y, reach in ((0.12, 0.13), (-0.01, 0.0), (-0.14, -0.15)):
        leg = pivot(f"leg_{n}", (x * 0.12, y, -0.02), body)
        n += 1
        knee = (x * 0.15, reach * 0.55, 0.085)
        foot = (x * 0.245, reach, -0.150)
        add(between((0, 0, 0), knee, 0.026, 0.020, 14), "flesh", leg, smooth=True)
        add(dome((0.027, 0.027, 0.027), knee, cut=-1, detail=(18, 12)), "shell", leg, smooth=True)
        add(between(knee, foot, 0.024, 0.004, 14), "shell", leg, smooth=True)

finish("crawler", height=0.14, distance=2.0)
