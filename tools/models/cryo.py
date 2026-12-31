"""The cryo emitter: a snowflake that turns above a frosted tank on a foot with six arms.

The snowflake grows, and then lies in a great dark dish with ice along its rim. In the end it makes
way for a giant crystal in a charging ring (Deep Freeze), a tall weather mast with cups that turn in
the wind (Long Winter), or a storm of curved blades (Blizzard).
"""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["glacier"] = ((0.17, 0.47, 0.80), 0.0, 0.16, 0)  # without a glow, so its edges show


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


def splinter(parent, at, r, low, high, stuff="glacier"):
    """A crystal with straight sides that ends in a blunt point."""
    add(rings([(-low, r * 0.70), (high * 0.62, r), (high, r * 0.10)], 6), stuff, parent, bevel=r * 0.09, matrix=at)


def blade(near, far, wide, sweep, rise, thick=0.016):
    """A blade that bends back as it goes out from +y, and rises. It ends in a point."""
    bm = bmesh.new()
    n = 7
    loops = []
    for i in range(n + 1):
        k = i / n
        r = near + (far - near) * k
        a = math.radians(90 + sweep * k**1.3)
        w = wide * (0.55 + 1.3 * k - 1.80 * k**3) if i < n else 0.004
        up = rise * k * k
        side = Vector((math.sin(a), -math.cos(a), 0))
        at = Vector((r * math.cos(a), r * math.sin(a), up))
        lift = Vector((0, 0, w * 0.35))  # it is banked, as a turbine's
        loops.append([bm.verts.new(p) for p in (at - side * w / 2 - lift, at + side * w / 2 + lift, at + side * w / 2 + lift + Vector((0, 0, thick)), at - side * w / 2 - lift + Vector((0, 0, thick)))])
    for a, b in zip(loops, loops[1:]):
        for k in range(4):
            bm.faces.new((a[k], a[(k + 1) % 4], b[(k + 1) % 4], b[k]))
    bm.faces.new(loops[0])
    bm.faces.new(loops[-1])
    return bm


def build():
    # ── the foot: a star with six arms ──
    add(rings([(0, 0.27), (0.05, 0.27), (0.10, 0.225)], 6, 0), "hull", bevel=0.007)
    for turn in around(6, 30):
        add(profile([(0.16, 0), (0.46, 0), (0.485, 0.025), (0.46, 0.060), (0.20, 0.120), (0.16, 0.120)], 0.105), "hull", bevel=0.008, matrix=turn)
        add(box((0.030, 0.19, 0.012)), "cyan", matrix=turn @ move(0, 0.330, 0.094) @ tilt(-13))
        for y in (0.255, 0.330, 0.405):
            add(box((0.085, 0.014, 0.020)), "dark", matrix=turn @ move(0, y, 0.108 - (y - 0.255) * 0.23) @ tilt(-13))
    # frost on the ground between the arms
    for turn in around(6, 0):
        add(plate([(-0.10, 0.20), (0.10, 0.20), (0.125, 0.33), (0.05, 0.36), (0.0, 0.42), (-0.06, 0.35), (-0.12, 0.33)], 0.018), "frost", bevel=0.005, matrix=turn)
    # ── the tank: white and round, with a bright ring ──
    add(rings([(0.09, 0.19), (0.13, 0.205), (0.20, 0.205), (0.215, 0.190)], 32), "hull", smooth="round")
    add(rings([(0.215, 0.180), (0.245, 0.180)], 32), "cyan", smooth="round")
    add(rings([(0.245, 0.190), (0.260, 0.205), (0.300, 0.195), (0.345, 0.150), (0.365, 0.090)], 32), "hull", smooth="round")
    for turn in around(6, 0):  # pipes from the tank into the arms
        add(cable([(0, 0.185, 0.29), (0, 0.250, 0.27), (0, 0.268, 0.18), (0, 0.255, 0.09)], 0.016, 10, 5), "steel", smooth=True, matrix=turn @ spin_z(30))
        add(box((0.034, 0.05, 0.06), (0, 0.195, 0.23)), "dark", bevel=0.005, matrix=turn)
    add(rings([(0.36, 0.075), (0.43, 0.055)], 20), "dark", smooth="round")
    pivot("muzzle_0", (0, 0, 0.50))
    turning = pivot("spin", (0, 0, 0.44))

    # ── level 1: a small snowflake ──
    one = until(2, turning)
    snowflake(one, 0.215, 0.026, 0.040, "snow", 0.0)
    add(rings([(-0.012, 0.070), (0.034, 0.070), (0.044, 0.058)], 6, 0), "pale", one, bevel=0.005)
    add(crystal(0.040, 0.02, 0.10, 6, 0.02), "ice", one, matrix=move(0, 0, 0.04))

    # ── level 2: one as wide as the foot, and ice on the arms ──
    two = grown(2, until(3, turning))
    snowflake(two, 0.375, 0.030, 0.052, "snow", 0.08)
    add(rings([(-0.02, 0.055), (0.07, 0.055), (0.075, 0.110), (0.118, 0.110), (0.130, 0.095)], 6, 0), "pale", two, bevel=0.005)
    add(crystal(0.068, 0.02, 0.22, 6, 0.02), "ice", two, matrix=move(0, 0, 0.12))
    levels = until(4)
    more = grown(2, until(3))
    for i, turn in enumerate(around(6, 30)):
        icicles(more, turn @ move(0, 0.435, 0.050), 3, 0.075, 0.150, i)

    # ── level 3: the snowflake high up in a dark dish, with large ice along its rim ──
    more = grown(3, levels)
    add(rings([(0.36, 0.085), (0.52, 0.065)], 18), "dark", more, smooth="round")
    for z in (0.40, 0.46):
        add(rings([(z, 0.092), (z + 0.026, 0.092)], 20), "cyan", more, smooth="round")
    add(rings([(0.50, 0.10), (0.535, 0.30), (0.590, 0.415), (0.610, 0.415), (0.565, 0.29), (0.550, 0.08)], 36), "dark", more, smooth="round")
    add(band(0.432, 0.405, 0.585, 0.622, 36), "cyan", more, smooth="round")
    for turn in around(6, 0):
        splinter(more, turn @ move(0, 0.400, 0.585) @ tilt(-24), 0.062, 0.10, 0.27)
    three = pivot("level_3_spin_0", (0, 0, 0.64), more)
    snowflake(three, 0.345, 0.034, 0.060, "snow", 0.0)
    add(rings([(-0.09, 0.05), (0.0, 0.05), (0.005, 0.090), (0.050, 0.090), (0.062, 0.075)], 6, 0), "pale", three, bevel=0.005)
    splinter(three, move(0, 0, 0.05), 0.058, 0.02, 0.22)

    deep_freeze()
    long_winter()
    blizzard()


def deep_freeze():
    """A giant crystal that has burst out of the tank, in a ring that charges it. All is iced over."""
    body = form(0)
    splinter(body, move(0, 0, 0.36), 0.150, 0.06, 0.73)
    random.seed(5)
    for i, turn in enumerate(around(6, 8)):
        splinter(body, turn @ move(0, 0.10, 0.31) @ tilt(-(24 + 8 * (i % 2))), 0.070 - 0.010 * (i % 2), 0.05, (0.40, 0.29, 0.34)[i % 3])
    for i, turn in enumerate(around(6, 30)):
        splinter(body, turn @ move(0, 0.38, 0.05) @ tilt(-14), 0.062, 0.03, 0.25)
        icicles(body, turn @ spin_z(30) @ move(0, 0.365, 0.010), 3, 0.075, 0.150, 40 + i)
    add(plate([(0.47 * math.cos(a) * k, 0.47 * math.sin(a) * k) for a, k in ((2 * math.pi * i / 18, (1.0, 0.86, 0.93)[i % 3]) for i in range(18))], 0.030), "frost", body, bevel=0.008)
    ring = pivot("form_0_spin", (0, 0, 0.60), body)
    add(band(0.315, 0.255, -0.030, 0.030, 36), "hull", ring, smooth="round")
    add(band(0.322, 0.248, -0.010, 0.010, 36), "cyan", ring, smooth="round")
    for turn in around(3):
        add(box((0.13, 0.110, 0.095), (0, 0.285, 0)), "dark", ring, bevel=0.012, matrix=turn)
        add(box((0.075, 0.116, 0.040), (0, 0.285, 0.010)), "cyan", ring, bevel=0.004, matrix=turn)
        add(profile([(0.245, -0.03), (0.245, 0.03), (0.165, 0.0)], 0.05), "steel", ring, matrix=turn)
    pivot("form_0_muzzle_0", (0, 0, 0.75), body)


def long_winter():
    """A weather station: a tall slim mast with a wheel of cups in the wind and a snowflake for an aerial, open and light."""
    body = form(1)
    add(rings([(0.36, 0.10), (0.39, 0.085), (0.40, 0.052), (0.80, 0.032)], 12), "pale", body, smooth="round")
    for z in (0.46, 0.57, 0.68):
        r = 0.052 - 0.048 * (z - 0.40)
        add(rings([(z, r + 0.010), (z + 0.022, r + 0.010)], 12), "cyan", body, smooth="round")
    for turn in around(3, 0):  # what keeps it upright
        add(between((0, 0.42, 0.07), (0, 0.02, 0.66), 0.010, 0.010, 6), "steel", body, matrix=turn)
        add(rings([(0.06, 0.036), (0.10, 0.030), (0.115, 0.018)], 10), "dark", body, smooth="round", matrix=turn @ move(0, 0.42))
    turning = pivot("form_1_spin", (0, 0, 0.80), body)
    add(rings([(-0.02, 0.050), (0.0, 0.062), (0.045, 0.062), (0.065, 0.035)], 14), "dark", turning, smooth="round")
    for turn in around(3, 0):
        add(between((0, 0.04, 0.022), (0, 0.32, 0.022), 0.020, 0.015, 8), "pale", turning, smooth="round", matrix=turn)
        # half a ball, open to one side
        quarter = [math.pi / 2 * i / 5 for i in range(6)]
        skin = [(-r * math.sin(a), max(r * math.cos(a), 0.004)) for r, way in ((0.125, reversed(quarter)), (0.108, quarter)) for a in way]
        at = turn @ move(0, 0.365, 0.022) @ spin_z(90)
        add(lathe(skin, 20), "pale", turning, smooth="round", matrix=at)
        add(torus(0.120, 0.013, 24, 6), "cyan", turning, smooth=True, matrix=at @ tilt(90))
    add(rings([(0.06, 0.026), (0.21, 0.020)], 10), "pale", turning, smooth="round")
    snowflake(turning, 0.235, 0.030, 0.044, "snow", 0.200)
    add(rings([(0.190, 0.060), (0.240, 0.060), (0.250, 0.048)], 6, 0), "cyan", turning)
    pivot("form_1_muzzle_0", (0, 0, 1.0), body)


def blizzard():
    """A storm: two wheels of curved blades, the upper one as wide as the foot, and splinters flying along."""
    body = form(2)
    add(rings([(0.36, 0.10), (0.40, 0.075), (0.50, 0.060)], 20), "dark", body, smooth="round")
    turning = pivot("form_2_spin", (0, 0, 0.46), body)
    for turn in around(6):
        add(blade(0.06, 0.335, 0.095, 75, 0.05), "glacier", turning, bevel=0.003, matrix=turn)
    for turn in around(7):
        add(blade(0.06, 0.490, 0.135, 85, 0.13), "snow", turning, bevel=0.004, matrix=turn @ move(0, 0, 0.17))
        splinter(turning, turn @ spin_z(60) @ move(0, 0.455, 0.155) @ Matrix.Rotation(math.radians(80), 4, "Y"), 0.020, 0.05, 0.10)
    add(rings([(-0.03, 0.085), (0.02, 0.095), (0.05, 0.070), (0.12, 0.070), (0.15, 0.105), (0.215, 0.105), (0.26, 0.070), (0.275, 0.02)], 24), "hull", turning, smooth="round")
    add(rings([(0.170, 0.109), (0.200, 0.109)], 24), "cyan", turning, smooth="round")
    add(crystal(0.045, 0.02, 0.20, 6, 0.02), "ice", turning, matrix=move(0, 0, 0.27))
    # snow has drifted up between the arms, all from one side
    for turn in around(6, 0):
        for x, y, w, h in ((0.02, 0.33, 0.115, 0.095), (-0.075, 0.37, 0.080, 0.055), (0.095, 0.285, 0.070, 0.060)):
            bm = ball(1, (0, 0, 0), (14, 8))
            bm.transform(move(x, y, 0.01) @ Matrix.Diagonal((w, w * 0.75, h, 1)))
            add(bm, "frost", body, smooth=True, matrix=turn)
    pivot("form_2_muzzle_0", (0, 0, 0.70), body)


if __name__ == "__main__":
    make("cryo", build, height=0.40, distance=2.8, pose={"spin": (0, 0, 0, 20)})
