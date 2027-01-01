"""The flamer: a long gun with a pilot burner under its mouth, fed from red fuel tanks through thick hoses.

It grows from one lance to two heavy guns. Then it becomes a jet engine (Inferno), a fat drum that
feeds two flat nozzles (Wall of Fire), or a wheel of burners round a tall tank (Ring of Fire).
At last the wheel becomes a blast furnace (Furnace) or a whirling firework (Wildfire), the drum gets
two long burners one behind the other (Twin Walls) or two cutting torches (Blue Flame), and the jet
engine becomes a dragon.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["pilot"] = ((0.45, 0.70, 1.0), 0.0, 0.3, 1)
STUFF["heat"] = ((1.0, 0.20, 0.008), 0.0, 0.3, 0.45)
STUFF["azure"] = ((0.02, 0.24, 1.0), 0.0, 0.3, 0.9)
STUFF["gas"] = ((0.030, 0.13, 0.42), 0.25, 0.36, 0)


def path(p, parent=None):
    """The parent of what a machine only has at level 4 in path p: an ending puts something else there."""
    return pivot(f"{parent.name}_path_{p}" if parent else f"path_{p}", (0, 0, 0), parent)


def end(p, e, parent=None):
    """The parent of what a machine only has at level 5, in ending e of path p."""
    return pivot(f"{parent.name}_end_{p}_{e}" if parent else f"end_{p}_{e}", (0, 0, 0), parent)


def tongue(parent, at, long, r):
    """A large tongue of fire along +z, amber inside."""
    add(rings([(0, r * 0.5), (long * 0.16, r), (long * 0.42, r * 0.72), (long * 0.72, r * 0.26), (long, r * 0.03)], 8), "flame", parent, smooth=True, matrix=at)
    add(rings([(-0.004, r * 0.75), (long * 0.10, r * 1.06), (long * 0.20, r * 0.95), (long * 0.30, r * 0.4)], 8), "amber", parent, smooth=True, matrix=at)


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
    furnace()
    wildfire()
    twin_walls(head, barrels)
    blue_flame(head, barrels)
    dragon(head, barrels)


def inferno(head, barrels):
    """A jet engine: a fan at its back, a waist, and a huge bell that glows."""
    cradle(form(2, head), 0.24, 0.12, -0.20, 0.16)
    body, jet = path(2, head), path(2, barrels)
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
    for x in (-1, 1):  # right below the nozzle, where nobody takes them for a stray flame
        igniter(jet, burning, at @ move(x * 0.05, 0.26, -0.15), 0.20, 1.0)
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
    cradle(form(1, head), 0.30, 0.10, -0.24, 0.12)
    body, feeder = path(1, head), path(1, barrels)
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
    add(rings([(0.18, 0.19), (0.24, 0.19), (0.27, 0.15)], 32), "hull", form(0), smooth="round")
    body = path(0)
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
        muzzle(f"form_0_muzzle_{i}", spin_z(-45 * i) @ move(0, 0.465), turning)


def furnace():
    """Ring of Fire, its end: a blast furnace with a fire door on every side, open at the top and full to the brim."""
    body = end(0, 0)
    eighth = math.pi / 8
    add(rings([(0.115, 0.400), (0.17, 0.445), (0.225, 0.445), (0.245, 0.415)], 8, eighth), "dark", body, bevel=0.008)
    add(rings([(0.235, 0.410), (0.60, 0.285)], 8, eighth), "fuel", body, bevel=0.006)
    lean = math.degrees(math.atan2(0.365, 0.125 * math.cos(eighth)))
    for turn in around(8):
        # a door on each side, with bars before the glow
        door = turn @ move(0, 0.410 * math.cos(eighth), 0.235) @ tilt(180 - lean) @ roll(180)
        add(box((0.165, 0.235, 0.040), (0, 0.170, 0.004)), "dark", body, bevel=0.007, matrix=door)
        add(box((0.115, 0.180, 0.010), (0, 0.168, 0.024)), "heat", body, matrix=door)
        add(box((0.070, 0.120, 0.004), (0, 0.150, 0.030)), "amber", body, matrix=door)
        for x in (-0.029, 0.029):
            add(box((0.014, 0.195, 0.016), (x, 0.168, 0.034)), "dark", body, matrix=door)
    for turn in around(8, 22.5):  # ribs down its edges
        add(profile([(0.255, 0.66), (0.330, 0.64), (0.475, 0.22), (0.475, 0.12), (0.41, 0.12), (0.41, 0.22)], 0.042), "hull", body, bevel=0.006, matrix=turn)
    # the brim and the melt
    add(rings([(0.58, 0.285), (0.60, 0.320), (0.68, 0.320), (0.70, 0.300), (0.70, 0.235), (0.655, 0.225)], 32), "hull", body, smooth="round")
    add(rings([(0.620, 0.230), (0.662, 0.230)], 32), "heat", body)
    whirl = pivot("end_0_0_spin", (0, 0, 0.665), body)
    for turn in around(4):  # it is stirred: bright streaks on it, and dark slag between them
        inner, outer = ([(r * math.sin(math.radians(a)), r * math.cos(math.radians(a))) for r, a in side] for side in (
            ((0.0, 0), (0.07, 10), (0.13, 32), (0.18, 62), (0.215, 96)), ((0.205, 74), (0.165, 36), (0.115, 4), (0.055, -30))))
        add(plate(inner + outer, 0.006), "amber", whirl, matrix=turn)
        slag = [(r * math.sin(math.radians(a)), r * math.cos(math.radians(a))) for r, a in ((0.135, 50), (0.185, 80), (0.222, 104), (0.222, 128), (0.185, 112), (0.145, 82))]
        add(plate(slag, 0.012), "dark", whirl, bevel=0.003, matrix=turn)
    burning = pivot("end_0_0_fire", (0, 0, 0.66), body)
    tongue(burning, move(), 0.36, 0.085)
    for k, turn in enumerate(around(5, 20)):
        tongue(burning, turn @ move(0, 0.13, 0) @ tilt(-10), (0.24, 0.19, 0.26, 0.20, 0.22)[k], 0.055)
    for i, turn in enumerate(around(8)):
        muzzle(f"end_0_0_muzzle_{i}", turn @ move(0, 0.40, 0.36), body)


def wildfire():
    """Ring of Fire, its other end: a round tank with three great curved horns that whirl and fling fire about."""
    body = end(0, 1)
    add(rings([(0.26, 0.115), (0.36, 0.085), (0.40, 0.11)], 28), "dark", body, smooth="round")
    turning = pivot("end_0_1_spin", (0, 0, 0.50), body)
    burning = pivot("end_0_1_fire", (0, 0, 0), turning)
    add(ball(0.180, (0, 0, 0.02), (22, 14)), "fuel", turning, smooth=True)
    add(rings([(-0.025, 0.188), (0.025, 0.188)], 28), "dark", turning, smooth="round")
    add(rings([(0.17, 0.085), (0.205, 0.075), (0.212, 0.060)], 20), "hull", turning, smooth="round")
    add(plate(FLAME, 0.012, 0.125), "amber", turning, matrix=move(0, 0, 0.208))
    for i, turn in enumerate(around(3)):
        way = [(0.13, 0), (0.235, 4), (0.325, 20), (0.375, 45), (0.370, 70)]
        points = [Vector((-r * math.sin(math.radians(a)), r * math.cos(math.radians(a)), z)) for (r, a), z in zip(way, (-0.02, -0.03, -0.01, 0.02, 0.05))]
        add(cable(points, [0.070, 0.066, 0.060, 0.052, 0.046], 14, 6), "fuel", turning, smooth=True, matrix=turn)
        for k in (1, 2, 3):
            ahead = (points[k + 1] - points[k - 1]).normalized() * 0.020
            wide = (0.078, 0.073, 0.067, 0.059)[k]
            add(between(points[k] - ahead, points[k] + ahead, wide, wide, 16), "dark", turning, smooth="round", matrix=turn)
        there = (points[-1] - points[-2]).normalized()
        mouth = turn @ Matrix.Translation(points[-1]) @ there.to_track_quat("Y", "Z").to_matrix().to_4x4()
        # a cup with a ball of fire in its claws
        add(lathe([(-0.03, 0.050), (0.01, 0.054), (0.03, 0.085), (0.07, 0.102), (0.085, 0.102), (0.085, 0.086), (0.03, 0.03)], 20), "dark", turning, smooth="round", matrix=mouth)
        add(ball(0.098, (0, 0.120, 0), (16, 10)), "amber", turning, smooth=True, matrix=mouth)
        for k in range(3):
            add(cable([(0, 0.050, 0.098), (0, 0.125, 0.118), (0, 0.200, 0.085), (0, 0.235, 0.045)], [0.022, 0.021, 0.015, 0.003], 8, 4), "dark", turning, smooth=True, matrix=mouth @ roll(60 + 120 * k))
        tongue(burning, mouth @ move(0, 0.10, 0) @ tilt(-90), 0.30, 0.100)
        muzzle(f"end_0_1_muzzle_{i}", mouth @ move(0, 0.17), turning)


def burner(parent, burning, at, wide):
    """A trough as wide as the way: fire stands along the whole of it."""
    add(profile([(-0.034, -0.040), (0.034, -0.040), (0.066, 0.040), (0.040, 0.044), (0.022, 0.0), (-0.022, 0.0), (-0.040, 0.044), (-0.066, 0.040)], wide), "hull", parent, bevel=0.004, matrix=at)
    add(box((wide - 0.02, 0.058, 0.010), (0, 0, 0.016)), "heat", parent, matrix=at)
    add(box((wide - 0.06, 0.022, 0.006), (0, 0, 0.022)), "amber", parent, matrix=at)
    for x in (-1, 1):
        add(box((0.030, 0.150, 0.105), (x * wide / 2, 0, 0.002)), "dark", parent, bevel=0.008, matrix=at)
    n = 5
    for i in range(n):
        x = (wide - 0.10) * (i / (n - 1) - 0.5)
        if 0 < i < n - 1:
            add(box((0.018, 0.140, 0.016), (x, 0, 0.040)), "dark", parent, matrix=at)
    for i in range(6):
        tongue(burning, at @ move((wide - 0.13) * (i / 5 - 0.5), 0, 0.02), (0.15, 0.19, 0.16)[i % 3], 0.036)


def twin_walls(head, barrels):
    """Wall of Fire, its end: two drums, and two burners as wide as the tower, one behind the other."""
    body, feeder = end(1, 0, head), end(1, 0, barrels)
    r = 0.118
    for y, z, wide in ((-0.365, 0.150, 0.70), (-0.155, 0.275, 0.62)):
        tank(body, move(-wide / 2, y, z) @ spin_z(-90), r, wide, sign=False)
        for x in (-0.13, 0.13):
            add(lathe([(-0.018, r + 0.010), (0.018, r + 0.010)], 28), "pale", body, smooth="round", matrix=move(x, y, z) @ spin_z(-90))
        add(plate(FLAME, 0.012, 0.19), "amber", body, matrix=move(0, y, z) @ tilt(26) @ move(0, 0, r * 0.975))
    for x in (-0.16, 0.16):
        add(profile([(-0.42, 0.02), (0.04, 0.02), (0.0, 0.26), (-0.12, 0.26), (-0.24, 0.12), (-0.40, 0.12)], 0.050), "dark", body, bevel=0.007, matrix=move(x))
    burning = pivot("end_1_0_fire", (0, 0, 0), feeder)
    near, far = move(0, -0.050, 0.135) @ tilt(-6), move(0, 0.340, -0.040) @ tilt(-6)
    burner(feeder, burning, near, 0.76)
    burner(feeder, burning, far, 0.80)
    for x in (-1, 1):
        add(profile([(-0.10, -0.09), (0.33, -0.10), (0.33, -0.065), (0.08, -0.03), (0.0, 0.10), (-0.09, 0.10), (-0.10, 0.0)], 0.040), "pale", feeder, bevel=0.007, matrix=move(x * 0.20))
        hose(body, [(x * 0.33, -0.365, 0.150), (x * 0.45, -0.28, 0.15), (x * 0.455, -0.02, 0.12), (x * 0.43, 0.24, 0.09), (x * 0.36, 0.41, 0.085)], 0.032)
        hose(body, [(x * 0.29, -0.155, 0.275), (x * 0.37, -0.12, 0.285), (x * 0.37, -0.03, 0.27), (x * 0.32, 0.04, 0.25)], 0.028)
    pivot("end_1_0_muzzle_0", far @ Vector((0, 0, 0.05)), feeder)
    pivot("end_1_0_muzzle_1", near @ Vector((0, 0, 0.05)), feeder)
    # the second wall may stand on any side, so a pipe with nozzles goes round the foot (see `RING` in fire/flamer.rs)
    add(torus(0.505, 0.034, 48, 8), "pale", body, smooth=True, matrix=move(0, 0, -0.105))
    for turn in around(18, 10):
        at = turn @ move(0, 0.515, -0.095) @ tilt(-48)
        add(rings([(0, 0.030), (0.075, 0.030), (0.085, 0.024)], 10), "dark", body, smooth="round", matrix=at)
        add(rings([(0.084, 0.019), (0.088, 0.019)], 10), "amber", body, matrix=at)
    for x in (-1, 1):
        hose(body, [(x * 0.33, -0.365, 0.150), (x * 0.43, -0.37, 0.06), (x * 0.40, -0.31, -0.10)], 0.026)


def blue_flame(head, barrels):
    """Wall of Fire, its other end: two bent cutting torches that meet in front, and bottles of gas standing behind."""
    body, torch = end(1, 1, head), end(1, 1, barrels)
    for x, y, high in ((-0.225, -0.20, 0.44), (0, -0.315, 0.54), (0.225, -0.20, 0.44)):
        r = 0.110
        at = move(x, y, 0.02)
        add(rings([(0, r * 0.94), (0.02, r), (high - 0.10, r), (high - 0.045, r * 0.80), (high, r * 0.42)], 26), "gas" if x else "fuel", body, smooth="round", matrix=at)
        for z in (0.09, high - 0.15):
            add(rings([(z, r + 0.007), (z + 0.028, r + 0.007)], 26), "dark", body, smooth="round", matrix=at)
        add(rings([(high - 0.075, r * 0.97), (high - 0.045, r * 0.86), (high - 0.035, r * 0.80)], 26), "pale", body, smooth="round", matrix=at)
        add(rings([(high - 0.01, 0.030), (high + 0.05, 0.030), (high + 0.06, 0.020)], 14), "yellow", body, smooth="round", matrix=at)
        add(torus(0.042, 0.009, 14, 6), "yellow", body, smooth=True, matrix=at @ move(0, 0, high + 0.065))
    # where the gases are mixed
    add(profile([(-0.16, 0.02), (0.14, 0.02), (0.17, 0.08), (0.10, 0.20), (-0.12, 0.25), (-0.16, 0.22)], 0.24), "hull", body, bevel=0.012)
    add(plate(FLAME, 0.012, 0.20), "azure", body, matrix=move(0, -0.01, 0.228) @ tilt(-13))
    burning = pivot("end_1_1_fire", (0, 0.42, -0.02), torch)
    for i, x in enumerate((-1, 1)):
        points = [Vector(p) for p in ((x * 0.10, -0.04, 0.03), (x * 0.27, -0.03, 0.07), (x * 0.385, 0.09, 0.09), (x * 0.395, 0.22, 0.06), (x * 0.30, 0.330, 0.02))]
        add(cable(points, [0.058, 0.058, 0.055, 0.050, 0.046], 14, 6), "copper", torch, smooth=True)
        for k in (1, 2, 3):
            ahead = (points[k + 1] - points[k - 1]).normalized() * 0.022
            add(between(points[k] - ahead, points[k] + ahead, 0.070, 0.070, 16), "dark", torch, smooth="round")
            add(between(points[k] - ahead * 0.35, points[k] + ahead * 0.35, 0.074, 0.074, 16), "azure", torch, smooth="round")
        there = (Vector((x * 0.02, 0.44, -0.03)) - points[-1]).normalized()
        mouth = Matrix.Translation(points[-1]) @ there.to_track_quat("Y", "Z").to_matrix().to_4x4() @ Matrix.Scale(1.3, 4)
        add(lathe([(-0.03, 0.054), (0.03, 0.054), (0.045, 0.066), (0.075, 0.066), (0.085, 0.056), (0.165, 0.030), (0.165, 0.018), (0.12, 0.01)], 20), "steel", torch, smooth="round", matrix=mouth)
        add(lathe([(0.100, 0.0535), (0.148, 0.038)], 20), "azure", torch, smooth="round", matrix=mouth)
        blue = move(0, -0.42, 0.02) @ mouth @ move(0, 0.165, 0)
        add(lathe([(0, 0.020), (0.03, 0.034), (0.08, 0.020), (0.15, 0.002)], 10), "azure", burning, smooth=True, matrix=blue)
        add(lathe([(-0.002, 0.024), (0.02, 0.036), (0.05, 0.012)], 10), "pilot", burning, smooth=True, matrix=blue)
        hose(body, [(x * 0.225, -0.20, 0.50), (x * 0.33, -0.13, 0.50), (x * 0.33, -0.02, 0.34), (x * 0.20, 0.06, 0.20)], 0.020)
    pivot("end_1_1_muzzle_0", (0, 0.44, -0.03), torch)


def dragon(head, barrels):
    """Inferno, its end: a dragon with spread wings; the flame comes out of its throat."""
    body, neck = end(2, 0, head), end(2, 0, barrels)
    # its body is the tank
    add(lathe([(-0.47, 0.012), (-0.40, 0.040), (-0.30, 0.095), (-0.18, 0.140), (-0.05, 0.150), (0.06, 0.120), (0.10, 0.095)], 26), "fuel", body, smooth="round", matrix=move(0, 0, 0.215))
    for y, r in ((-0.30, 0.100), (-0.17, 0.147), (-0.03, 0.153)):
        add(lathe([(y - 0.013, r), (y + 0.013, r + 0.003)], 26), "dark", body, smooth="round", matrix=move(0, 0, 0.215))
    for y, z, k in ((-0.36, 0.265, 0.6), (-0.24, 0.330, 0.85), (-0.10, 0.360, 1.0), (0.03, 0.350, 0.9)):
        add(profile([(y - 0.075 * k, z + 0.085 * k), (y - 0.03 * k, z - 0.02), (y + 0.07 * k, z - 0.02), (y + 0.03 * k, z + 0.04 * k)], 0.022), "pale", body, bevel=0.003)
    for x in (-1, 1):
        # a wing: three fingers with red skin between them
        wing = move(x * 0.10, 0, 0.27) @ roll(-24 * x)
        tips = [(0.46, 0.13), (0.47, -0.13), (0.33, -0.36)]
        skin = [(0, 0.07), (0.20, 0.155), tips[0], (0.405, 0.0), tips[1], (0.345, -0.215), tips[2], (0.17, -0.27), (0.0, -0.22)]
        add(plate([(x * a, b) for a, b in skin], 0.014), "fuel", body, bevel=0.003, matrix=wing)
        for a, b in tips:
            add(between((0, -0.02, 0.012), (x * a * 1.03, b * 1.03, 0.012), 0.026, 0.009, 10), "dark", body, smooth="round", matrix=wing)
        add(cable([(0, 0.02, 0.014), (x * 0.20, 0.155, 0.02), (x * 0.47, 0.135, 0.014)], [0.034, 0.028, 0.010], 12, 5), "hull", body, smooth=True, matrix=wing)
        add(rings([(-0.01, 0.022), (0.02, 0.020), (0.075, 0.002)], 8), "pale", body, smooth="round", matrix=wing @ move(x * 0.20, 0.160, 0.02) @ tilt(-60))
    # the neck: rings with the fire showing between them
    way = [Vector(p) for p in ((0, -0.08, 0.09), (0, 0.02, 0.16), (0, 0.12, 0.20), (0, 0.22, 0.20))]
    add(cable(way, [0.085, 0.080, 0.075, 0.072], 16, 6), "heat", neck, smooth=True)
    for a, b in zip(way, way[1:]):
        for k in (0.25, 0.75):
            at, half = a.lerp(b, k), (b - a).normalized() * 0.019
            add(between(at - half, at + half, 0.102, 0.090, 18), "dark", neck, smooth="round")
    skull_at = move(0, 0.19, 0.20) @ Matrix.Scale(1.18, 4)
    upper, lower = skull_at @ tilt(6), skull_at @ tilt(-6)
    # the lower jaw is longer and full of fire
    add(plate([(-0.085, 0), (-0.105, 0.10), (-0.092, 0.26), (-0.060, 0.355), (0.060, 0.355), (0.092, 0.26), (0.105, 0.10), (0.085, 0)], 0.036), "dark", neck, bevel=0.008, matrix=lower @ move(0, 0, -0.060))
    add(plate([(-0.060, 0.02), (-0.074, 0.12), (-0.064, 0.26), (-0.040, 0.335), (0.040, 0.335), (0.064, 0.26), (0.074, 0.12), (0.060, 0.02)], 0.010), "amber", neck, matrix=lower @ move(0, 0, -0.026))
    # the upper jaw, seen from above: broad cheeks, a narrow snout, nostrils
    add(plate([(-0.080, -0.05), (-0.135, 0.03), (-0.120, 0.10), (-0.072, 0.15), (-0.066, 0.170), (-0.040, 0.205), (0.040, 0.205), (0.066, 0.170), (0.072, 0.15), (0.120, 0.10), (0.135, 0.03), (0.080, -0.05)], 0.060), "fuel", neck, bevel=0.012, matrix=upper @ move(0, 0, 0.004))
    add(profile([(-0.06, 0.05), (0.11, 0.060), (0.195, 0.060), (0.18, 0.076), (0.11, 0.092), (0.06, 0.115), (-0.05, 0.105)], 0.085), "fuel", neck, bevel=0.012, matrix=upper)
    for x in (-1, 1):
        add(plate([(x * 0.052, 0.115), (x * 0.108, 0.065), (x * 0.100, 0.035), (x * 0.050, 0.075)], 0.018), "amber", neck, matrix=upper @ move(0, 0, 0.058))
        add(profile([(0.02, 0.070), (0.135, 0.070), (0.125, 0.092), (0.03, 0.115)], 0.018), "dark", neck, bevel=0.003, matrix=upper @ move(x * 0.050))
        add(rings([(0, 0.013), (0.010, 0.013)], 8), "heat", neck, matrix=upper @ move(x * 0.034, 0.180, 0.060))
        for y, inward in ((0.265, 0.074), (0.325, 0.050)):  # teeth
            add(rings([(-0.02, 0.013), (0.055, 0.001)], 6), "pale", neck, matrix=lower @ move(x * inward, y, -0.02))
        add(cable([upper @ Vector(p) for p in ((x * 0.075, -0.01, 0.055), (x * 0.135, -0.075, 0.110), (x * 0.185, -0.170, 0.150), (x * 0.175, -0.275, 0.200))], [0.034, 0.029, 0.018, 0.002], 12, 6), "pale", neck, smooth=True)
        add(cable([upper @ Vector(p) for p in ((x * 0.120, 0.04, 0.035), (x * 0.170, 0.0, 0.045), (x * 0.205, -0.060, 0.060))], [0.022, 0.015, 0.002], 10, 4), "pale", neck, smooth=True)
    burning = pivot("end_2_0_fire", (0, 0.44, 0.14), neck)
    tongue(burning, tilt(-90), 0.34, 0.085)
    pivot("end_2_0_muzzle_0", (0, 0.50, 0.14), neck)


if __name__ == "__main__":
    make("flamer", build, height=0.34, distance=2.7, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.03, 0, 0)})
