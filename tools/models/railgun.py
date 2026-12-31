"""The railgun: two rails with light between them, longer and thicker from level to level: first alone, then between
two great coils, then with wings and a wide stand. In the end a lance as long as the hex allows, two guns far apart,
or a short, very thick gun that shoots spikes."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def frame(parent, y, w, h, stuff="dark", deep=0.024, t=0.018, bevel=0.004, at=move()):
    """A square ring round the rails."""
    for x in (-1, 1):
        add(box((t, deep, h), (x * (w - t) / 2, y, 0)), stuff, parent, bevel=bevel, matrix=at)
        add(box((w, deep, t), (0, y, x * (h - t) / 2)), stuff, parent, bevel=bevel, matrix=at)


def coil(parent, y, w, h, at=move()):
    """A thick square ring with a glowing one round its middle."""
    frame(parent, y, w, h, "hull", 0.054, 0.030, 0.008, at)
    frame(parent, y, w + 0.012, h + 0.012, "cyan", 0.016, 0.014, 0, at)


def capacitor(parent, at, r=0.034, long=0.13):
    add(lathe([(0, r * 0.8), (0.008, r), (long * 0.3, r)], 16), "hull", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.3, r * 0.88), (long * 0.72, r * 0.88)], 16), "cyan", parent, smooth="round", matrix=at)
    for k in (0.44, 0.58):
        add(lathe([(long * k - 0.004, r), (long * k + 0.004, r)], 16), "dark", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.72, r), (long - 0.008, r), (long, r * 0.8)], 16), "hull", parent, smooth="round", matrix=at)


def rails(parent, start, end, thick, high, gap, at=move()):
    """Two rails that glow on the inside, with the gap between them open."""
    long, x = end - start - high * 0.8, (gap + thick) / 2
    for side in (-1, 1):
        add(box((thick, long, high), (side * x, start + long / 2, 0)), "pale", parent, bevel=0.007, matrix=at)
        add(profile([(start + long, -high / 2), (end, -high * 0.27), (end, high * 0.27), (start + long, high / 2)], thick), "steel", parent, bevel=0.004, matrix=at @ move(side * x))
        add(box((0.009, long, high * 0.5), (side * (gap / 2), start + long / 2, 0)), "cyan", parent, matrix=at)


def breech(parent, back, wide, high, at=move(), stuff="dark"):
    """The closed end that the rails come out of."""
    h = high / 2
    add(profile([(-back, -h * 0.6), (-back + 0.03, -h), (-0.06, -h), (0.02, -h * 0.7), (0.02, h * 0.7), (-0.06, h), (-back + 0.05, h), (-back, h * 0.5)], wide), stuff, parent, bevel=0.009, matrix=at)


def build():
    # ── a small foot on four long legs, as for something with a hard kick ──
    add(rings([(0, 0.20), (0.06, 0.20), (0.20, 0.135), (0.24, 0.135)], 8, math.pi / 8), "hull", bevel=0.007)
    add(rings([(0.055, 0.209), (0.075, 0.202)], 8, math.pi / 8), "cyan")
    for turn in around(4, 45):
        add(profile([(0.12, 0.17), (0.17, 0.20), (0.46, 0.065), (0.47, 0.03), (0.42, 0.03), (0.13, 0.11)], 0.066), "hull", bevel=0.007, matrix=turn)
        add(profile([(0.385, 0), (0.50, 0), (0.50, 0.022), (0.47, 0.05), (0.40, 0.05)], 0.13), "dark", bevel=0.007, matrix=turn)
        add(between((0, 0.20, 0.055), (0, 0.39, 0.055), 0.020, 0.016, 12), "steel", smooth="round", matrix=turn)
    bearing(0.24, 0.15, high=0.035, teeth=16)

    head = pivot("head", (0, 0, 0.29))
    add(rings([(0, 0.165), (0.02, 0.165), (0.03, 0.15)], 32), "hull", head, smooth="round")
    # a fork that carries the gun
    for x in (-1, 1):
        add(profile([(-0.12, 0.02), (0.12, 0.02), (0.075, 0.13), (0.04, 0.205), (-0.06, 0.205), (-0.10, 0.13)], 0.030), "hull", head, bevel=0.006, matrix=move(x * 0.108))
        add(rings([(0, 0.042), (0.014, 0.042), (0.020, 0.034)], 16), "dark", head, smooth="round", matrix=move(x * 0.120, -0.01, 0.145) @ roll(90 * x))
    barrels = pivot("barrels", (0, 0, 0.150), head)

    first(until(2, barrels))
    second(grown(2, until(3, barrels)))
    third(grown(3, until(4, barrels)))
    more = grown(2)  # a wide stand, for good
    add(band(0.415, 0.335, 0.020, 0.085, 8, math.pi / 8), "hull", more, bevel=0.010)
    add(band(0.385, 0.365, 0.080, 0.092, 8, math.pi / 8), "cyan", more)
    more = grown(3)  # and batteries on it
    for turn in around(4, 0):
        at = turn @ move(0, 0.345)
        add(rings([(0.0, 0.078), (0.22, 0.078), (0.245, 0.060)], 14), "dark", more, smooth="round", matrix=at)
        for z in (0.105, 0.165):
            add(rings([(z, 0.081), (z + 0.034, 0.081)], 14), "cyan", more, smooth="round", matrix=at)
        add(rings([(0.245, 0.044), (0.262, 0.044)], 14), "steel", more, smooth="round", matrix=at)
    lance(form(0, barrels))
    twin_rails(form(1, head), form(1, barrels))
    breaker(form(2, barrels))


# ── the levels ──
def first(parent):
    """Two rails and no more, between two plates of armour."""
    breech(parent, 0.30, 0.190, 0.155)
    for k in range(3):
        add(box((0.090, 0.026, 0.010), (0, -0.205 + k * 0.052, 0.078)), "cyan", parent)
    rails(parent, 0.0, 0.58, 0.046, 0.090, 0.058)
    frame(parent, 0.28, 0.194, 0.130)
    for x in (-1, 1):
        add(box((0.070, 0.050, 0.060), (x * 0.140, -0.07, 0)), "dark", parent)
        add(plate([(x * 0.165, -0.24), (x * 0.255, -0.20), (x * 0.255, 0.02), (x * 0.165, 0.11)][::x], 0.110), "hull", parent, bevel=0.010, matrix=move(0, 0, -0.055))
    pivot("muzzle_0", (0, 0.59, 0), parent)


def second(parent):
    """Longer, between two coils as large as wheels."""
    breech(parent, 0.32, 0.170, 0.160)
    for k in range(4):
        add(box((0.080, 0.022, 0.010), (0, -0.245 + k * 0.050, 0.081)), "cyan", parent)
    rails(parent, 0.0, 0.69, 0.052, 0.100, 0.066)
    for y in (0.20, 0.42):
        frame(parent, y, 0.225, 0.150, "hull", 0.040, 0.026)
    for x in (-1, 1):
        at = move(x * 0.080, -0.12, 0) @ roll(90 * x)
        add(rings([(0, 0.075), (0.050, 0.075)], 16), "dark", parent, smooth="round", matrix=at)
        for z in (0.045, 0.225):
            add(rings([(z, 0.135), (z + 0.008, 0.150), (z + 0.032, 0.150), (z + 0.040, 0.135)], 26), "hull", parent, smooth="round", matrix=at)
        for z in (0.093, 0.135, 0.177):
            add(rings([(z, 0.110), (z + 0.006, 0.124), (z + 0.026, 0.124), (z + 0.032, 0.110)], 26), "cyan", parent, smooth="round", matrix=at)
        add(rings([(0.08, 0.108), (0.23, 0.108)], 26), "dark", parent, smooth="round", matrix=at)
        add(rings([(0.262, 0.060), (0.280, 0.050)], 16), "steel", parent, smooth="round", matrix=at)
    pivot("level_2_muzzle_0", (0, 0.70, 0), parent)


def third(parent):
    """A cannon: rails as thick as beams in four large coils, and wings that carry off the heat."""
    breech(parent, 0.42, 0.220, 0.210)
    add(profile([(-0.42, 0.07), (-0.36, 0.10), (-0.04, 0.10), (0.02, 0.07), (-0.04, 0.165), (-0.33, 0.180)], 0.130), "pale", parent, bevel=0.008)
    add(box((0.050, 0.24, 0.014), (0, -0.185, 0.174)), "cyan", parent)
    rails(parent, 0.0, 0.76, 0.066, 0.120, 0.080)
    for n, y in enumerate((0.09, 0.22, 0.35, 0.48)):
        coil(parent, y, 0.350 - n * 0.030, 0.240 - n * 0.020)
    for x in (-1, 1):
        for k in range(3):  # three long feathers each, one behind the other
            y = -0.045 - k * 0.130
            far = 0.440 - k * 0.045
            add(plate([(x * 0.10, y), (x * far, y - 0.075), (x * far, y - 0.150), (x * 0.10, y - 0.110)][::x], 0.035), "hull", parent, bevel=0.007, matrix=move(0, 0, 0.012))
            add(plate([(x * 0.13, y - 0.040), (x * (far - 0.02), y - 0.098), (x * (far - 0.02), y - 0.122), (x * 0.13, y - 0.070)][::x], 0.010), "cyan", parent, matrix=move(0, 0, 0.044))
    pivot("level_3_muzzle_0", (0, 0.77, 0), parent)


# ── the final forms ──
def lance(parent):
    """One needle from end to end, with a guard as on a knight's lance and a great scope: nothing is too far for it."""
    up = move(0, 0, 0.055)
    add(lathe([(-0.33, 0.066), (-0.31, 0.078), (-0.06, 0.078), (-0.04, 0.060)], 12), "pale", parent, smooth="round", matrix=up)
    add(lathe([(-0.47, 0.030), (-0.46, 0.046), (-0.33, 0.046)], 12), "dark", parent, smooth="round", matrix=up)
    for y in (-0.43, -0.385):
        add(lathe([(y - 0.012, 0.054), (y + 0.012, 0.054)], 12), "cyan", parent, smooth="round", matrix=up)
    # the guard: wide behind, closing round the shaft
    add(lathe([(-0.045, 0.090), (-0.030, 0.168), (-0.010, 0.172), (0.060, 0.090), (0.130, 0.046)], 24), "hull", parent, smooth="round", matrix=up)
    add(lathe([(-0.024, 0.1755), (-0.008, 0.1755)], 24), "cyan", parent, smooth="round", matrix=up)
    # the shaft, with a few rings far apart
    add(lathe([(0.08, 0.042), (0.56, 0.026)], 12), "pale", parent, smooth="round", matrix=up)
    for y, r in ((0.20, 0.066), (0.33, 0.058), (0.46, 0.050)):
        add(lathe([(y - 0.020, r - 0.010), (y - 0.014, r), (y + 0.014, r), (y + 0.020, r - 0.010)], 14), "dark", parent, smooth="round", matrix=up)
        add(lathe([(y - 0.007, r + 0.004), (y + 0.007, r + 0.004)], 14), "cyan", parent, smooth="round", matrix=up)
    # the point: a long blade, split down its middle
    for x in (-1, 1):
        add(plate([(x * 0.009, 0.51), (x * 0.036, 0.51), (x * 0.056, 0.575), (x * 0.009, 0.755)][::x], 0.040), "pale", parent, bevel=0.005, matrix=up @ move(0, 0, -0.020))
    add(box((0.018, 0.210, 0.026), (0, 0.605, 0)), "cyan", parent, matrix=up)
    # the scope, beside the shaft so that both are seen from above
    eye = up @ move(0.150, -0.15, 0.090)
    add(box((0.120, 0.040, 0.030), (-0.060, -0.03, -0.030)), "dark", parent, matrix=eye)
    add(lathe([(-0.17, 0.036), (-0.10, 0.036), (-0.08, 0.026), (0.08, 0.026), (0.12, 0.054), (0.22, 0.054)], 14), "dark", parent, smooth="round", matrix=eye)
    add(lathe([(0.215, 0.044), (0.228, 0.038)], 14), "cyan", parent, matrix=eye)
    add(lathe([(0.150, 0.058), (0.170, 0.058)], 14), "pale", parent, smooth="round", matrix=eye)
    pivot("form_0_muzzle_0", (0, 0.76, 0.055), parent)


def twin_rails(head, parent):
    """Two slim guns at the ends of a wide beam, and a store of power between them that feeds both."""
    add(box((0.66, 0.085, 0.060), (0, -0.01, 0.075)), "dark", head, bevel=0.010)
    add(rings([(0.02, 0.105), (0.20, 0.105), (0.225, 0.085)], 20), "hull", head, smooth="round", matrix=move(0, -0.06, 0))
    for z in (0.075, 0.130):
        add(rings([(z, 0.109), (z + 0.026, 0.109)], 20), "cyan", head, smooth="round", matrix=move(0, -0.06, 0))
    add(rings([(0.222, 0.070), (0.240, 0.062)], 20), "cyan", head, smooth="round", matrix=move(0, -0.06, 0))
    for n, x in enumerate((-1, 1)):
        at = move(x * 0.320, 0, 0.020)
        add(cable([(x * 0.07, -0.11, 0.02), (x * 0.14, -0.20, 0.05), (x * 0.24, -0.23, 0.04), (x * 0.31, -0.19, 0.02)], 0.022, 8, 4), "black", parent, smooth=True)
        # a round body, not a square one
        add(lathe([(-0.27, 0.045), (-0.25, 0.070), (0.02, 0.070), (0.05, 0.052)], 14), "pale", parent, smooth="round", matrix=at)
        for y in (-0.19, -0.05):
            add(lathe([(y - 0.014, 0.074), (y + 0.014, 0.074)], 14), "cyan", parent, smooth="round", matrix=at)
        rails(parent, 0.0, 0.74, 0.028, 0.060, 0.034, at)
        for y in (0.16, 0.34, 0.52):
            add(lathe([(y - 0.024, 0.056), (y - 0.016, 0.068), (y + 0.016, 0.068), (y + 0.024, 0.056)], 16), "dark", parent, smooth="round", matrix=at)
            add(lathe([(y - 0.008, 0.073), (y + 0.008, 0.073)], 16), "cyan", parent, smooth="round", matrix=at)
        pivot(f"form_1_muzzle_{n}", (x * 0.320, 0.75, 0.020), parent)


def spike(parent, at, r, long, stuff="steel"):
    """A heavy pointed bolt with six edges, lying along +y."""
    add(lathe([(0, r * 0.75), (long * 0.04, r), (long * 0.45, r), (long, r * 0.05)], 6), stuff, parent, bevel=r * 0.08, matrix=at)


def breaker(parent):
    """Short and very thick: a blunt barrel with a spike in it as long as the gun, that cracks any armour."""
    up = move(0, 0, 0.055)
    add(lathe([(-0.36, 0.090), (-0.33, 0.135), (-0.22, 0.135)], 8), "dark", parent, bevel=0.008, matrix=up)
    add(lathe([(-0.24, 0.150), (-0.22, 0.172), (0.03, 0.172), (0.05, 0.150)], 8), "hull", parent, bevel=0.008, matrix=up)
    add(lathe([(0.03, 0.145), (0.16, 0.145)], 8), "dark", parent, matrix=up)
    for y in (0.060, 0.108):
        add(lathe([(y, 0.156), (y + 0.024, 0.156)], 8), "cyan", parent, matrix=up)
    # the mouth, a heavy ring that is open round the spike
    add(lathe([(0.140, 0.180), (0.155, 0.215), (0.270, 0.215), (0.285, 0.200), (0.285, 0.135), (0.22, 0.125)], 8), "dark", parent, bevel=0.007, matrix=up)
    add(lathe([(0.222, 0.124), (0.250, 0.124)], 16), "cyan", parent, matrix=up)
    add(lathe([(0.22, 0.082), (0.46, 0.082)], 6), "steel", parent, matrix=up)
    add(lathe([(0.44, 0.080), (0.455, 0.112), (0.50, 0.112), (0.78, 0.005)], 6), "pale", parent, bevel=0.006, matrix=up)
    # a sight of light along its back
    add(box((0.100, 0.21, 0.020), (0, -0.09, 0.162)), "dark", parent, bevel=0.005, matrix=up)
    for k in range(3):
        add(box((0.070, 0.036, 0.012), (0, -0.155 + k * 0.065, 0.176)), "cyan", parent, matrix=up)
    for x in (-1, 1):
        # what takes up its kick
        at = up @ move(x * 0.235, 0, 0.0)
        add(lathe([(-0.40, 0.045), (-0.38, 0.060), (-0.02, 0.060), (0.00, 0.045)], 14), "dark", parent, smooth="round", matrix=at)
        for y in (-0.33, -0.09):
            add(lathe([(y - 0.016, 0.066), (y + 0.016, 0.066)], 14), "cyan", parent, smooth="round", matrix=at)
        add(lathe([(-0.01, 0.028), (0.19, 0.028)], 10), "steel", parent, smooth="round", matrix=at)
        add(box((0.110, 0.060, 0.090), (-x * 0.010, 0.205, 0)), "hull", parent, bevel=0.010, matrix=at)
        # a rack with two spare spikes
        rack = up @ move(x * 0.375, -0.30, -0.030)
        add(box((0.150, 0.36, 0.030), (0, 0.15, -0.020)), "dark", parent, bevel=0.006, matrix=rack)
        for y in (0.00, 0.13):
            add(box((0.160, 0.030, 0.085), (0, y, 0.022)), "hull", parent, bevel=0.006, matrix=rack)
        for side in (-0.036, 0.036):
            spike(parent, rack @ move(side, -0.06, 0.030), 0.034, 0.38, "pale")
    pivot("form_2_muzzle_0", (0, 0.78, 0.055), parent)


if __name__ == "__main__":
    make("railgun", build, height=0.32, distance=2.8, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.07, 0, 0)})
