"""The laser: a glowing crystal in an angular body, and its beam in the open, thin and straight, into a framed lens."""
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
    # an angular body, broad and flat at the back, with a slit through which the crystal in it shows
    # (as a tube with rings it was taken for a coil gun)
    for x in (-1, 1):
        add(plate([(x * 0.034, -0.34), (x * 0.150, -0.34), (x * 0.165, -0.26), (x * 0.135, 0.00), (x * 0.075, 0.17), (x * 0.034, 0.17)][::x], 0.125), "hull", barrels, bevel=0.010, matrix=move(0, 0, -0.065))
        add(plate([(x * 0.044, -0.24), (x * 0.120, -0.24), (x * 0.105, -0.02), (x * 0.060, 0.11), (x * 0.044, 0.11)][::x], 0.016), "pale", barrels, bevel=0.004, matrix=move(0, 0, 0.060))
    add(box((0.100, 0.51, 0.060), (0, -0.085, -0.030)), "dark", barrels)
    add(box((0.052, 0.44, 0.050), (0, -0.085, 0.018)), "beam", barrels)
    add(box((0.240, 0.030, 0.090), (0, -0.345, 0.0)), "dark", barrels, bevel=0.006)
    for x in (-0.08, -0.04, 0, 0.04, 0.08):  # the grille of its cooler
        add(box((0.014, 0.020, 0.080), (x, -0.365, 0.0)), "hull", barrels, bevel=0.002)
    # the beam, in the open between two rails, through a ring and into the lens
    add(lathe([(0.15, 0.016), (0.55, 0.016)], 8), "white", barrels, smooth="round")
    for x in (-1, 1):
        add(between((x * 0.075, 0.14, -0.030), (x * 0.070, 0.560, -0.020), 0.012, 0.010, 8), "hull", barrels, smooth="round")
    add(torus(0.060, 0.013, 28, 8), "hull", barrels, smooth=True, matrix=move(0, 0.330, 0) @ tilt(90))
    # the mouth: a flat lens in a square frame (a point made it a rocket, a ball or a bar other things)
    for x in (-1, 1):
        add(box((0.030, 0.050, 0.170), (x * 0.078, 0.555, 0)), "hull", barrels, bevel=0.007)
        add(box((0.186, 0.050, 0.030), (0, 0.555, x * 0.078)), "hull", barrels, bevel=0.007)
    add(lathe([(0.530, 0.004), (0.540, 0.046), (0.555, 0.064), (0.572, 0.046), (0.582, 0.004)], 24), "beam", barrels, smooth="round")
    add(ball(0.026, (0, 0.572, 0), (10, 8)), "white", barrels, smooth=True)
    pivot("muzzle_0", (0, 0.600, 0), barrels)

    # ── level 2: cooling fins on both sides ──
    more = grown(2, barrels)
    for x in (-1, 1):
        add(box((0.030, 0.26, 0.050), (x * 0.150, -0.14, -0.010)), "dark", more, bevel=0.005)
        for k in range(6):
            add(plate([(0, -0.012), (0.115 - 0.010 * k, 0.020), (0.125 - 0.010 * k, 0.034), (0, 0.016)], 0.075), "hull", more, bevel=0.003, matrix=move(x * 0.150, -0.245 + k * 0.042, -0.0475) @ Matrix.Diagonal((x, 1, 1, 1)))
    # ── level 3: two thinner rods beside the first, whose beams meet it in the last lens ──
    def side(parent, x, z, r):
        far = Vector((0, 0.540, 0))
        near = Vector((x, 0.06, z))
        way = (far - near).normalized()
        add(between(near - way * 0.20, near, r * 1.7, r * 1.7, 12), "hull", parent, smooth="round")
        add(between(near, near + way * 0.045, r * 1.7, r * 0.9, 12), "dark", parent, smooth="round")
        add(between(near + way * 0.04, far, 0.0075, 0.0075, 6), "magenta", parent)

    more = grown(3, barrels)
    for x in (-1, 1):
        side(more, x * 0.215, 0.015, 0.020)
        add(box((0.13, 0.050, 0.026), (x * 0.155, -0.03, 0.006)), "pale", more, bevel=0.004)
    # ── level 4: two more above, on white brackets ──
    more = grown(4, barrels)
    for x in (-1, 1):
        side(more, x * 0.120, 0.165, 0.018)
        add(box((0.028, 0.050, 0.13), (x * 0.105, -0.03, 0.095)), "pale", more, bevel=0.004)
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.30, 0.09), (-0.20, 0.035), (-0.02, 0.035), (0.02, 0.08), (-0.05, 0.115), (-0.27, 0.125)], 0.026), "pale", more, bevel=0.006, matrix=move(x * 0.125))


if __name__ == "__main__":
    make("laser", build, height=0.32, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
