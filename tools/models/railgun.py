"""The railgun: two rails with light between them, as long as the hex allows, on a small foot."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def frame(parent, y, w, h, stuff="dark", deep=0.024, t=0.018, bevel=0.004):
    """A square ring round the rails."""
    for x in (-1, 1):
        add(box((t, deep, h), (x * (w - t) / 2, y, 0)), stuff, parent, bevel=bevel)
        add(box((w, deep, t), (0, y, x * (h - t) / 2)), stuff, parent, bevel=bevel)


def capacitor(parent, at, r=0.034, long=0.13):
    add(lathe([(0, r * 0.8), (0.008, r), (long * 0.3, r)], 16), "hull", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.3, r * 0.88), (long * 0.72, r * 0.88)], 16), "cyan", parent, smooth="round", matrix=at)
    for k in (0.44, 0.58):
        add(lathe([(long * k - 0.004, r), (long * k + 0.004, r)], 16), "dark", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.72, r), (long - 0.008, r), (long, r * 0.8)], 16), "hull", parent, smooth="round", matrix=at)


def build():
    # ── a small foot on four long legs, as for something with a hard kick ──
    add(rings([(0, 0.20), (0.06, 0.20), (0.20, 0.135), (0.24, 0.135)], 8, math.pi / 8), "hull", bevel=0.007)
    add(rings([(0.055, 0.209), (0.075, 0.202)], 8, math.pi / 8), "cyan")
    for turn in around(4, 45):
        add(profile([(0.12, 0.17), (0.17, 0.20), (0.46, 0.065), (0.47, 0.03), (0.42, 0.03), (0.13, 0.11)], 0.066), "hull", bevel=0.007, matrix=turn)
        add(profile([(0.385, 0), (0.50, 0), (0.50, 0.022), (0.47, 0.05), (0.40, 0.05)], 0.13), "dark", bevel=0.007, matrix=turn)
        add(between((0, 0.20, 0.055), (0, 0.39, 0.055), 0.020, 0.016, 12), "steel", smooth="round", matrix=turn)
        add(box((0.030, 0.11, 0.008), (0, 0.30, 0.1405)), "dark", matrix=turn @ move(0, 0.0, 0.0) @ Matrix.Translation((0, 0.30, 0.1405)) @ tilt(-25) @ Matrix.Translation((0, -0.30, -0.1405)))
    bearing(0.24, 0.15, high=0.035, teeth=16)

    head = pivot("head", (0, 0, 0.29))
    add(rings([(0, 0.165), (0.02, 0.165), (0.03, 0.15)], 32), "hull", head, smooth="round")
    # a fork that carries the gun
    for x in (-1, 1):
        add(profile([(-0.12, 0.02), (0.12, 0.02), (0.075, 0.13), (0.04, 0.205), (-0.06, 0.205), (-0.10, 0.13)], 0.030), "hull", head, bevel=0.006, matrix=move(x * 0.108))
        add(rings([(0, 0.042), (0.014, 0.042), (0.020, 0.034)], 16), "dark", head, smooth="round", matrix=move(x * 0.120, -0.01, 0.145) @ roll(90 * x))

    barrels = pivot("barrels", (0, 0, 0.150), head)
    # breech
    add(profile([(-0.36, -0.045), (-0.33, -0.070), (-0.06, -0.070), (0.02, -0.05), (0.02, 0.05), (-0.06, 0.070), (-0.31, 0.070), (-0.36, 0.035)], 0.150), "dark", barrels, bevel=0.008)
    add(box((0.075, 0.17, 0.014), (0, -0.20, 0.072)), "hull", barrels, bevel=0.005)
    for k in range(4):
        add(box((0.055, 0.016, 0.010), (0, -0.26 + k * 0.036, 0.081)), "cyan", barrels)
    add(lathe([(-0.41, 0.030), (-0.40, 0.045), (-0.35, 0.045)], 16), "hull", barrels, smooth="round")
    # the rails, and the light between them
    for x in (-1, 1):
        add(box((0.030, 0.50, 0.066), (x * 0.052, 0.260, 0)), "pale", barrels, bevel=0.007)
        add(profile([(0.50, -0.033), (0.555, -0.018), (0.555, 0.018), (0.50, 0.033)], 0.030), "steel", barrels, bevel=0.004, matrix=move(x * 0.052))
    for x in (-1, 1):  # both rails glow on the inside, and the gap between them stays open
        add(box((0.008, 0.500, 0.034), (x * 0.034, 0.262, 0)), "cyan", barrels)
    for y in (0.05, 0.30):
        frame(barrels, y, 0.152, 0.096)
    pivot("muzzle_0", (0, 0.56, 0), barrels)

    # ── level 2: capacitors on both sides ──
    more = grown(2, barrels)
    for x in (-1, 1):
        for z in (-0.036, 0.036):
            capacitor(more, move(x * 0.150, -0.325, z), 0.035, 0.21)
        add(box((0.050, 0.030, 0.150), (x * 0.115, -0.30, 0)), "dark", more, bevel=0.005)
        add(box((0.050, 0.030, 0.150), (x * 0.115, -0.15, 0)), "dark", more, bevel=0.005)
    # ── level 3: coils round the rails ──
    more = grown(3, barrels)
    for y in (0.10, 0.20):
        frame(more, y, 0.196, 0.142, "hull", 0.050, 0.026, 0.008)
        frame(more, y, 0.204, 0.150, "cyan", 0.012, 0.012, 0)
    more = grown(3)
    for turn in around(4, 0):
        add(rings([(0.0, 0.050), (0.15, 0.050), (0.165, 0.040)], 14), "dark", more, smooth="round", matrix=turn @ move(0, 0.265))
        add(rings([(0.05, 0.053), (0.11, 0.053)], 14), "cyan", more, smooth="round", matrix=turn @ move(0, 0.265))
        add(rings([(0.165, 0.030), (0.18, 0.030)], 14), "steel", more, smooth="round", matrix=turn @ move(0, 0.265))
        add(cable([(0, 0.265, 0.17), (0, 0.255, 0.215), (0, 0.200, 0.215), (0, 0.140, 0.185)], 0.014, 10, 5), "black", more, smooth=True, matrix=turn)
    # ── level 4: white armour along the whole gun, and a forked muzzle ──
    more = grown(4, barrels)
    for x in (-1, 1):
        add(profile([(0.395, -0.050), (0.50, -0.050), (0.60, -0.012), (0.60, 0.030), (0.50, 0.062), (0.395, 0.062)], 0.034), "pale", more, bevel=0.007, matrix=move(x * 0.088))
        add(profile([(-0.36, 0.03), (-0.10, 0.03), (0.06, 0.045), (0.02, 0.105), (-0.10, 0.125), (-0.30, 0.125), (-0.41, 0.075)], 0.032), "pale", more, bevel=0.007, matrix=move(x * 0.090))
        add(box((0.010, 0.10, 0.016), (x * 0.1055, 0.47, 0.010)), "cyan", more)
    add(box((0.030, 0.26, 0.022), (0, -0.21, 0.084)), "cyan", more)


if __name__ == "__main__":
    make("railgun", build, height=0.30, distance=2.35, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.07, 0, 0)})
