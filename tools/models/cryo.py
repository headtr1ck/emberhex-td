"""The cryo emitter: a snowflake turning above a frosted tank, with ice growing out of its six arms."""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def snowflake(parent, r, thick, wide, stuff, z, branches=((0.45, 0.30), (0.70, 0.22))):
    """Six arms with side twigs, lying flat."""
    for turn in around(6, 30):
        at = turn @ move(0, 0, z)
        add(plate([(-wide / 2, 0), (wide / 2, 0), (wide / 2, r - wide), (0, r), (-wide / 2, r - wide)], thick), stuff, parent, bevel=0.004, matrix=at)
        for where, long in branches:
            for x in (-1, 1):
                twig = at @ move(0, r * where, 0) @ spin_z(-52 * x)
                w = wide * 0.72
                add(plate([(-w / 2, 0), (w / 2, 0), (w / 2, r * long - w), (0, r * long), (-w / 2, r * long - w)], thick * 0.9), stuff, parent, bevel=0.003, matrix=twig)


def icicles(parent, at, n, r, high, seed):
    """A clump of ice needles, the tallest in the middle."""
    random.seed(seed)
    add(crystal(r * 0.52, 0.02, high, 6, 0.01), "ice", parent, matrix=at)
    for i in range(n):
        lean = random.uniform(22, 38)
        add(crystal(r * random.uniform(0.26, 0.38), 0.02, high * random.uniform(0.55, 0.80), 6, 0.01), "ice", parent, matrix=at @ spin_z(360 * i / n + random.uniform(-15, 15)) @ move(0, r * 0.35, 0) @ tilt(-lean))


def build():
    # ── the foot: a star with six arms ──
    add(rings([(0, 0.27), (0.05, 0.27), (0.10, 0.225)], 6, 0), "hull", bevel=0.007)
    for turn in around(6, 30):
        add(profile([(0.16, 0), (0.46, 0), (0.485, 0.025), (0.46, 0.060), (0.20, 0.120), (0.16, 0.120)], 0.105), "pale", bevel=0.008, matrix=turn)
        add(box((0.030, 0.19, 0.012)), "cyan", matrix=turn @ move(0, 0.330, 0.094) @ tilt(-13))
        for y in (0.255, 0.330, 0.405):
            add(box((0.085, 0.014, 0.020)), "dark", matrix=turn @ move(0, y, 0.108 - (y - 0.255) * 0.23) @ tilt(-13))
    # frost on the ground between the arms
    for turn in around(6, 0):
        add(plate([(-0.10, 0.20), (0.10, 0.20), (0.125, 0.33), (0.05, 0.36), (0.0, 0.42), (-0.06, 0.35), (-0.12, 0.33)], 0.018), "frost", bevel=0.005, matrix=turn)
    # ── the tank: white and round, with a bright ring ──
    add(rings([(0.09, 0.19), (0.13, 0.205), (0.20, 0.205), (0.215, 0.190)], 32), "pale", smooth="round")
    add(rings([(0.215, 0.180), (0.245, 0.180)], 32), "cyan", smooth="round")
    add(rings([(0.245, 0.190), (0.260, 0.205), (0.300, 0.195), (0.345, 0.150), (0.365, 0.090)], 32), "pale", smooth="round")
    for turn in around(6, 0):  # pipes from the tank into the arms
        add(cable([(0, 0.185, 0.29), (0, 0.250, 0.27), (0, 0.268, 0.18), (0, 0.255, 0.09)], 0.016, 10, 5), "steel", smooth=True, matrix=turn @ spin_z(30))
        add(box((0.034, 0.05, 0.06), (0, 0.195, 0.23)), "dark", bevel=0.005, matrix=turn)
    add(rings([(0.36, 0.075), (0.43, 0.055)], 20), "dark", smooth="round")
    pivot("muzzle_0", (0, 0, 0.56))

    # ── the snowflake ──
    turning = pivot("spin", (0, 0, 0.44))
    snowflake(turning, 0.335, 0.028, 0.044, "white", 0.0)
    add(rings([(-0.012, 0.100), (0.034, 0.100), (0.046, 0.085)], 6, 0), "pale", turning, bevel=0.005)
    add(crystal(0.066, 0.02, 0.20, 6, 0.02), "ice", turning, matrix=move(0, 0, 0.04))

    # ── level 2: ice on the ends of the arms ──
    more = grown(2)
    for i, turn in enumerate(around(6, 30)):
        icicles(more, turn @ move(0, 0.435, 0.050), 4, 0.075, 0.150, i)
    # ── level 3: bottles of coolant between the arms ──
    more = grown(3)
    for turn in around(6, 0):
        add(rings([(0.015, 0.050), (0.03, 0.058), (0.16, 0.058), (0.195, 0.040), (0.20, 0.022), (0.225, 0.022)], 16), "pale", more, smooth="round", matrix=turn @ move(0, 0.300))
        add(rings([(0.075, 0.0605), (0.115, 0.0605)], 16), "cyan", more, smooth="round", matrix=turn @ move(0, 0.300))
    # ── level 4: a second snowflake above, and a crown of ice ──
    more = grown(4, turning)
    for turn in around(6, 0):
        add(crystal(0.030, 0.05, 0.215, 6, 0.0), "ice", more, matrix=turn @ move(0, 0.095, 0.045) @ tilt(-24))
        add(crystal(0.020, 0.05, 0.13, 6, 0.0), "ice", more, matrix=turn @ spin_z(30) @ move(0, 0.135, 0.040) @ tilt(-40))
    for turn in around(6, 30):  # points on the arms, so the snowflake grows
        add(plate([(0, 0.27), (0.062, 0.355), (0, 0.475), (-0.062, 0.355)], 0.030), "white", more, bevel=0.005, matrix=turn @ move(0, 0, 0.012))
    more = grown(4)
    for i, turn in enumerate(around(6, 0)):
        icicles(more, turn @ move(0, 0.395, 0.010), 3, 0.060, 0.12, 20 + i)


if __name__ == "__main__":
    make("cryo", build, height=0.30, distance=2.3, pose={"spin": (0, 0, 0, 20)})
