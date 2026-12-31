"""The relay: a mast that sends power along six arms to the six hexes round it, under the sign for "stronger":
arrows that point up. It gets dishes and a ring, and ends as a core of raw power under a huge sign (Overcharge), a giant
dish (Far Sight), or a flower that catches ember (Condenser)."""
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["ember"] = ((1.0, 0.17, 0.005), 0.0, 0.3, 0.28)
STUFF["ember_light"] = ((1.0, 0.36, 0.02), 0.0, 0.3, 0.45)
STUFF["power"] = ((1.0, 0.72, 0.16), 0.0, 0.3, 0.75)


def up(parent, y, wide, thick=0.030):
    """An arrow head that points up the picture, lying in a plane that faces the game's camera."""
    w, t = wide, wide * 0.44
    shape = [(-w, -w * 0.62), (0, w * 0.38), (w, -w * 0.62), (w, -w * 0.62 + t), (0, w * 0.38 + t), (-w, -w * 0.62 + t)]
    at = move(0, 0, 0.10) @ tilt(32) @ move(0, y, 0)
    add(plate(shape, thick), "gold", parent, bevel=0.004, matrix=at)
    add(plate([(x * 1.13, (v - 0.10 * w) * 1.16 + 0.10 * w) for x, v in shape], thick * 0.6), "dark", parent, bevel=0.004, matrix=at @ move(0, 0, -thick * 0.35))


def mast(parent, top, wide=0.125):
    """Three legs that meet, with rungs, round a pipe that glows."""
    steps = round((top - 0.12) / 0.13)
    high = (top - 0.10) / steps

    def leg(z, a):
        r = wide - (wide - 0.045) * (z - 0.09) / (top - 0.09)
        return (r * math.sin(math.radians(a)), r * math.cos(math.radians(a)), z)

    for turn in around(3, 0):
        add(between(leg(0.09, 0), leg(top, 0), 0.019, 0.013, 8), "hull", parent, smooth="round", matrix=turn)
        for k in range(steps):
            z = 0.16 + high * k
            add(between(leg(z, 0), leg(z, 120), 0.009, 0.009, 6), "steel", parent, matrix=turn)
            if k < steps - 1:
                add(between(leg(z, 0), leg(z + high, 120), 0.007, 0.007, 5), "steel", parent, matrix=turn)
    add(rings([(0.10, 0.028), (top, 0.022)], 10), "gold", parent, smooth="round")
    add(rings([(top - 0.02, 0.050), (top, 0.070), (top + 0.03, 0.070), (top + 0.05, 0.050)], 16), "dark", parent, smooth="round")


def dish(parent, at, r, deep, sides=24):
    """A dish that looks up, with a rim that glows and a feeler on three struts in front of it."""
    s = [(-0.022, r * 0.18)] + [(deep * (k / 5) ** 2 - 0.014, r * k / 5) for k in range(2, 6)]
    s += [(deep + 0.004, r)] + [(deep * (k / 5) ** 2, r * k / 5 * 0.985) for k in range(5, 0, -1)]
    add(rings(s, sides), "pale", parent, smooth="round", matrix=at)
    add(torus(r, r * 0.045, sides * 2 // 3 * 2, 6), "gold", parent, smooth=True, matrix=at @ move(0, 0, deep))
    for turn in around(3, 60):
        add(between((0, r * 0.72, deep * 0.55), (0, 0.004, r * 0.78), r * 0.022, r * 0.022, 5), "dark", parent, matrix=at @ turn)
    add(rings([(r * 0.66, r * 0.05), (r * 0.72, r * 0.12), (r * 0.86, r * 0.12), (r * 0.92, r * 0.05)], 10), "gold", parent, smooth="round", matrix=at)


def build():
    # ── a small foot, and an arm towards each neighbour with arrows that point there: this stays ──
    add(rings([(0, 0.21), (0.05, 0.21), (0.11, 0.15)], 6, 0), "hull", bevel=0.007)
    for turn in around(6, 30):
        add(profile([(0.12, 0), (0.44, 0), (0.44, 0.030), (0.40, 0.045), (0.12, 0.060)], 0.150), "hull", bevel=0.007, matrix=turn)
        add(box((0.150, 0.050, 0.060), (0, 0.455, 0.030)), "dark", bevel=0.008, matrix=turn)
        add(box((0.105, 0.012, 0.020), (0, 0.480, 0.035)), "gold", matrix=turn)
        for k in range(2):
            add(plate(CHEVRON, 0.012, 0.125), "gold", matrix=turn @ move(0, 0.245 + 0.105 * k, 0.057 - 0.006 * k) @ tilt(-3))
    pivot("muzzle_0", (0, 0, 0.60))

    before = until(4)  # what the final forms put something else in the place of
    # ── level 1: a short mast with a small sign ──
    here = until(2)
    mast(here, 0.36)
    add(between((0, 0, 0.40), (0, 0, 0.47), 0.018, 0.014, 8), "dark", here)
    sign = pivot("until_2_sign", (0, 0, 0.37), here)
    up(sign, -0.040, 0.115)
    up(sign, 0.040, 0.115)

    # ── level 2: a tall mast, and three dishes that go round it ──
    here = grown(2, before)
    mast(here, 0.66)
    add(between((0, 0, 0.70), (0, 0, 0.80), 0.018, 0.014, 8), "dark", here)
    sign = pivot("level_2_sign", (0, 0, 0.70), here)
    up(sign, -0.045, 0.140)
    up(sign, 0.050, 0.140)
    turning = pivot("level_2_spin", (0, 0, 0.40), here)
    add(rings([(-0.03, 0.115), (-0.02, 0.130), (0.02, 0.130), (0.03, 0.115)], 24), "dark", turning, smooth="round")
    for turn in around(3, 60):
        add(between((0, 0.11, 0), (0, 0.205, 0.03), 0.018, 0.014, 8), "steel", turning, matrix=turn)
        dish(turning, turn @ move(0, 0.215, 0.035) @ tilt(-38), 0.115, 0.035, 20)

    # ── level 3: a thick ring full of light over the ends of the arms, and a third arrow ──
    here = grown(3, before)
    add(torus(0.405, 0.046, 48, 10), "power", here, smooth=True, matrix=move(0, 0, 0.30))
    add(band(0.462, 0.345, 0.245, 0.290, 36), "dark", here, smooth="round")
    for turn in around(6, 30):
        add(profile([(0.375, 0.03), (0.470, 0.03), (0.450, 0.25), (0.375, 0.25)], 0.070), "dark", here, bevel=0.006, matrix=turn)
        add(box((0.085, 0.130, 0.120), (0, 0.410, 0.300)), "hull", here, bevel=0.012, matrix=turn)
    up(pivot("level_3_sign", (0, 0, 0.70), here), 0.145, 0.140)

    # ── Overcharge: a thick core of raw power that feeds six cells, under a huge sign ──
    here = form(0)
    add(rings([(0.10, 0.19), (0.14, 0.19), (0.17, 0.15)], 24), "dark", here, smooth="round")
    add(rings([(0.15, 0.125), (0.46, 0.125)], 20), "power", here, smooth="round")
    for z in (0.20, 0.29, 0.38):
        add(rings([(z, 0.13), (z + 0.010, 0.165), (z + 0.040, 0.165), (z + 0.050, 0.13)], 24), "hull", here, smooth="round")
    add(rings([(0.45, 0.13), (0.465, 0.175), (0.505, 0.175), (0.525, 0.145)], 24), "hull", here, smooth="round")
    add(rings([(0.52, 0.128), (0.532, 0.128), (0.56, 0.085)], 24), "power", here, smooth="round")
    add(rings([(0.55, 0.050), (0.575, 0.050), (0.585, 0.030)], 12), "dark", here, smooth="round")
    for turn in around(6, 30):
        at = turn @ move(0, 0.400, 0.03)
        add(rings([(0, 0.072), (0.05, 0.072), (0.06, 0.056)], 16), "dark", here, smooth="round", matrix=at)
        add(rings([(0.05, 0.060), (0.27, 0.060)], 14), "power", here, smooth="round", matrix=at)
        for a in (0, 120, 240):
            add(box((0.018, 0.016, 0.22), (0, 0.062, 0.16)), "dark", here, matrix=at @ spin_z(a))
        add(rings([(0.26, 0.066), (0.31, 0.066), (0.335, 0.040)], 16), "hull", here, smooth="round", matrix=at)
        add(cable([(0, 0.40, 0.355), (0, 0.37, 0.43), (0, 0.27, 0.485), (0, 0.15, 0.485)], 0.020, 8, 4), "dark", here, smooth=True, matrix=turn)
    for x in (-0.09, 0.09):
        add(between((x, 0.13, 0.47), (x, 0.19, 0.69), 0.022, 0.018, 8), "dark", here)
    sign = pivot("form_0_sign", (0, 0.155, 0.560), here)
    for y in (-0.060, 0.056, 0.172):
        up(sign, y, 0.200, 0.036)

    # ── Far Sight: a giant dish on a strong mast ──
    here = form(1)
    mast(here, 0.54, 0.150)
    for turn in around(3, 60):
        add(profile([(0.12, 0.05), (0.24, 0.05), (0.20, 0.16), (0.085, 0.50), (0.060, 0.50), (0.12, 0.16)], 0.045), "hull", here, bevel=0.006, matrix=turn)
    turning = pivot("form_1_spin", (0, 0, 0.60), here)
    add(rings([(-0.02, 0.085), (0.03, 0.085), (0.05, 0.060)], 20), "dark", turning, smooth="round")
    way = spin_z(205)  # (so that the pictures show it from its good side)
    for x in (-1, 1):
        add(profile([(-0.09, 0.0), (0.05, 0.0), (0.055, 0.09), (0.02, 0.13), (-0.05, 0.13)], 0.030), "hull", turning, bevel=0.005, matrix=way @ move(x * 0.075, 0, 0.02))
    add(box((0.13, 0.11, 0.08), (0, -0.13, 0.055)), "dark", turning, bevel=0.010, matrix=way)
    look = way @ move(0, 0.01, 0.115) @ tilt(-34)
    dish(turning, look, 0.345, 0.100, 44)
    for r in (0.13, 0.24):
        z = 0.100 * (r / 0.345) ** 2
        add(band(r + 0.010, r - 0.010, z - 0.004, z + 0.007, 32), "gold", turning, matrix=look)
    pivot("form_1_muzzle_0", (0, 0, 0.90), here)

    # ── Condenser: a flower of plates that catches ember, with a heap of it inside ──
    here = form(2)
    add(rings([(0.10, 0.16), (0.16, 0.13), (0.26, 0.13), (0.30, 0.19)], 24), "dark", here, smooth="round")
    add(rings([(0.17, 0.134), (0.25, 0.134)], 24), "ember", here, smooth="round")
    add(rings([(0.28, 0.17), (0.40, 0.265), (0.42, 0.265), (0.40, 0.23)], 24), "hull", here, smooth="round")
    leaf = [(-0.085, 0.0), (0.085, 0.0), (0.142, 0.16), (0.110, 0.260), (0.0, 0.325), (-0.110, 0.260), (-0.142, 0.16)]
    for turn in around(6, 0):
        at = turn @ move(0, 0.225, 0.36) @ tilt(50)
        add(plate(leaf, 0.024), "hull", here, bevel=0.006, matrix=at)
        add(plate(CHEVRON, 0.010, 0.120), "gold", here, matrix=at @ move(0, 0.225, 0.024))
        add(plate([(-0.085, 0.262), (0.0, 0.312), (0.085, 0.262), (0.110, 0.260), (0.0, 0.335), (-0.110, 0.260)], 0.034), "gold", here, matrix=at @ move(0, 0, -0.004))
        add(between((0, 0.14, 0.20), (0, 0.335, 0.46), 0.016, 0.012, 8), "steel", here, matrix=turn)
    random.seed(5)
    add(rings([(0.38, 0.235), (0.42, 0.235), (0.46, 0.15)], 16), "ember", here)
    for i in range(16):  # the heap
        r = 0.0 if i == 0 else 0.10 if i < 6 else 0.195
        a = i * 72 if i < 6 else i * 36
        size = random.uniform(0.052, 0.072) * (1.45 if i == 0 else 1.15 if i < 6 else 1)
        lean = spin_z(a) @ move(0, r, 0.52 - r * 0.60) @ tilt(random.uniform(-45, -10)) @ spin_z(random.uniform(0, 60))
        add(crystal(size, size * 1.1, size * 1.7, 6), "ember_light" if i % 3 == 0 else "ember", here, matrix=lean)


if __name__ == "__main__":
    make("relay", build, height=0.40, distance=2.5, pose={"form_0_sign": (0, 0, 0, 0)})
