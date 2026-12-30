"""The laser: a glowing crystal between coils, rings that gather its light, and a lens in three prongs."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def build():
    # ── a round, stepped foot with cooling slots: nothing on it glows but one thin ring ──
    add(rings([(0, 0.43), (0.040, 0.43), (0.070, 0.395)], 36), "hull", smooth="round")
    add(rings([(0.065, 0.375), (0.095, 0.365), (0.125, 0.300)], 36), "dark", smooth="round")
    add(band(0.304, 0.290, 0.115, 0.134, 36), "magenta", smooth="round")
    add(rings([(0.120, 0.285), (0.150, 0.270), (0.200, 0.180)], 36), "hull", smooth="round")
    for turn in around(18, 10):
        add(box((0.026, 0.115, 0.026)), "hull", bevel=0.004, matrix=turn @ move(0, 0.345, 0.108) @ tilt(-22))
    for turn in around(6, 0):
        add(profile([(0.385, 0), (0.480, 0), (0.480, 0.030), (0.455, 0.060), (0.385, 0.085)], 0.15), "dark", bevel=0.008, matrix=turn)
        add(bolt((0, 0.462, 0.052), (0, 0.8, 0.6), 0.013), "steel", matrix=turn)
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
    add(lathe([(-0.390, 0.030), (-0.37, 0.050)], 16), "dark", barrels, smooth="round")
    add(lathe([(-0.25, 0.020), (-0.21, 0.052), (0.06, 0.052), (0.10, 0.020)], 6), "beam", barrels)
    add(lathe([(0.075, 0.070), (0.085, 0.085), (0.150, 0.085), (0.175, 0.055)], 8), "hull", barrels, bevel=0.005)
    for k in range(4):  # rods that hold the caps apart
        add(lathe([(-0.26, 0.010), (0.09, 0.010)], 8), "steel", barrels, smooth="round", matrix=roll(45 + 90 * k) @ move(0.078, 0, 0))
    for y in (-0.205, -0.145, -0.085, -0.025, 0.035):
        add(torus(0.066, 0.017, 20, 8), "dark", barrels, smooth=True, matrix=move(0, y, 0) @ tilt(90))
    # discs that gather the light, smaller and smaller
    add(lathe([(0.15, 0.030), (0.44, 0.022)], 16), "dark", barrels, smooth="round")
    for y, r in ((0.205, 0.105), (0.255, 0.085), (0.305, 0.066)):
        add(lathe([(y - 0.010, r * 0.5), (y - 0.006, r), (y + 0.006, r), (y + 0.010, r * 0.5)], 28), "steel", barrels, smooth="round")
        add(torus(r, 0.0065, 28, 6), "magenta", barrels, smooth=True, matrix=move(0, y, 0) @ tilt(90))
    # the point
    add(lathe([(0.335, 0.030), (0.375, 0.066), (0.385, 0.066), (0.560, 0.001)], 4), "beam", barrels)
    for k in range(4):
        add(profile([(0.310, 0.018), (0.330, 0.085), (0.365, 0.118), (0.440, 0.098), (0.480, 0.050), (0.430, 0.076), (0.375, 0.092), (0.345, 0.060)], 0.026), "hull", barrels, bevel=0.002, matrix=roll(45 + 90 * k))
    pivot("muzzle_0", (0, 0.560, 0), barrels)

    # ── level 2: cooling fins on both sides ──
    more = grown(2, barrels)
    for x in (-1, 1):
        add(box((0.030, 0.26, 0.050), (x * 0.105, -0.12, 0.0)), "dark", more, bevel=0.005)
        for k in range(6):
            add(plate([(0, -0.012), (0.115 - 0.010 * k, 0.020), (0.125 - 0.010 * k, 0.034), (0, 0.016)], 0.075), "hull", more, bevel=0.003, matrix=move(x * 0.115, -0.225 + k * 0.042, -0.0375) @ Matrix.Diagonal((x, 1, 1, 1)))
    # ── level 3: larger rings, and two side crystals ──
    more = grown(3, barrels)
    add(torus(0.172, 0.014, 36, 8), "hull", more, smooth=True, matrix=move(0, 0.150, 0) @ tilt(90))
    add(torus(0.172, 0.008, 36, 6), "magenta", more, smooth=True, matrix=move(0, 0.164, 0) @ tilt(90))
    for k in range(4):
        add(box((0.090, 0.014, 0.014), (0.125, 0.150, 0)), "dark", more, matrix=roll(45 + 90 * k))
    for x in (-1, 1):
        at = move(x * 0.150, 0.06, 0.0) @ Matrix.Rotation(math.radians(7 * x), 4, "Z")
        add(lathe([(-0.02, 0.030), (0.0, 0.038), (0.06, 0.038), (0.07, 0.026)], 12), "hull", more, smooth="round", matrix=at)
        add(lathe([(0.06, 0.024), (0.10, 0.030), (0.21, 0.004)], 6), "magenta", more, matrix=at)
    # ── level 4: white prongs that carry four crystals round the point ──
    more = grown(4, barrels)
    for k in range(4):
        at = roll(45 + 90 * k)
        add(plate([(0.095, -0.05), (0.180, 0.02), (0.205, 0.18), (0.190, 0.31), (0.168, 0.31), (0.170, 0.18), (0.135, 0.04), (0.070, 0.00)], 0.030), "pale", more, bevel=0.005, matrix=at @ move(0, 0, -0.015))
        add(lathe([(0.27, 0.010), (0.31, 0.030), (0.34, 0.026), (0.410, 0.002)], 6), "magenta", more, matrix=at @ move(0.179, 0, 0))
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.30, 0.09), (-0.20, 0.035), (-0.02, 0.035), (0.02, 0.08), (-0.05, 0.115), (-0.27, 0.125)], 0.026), "pale", more, bevel=0.006, matrix=move(x * 0.125))


if __name__ == "__main__":
    make("laser", build, height=0.32, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
