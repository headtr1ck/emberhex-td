"""The laser: a glowing crystal between coils, rings that gather its light, and a lens in three prongs."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def build():
    # ── three broad feet, a slim middle ──
    add(rings([(0, 0.27), (0.05, 0.27), (0.17, 0.17), (0.20, 0.17)], 6, 0), "hull", bevel=0.007)
    add(rings([(0.052, 0.274), (0.070, 0.262)], 6, 0), "magenta")
    for turn in around(3, 180):
        add(profile([(0.12, 0.0), (0.46, 0.0), (0.49, 0.030), (0.45, 0.085), (0.24, 0.165), (0.12, 0.165)], 0.17, lambda y, z: 1 - 0.35 * max(0, y - 0.2) / 0.3), "hull", bevel=0.010, matrix=turn)
        add(box((0.030, 0.17, 0.012), (0, 0, 0)), "magenta", matrix=turn @ move(0, 0.335, 0.133) @ tilt(-21))
        for x in (-0.050, 0.050):
            add(box((0.022, 0.15, 0.020), (x, 0, 0)), "dark", bevel=0.003, matrix=turn @ move(0, 0.325, 0.132) @ tilt(-21))
    for turn in around(3, 0):
        vent(turn @ move(0, 0.205, 0.120) @ tilt(-50), None, 0.12, 0.08)
    bearing(0.195, 0.155, high=0.035, teeth=16)

    head = pivot("head", (0, 0, 0.245))
    add(rings([(0, 0.170), (0.022, 0.170), (0.032, 0.155)], 32), "hull", head, smooth="round")
    # cradle
    for x in (-1, 1):
        add(profile([(-0.26, 0.09), (-0.16, 0.02), (0.10, 0.02), (0.16, 0.08), (0.13, 0.14), (-0.22, 0.14)], 0.030), "hull", head, bevel=0.007, matrix=move(x * 0.094))
    add(profile([(-0.24, 0.06), (-0.16, 0.025), (0.10, 0.025), (0.14, 0.07), (-0.22, 0.075)], 0.17), "dark", head, bevel=0.005)

    barrels = pivot("barrels", (0, 0, 0.150), head)
    # end caps and the crystal rod between them, open to the sky
    add(lathe([(-0.37, 0.055), (-0.35, 0.085), (-0.255, 0.085), (-0.245, 0.070)], 8), "hull", barrels, bevel=0.005)
    add(lathe([(-0.385, 0.030), (-0.37, 0.045)], 16), "magenta", barrels, smooth="round")
    add(lathe([(-0.25, 0.020), (-0.21, 0.052), (0.06, 0.052), (0.10, 0.020)], 6), "magenta", barrels)
    add(lathe([(0.075, 0.070), (0.085, 0.085), (0.150, 0.085), (0.175, 0.055)], 8), "hull", barrels, bevel=0.005)
    for k in range(4):  # rods that hold the caps apart
        add(lathe([(-0.26, 0.010), (0.09, 0.010)], 8), "steel", barrels, smooth="round", matrix=roll(45 + 90 * k) @ move(0.078, 0, 0))
    for y in (-0.175, -0.075, 0.025):
        add(torus(0.069, 0.010, 24, 8), "dark", barrels, smooth=True, matrix=move(0, y, 0) @ tilt(90))
    # discs that gather the light, smaller and smaller
    add(lathe([(0.15, 0.030), (0.44, 0.022)], 16), "dark", barrels, smooth="round")
    for y, r in ((0.215, 0.100), (0.275, 0.080), (0.335, 0.062)):
        add(lathe([(y - 0.010, r * 0.5), (y - 0.006, r), (y + 0.006, r), (y + 0.010, r * 0.5)], 28), "steel", barrels, smooth="round")
        add(torus(r, 0.0065, 28, 6), "magenta", barrels, smooth=True, matrix=move(0, y, 0) @ tilt(90))
    # the point
    add(lathe([(0.41, 0.018), (0.44, 0.034), (0.475, 0.026), (0.51, 0.002)], 6), "magenta", barrels)
    for k in range(3):
        add(profile([(0.385, 0.018), (0.41, 0.046), (0.475, 0.052), (0.50, 0.040), (0.47, 0.036), (0.42, 0.030)], 0.014), "hull", barrels, bevel=0.002, matrix=roll(120 * k))
    pivot("muzzle_0", (0, 0.51, 0), barrels)

    # ── level 2: cooling fins on both sides ──
    more = grown(2, barrels)
    for x in (-1, 1):
        add(box((0.030, 0.26, 0.050), (x * 0.105, -0.12, 0.0)), "dark", more, bevel=0.005)
        for k in range(6):
            add(plate([(0, -0.012), (0.115 - 0.010 * k, 0.020), (0.125 - 0.010 * k, 0.034), (0, 0.016)], 0.075), "hull", more, bevel=0.003, matrix=move(x * 0.115, -0.225 + k * 0.042, -0.0375) @ Matrix.Diagonal((x, 1, 1, 1)))
    # ── level 3: larger rings, and two side crystals ──
    more = grown(3, barrels)
    add(torus(0.150, 0.014, 36, 8), "hull", more, smooth=True, matrix=move(0, 0.195, 0) @ tilt(90))
    add(torus(0.150, 0.008, 36, 6), "magenta", more, smooth=True, matrix=move(0, 0.209, 0) @ tilt(90))
    for k in range(4):
        add(box((0.070, 0.014, 0.014), (0.110, 0.195, 0)), "dark", more, matrix=roll(45 + 90 * k))
    for x in (-1, 1):
        at = move(x * 0.150, 0.06, 0.0) @ Matrix.Rotation(math.radians(7 * x), 4, "Z")
        add(lathe([(-0.02, 0.030), (0.0, 0.038), (0.06, 0.038), (0.07, 0.026)], 12), "hull", more, smooth="round", matrix=at)
        add(lathe([(0.06, 0.024), (0.10, 0.030), (0.21, 0.004)], 6), "magenta", more, matrix=at)
    # ── level 4: white prongs that carry four crystals round the point ──
    more = grown(4, barrels)
    for k in range(4):
        at = roll(45 + 90 * k)
        add(plate([(0.095, -0.03), (0.150, 0.06), (0.150, 0.26), (0.118, 0.40), (0.098, 0.40), (0.112, 0.26), (0.108, 0.08), (0.070, 0.02)], 0.030), "pale", more, bevel=0.005, matrix=at @ move(0, 0, -0.015))
        add(lathe([(0.36, 0.008), (0.40, 0.026), (0.44, 0.022), (0.495, 0.002)], 6), "magenta", more, matrix=at @ move(0.108, 0, 0) @ Matrix.Rotation(math.radians(8), 4, "Z") @ move(0.055, 0, 0))
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.30, 0.09), (-0.20, 0.035), (-0.02, 0.035), (0.02, 0.08), (-0.05, 0.115), (-0.27, 0.125)], 0.026), "pale", more, bevel=0.006, matrix=move(x * 0.125))


if __name__ == "__main__":
    make("laser", build, height=0.32, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
