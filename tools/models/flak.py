"""The flak: four long barrels pointing up at the sky, each with a wide muzzle, between drums of shells."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def gun(parent, at, long=0.50, r=0.021):
    """A thin barrel with a spring round it and a cone at its mouth."""
    add(lathe([(-0.10, r * 1.6), (0.10, r * 1.6), (0.12, r * 1.2)], 14), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.10, r), (long - 0.05, r * 0.85)], 14), "steel", parent, smooth="round", matrix=at)
    for k in range(5):
        y = 0.135 + k * 0.024
        add(lathe([(y, r), (y + 0.003, r * 1.45), (y + 0.010, r * 1.45), (y + 0.013, r)], 14), "hull", parent, smooth="round", matrix=at)
    add(lathe([(long - 0.075, r * 0.9), (long - 0.065, r * 1.35), (long, r * 2.1), (long, r * 1.5), (long - 0.045, r * 0.7)], 16), "steel", parent, smooth="round", matrix=at)
    add(band(r * 2.25, r * 1.55, 0, 0.012, 16), "yellow", parent, matrix=at @ move(0, long - 0.004, 0) @ tilt(-90))
    add(lathe([(long - 0.030, r * 1.05), (long - 0.022, r * 1.05)], 14), "black", parent, matrix=at)


def drum(parent, at, r=0.085, wide=0.07):
    """A round magazine lying on its side along x, with the shells showing."""
    lying = at @ roll(90)
    add(rings([(-wide / 2, r * 0.9), (-wide / 2 + 0.008, r), (-wide / 4, r), (-wide / 4, r * 0.86), (wide / 4, r * 0.86), (wide / 4, r), (wide / 2 - 0.008, r), (wide / 2, r * 0.9)], 24), "dark", parent, smooth="round", matrix=lying)
    for k in range(14):
        a = 2 * math.pi * k / 14
        add(between((-wide * 0.2, r * 0.90 * math.cos(a), r * 0.90 * math.sin(a)), (wide * 0.2, r * 0.90 * math.cos(a), r * 0.90 * math.sin(a)), 0.012, 0.012, 8), "yellow", parent, smooth="round", matrix=at)
    for x in (-1, 1):
        add(rings([(0, r * 0.5), (0.010, r * 0.45)], 8), "hull", parent, matrix=at @ move(x * wide / 2) @ roll(90 * x))


def build():
    # ── an open ring on the ground with a cross in it, as under old anti-aircraft guns ──
    add(band(0.45, 0.375, 0.0, 0.055, 8, math.pi / 8), "hull", bevel=0.008)
    add(band(0.425, 0.400, 0.050, 0.062, 8, math.pi / 8), "cyan")
    for turn in around(4, 0):
        add(profile([(0.0, 0.01), (0.40, 0.01), (0.40, 0.05), (0.17, 0.12), (0.0, 0.12)], 0.095), "hull", bevel=0.007, matrix=turn)
    for turn in around(8, 0):
        add(box((0.115, 0.075, 0.075), (0, 0.418, 0.0375)), "dark", bevel=0.010, matrix=turn)
        add(bolt((0, 0.418, 0.076), (0, 0, 1), 0.014), "steel", matrix=turn)
    add(rings([(0.02, 0.21), (0.11, 0.20), (0.135, 0.175)], 8, math.pi / 8), "dark", bevel=0.006)
    bearing(0.13, 0.165, high=0.030, teeth=18)

    head = pivot("head", (0, 0, 0.17))
    add(rings([(0, 0.185), (0.022, 0.185), (0.032, 0.17)], 32), "hull", head, smooth="round")
    for x in (-1, 1):
        add(profile([(-0.12, 0.02), (0.13, 0.02), (0.085, 0.12), (0.045, 0.20), (-0.045, 0.20), (-0.09, 0.12)], 0.032), "hull", head, bevel=0.007, matrix=move(x * 0.095))
    # the seat of its aiming eye
    add(box((0.11, 0.09, 0.07), (0, -0.165, 0.065)), "hull", head, bevel=0.010)
    add(box((0.075, 0.012, 0.022), (0, -0.212, 0.070)), "cyan", head)

    barrels = pivot("barrels", (0, 0.0, 0.160), head)
    barrels.rotation_euler = (math.radians(62), 0, 0)
    add(profile([(-0.13, -0.065), (0.09, -0.065), (0.12, -0.04), (0.12, 0.04), (0.09, 0.065), (-0.13, 0.065)], 0.150), "hull", barrels, bevel=0.009)
    add(between((-0.20, 0, 0), (0.20, 0, 0), 0.034, 0.034, 16), "steel", barrels, smooth="round")
    for i, (x, z) in enumerate(((-0.165, 0.060), (0.165, 0.060), (-0.165, -0.060), (0.165, -0.060))):
        gun(barrels, move(x, 0.02, z))
        pivot(f"muzzle_{i}", (x, 0.52, z), barrels)
    for x in (-1, 1):
        add(box((0.070, 0.15, 0.190), (x * 0.165, -0.01, 0)), "hull", barrels, bevel=0.009)
        add(box((0.060, 0.026, 0.165), (x * 0.165, 0.27, 0)), "dark", barrels, bevel=0.005)
        drum(barrels, move(x * 0.250, -0.03, 0.0))
    # ring sight
    add(torus(0.058, 0.005, 24, 6), "cyan", barrels, smooth=True, matrix=move(0, 0.20, 0.085) @ tilt(90))
    add(torus(0.028, 0.004, 18, 6), "cyan", barrels, smooth=True, matrix=move(0, 0.20, 0.085) @ tilt(90))
    add(between((0, 0.10, 0.03), (0, 0.20, 0.030), 0.008, 0.006, 8), "dark", barrels)

    # ── level 2: a small dish that looks for flyers ──
    more = grown(2, head)
    add(between((0, -0.18, 0.09), (0, -0.285, 0.31), 0.019, 0.013, 10), "dark", more, smooth="round")
    turning = pivot("spin", (0, -0.285, 0.325), head)
    more = grown(2, turning)
    at = tilt(-38) @ Matrix.Scale(1.45, 4)
    add(rings([(0.0, 0.020), (0.010, 0.060), (0.032, 0.098), (0.038, 0.098), (0.018, 0.056), (0.010, 0.012)], 22), "pale", more, smooth="round", matrix=at)
    add(torus(0.098, 0.006, 22, 6), "cyan", more, smooth=True, matrix=at @ move(0, 0, 0.037))
    add(rings([(0.010, 0.006), (0.055, 0.005)], 8), "steel", more, matrix=at)
    add(ball(0.015, (0, 0, 0.060), (10, 6)), "cyan", more, smooth=True, matrix=at)
    # ── level 3: boxes of shells on the ring, and heavier drums ──
    more = grown(3)
    for turn in around(4, 45):
        add(box((0.17, 0.095, 0.11), (0, 0.335, 0.065)), "hull", more, bevel=0.009, matrix=turn)
        for k in range(4):
            add(rings([(0.10, 0.015), (0.145, 0.015), (0.170, 0.004)], 10), "yellow", more, smooth="round", matrix=turn @ move((k - 1.5) * 0.037, 0.335))
    more = grown(3, barrels)
    for x in (-1, 1):
        drum(more, move(x * 0.335, -0.03, 0.0), 0.105, 0.07)
    # ── level 4: four more barrels in the middle, white shields ──
    more = grown(4, barrels)
    for x, z in ((-0.055, 0.060), (0.055, 0.060), (-0.055, -0.060), (0.055, -0.060)):
        gun(more, move(x, 0.08, z), 0.54, 0.025)
    for x in (-1, 1):
        add(plate([(0.105, 0.0), (0.255, 0.0), (0.290, 0.07), (0.255, 0.17), (0.105, 0.17)], 0.022), "pale", more, bevel=0.006, matrix=Matrix.Diagonal((x, 1, 1, 1)) @ move(0, 0.03, 0.105))
        add(box((0.10, 0.014, 0.006), (x * 0.185, 0.115, 0.129)), "cyan", more)


if __name__ == "__main__":
    make("flak", build, height=0.34, distance=2.4, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0), "spin": (0, 0, 0, 100)})
