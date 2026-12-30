"""The toxin sprayer: round tanks full of something green, a skull, and a wide bar of spray nozzles."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def globe(parent, at, r):
    """A glass ball of poison in a cage, on a foot, with a filler cap."""
    add(rings([(0, r * 0.75), (0.03, r * 0.80), (0.05, r * 0.55)], 16), "dark", parent, smooth="round", matrix=at)
    add(ball(r, (0, 0, 0.03 + r), (16, 10)), "acid", parent, smooth=True, matrix=at)
    add(torus(r * 1.02, r * 0.085, 16, 5), "dark", parent, smooth=True, matrix=at @ move(0, 0, 0.03 + r))
    for k in range(2):
        add(torus(r * 1.02, r * 0.065, 16, 5), "dark", parent, smooth=True, matrix=at @ move(0, 0, 0.03 + r) @ spin_z(90 * k + 45) @ tilt(90))
    add(rings([(0.02 + r * 1.9, r * 0.42), (0.04 + r * 2.0, r * 0.42), (0.05 + r * 2.05, r * 0.26)], 12), "hull", parent, smooth="round", matrix=at)


def spout(parent, at, k=1.0):
    """A nozzle along +y with a fan-shaped mouth and a green drop in it."""
    at = at @ Matrix.Scale(k, 4)
    add(lathe([(0, 0.020), (0.045, 0.020), (0.05, 0.014), (0.07, 0.014)], 12), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.065, 0.016), (0.110, 0.034), (0.118, 0.034), (0.118, 0.026), (0.090, 0.014)], 14), "hull", parent, smooth="round", matrix=at)
    add(ball(0.031, (0, 0.120, 0), (12, 8)), "slime", parent, smooth=True, matrix=at)


def build():
    # ── the foot: a round sump with a green moat ──
    add(rings([(0, 0.40), (0.045, 0.40), (0.075, 0.365)], 9), "hull", bevel=0.008)
    add(band(0.345, 0.285, 0.060, 0.082, 36), "acid", smooth="round")
    add(rings([(0.05, 0.290), (0.10, 0.275), (0.13, 0.215)], 36), "dark", smooth="round")
    for turn in around(3, 0):
        for a in (-20, 20):
            claw(turn @ spin_z(a), near=0.34, far=0.485, wide=0.085, top=0.10)
    # two globes of poison at the back, one in front
    for turn in around(3, 180):
        add(rings([(0, 0.125), (0.075, 0.120), (0.09, 0.10)], 16), "hull", smooth="round", matrix=turn @ move(0, 0.355))
        globe(None, turn @ move(0, 0.355, 0.080), 0.088)
    bearing(0.125, 0.185, high=0.035)

    head = pivot("head", (0, 0, 0.175))
    add(rings([(0, 0.195), (0.022, 0.195), (0.032, 0.18)], 32), "hull", head, smooth="round")
    # a body with a sloping back, which is where the skull is
    add(profile([(-0.17, 0.03), (0.12, 0.03), (0.15, 0.08), (0.13, 0.225), (0.05, 0.250), (-0.15, 0.125)], 0.27, lambda y, z: 1 - 0.8 * max(0, z - 0.12)), "moss", head, bevel=0.010)
    skull(head, "pale", "black", move(0, -0.052, 0.1885) @ tilt(32), 0.205)
    # the arm and the wide bar with its nozzles
    barrels = pivot("barrels", (0, 0.13, 0.170), head)
    add(box((0.10, 0.13, 0.075), (0, 0.045, 0)), "dark", barrels, bevel=0.009)
    add(between((-0.27, 0.120, 0), (0.27, 0.120, 0), 0.026, 0.026, 14), "hull", barrels, smooth="round")
    for x in (-0.275, 0.275):
        add(ball(0.034, (x, 0.120, 0), (12, 8)), "dark", barrels, smooth=True)
    for i, x in enumerate((-0.225, 0.0, 0.225)):
        spout(barrels, move(x, 0.120, 0) @ spin_z(-x * 90), 1.60)
        pivot(f"muzzle_{i}", (x * 1.2, 0.27, 0), barrels)
    for x in (-1, 1):  # hoses, full of green
        add(cable([(x * 0.10, -0.06, 0.12), (x * 0.185, -0.03, 0.19), (x * 0.205, 0.10, 0.215), (x * 0.150, 0.235, 0.180)], 0.017, 10, 6), "acid", head, smooth=True)

    # ── level 2: two more nozzles ──
    more = grown(2, barrels)
    for x in (-0.110, 0.110):
        spout(more, move(x, 0.120, 0.015) @ spin_z(-x * 90), 1.60)
    for x in (-1, 1):
        add(rings([(0, 0.040), (0.12, 0.040), (0.135, 0.028)], 14), "acid", more, smooth="round", matrix=move(x * 0.17, 0.085, 0.020))
        add(rings([(0.10, 0.043), (0.14, 0.040), (0.15, 0.02)], 14), "hull", more, smooth="round", matrix=move(x * 0.17, 0.085, 0.020))
    # ── level 3: three more globes ──
    more = grown(3)
    for turn in around(3, 0):
        add(rings([(0, 0.105), (0.075, 0.100), (0.09, 0.08)], 16), "hull", more, smooth="round", matrix=turn @ move(0, 0.375))
        globe(more, turn @ move(0, 0.375, 0.080), 0.072)
    # ── level 4: exhaust pipes that leak, white armour ──
    more = grown(4, head)
    for x in (-1, 1):
        add(cable([(x * 0.12, -0.10, 0.08), (x * 0.20, -0.12, 0.14), (x * 0.205, -0.12, 0.30), (x * 0.215, -0.125, 0.40)], 0.030, 12, 5), "dark", more, smooth=True)
        add(rings([(0, 0.032), (0.012, 0.042), (0.035, 0.042)], 14), "hull", more, smooth="round", matrix=move(x * 0.215, -0.125, 0.385))
        for dx, dy, dz, r in ((0, 0, 0.050, 0.042), (0.030, -0.025, 0.085, 0.034), (-0.026, 0.012, 0.100, 0.028), (0.012, 0.012, 0.135, 0.020)):
            add(ball(r, (x * (0.215 + dx), -0.125 + dy, 0.385 + dz), (10, 7)), "acid", more, smooth=True)
        add(profile([(-0.15, 0.06), (0.09, 0.05), (0.13, 0.10), (0.10, 0.20), (0.0, 0.235), (-0.13, 0.150)], 0.026), "pale", more, bevel=0.007, matrix=move(x * 0.155))


if __name__ == "__main__":
    make("toxin", build, height=0.28, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
