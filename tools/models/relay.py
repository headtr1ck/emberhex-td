"""The relay: a mast that sends power along six arms to the six hexes round it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def dish(parent, at, r):
    add(rings([(0.0, r * 0.18), (r * 0.10, r * 0.60), (r * 0.36, r), (r * 0.42, r), (r * 0.18, r * 0.56), (r * 0.10, r * 0.10)], 24), "pale", parent, smooth="round", matrix=at)
    add(torus(r, r * 0.05, 24, 6), "cyan", parent, smooth=True, matrix=at @ move(0, 0, r * 0.40))
    for k in range(3):
        a = 2 * math.pi * k / 3
        add(between((r * 0.7 * math.cos(a), r * 0.7 * math.sin(a), r * 0.24), (0, 0, r * 0.66), r * 0.035, r * 0.03, 5), "steel", parent, matrix=at)
    add(ball(r * 0.14, (0, 0, r * 0.68), (10, 8)), "white", parent, smooth=True, matrix=at)


def build():
    # ── a small foot, and an arm towards each neighbour with arrows that point there ──
    add(rings([(0, 0.21), (0.05, 0.21), (0.11, 0.15)], 6, 0), "hull", bevel=0.007)
    for turn in around(6, 30):
        add(profile([(0.12, 0), (0.44, 0), (0.44, 0.030), (0.40, 0.045), (0.12, 0.060)], 0.115), "hull", bevel=0.007, matrix=turn)
        add(box((0.150, 0.050, 0.060), (0, 0.455, 0.030)), "dark", bevel=0.008, matrix=turn)
        add(box((0.105, 0.012, 0.020), (0, 0.480, 0.035)), "cyan", matrix=turn)
        for k in range(3):
            add(plate(CHEVRON, 0.010, 0.082), "cyan", matrix=turn @ move(0, 0.240 + 0.070 * k, 0.057 - 0.005 * k) @ tilt(-3))
    # ── the mast: three legs that meet, with rungs ──
    for turn in around(3, 0):
        add(between((0, 0.125, 0.09), (0, 0.045, 0.66), 0.018, 0.012, 10), "hull", smooth="round", matrix=turn)
        for z in (0.20, 0.32, 0.44, 0.56):
            r = 0.125 - 0.080 * (z - 0.09) / 0.57
            r2 = 0.125 - 0.080 * (z + 0.12 - 0.09) / 0.57
            x, y = r * math.sin(math.radians(120)), r * math.cos(math.radians(120))
            add(between((0, r, z), (x, y, z), 0.008, 0.008, 6), "steel", matrix=turn)
            if z < 0.5:
                add(between((0, r, z), (r2 * math.sin(math.radians(120)), r2 * math.cos(math.radians(120)), z + 0.12), 0.006, 0.006, 5), "steel", matrix=turn)
    add(rings([(0.10, 0.028), (0.66, 0.022)], 10), "cyan", smooth="round")
    add(rings([(0.64, 0.050), (0.66, 0.070), (0.69, 0.070), (0.71, 0.050)], 16), "dark", smooth="round")
    # ── what turns on top: two dishes back to back and a beacon ──
    turning = pivot("spin", (0, 0, 0.71))
    add(rings([(0, 0.045), (0.05, 0.040), (0.10, 0.022)], 12), "hull", turning, smooth="round")
    for a in (90, -90):
        dish(turning, spin_z(a) @ move(0, 0.045, 0.045) @ tilt(-52), 0.120)
    add(between((0, 0, 0.09), (0, 0, 0.215), 0.007, 0.004, 6), "steel", turning)
    add(ball(0.022, (0, 0, 0.225), (12, 8)), "white", turning, smooth=True)
    pivot("muzzle_0", (0, 0, 0.71))

    # ── level 2: a ring of light round the mast, low and wide ──
    def halo(parent, r, z, thick):
        add(torus(r, thick, 48, 8), "hull", parent, smooth=True, matrix=move(0, 0, z))
        add(torus(r, thick * 0.55, 48, 6), "cyan", parent, smooth=True, matrix=move(0, 0, z + thick * 0.75))
        for turn in around(3, 0):
            add(box((0.016, r - 0.06, 0.016), (0, (r + 0.06) / 2, z)), "dark", parent, bevel=0.003, matrix=turn)

    halo(grown(2), 0.255, 0.28, 0.018)
    # ── level 3: a second ring, and lamps on the arms ──
    more = grown(3)
    halo(more, 0.190, 0.42, 0.016)
    for turn in around(6, 30):
        add(rings([(0.03, 0.028), (0.15, 0.022), (0.16, 0.030), (0.175, 0.030)], 10), "dark", more, smooth="round", matrix=turn @ move(0, 0.440))
        add(crystal(0.032, 0.03, 0.075, 6), "cyan", more, matrix=turn @ move(0, 0.440, 0.205))
    # ── level 4: a third ring, two more dishes, white blades along the mast ──
    more = grown(4)
    halo(more, 0.135, 0.555, 0.014)
    for turn in around(3, 60):
        add(profile([(0.12, 0.05), (0.20, 0.05), (0.17, 0.20), (0.085, 0.60), (0.070, 0.60), (0.105, 0.20)], 0.030), "pale", more, bevel=0.005, matrix=turn)
    more = grown(4, turning)
    for a in (0, 180):
        dish(more, spin_z(a) @ move(0, 0.045, 0.045) @ tilt(-52), 0.120)


if __name__ == "__main__":
    make("relay", build, height=0.40, distance=2.5, pose={"spin": (0, 0, 0, 45)})
