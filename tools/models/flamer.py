"""The flamer: a long gun with a pilot burner under its mouth, fed from red fuel tanks through thick hoses.

It grows from one lance to two heavy guns. Then it becomes a jet engine (Inferno), a fat drum that
feeds two flat nozzles (Wall of Fire), or a wheel of burners round a tall tank (Ring of Fire).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["pilot"] = ((0.45, 0.70, 1.0), 0.0, 0.3, 1)
STUFF["heat"] = ((1.0, 0.20, 0.008), 0.0, 0.3, 0.45)


def tank(parent, at, r, long, sign=True, stuff="fuel"):
    """A pressure tank along +y with round ends, straps and a flame sign on top."""
    s = [(0, r * 0.25), (r * 0.12, r * 0.62), (r * 0.38, r * 0.90), (r * 0.7, r), (long - r * 0.7, r), (long - r * 0.38, r * 0.90), (long - r * 0.12, r * 0.62), (long, r * 0.25)]
    add(lathe(s, 28), stuff, parent, smooth="round", matrix=at)
    for y in (r * 0.8, long - r * 0.8):
        add(lathe([(y - 0.012, r + 0.007), (y + 0.012, r + 0.007)], 28), "dark", parent, smooth="round", matrix=at)
    if sign:
        add(plate(FLAME, 0.010, r * 1.75), "amber", parent, matrix=at @ move(0, long / 2, r * 0.94))


def bottle(parent, at, r, long):
    """A slim pressure bottle along +y: pale, with a yellow collar and a valve at its near end."""
    add(lathe([(0, r * 0.7), (r * 0.5, r), (long - r, r), (long - r * 0.3, r * 0.7), (long, r * 0.2)], 18), "pale", parent, smooth="round", matrix=at)
    add(lathe([(r * 1.2, r * 1.06), (r * 2.2, r * 1.06)], 18), "yellow", parent, smooth="round", matrix=at)
    add(lathe([(-0.035, r * 0.35), (0.01, r * 0.35)], 10), "steel", parent, smooth="round", matrix=at)
    add(box((r * 1.5, 0.014, 0.014), (0, -0.032, 0)), "dark", parent, matrix=at)


def flame(parent, at, k=1.0):
    """The small flame of a pilot burner along +y, 0.07 long: blue-white, amber at its tip."""
    add(lathe([(0, 0.008 * k), (0.018 * k, 0.015 * k), (0.045 * k, 0.009 * k), (0.052 * k, 0.004 * k)], 10), "pilot", parent, smooth=True, matrix=at)
    add(lathe([(0.030 * k, 0.012 * k), (0.045 * k, 0.0125 * k), (0.072 * k, 0.001)], 10), "amber", parent, smooth=True, matrix=at)


def igniter(parent, burning, at, long, k=1.0):
    """The pilot burner: a thin pipe below the gun, ahead of its mouth by a little, with a flame."""
    add(lathe([(0, 0.010 * k), (long, 0.010 * k)], 10), "copper", parent, smooth="round", matrix=at)
    add(lathe([(long - 0.05 * k, 0.017 * k), (long, 0.017 * k), (long, 0.011 * k), (long - 0.01, 0.011 * k)], 12), "steel", parent, smooth="round", matrix=at)
    flame(burning, at @ move(0, long, 0), k)


def gun(parent, burning, at, long, r, jacket=(0.30, 0.80), flare=1.5):
    """A flamethrower: breech, a pipe in a pierced jacket, a flared mouth, a pilot burner below."""
    add(box((r * 3.0, 0.11, r * 3.2), (0, 0.035, -r * 0.2)), "dark", parent, bevel=0.008, matrix=at)
    add(lathe([(0.08, r * 1.25), (0.12, r * 1.25), (0.13, r * 0.72), (long - 0.05, r * 0.72)], 20), "steel", parent, smooth="round", matrix=at)
    a, b = (long * k for k in jacket)
    add(lathe([(a, r * 0.9), (a + 0.012, r * 1.2), (b - 0.012, r * 1.2), (b, r * 0.9)], 22), "hull", parent, smooth="round", matrix=at)
    n = max(2, round((b - a) / (r * 1.25)))
    for i in range(n):  # the holes of the jacket
        y = a + (b - a) * (i + 0.5) / n
        for turn in (-62, 0, 62) if i % 2 else (-90, -31, 31, 90):
            add(rings([(0, r * 0.36), (r * 1.2 + 0.002, r * 0.36)], 8), "black", parent, matrix=at @ move(0, y, 0) @ roll(turn))
    m = r * flare
    add(lathe([(b, r * 0.8), (b + (long - b) * 0.35, r * 0.95), (long - 0.03, m), (long, m), (long, m * 0.78), (b + (long - b) * 0.4, r * 0.6)], 24), "dark", parent, smooth="round", matrix=at)
    add(lathe([(long - 0.034, m * 1.07), (long - 0.012, m * 1.07)], 24), "steel", parent, smooth="round", matrix=at)
    add(lathe([(b + (long - b) * 0.45, r * 0.55), (b + (long - b) * 0.5, r * 0.55)], 16), "heat", parent, matrix=at)
    igniter(parent, burning, at @ move(0, 0.06, -r * 1.35 - 0.012), long - 0.035, max(0.95, r * 22))
    for y in (a + 0.01, b - 0.015):
        add(box((r * 0.7, 0.018, r * 0.9), (0, y, -r * 1.4)), "dark", parent, matrix=at)


def hose(parent, points, r, stuff="black"):
    """A thick hose with a metal collar at each end."""
    add(cable(points, r, 12, 6), stuff, parent, smooth=True)
    for a, b in ((points[0], points[1]), (points[-1], points[-2])):
        a, b = Vector(a), Vector(b)
        way = (b - a).normalized() * r
        add(between(a - way * 0.6, a + way * 1.2, r * 1.35, r * 1.35, 12), "steel", parent, smooth="round")


def cradle(parent, wide, high=0.09, near=-0.20, far=0.13):
    """What carries the gun: a sloping block on the turntable."""
    add(profile([(near, 0.02), (far, 0.02), (far + 0.03, 0.05), (far, high), (near + 0.03, high), (near, high - 0.03)], wide), "hull", parent, bevel=0.009)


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
    barrels = pivot("barrels", (0, 0.10, 0.14), head)
    fire = pivot("fire", (0, 0, 0), barrels)  # apart, so that the game can hide it or let it flicker
    add(rings([(0, 0.215), (0.02, 0.215), (0.03, 0.20)], 32), "hull", head, smooth="round")

    # ── level 1: a thin lance and one tank ──
    one, one_gun, one_fire = until(2, head), until(2, barrels), until(2, fire)
    cradle(one, 0.17)
    tank(one, move(0, -0.40, 0.175), 0.088, 0.36)
    for y in (-0.33, -0.11):
        add(box((0.12, 0.035, 0.09), (0, y, 0.07)), "dark", one, bevel=0.006)
    hose(one, [(0.0, -0.045, 0.175), (0.05, 0.01, 0.20), (0.095, 0.07, 0.17), (0.045, 0.13, 0.14)], 0.017)
    gun(one_gun, one_fire, move(), 0.44, 0.030, (0.42, 0.78))
    pivot("muzzle_0", (0, 0.45, 0), barrels)

    # ── level 2: a heavy gun, two tanks, and a bottle that presses the fuel out ──
    two, two_gun, two_fire = grown(2, until(3, head)), grown(2, until(3, barrels)), grown(2, until(3, fire))
    cradle(two, 0.25, 0.10)
    for x in (-0.105, 0.105):
        tank(two, move(x, -0.42, 0.155), 0.096, 0.40)
        hose(two, [(x * 0.9, -0.02, 0.155), (x * 1.75, 0.03, 0.185), (x * 1.75, 0.12, 0.175), (x * 0.6, 0.19, 0.150)], 0.022)
    bottle(two, move(0, -0.36, 0.265), 0.042, 0.30)
    for y in (-0.34, -0.12):
        add(box((0.36, 0.035, 0.07), (0, y, 0.055)), "dark", two, bevel=0.006)
    gun(two_gun, two_fire, move(0, 0, 0.015), 0.52, 0.050, (0.30, 0.74), 1.65)
    pivot("level_2_muzzle_0", (0, 0.53, 0.015), barrels)

    # ── level 3: two heavy guns on a wide mount, a tank outside each, and a shield ──
    three, three_gun, three_fire = grown(3, until(4, head)), grown(3, until(4, barrels)), grown(3, until(4, fire))
    cradle(three, 0.46, 0.13, -0.18, 0.12)
    tank(three, move(0, -0.42, 0.235), 0.105, 0.42)
    for x in (-1, 1):
        tank(three, move(x * 0.285, -0.30, 0.150), 0.090, 0.46)
        bottle(three, move(x * 0.145, -0.33, 0.165), 0.036, 0.26)
        hose(three, [(x * 0.285, 0.15, 0.150), (x * 0.280, 0.24, 0.170), (x * 0.20, 0.27, 0.200), (x * 0.135, 0.22, 0.205)], 0.024)
        gun(three_gun, three_fire, move(x * 0.105, 0, 0.075), 0.53, 0.050, (0.32, 0.76), 1.55)
    add(box((0.52, 0.045, 0.07), (0, -0.23, 0.10)), "dark", three, bevel=0.006)
    # (leans back over the breeches)
    add(plate([(-0.20, 0), (0.20, 0), (0.17, 0.12), (0.09, 0.15), (-0.09, 0.15), (-0.17, 0.12)], 0.022), "pale", three, bevel=0.007, matrix=move(0, 0.055, 0.27) @ tilt(-28))
    pivot("level_3_muzzle_0", (0, 0.54, 0.075), barrels)

    inferno(head, barrels)
    wall_of_fire(head, barrels)
    ring_of_fire()


def inferno(head, barrels):
    """A jet engine: a fan at its back, a waist, and a huge bell that glows."""
    body, jet = form(2, head), form(2, barrels)
    cradle(body, 0.24, 0.12, -0.20, 0.16)
    for x in (-1, 1):
        tank(body, move(x * 0.235, -0.36, 0.115), 0.085, 0.50)
        hose(body, [(x * 0.235, 0.13, 0.115), (x * 0.235, 0.22, 0.14), (x * 0.17, 0.25, 0.20), (x * 0.09, 0.22, 0.24)], 0.024)
        add(box((0.16, 0.05, 0.05), (x * 0.14, -0.12, 0.09)), "dark", body, bevel=0.006)
    at = move(0, 0, 0.13)
    # the air intake behind
    add(lathe([(-0.36, 0.105), (-0.445, 0.125), (-0.460, 0.140), (-0.445, 0.158), (-0.36, 0.165), (-0.20, 0.150), (-0.10, 0.105), (-0.04, 0.090)], 32), "hull", jet, smooth="round", matrix=at)
    add(lathe([(-0.463, 0.122), (-0.461, 0.122)], 28), "black", jet, matrix=at)
    face = pivot("form_2_face", (0, -0.463, 0.13), jet)
    face.rotation_euler = (math.pi / 2, 0, 0)
    turning = pivot("form_2_spin", (0, 0, 0), face)
    for turn in around(9):
        add(box((0.030, 0.095, 0.006), (0, 0.066, 0)), "steel", turning, matrix=turn @ roll(35))
    add(rings([(-0.01, 0.034), (0.02, 0.028), (0.045, 0.006)], 14), "yellow", turning, smooth="round")
    # the middle: rings and white shields
    add(lathe([(-0.06, 0.085), (0.26, 0.085)], 28), "dark", jet, smooth="round", matrix=at)
    for y in (-0.03, 0.025, 0.08, 0.135):
        add(lathe([(y, 0.100), (y + 0.028, 0.100)], 28), "steel", jet, smooth="round", matrix=at)
    add(lathe([(-0.345, 0.169), (-0.30, 0.167)], 32), "fuel", jet, smooth="round", matrix=at)
    # the bell
    add(lathe([(0.17, 0.095), (0.20, 0.118), (0.25, 0.118), (0.29, 0.088), (0.33, 0.094), (0.40, 0.142), (0.49, 0.172), (0.560, 0.184), (0.560, 0.168), (0.49, 0.154), (0.40, 0.118), (0.34, 0.07)], 32), "pale", jet, smooth="round", matrix=at)
    for turn in range(12):
        add(profile([(0.36, 0.110), (0.42, 0.146), (0.49, 0.170), (0.567, 0.184), (0.567, 0.199), (0.49, 0.189), (0.41, 0.160), (0.36, 0.124)], 0.022), "dark", jet, matrix=at @ roll(turn * 30))
    add(lathe([(0.474, 0.080), (0.480, 0.070)], 24), "pilot", jet, matrix=at)
    add(lathe([(0.268, 0.103), (0.285, 0.098)], 28), "heat", jet, smooth="round", matrix=at)
    add(band(0.190, 0.160, -0.566, -0.550, 32), "heat", jet, matrix=at @ tilt(90))
    add(lathe([(0.468, 0.142), (0.474, 0.142)], 28), "heat", jet, matrix=at)
    burning = pivot("form_2_fire", (0, 0, 0), jet)
    for x in (-1, 1):
        igniter(jet, burning, at @ move(x * 0.13, 0.26, -0.15), 0.305, 1.0)
    pivot("form_2_muzzle_0", (0, 0.56, 0.13), jet)


def fishtail(parent, burning, at):
    """A nozzle that ends in a wide flat mouth, glowing inside, with a pilot flame at each corner."""
    add(lathe([(-0.04, 0.050), (0.09, 0.050), (0.10, 0.062), (0.13, 0.062)], 20), "steel", parent, smooth="round", matrix=at)
    fan = [(-0.060, 0.11), (0.060, 0.11), (0.150, 0.30), (0.150, 0.385), (-0.150, 0.385), (-0.150, 0.30)]
    for z in (0.020, -0.046):
        add(plate(fan, 0.026), "hull", parent, bevel=0.007, matrix=at @ move(0, 0, z))
    add(plate([(x * 0.90, min(y, 0.372)) for x, y in fan], 0.044), "heat", parent, matrix=at @ move(0, 0, -0.022))
    add(box((0.310, 0.028, 0.104), (0, 0.330, 0)), "dark", parent, bevel=0.006, matrix=at)
    for x in (-0.09, 0, 0.09):  # ribs
        add(box((0.014, 0.15, 0.018), (x * 0.75, 0.235, 0.050)), "dark", parent, matrix=at @ move(x * 0.2, 0, 0))
    for x in (-0.115, 0.115):
        flame(burning, at @ move(x, 0.375, 0.030), 1.0)


def wall_of_fire(head, barrels):
    """Two flat nozzles, aimed low and apart, that never stop: a fat drum across the back feeds them."""
    body, feeder = form(1, head), form(1, barrels)
    cradle(body, 0.30, 0.10, -0.24, 0.12)
    r, y, z = 0.165, -0.225, 0.225
    tank(body, move(-0.40, y, z) @ spin_z(-90), r, 0.80, sign=False)
    for x in (-0.16, 0.16):
        add(lathe([(-0.022, r + 0.010), (0.022, r + 0.010)], 28), "pale", body, smooth="round", matrix=move(x, y, z) @ spin_z(-90))
        add(profile([(y - 0.13, 0.02), (y + 0.15, 0.02), (y + 0.12, 0.16), (y - 0.10, 0.16)], 0.050), "dark", body, bevel=0.007, matrix=move(x))
    add(plate(FLAME, 0.012, 0.25), "amber", body, matrix=move(0, y, z) @ tilt(26) @ move(0, 0, r * 0.985))
    for x in (-0.278, 0.278):
        add(plate(FLAME, 0.012, 0.17), "amber", body, matrix=move(x, y, z) @ tilt(26) @ move(0, 0, r * 0.985))
    # the manifold, lit from inside, and the hoses into it
    add(between((-0.24, 0.045, 0.17), (0.24, 0.045, 0.17), 0.048, 0.048, 18), "dark", body, smooth="round")
    for x in (-0.18, -0.09, 0, 0.09, 0.18):
        add(between((x - 0.024, 0.045, 0.17), (x + 0.024, 0.045, 0.17), 0.053, 0.053, 18), "amber", body, smooth="round")
    for x in (-1, 1):
        add(ball(0.060, (x * 0.24, 0.045, 0.17), (14, 8)), "steel", body, smooth=True)
        hose(body, [(x * 0.375, y, z), (x * 0.455, y + 0.06, z - 0.01), (x * 0.42, 0.02, 0.19), (x * 0.26, 0.045, 0.17)], 0.032)
        fishtail(feeder, pivot(f"form_1_{'left' if x < 0 else 'right'}_fire", (0, 0, 0), feeder), move(x * 0.150, 0.0, 0.025) @ spin_z(-11 * x) @ tilt(-13))
    pivot("form_1_muzzle_0", (0, 0.38, -0.05), feeder)


def ring_of_fire():
    """No gun, but a wheel of eight burners that turns round a tall tank."""
    body = form(0)
    add(rings([(0.18, 0.19), (0.24, 0.19), (0.27, 0.15)], 32), "hull", body, smooth="round")
    add(rings([(0.26, 0.105), (0.30, 0.125), (0.66, 0.125), (0.73, 0.105), (0.775, 0.060), (0.785, 0.02)], 32), "fuel", body, smooth="round")
    for z in (0.32, 0.52, 0.63):
        add(rings([(z, 0.133), (z + 0.026, 0.133)], 32), "dark", body, smooth="round")
    add(rings([(0.77, 0.040), (0.83, 0.040), (0.835, 0.055), (0.86, 0.055)], 16), "steel", body, smooth="round")
    add(torus(0.062, 0.012, 18, 6), "yellow", body, smooth=True, matrix=move(0, 0, 0.875))
    add(box((0.12, 0.016, 0.014), (0, 0, 0.875)), "yellow", body)
    turning = pivot("form_0_spin", (0, 0, 0.40), body)
    burning = pivot("form_0_fire", (0, 0, 0), turning)
    add(torus(0.265, 0.034, 40, 10), "hull", turning, smooth=True)
    add(rings([(-0.03, 0.150), (0.04, 0.150)], 28), "steel", turning, smooth="round")
    for turn in around(4, 22.5):
        add(box((0.030, 0.12, 0.034), (0, 0.195, 0)), "dark", turning, bevel=0.005, matrix=turn)
        add(box((0.030, 0.12, 0.034), (0, 0.195, 0)), "dark", turning, bevel=0.005, matrix=turn @ spin_z(180))
    for turn in around(8):
        add(lathe([(0.27, 0.036), (0.33, 0.036), (0.34, 0.028), (0.37, 0.034), (0.445, 0.064), (0.465, 0.064), (0.465, 0.052), (0.39, 0.018)], 18), "steel", turning, smooth="round", matrix=turn)
        add(lathe([(0.440, 0.068), (0.453, 0.068)], 18), "heat", turning, smooth="round", matrix=turn)
        flame(burning, turn @ move(0, 0.43, 0), 1.1)
    for i in range(8):
        pivot(f"form_0_muzzle_{i}", (0.42 * math.sin(math.radians(45 * i)), 0.42 * math.cos(math.radians(45 * i)), 0), turning)


if __name__ == "__main__":
    make("flamer", build, height=0.34, distance=2.7, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
