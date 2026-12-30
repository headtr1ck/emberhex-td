"""The flamer: red fuel tanks behind, hoses, and a wide nozzle with a flame already at its mouth."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def tank(parent, at, r, long, sign=True):
    """A pressure tank along +y with round ends, straps, a valve and a flame sign on top."""
    s = [(0, r * 0.25), (r * 0.12, r * 0.62), (r * 0.38, r * 0.90), (r * 0.7, r), (long - r * 0.7, r), (long - r * 0.38, r * 0.90), (long - r * 0.12, r * 0.62), (long, r * 0.25)]
    add(lathe(s, 28), "fuel", parent, smooth="round", matrix=at)
    for y in (r * 0.8, long - r * 0.8):
        add(lathe([(y - 0.012, r + 0.007), (y + 0.012, r + 0.007)], 28), "dark", parent, smooth="round", matrix=at)
    if sign:
        add(plate(FLAME, 0.010, r * 1.75), "amber", parent, matrix=at @ move(0, long / 2, r * 0.94))


def flames(parent, at, k, n=5):
    """Tongues of fire along +y."""
    for i in range(n):
        a = 360 / n * i
        add(lathe([(0, 0.010 * k), (0.030 * k, 0.024 * k), (0.07 * k, 0.018 * k), (0.125 * k, 0.001)], 8), "flame", parent, smooth=True, matrix=at @ roll(a) @ move(0.026 * k, 0, 0) @ Matrix.Rotation(math.radians(-10), 4, "Z"))
    add(lathe([(0, 0.012 * k), (0.045 * k, 0.026 * k), (0.10 * k, 0.018 * k), (0.175 * k, 0.001)], 10), "amber", parent, smooth=True, matrix=at)


def nozzle(parent, at, k=1.0):
    """A pipe in a pierced heat jacket that ends in a wide mouth."""
    at = at @ Matrix.Scale(k, 4)
    add(lathe([(0, 0.040), (0.02, 0.050), (0.05, 0.050), (0.06, 0.036), (0.24, 0.036)], 24), "dark", parent, smooth="round", matrix=at)
    for y in (0.075, 0.115, 0.155, 0.195):
        add(lathe([(y, 0.048), (y + 0.020, 0.048)], 24), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.215, 0.042), (0.235, 0.050), (0.305, 0.088), (0.330, 0.092), (0.330, 0.078), (0.24, 0.035)], 24), "hull", parent, smooth="round", matrix=at)
    add(lathe([(0.250, 0.040), (0.262, 0.049)], 24), "amber", parent, smooth="round", matrix=at)


def build():
    # ── a square, scorched foot with warning strips ──
    square = [(-0.40, -0.30), (-0.30, -0.40), (0.30, -0.40), (0.40, -0.30), (0.40, 0.30), (0.30, 0.40), (-0.30, 0.40), (-0.40, 0.30)]
    add(plate(square, 0.075), "hull", bevel=0.012)
    add(plate(square, 0.045, 0.86), "dark", bevel=0.008, matrix=move(0, 0, 0.065))
    for turn in around(4, 0):
        stripes(None, 0.46, 0.045, turn @ move(0, 0.372, 0.0755), 5)
    for turn in around(4, 45):
        add(profile([(0.34, 0.05), (0.40, 0), (0.505, 0), (0.505, 0.05), (0.46, 0.115), (0.34, 0.145)], 0.12), "dark", bevel=0.008, matrix=turn)
        add(bolt((0, 0.485, 0.085), (0, 0.8, 0.6), 0.014), "steel", matrix=turn)
    add(rings([(0.10, 0.25), (0.15, 0.22)], 24), "hull", smooth="round")
    bearing(0.15, 0.20, high=0.035)

    head = pivot("head", (0, 0, 0.20))
    add(rings([(0, 0.215), (0.02, 0.215), (0.03, 0.20)], 32), "hull", head, smooth="round")
    # the body, low and wedge-shaped in front
    add(profile([(-0.10, 0.02), (0.15, 0.02), (0.19, 0.07), (0.17, 0.15), (0.07, 0.205), (-0.10, 0.205)], 0.20, lambda y, z: 1 - 0.8 * max(0, y - 0.02)), "hull", head, bevel=0.008)
    vent(move(0, 0.115, 0.183) @ tilt(-29), head, 0.11, 0.07)
    # two tanks, side by side
    for x in (-0.098, 0.098):
        tank(head, move(x, -0.40, 0.150), 0.092, 0.36)
        add(between((x, -0.40, 0.150), (x, -0.425, 0.150), 0.024, 0.024, 12), "steel", head, smooth="round")
        add(torus(0.030, 0.007, 16, 6), "yellow", head, smooth=True, matrix=move(x, -0.428, 0.150) @ tilt(90))
    for y in (-0.33, -0.12):
        add(box((0.36, 0.035, 0.05), (0, y, 0.055)), "dark", head, bevel=0.006)
    # hoses
    for x in (-1, 1):
        add(cable([(x * 0.098, -0.05, 0.150), (x * 0.150, -0.01, 0.170), (x * 0.158, 0.09, 0.160), (x * 0.115, 0.19, 0.135), (x * 0.055, 0.225, 0.125)], 0.017, 10, 6), "black", head, smooth=True)

    barrels = pivot("barrels", (0, 0.125, 0.115), head)
    nozzle(barrels, move(0, 0, 0))
    fire = pivot("fire", (0, 0, 0), barrels)  # apart, so that the game can hide it or let it flicker
    flames(fire, move(0, 0.285, 0), 1.35)
    pivot("muzzle_0", (0, 0.33, 0), barrels)

    # ── level 2: a third tank on top ──
    more = grown(2, head)
    tank(more, move(0, -0.36, 0.292), 0.078, 0.33)
    for y in (-0.30, -0.13):
        add(box((0.10, 0.030, 0.06), (0, y, 0.215)), "dark", more, bevel=0.005)
    # ── level 3: two smaller nozzles beside the large one ──
    more = grown(3, barrels)
    burning = grown(3, fire)
    for x in (-1, 1):
        nozzle(more, move(x * 0.150, -0.09, 0.0) @ Matrix.Rotation(math.radians(-7 * x), 4, "Z"), 0.80)
        flames(burning, move(x * 0.150, -0.09, 0.0) @ Matrix.Rotation(math.radians(-7 * x), 4, "Z") @ move(0, 0.235, 0), 1.15)
        add(box((0.09, 0.06, 0.06), (x * 0.115, -0.06, 0)), "dark", more, bevel=0.007)
    # ── level 4: white heat shields, and a mouth twice as wide ──
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.30, 0.06), (-0.03, 0.04), (0.06, 0.09), (0.03, 0.20), (-0.08, 0.265), (-0.26, 0.255), (-0.34, 0.17)], 0.030), "pale", more, bevel=0.007, matrix=move(x * 0.222))
        add(box((0.010, 0.15, 0.022), (x * 0.238, -0.15, 0.155)), "flame", more)
        add(box((0.030, 0.30, 0.030), (x * 0.222, -0.150, 0.275)), "dark", more, bevel=0.006)
    more = grown(4, barrels)  # a wide ring of small jets round the large mouth
    add(lathe([(0.225, 0.060), (0.24, 0.085), (0.300, 0.118), (0.345, 0.122), (0.345, 0.095), (0.30, 0.090)], 24), "pale", more, smooth="round")
    flames(grown(4, fire), move(0, 0.29, 0), 1.30, 9)


if __name__ == "__main__":
    make("flamer", build, height=0.28, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
