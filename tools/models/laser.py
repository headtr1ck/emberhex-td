"""The laser: a glowing crystal in an angular body, and its beam in the open, thin and straight, into a framed lens.
Then more beams that meet in the lens, then a great crystal standing on top. In the end a prism that splits
the beam in three, a burning glass, or a bowl full of ember."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

# (stones glow little, or their facets don't show)
STUFF["glass"] = ((1.0, 0.36, 0.66), 0.0, 0.10, 0.12)
STUFF["stone"] = ((1.0, 0.05, 0.36), 0.0, 0.15, 0.22)
STUFF["ember"] = ((1.0, 0.30, 0.015), 0.0, 0.20, 0.25)
STUFF["ore"] = ((1.0, 0.50, 0.04), 0.0, 0.20, 0.28)
STUFF["blue_ray"] = ((0.02, 0.30, 1.0), 0.0, 0.3, 0.40)
STUFF["violet_ray"] = ((0.34, 0.04, 1.0), 0.0, 0.3, 0.45)
STUFF["pink_ray"] = ((1.0, 0.02, 0.28), 0.0, 0.3, 0.40)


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

    first(until(2, barrels))
    more = until(4, barrels)
    second(grown(2, more))
    third(grown(3, more))
    lens(grown(2, until(3, barrels)), 0.555, 0.078)
    prism(form(0, barrels))
    focus(form(1, barrels))
    reclaimer(form(2, barrels))


def body(parent, k=1.0):
    """Angular, broad and flat at the back, with a slit through which the crystal in it shows.
    (As a tube with rings it was taken for a coil gun.)"""
    at = Matrix.Diagonal((k, k, 1, 1))
    for x in (-1, 1):
        add(plate([(x * 0.034, -0.34), (x * 0.150, -0.34), (x * 0.165, -0.26), (x * 0.135, 0.00), (x * 0.075, 0.17), (x * 0.034, 0.17)][::x], 0.125), "hull", parent, bevel=0.010, matrix=at @ move(0, 0, -0.065))
        add(plate([(x * 0.044, -0.24), (x * 0.120, -0.24), (x * 0.105, -0.02), (x * 0.060, 0.11), (x * 0.044, 0.11)][::x], 0.016), "pale", parent, bevel=0.004, matrix=at @ move(0, 0, 0.060))
    add(box((0.100, 0.51, 0.060), (0, -0.085, -0.030)), "dark", parent, matrix=at)
    add(box((0.052, 0.44, 0.050), (0, -0.085, 0.018)), "beam", parent, matrix=at)
    add(box((0.240, 0.030, 0.090), (0, -0.345, 0.0)), "dark", parent, bevel=0.006, matrix=at)
    for x in (-0.08, -0.04, 0, 0.04, 0.08):  # the grille of its cooler
        add(box((0.014, 0.020, 0.080), (x, -0.365, 0.0)), "hull", parent, bevel=0.002, matrix=at)


def lens(parent, y, r):
    """The mouth: a flat lens in a square frame (a point made it a rocket, a ball or a bar other things)."""
    for x in (-1, 1):
        add(box((0.030, 0.050, r * 2 + 0.014), (x * r, y, 0)), "hull", parent, bevel=0.007)
        add(box((r * 2 + 0.030, 0.050, 0.030), (0, y, x * r)), "hull", parent, bevel=0.007)
    add(lathe([(y - 0.025, 0.004), (y - 0.015, r * 0.6), (y, r * 0.82), (y + 0.017, r * 0.6), (y + 0.027, 0.004)], 24), "beam", parent, smooth="round")
    add(ball(r / 3, (0, y + 0.017, 0), (10, 8)), "white", parent, smooth=True)


def feeder(parent, near, far, r, thin=0.0085):
    """A rod whose beam joins the others at `far`."""
    near, far = Vector(near), Vector(far)
    way = (far - near).normalized()
    add(between(near - way * 0.20, near, r * 1.7, r * 1.7, 12), "hull", parent, smooth="round")
    add(between(near - way * 0.15, near - way * 0.10, r * 1.85, r * 1.85, 12), "magenta", parent, smooth="round")
    add(between(near, near + way * 0.045, r * 1.7, r * 0.9, 12), "dark", parent, smooth="round")
    add(between(near + way * 0.04, far, thin, thin, 6), "beam", parent)


# ── the levels ──
def first(parent):
    """A small one with a short beam."""
    body(parent, 0.78)
    add(lathe([(0.10, 0.014), (0.37, 0.014)], 8), "white", parent, smooth="round")
    for x in (-1, 1):
        add(between((x * 0.058, 0.10, -0.030), (x * 0.055, 0.375, -0.020), 0.011, 0.010, 8), "hull", parent, smooth="round")
    lens(parent, 0.375, 0.060)
    pivot("muzzle_0", (0, 0.42, 0), parent)
    hinges("", parent, rear=0.21, front=0.05)


def second(parent):
    """Full size: a longer beam, and two more from the sides that meet it in the lens."""
    body(parent)
    add(lathe([(0.15, 0.017), (0.55, 0.017)], 8), "white", parent, smooth="round")
    for x in (-1, 1):
        add(between((x * 0.075, 0.14, -0.030), (x * 0.070, 0.560, -0.020), 0.012, 0.010, 8), "hull", parent, smooth="round")
        add(box((0.16, 0.050, 0.030), (x * 0.190, -0.04, 0.0)), "pale", parent, bevel=0.004)
        add(box((0.12, 0.050, 0.030), (x * 0.190, -0.15, 0.0)), "dark", parent, bevel=0.004)
        feeder(parent, (x * 0.255, 0.05, 0.010), (0, 0.545, 0), 0.026)
    pivot("level_2_muzzle_0", (0, 0.60, 0), parent)
    hinges("level_2_", parent, rear=0.28, front=0.10)


def third(parent):
    """A great crystal standing in claws on top, that feeds a wide lens from above."""
    add(rings([(0.055, 0.130), (0.095, 0.130), (0.120, 0.105)], 8, math.pi / 8), "dark", parent, bevel=0.006, matrix=move(0, -0.14))
    add(crystal(0.115, 0.10, 0.33, 6), "stone", parent, matrix=move(0, -0.14, 0.215))
    for turn in around(4, 45):
        add(profile([(0.085, 0.06), (0.160, 0.08), (0.190, 0.20), (0.150, 0.310), (0.132, 0.300), (0.155, 0.20), (0.125, 0.12)], 0.034), "pale", parent, bevel=0.005, matrix=move(0, -0.14) @ turn)
    add(between((0, -0.10, 0.30), (0, 0.550, 0.03), 0.0100, 0.0100, 6), "beam", parent)
    # fins that spread behind
    for x in (-1, 1):
        for k in range(3):
            add(plate([(0, 0.0), (0.20 - 0.030 * k, -0.075), (0.215 - 0.030 * k, -0.045), (0, 0.045)][::-1], 0.085), "hull", parent, bevel=0.004, matrix=move(x * 0.145, -0.185 - k * 0.062, -0.055) @ Matrix.Diagonal((x, 1, 1, 1)))
    lens(parent, 0.600, 0.115)
    pivot("level_3_muzzle_0", (0, 0.65, 0), parent)
    hinges("level_3_", parent, rear=0.28, front=0.21)


# ── the final forms ──
def prism(parent):
    """A great three-sided prism lying in front: one beam goes in at its tip, three come out at its broad side."""
    body(parent, 0.95)
    tip, broad, half, up = -0.02, 0.385, 0.275, 0.045
    stone = [(0, tip), (half, broad), (-half, broad)]
    middle = Vector((0, (tip + 2 * broad) / 3))
    grow = lambda k: [tuple(middle + (Vector(p) - middle) * k) for p in stone]
    add(lathe([(-0.10, 0.022), (0.04, 0.022)], 8), "white", parent, smooth="round", matrix=move(0, 0, up + 0.055))
    add(plate(stone, 0.170), "glass", parent, bevel=0.014, matrix=move(0, 0, up - 0.075))
    add(plate(grow(0.50), 0.014), "beam", parent, matrix=move(0, 0, up + 0.090))
    # its setting: a frame below, a clamp on every corner
    add(plate(grow(1.12), 0.036), "hull", parent, bevel=0.007, matrix=move(0, 0, up - 0.110))
    for x, y in stone:
        out = Vector((x, y)) - middle
        add(box((0.062, 0.070, 0.235), (0, out.length - 0.022, up)), "pale", parent, bevel=0.009, matrix=move(*middle) @ Matrix.Rotation(math.atan2(-out.x, out.y), 4, "Z"))
    for n, (turn, stuff, long) in enumerate(((36, "violet_ray", 0.52), (0, "pink_ray", 0.54), (-36, "blue_ray", 0.52))):
        near = 0.215 / math.cos(math.radians(turn))
        ray = arm(f"form_0_arm_{n}", move(0, 0.17, up + 0.010) @ spin_z(turn) @ move(0, near - 0.03), parent)
        at = move(0, 0.03 - near)
        add(lathe([(near - 0.03, 0.036), (long - 0.10, 0.036), (long, 0.005)], 8), stuff, ray, smooth="round", matrix=at)
        add(lathe([(near - 0.03, 0.054), (near + 0.050, 0.054)], 10), "dark", ray, smooth="round", matrix=at)
        pivot(f"form_0_muzzle_{n}", at @ Vector((0, long, 0)), ray)


def focus(parent):
    """A burning glass, as large as fits: all that goes through it meets in one white hot point far in front."""
    body(parent, 0.86)
    up, far, r = move(0, 0.10, 0.105), 0.60, 0.235
    glass = up @ tilt(-14)
    add(lathe([(0.02, 0.016), (0.17, 0.016)], 8), "white", parent, smooth="round", matrix=move(0, 0.05, 0.03))
    add(lathe([(-0.045, 0.010), (-0.036, r * 0.45), (-0.012, r * 0.92), (0.012, r * 0.92), (0.036, r * 0.45), (0.045, 0.010)], 28), "glass", parent, smooth="round", matrix=glass)
    add(lathe([(-0.052, r * 0.30), (0.052, r * 0.30)], 16), "beam", parent, smooth="round", matrix=glass)
    add(torus(r, 0.028, 32, 8), "pale", parent, smooth=True, matrix=glass @ tilt(90))
    for k in range(6):
        a = math.radians(60 * k)
        rim = glass @ Vector((math.cos(a) * r, 0, math.sin(a) * r))
        add(between(rim - Vector((0, 0.040, 0)), rim + Vector((0, 0.045, 0)), 0.042, 0.034, 8), "hull", parent, bevel=0.005)
        add(between(rim + Vector((0, 0.04, 0)), up @ Vector((0, far, 0)), 0.012, 0.007, 6), "pink_ray", parent)
    add(between(glass @ Vector((0, 0.03, 0)), up @ Vector((0, far, 0)), 0.050, 0.010, 10), "beam", parent, smooth="round")
    add(ball(0.030, (0, far, 0), (12, 8)), "white", parent, smooth=True, matrix=up)
    # the arms that hold it
    for x in (-1, 1):
        add(profile([(-0.20, -0.04), (-0.12, -0.05), (0.13, 0.05), (0.13, 0.13), (0.07, 0.13), (-0.20, 0.03)], 0.036), "pale", parent, bevel=0.007, matrix=move(x * 0.185))
    pivot("form_1_muzzle_0", (0, far + 0.12, 0.105), parent)
    hinges("form_1_", parent, rear=0.18, front=0.05)


def reclaimer(parent):
    """A short emitter between grabbing claws, and behind it a bowl heaped with the ember it has won back."""
    bowl = move(0, -0.13, 0.0)
    add(rings([(-0.060, 0.150), (0.050, 0.245), (0.130, 0.262), (0.150, 0.262)], 24), "hull", parent, smooth="round", matrix=bowl)
    add(band(0.275, 0.215, 0.135, 0.172, 24), "pale", parent, smooth="round", matrix=bowl)
    add(rings([(0.145, 0.218), (0.165, 0.200)], 12), "ember", parent, matrix=bowl)
    for x, y, r, high, lean in ((0.0, 0.0, 0.085, 0.215, 4), (0.115, 0.045, 0.060, 0.140, 22), (-0.105, 0.070, 0.062, 0.150, -20), (-0.085, -0.095, 0.064, 0.130, -14), (0.080, -0.100, 0.058, 0.150, 16), (0.010, 0.135, 0.046, 0.095, 2)):
        add(crystal(r, 0.05, high, 6), "ore" if r > 0.0615 else "ember", parent, matrix=bowl @ move(x, y, 0.175) @ roll(lean) @ spin_z(lean * 9))
    # the emitter
    add(profile([(0.10, -0.060), (0.26, -0.050), (0.30, -0.02), (0.30, 0.040), (0.24, 0.070), (0.10, 0.075)], 0.150), "hull", parent, bevel=0.009)
    add(box((0.046, 0.150, 0.014), (0, 0.195, 0.072)), "beam", parent)
    add(lathe([(0.29, 0.058), (0.33, 0.058), (0.35, 0.046)], 16), "dark", parent, smooth="round")
    add(lathe([(0.34, 0.044), (0.375, 0.030), (0.390, 0.006)], 16), "beam", parent, smooth="round")
    # what it kills is drawn in: claws, and pipes that lead back into the bowl
    for x in (-1, 1):
        hook = [(0.070, 0.13), (0.150, 0.10), (0.300, 0.24), (0.310, 0.40), (0.180, 0.585), (0.150, 0.565), (0.235, 0.395), (0.225, 0.285), (0.120, 0.20)]
        add(plate([(x * a, b) for a, b in hook][::x], 0.060), "pale", parent, bevel=0.009, matrix=move(0, 0, -0.035))
        add(cable([(x * 0.215, 0.350, 0.045), (x * 0.230, 0.270, 0.075), (x * 0.215, 0.130, 0.150), (x * 0.170, 0.03, 0.190)], 0.022, 8, 4), "ember", parent, smooth=True)
    pivot("form_2_muzzle_0", (0, 0.41, 0), parent)
    hinges("form_2_", parent, rear=0.25)


if __name__ == "__main__":
    make("laser", build, height=0.34, distance=2.8, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
