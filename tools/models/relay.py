"""The relay: a mast that sends power along six arms to the six hexes round it, under the sign for "stronger":
arrows that point up."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def up(parent, y, wide, thick=0.030):
    """An arrow head that points up the picture, lying in a plane that faces the game's camera."""
    w, t = wide, wide * 0.44
    shape = [(-w, -w * 0.62), (0, w * 0.38), (w, -w * 0.62), (w, -w * 0.62 + t), (0, w * 0.38 + t), (-w, -w * 0.62 + t)]
    at = move(0, 0, 0.10) @ tilt(32) @ move(0, y, 0)
    add(plate(shape, thick), "gold", parent, bevel=0.004, matrix=at)
    add(plate([(x * 1.13, (v - 0.10 * w) * 1.16 + 0.10 * w) for x, v in shape], thick * 0.6), "dark", parent, bevel=0.004, matrix=at @ move(0, 0, -thick * 0.35))


def build():
    # ── a small foot, and an arm towards each neighbour with arrows that point there ──
    add(rings([(0, 0.21), (0.05, 0.21), (0.11, 0.15)], 6, 0), "hull", bevel=0.007)
    for turn in around(6, 30):
        add(profile([(0.12, 0), (0.44, 0), (0.44, 0.030), (0.40, 0.045), (0.12, 0.060)], 0.150), "hull", bevel=0.007, matrix=turn)
        add(box((0.150, 0.050, 0.060), (0, 0.455, 0.030)), "dark", bevel=0.008, matrix=turn)
        add(box((0.105, 0.012, 0.020), (0, 0.480, 0.035)), "gold", matrix=turn)
        for k in range(2):
            add(plate(CHEVRON, 0.012, 0.125), "gold", matrix=turn @ move(0, 0.245 + 0.105 * k, 0.057 - 0.006 * k) @ tilt(-3))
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
    add(rings([(0.10, 0.028), (0.66, 0.022)], 10), "gold", smooth="round")
    add(rings([(0.64, 0.050), (0.66, 0.070), (0.69, 0.070), (0.71, 0.050)], 16), "dark", smooth="round")
    # ── what turns on top: a collar with three lamps; above it the sign, which stands still: two arrows, as one alone would be a direction ──
    turning = pivot("spin", (0, 0, 0.71))
    add(rings([(0, 0.060), (0.03, 0.060), (0.05, 0.035)], 12), "hull", turning, smooth="round")
    for turn in around(3, 0):
        add(between((0, 0.05, 0.015), (0, 0.105, 0.015), 0.010, 0.008, 6), "steel", turning, matrix=turn)
        add(ball(0.020, (0, 0.115, 0.015), (10, 8)), "white", turning, smooth=True, matrix=turn)
    sign = pivot("sign", (0, 0, 0.71))
    add(between((0, 0, 0.03), (0, 0, 0.10), 0.018, 0.014, 8), "dark", sign)
    up(sign, -0.045, 0.140)
    up(sign, 0.050, 0.120)
    pivot("muzzle_0", (0, 0, 0.71))

    # ── level 2: a ring of light round the mast, low and wide ──
    def halo(parent, r, z, thick):
        add(torus(r, thick, 48, 8), "hull", parent, smooth=True, matrix=move(0, 0, z))
        add(torus(r, thick * 0.55, 48, 6), "gold", parent, smooth=True, matrix=move(0, 0, z + thick * 0.75))
        for turn in around(3, 0):
            add(box((0.016, r - 0.06, 0.016), (0, (r + 0.06) / 2, z)), "dark", parent, bevel=0.003, matrix=turn)

    halo(grown(2), 0.215, 0.28, 0.018)
    # ── level 3: a second ring, and lamps on the arms ──
    more = grown(3)
    halo(more, 0.165, 0.42, 0.016)
    for turn in around(6, 30):
        add(rings([(0.03, 0.045), (0.10, 0.030), (0.11, 0.052), (0.125, 0.052)], 12), "dark", more, smooth="round", matrix=turn @ move(0, 0.440))
        add(rings([(0.124, 0.040), (0.132, 0.036)], 12), "gold", more, smooth="round", matrix=turn @ move(0, 0.440))
    up(grown(2, sign), 0.133, 0.100)
    # ── level 4: a third ring and white blades along the mast ──
    more = grown(4)
    halo(more, 0.120, 0.555, 0.014)
    for turn in around(3, 60):
        add(profile([(0.12, 0.05), (0.20, 0.05), (0.17, 0.20), (0.085, 0.60), (0.070, 0.60), (0.105, 0.20)], 0.030), "pale", more, bevel=0.005, matrix=turn)


if __name__ == "__main__":
    make("relay", build, height=0.40, distance=2.5, pose={"spin": (0, 0, 0, 45)})
