"""The tesla coil: copper windings that carry a glowing ball. It grows taller, gets rings and small coils round it, and ends as
a circle of six coils (Storm), one huge ball in a cage (Overload), or three horns round a burning core (Ion Storm)."""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

# deeper than "violet", so that a large ball still looks round
STUFF["plasma"] = ((0.26, 0.05, 0.95), 0.0, 0.16, 0.50)
STUFF["ion"] = ((0.72, 0.01, 0.90), 0.0, 0.2, 0.7)


def strokes(parent, n, r0, r1, z0, z1, thick, seed, start=0.0):
    """Lightning that leaps outwards, a stroke in each of n directions."""
    random.seed(seed)
    for turn in around(n, start):
        way = [(0, r0, z0)]
        for k in range(1, 5):
            f = k / 4
            way.append(((random.uniform(-0.05, 0.05) if k < 4 else 0), r0 + (r1 - r0) * f, z0 + (z1 - z0) * f + (random.uniform(-0.035, 0.035) if k < 4 else 0)))
        add(zigzag(way, thick), "spark", parent, matrix=turn)


def windings(parent, z0, z1, r0, r1, turns, at=None, sides=28):
    """Copper wound round a core, r0 wide below and r1 on top."""
    s, d = [], (z1 - z0) / turns
    for k in range(turns):
        z, r = z0 + k * d, r0 + (r1 - r0) * k / turns
        s += [(z, r * 0.88), (z + d * 0.15, r), (z + d * 0.75, r), (z + d * 0.95, r * 0.88)]
    add(rings(s, sides), "copper", parent, smooth="round", matrix=at)


def coil(parent, at, r, high, turns, ball_r):
    """A small coil with a ball."""
    add(rings([(0, r * 1.6), (0.03, r * 1.6), (0.05, r * 1.2)], 16), "dark", parent, smooth="round", matrix=at)
    windings(parent, 0.05, high, r * 1.18, r * 0.9, turns, at, 16)
    add(rings([(high - 0.004, r * 1.25), (high + 0.014, r * 1.25), (high + 0.024, r * 0.7)], 16), "steel", parent, smooth="round", matrix=at)
    add(ball(ball_r, (0, 0, high + 0.012 + ball_r * 0.85), (16, 10)), "violet", parent, smooth=True, matrix=at)


def tower(parent, top, r, turns):
    """The large coil in the middle, and the rods that hold its top."""
    windings(parent, 0.245, top, r, r * 0.68, turns)
    for turn in around(3, 30):
        add(between((0, r + 0.038, 0.16), (0, r * 0.68 + 0.030, top + 0.01), 0.012, 0.010, 8), "dark", parent, smooth="round", matrix=turn)
    add(rings([(top - 0.01, r * 0.80), (top + 0.005, r * 0.68 + 0.045), (top + 0.03, r * 0.68 + 0.045), (top + 0.045, r * 0.6)], 28), "dark", parent, smooth="round")


def ring(parent, big, small, z, arms=4):
    """A steel ring round the coil, like a doughnut."""
    add(torus(big, small, 40, 12), "steel", parent, smooth=True, matrix=move(0, 0, z))
    for turn in around(arms, 45):
        add(box((0.024, big, 0.022), (0, big / 2, z)), "dark", parent, bevel=0.003, matrix=turn)


def build():
    # ── a round foot of heavy plates, with insulators: this stays ──
    add(rings([(0, 0.40), (0.04, 0.40), (0.075, 0.355), (0.10, 0.30)], 12, math.pi / 12), "hull", bevel=0.006)
    add(band(0.335, 0.318, 0.07, 0.098, 12, math.pi / 12), "violet")
    for turn in around(6, 0):
        claw(turn, near=0.33, far=0.485, wide=0.095, top=0.10)
    add(rings([(0.09, 0.245), (0.14, 0.23), (0.15, 0.19)], 32), "dark", smooth="round")
    s = []
    for k in range(3):
        z = 0.145 + k * 0.032
        s += [(z, 0.135), (z + 0.006, 0.195 - k * 0.018), (z + 0.016, 0.195 - k * 0.018), (z + 0.026, 0.135)]
    add(rings(s, 32), "pale", smooth="round")

    # ── level 1: a short coil with a ball, no more ──
    here = until(2)
    tower(here, 0.36, 0.125, 5)
    add(ball(0.095, (0, 0, 0.475), (24, 14)), "violet", here, smooth=True)
    pivot("muzzle_0", (0, 0, 0.475))
    turning = pivot("until_2_spin", (0, 0, 0.475), here)
    strokes(turning, 3, 0.08, 0.36, 0.02, -0.12, 0.009, 4)

    # ── level 2: twice as tall, under a wide steel ring ──
    here = grown(2, until(3))
    tower(here, 0.60, 0.128, 11)
    ring(here, 0.205, 0.055, 0.665)
    add(rings([(0.63, 0.045), (0.74, 0.035)], 16), "copper", here, smooth="round")
    add(ball(0.090, (0, 0, 0.805), (24, 14)), "violet", here, smooth=True)
    pivot("level_2_muzzle_0", (0, 0, 0.805), here)
    turning = pivot("level_2_spin", (0, 0, 0.74), here)
    strokes(turning, 4, 0.08, 0.42, 0.08, -0.04, 0.009, 5)

    # ── level 3: two rings, and three coils of their own round it ──
    here = grown(3, until(4))
    tower(here, 0.64, 0.128, 11)
    ring(here, 0.225, 0.048, 0.56, 3)
    add(torus(0.225, 0.014, 40, 6), "violet", here, smooth=True, matrix=move(0, 0, 0.604))
    ring(here, 0.140, 0.045, 0.735)
    add(rings([(0.67, 0.045), (0.80, 0.035)], 16), "copper", here, smooth="round")
    add(ball(0.095, (0, 0, 0.875), (24, 14)), "violet", here, smooth=True)
    for turn in around(3, 180):
        coil(here, turn @ move(0, 0.355, 0.07), 0.050, 0.27, 5, 0.066)
    pivot("level_3_muzzle_0", (0, 0, 0.875), here)
    turning = pivot("level_3_spin", (0, 0, 0.80), here)
    strokes(turning, 6, 0.08, 0.46, 0.08, 0.0, 0.009, 9)

    # ── Storm: six tall coils in a circle, leaning out, round an open middle ──
    here = form(0)
    for i, turn in enumerate(around(6, 30)):
        lean = turn @ move(0, 0.270, 0.075) @ tilt(-13)
        coil(here, lean, 0.054, 0.50, 8, 0.078)
        top = lean @ Vector((0, 0, 0.58))
        pivot(f"form_0_muzzle_{i}", top, here)
        add(between((0, 0.10, 0.20), (0, 0.32, 0.33), 0.016, 0.016, 8), "steel", here, smooth="round", matrix=turn)
    add(torus(0.325, 0.020, 48, 8), "steel", here, smooth=True, matrix=move(0, 0, 0.33))
    add(rings([(0.23, 0.12), (0.26, 0.16), (0.30, 0.16), (0.33, 0.12)], 24), "dark", here, smooth="round")
    add(ball(0.110, (0, 0, 0.36), (24, 14)), "violet", here, smooth=True)
    turning = pivot("form_0_spin", (0, 0, 0.42), here)
    strokes(turning, 6, 0.08, 0.40, 0.02, 0.20, 0.010, 12)

    # ── Overload: one huge ball in a cage, over a fat coil with stores of power round it ──
    here = form(1)
    windings(here, 0.22, 0.34, 0.215, 0.195, 4)
    middle = move(0, 0, 0.60)
    add(rings([(0.33, 0.15), (0.35, 0.21), (0.385, 0.21), (0.41, 0.15)], 32), "dark", here, smooth="round")
    add(ball(0.262, (0, 0, 0.60), (36, 22)), "plasma", here, smooth=True)
    add(torus(0.278, 0.030, 48, 10), "steel", here, smooth=True, matrix=middle)
    for a in (45, 135):  # hoops over the ball
        add(torus(0.276, 0.017, 40, 8, 180), "steel", here, smooth=True, matrix=middle @ spin_z(a) @ tilt(90))
    add(rings([(0.855, 0.075), (0.885, 0.075), (0.90, 0.055)], 20), "dark", here, smooth="round")
    add(ball(0.045, (0, 0, 0.91), (16, 10)), "spark", here, smooth=True)
    for turn in around(4, 45):
        add(profile([(0.20, 0.10), (0.30, 0.10), (0.345, 0.40), (0.325, 0.63), (0.280, 0.63), (0.285, 0.42)], 0.060), "hull", here, bevel=0.007, matrix=turn)
    for turn in around(4, 0):
        at = turn @ move(0, 0.375, 0.06)
        add(rings([(0, 0.062), (0.17, 0.062), (0.19, 0.045)], 18), "pale", here, smooth="round", matrix=at)
        add(band(0.066, 0.05, 0.05, 0.075, 18), "violet", here, matrix=at)
        add(band(0.066, 0.05, 0.11, 0.135, 18), "violet", here, matrix=at)
        add(rings([(0.18, 0.022), (0.21, 0.022)], 10), "copper", here, matrix=at)
    pivot("form_1_muzzle_0", (0, 0, 0.91), here)
    turning = pivot("form_1_spin", (0, 0, 0.60), here)
    strokes(turning, 5, 0.265, 0.48, 0.05, 0.0, 0.012, 3)

    # ── Ion Storm: three great horns, and between them a core so hot that armour burns ──
    here = form(2)
    horn = [(0.24, 0.07), (0.43, 0.07), (0.475, 0.28), (0.445, 0.54), (0.345, 0.78), (0.175, 0.985), (0.135, 0.985), (0.235, 0.76), (0.305, 0.54), (0.325, 0.30)]
    inner = [(0.320, 0.34), (0.302, 0.54), (0.232, 0.76), (0.158, 0.95), (0.130, 0.95), (0.195, 0.75), (0.268, 0.53), (0.290, 0.34)]
    outer = [(0.40, 0.10), (0.445, 0.10), (0.489, 0.28), (0.460, 0.545), (0.358, 0.79), (0.178, 1.005), (0.150, 0.985), (0.180, 0.94), (0.33, 0.76), (0.42, 0.53), (0.45, 0.28)]
    for turn in around(3, 0):
        add(profile(horn, 0.125, lambda y, z: 1.15 - 0.70 * z), "hull", here, bevel=0.010, matrix=turn)
        for side in (inner, outer):
            add(profile(side, 0.050, lambda y, z: 1.15 - 0.70 * z), "ion", here, matrix=turn)
    windings(here, 0.235, 0.33, 0.150, 0.120, 4)
    add(rings([(0.33, 0.08), (0.345, 0.135), (0.37, 0.135), (0.39, 0.07)], 24), "dark", here, smooth="round")
    add(rings([(0.40, 0.015), (0.55, 0.105), (0.63, 0.105), (0.88, 0.008)], 8), "ion", here)
    for z, r in ((0.47, 0.165), (0.59, 0.190), (0.71, 0.150)):
        add(torus(r, 0.013, 32, 8), "steel", here, smooth=True, matrix=move(0, 0, z))
    pivot("form_2_muzzle_0", (0, 0, 0.84), here)
    turning = pivot("form_2_spin", (0, 0, 0.60), here)
    strokes(turning, 3, 0.07, 0.42, 0.06, 0.10, 0.010, 21, 60)


if __name__ == "__main__":
    make("tesla", build, height=0.40, distance=2.45, pose={"form_0_spin": (0, 0, 0, 50)})
