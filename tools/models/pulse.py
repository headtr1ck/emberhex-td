"""The pulse turret: twin barrels on a turning head, then four, then six.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/pulse.py

The game turns `head` and kicks `barrels` back along y.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


def turned(i, off=0.0):
    """Turns what was made facing +y to the i-th side of the hexagon."""
    return Matrix.Rotation(off + i * math.pi / 3 + math.pi / 6 - math.pi / 2 + flat, 4, "Z")


def build():
    # ── the foot ──
    add(panels(rings([(0, 0.45), (0.045, 0.45), (0.085, 0.385)], 6, flat), lambda f: 0.3 < f.normal.z < 0.95, 0.014), "hull", bevel=0.005)
    add(rings([(0.085, 0.335), (0.115, 0.335)], 6, flat), "cyan")
    # the glowing seam sits behind short ribs
    for i in range(6):
        for k in range(-3, 4):
            add(box((0.012, 0.018, 0.034), (k * 0.045, 0.2925, 0.100)), "dark", matrix=turned(i), fine=True)
    add(
        panels(rings([(0.112, 0.36), (0.145, 0.355), (0.265, 0.235), (0.285, 0.20)], 6, flat), lambda f: 0.3 < f.normal.z < 0.95 and f.calc_area() > 0.02, 0.014, 0.010),
        "hull",
        bevel=0.004,
    )
    for i in range(6):
        turn = turned(i)
        if i % 2:  # a vent: a dark recess with slats
            add(box((0.13, 0.085, 0.012), (0, 0, 0)), "dark", bevel=0.004, matrix=turn @ Matrix.Translation((0, 0.262, 0.205)) @ Matrix.Rotation(-math.radians(49), 4, "X"), fine=True)
            for k in range(4):
                add(box((0.115, 0.007, 0.018), (0, (k - 1.5) * 0.019, 0.008)), "hull", matrix=turn @ Matrix.Translation((0, 0.262, 0.205)) @ Matrix.Rotation(-math.radians(49), 4, "X"), fine=True)
        else:  # a hatch with bolts at its corners
            add(box((0.12, 0.080, 0.016), (0, 0, 0)), "hull", bevel=0.006, matrix=turn @ Matrix.Translation((0, 0.262, 0.205)) @ Matrix.Rotation(-math.radians(49), 4, "X"), fine=True)
            for x in (-0.045, 0.045):
                for y in (-0.027, 0.027):
                    add(bolt((x, y, 0.010), (0, 0, 1), 0.008, 0.006), "dark", matrix=turn @ Matrix.Translation((0, 0.262, 0.205)) @ Matrix.Rotation(-math.radians(49), 4, "X"), fine=True)
    # a claw on every corner: pad, arm and a piston that presses it down
    for i in range(6):
        turn = turned(i, math.pi / 6)
        add(profile([(0.355, 0), (0.505, 0), (0.505, 0.025), (0.475, 0.060), (0.355, 0.115)], 0.105), "dark", bevel=0.007, matrix=turn)
        add(profile([(0.32, 0.105), (0.40, 0.112), (0.468, 0.075), (0.475, 0.050), (0.44, 0.050), (0.38, 0.080), (0.32, 0.080)], 0.052), "hull", bevel=0.005, matrix=turn)
        add(between((0, 0.445, 0.080), (0, 0.345, 0.165), 0.010, 0.010, 14), "hull", smooth="round", matrix=turn)
        add(between((0, 0.405, 0.114), (0, 0.325, 0.182), 0.017, 0.017, 16), "dark", smooth="round", matrix=turn)
        for x in (-0.037, 0.037):
            add(bolt((x, 0.485, 0.050), (0, 0.8, 0.6), 0.010), "hull", matrix=turn, fine=True)

    # ── the bearing ──
    add(rings([(0.28, 0.185), (0.30, 0.185), (0.30, 0.150), (0.345, 0.150), (0.345, 0.17), (0.36, 0.17)], 40), "dark", smooth="round")
    for i in range(20):
        a = i * math.pi / 10
        add(box((0.014, 0.016, 0.036), (0, 0.153, 0.323)), "hull", matrix=Matrix.Rotation(a, 4, "Z"), fine=True)

    # ── the head ──
    head = pivot("head", (0, 0, 0.36))
    add(rings([(0, 0.185), (0.012, 0.20), (0.035, 0.20), (0.045, 0.185)], 40), "hull", head, smooth="round")
    for i in range(12):
        a = i * math.pi / 6
        add(bolt((0.192 * math.cos(a), 0.192 * math.sin(a), 0.042), (0, 0, 1), 0.007, 0.005), "dark", head, fine=True)

    side = [(-0.20, 0.045), (0.12, 0.045), (0.205, 0.085), (0.215, 0.135), (0.135, 0.225), (-0.03, 0.265), (-0.16, 0.255), (-0.215, 0.20), (-0.225, 0.09)]
    narrow = lambda y, z: (1 - 0.35 * max(0, y) / 0.215) * (1 - 0.22 * max(0, z - 0.13) / 0.135)
    add(panels(profile(side, 0.27, narrow), lambda f: f.calc_area() > 0.012, 0.012, 0.008), "hull", head, bevel=0.004)
    # top hatch, its hinges and a grip
    top = Matrix.Translation((0, -0.095, 0.262)) @ Matrix.Rotation(math.radians(4), 4, "X")
    add(rings([(0, 0.062), (0.012, 0.062), (0.018, 0.052)], 8, math.pi / 8), "dark", head, bevel=0.003, matrix=top)
    add(cable([(-0.024, 0, 0.014), (-0.020, 0, 0.032), (0.020, 0, 0.032), (0.024, 0, 0.014)], 0.0045, 8, 5), "hull", head, smooth=True, matrix=top, fine=True)
    for x in (-0.03, 0.03):
        add(between((x - 0.012, -0.066, 0.008), (x + 0.012, -0.066, 0.008), 0.009, 0.009, 12), "hull", head, smooth="round", matrix=top, fine=True)

    # armoured cheeks, standing off the head on struts
    cheek = [(-0.19, 0.075), (0.07, 0.060), (0.155, 0.095), (0.13, 0.165), (0.03, 0.220), (-0.15, 0.225), (-0.205, 0.165)]
    for x in (-1, 1):
        at = Matrix.Translation((x * 0.180, 0, 0))
        add(panels(profile(cheek, 0.038), lambda f: abs(f.normal.x) > 0.9, 0.014, 0.007), "dark", head, bevel=0.005, matrix=at)
        add(box((0.010, 0.150, 0.016), (x * 0.021, -0.045, 0.150)), "cyan", head, matrix=at, fine=True)
        for k in range(4):
            add(box((0.014, 0.008, 0.024), (x * 0.022, -0.105 + k * 0.040, 0.150)), "dark", head, matrix=at, fine=True)
        for y, z in ((-0.165, 0.095), (-0.165, 0.195), (0.095, 0.100), (0.030, 0.190)):
            add(bolt((x * 0.019, y, z), (x, 0, 0), 0.009, 0.007), "hull", head, matrix=at, fine=True)
        for y in (-0.12, 0.05):
            add(between((x * 0.10, y, 0.12), (x * 0.17, y, 0.12), 0.018, 0.018, 14), "hull", head, smooth="round")

    # the power cell in its cradle, wound with coils
    lying = Matrix.Translation((0, -0.262, 0.150)) @ Matrix.Rotation(math.pi / 2, 4, "Y")
    add(rings([(-0.10, 0.052 if level.low else 0.046), (0.10, 0.052 if level.low else 0.046)], 32), "cyan", head, smooth="round", matrix=lying)
    for k in range(9):
        add(rings([(-0.0045, 0.050), (-0.0025, 0.055), (0.0025, 0.055), (0.0045, 0.050)], 32), "dark", head, smooth="round", matrix=lying @ Matrix.Translation((0, 0, (k - 4) * 0.021)), fine=True)
    for z in (-0.115, 0.115):
        add(rings([(-0.020, 0.052), (-0.014, 0.062), (0.014, 0.062), (0.020, 0.052)], 32), "hull", head, smooth="round", matrix=lying @ Matrix.Translation((0, 0, z)))
    for x in (-0.07, 0.07):
        add(box((0.022, 0.05, 0.035), (x, -0.225, 0.088)), "dark", head, bevel=0.004)
    # cables from the cell to the barrels
    for x in (-1, 1):
        add(cable([(x * 0.128, -0.262, 0.175), (x * 0.150, -0.225, 0.240), (x * 0.135, -0.10, 0.262), (x * 0.118, 0.04, 0.240), (x * 0.090, 0.135, 0.185), (x * 0.066, 0.19, 0.150)], 0.0095, 12, 8), "dark", head, smooth=True)
        for y, z, w in ((-0.10, 0.262, 0.135), (0.04, 0.240, 0.118)):
            add(box((0.026, 0.014, 0.026), (x * w, y, z)), "hull", head, bevel=0.003, fine=True)

    # what it aims with: a hooded lens, and a mast
    add(lathe([(0.0, 0.028), (0.045, 0.028), (0.045, 0.022), (0.030, 0.021)], 28), "dark", head, smooth="round", matrix=Matrix.Translation((0, 0.115, 0.232)))
    add(lathe([(0, 0.0205), (0.034, 0.0205)], 28), "cyan", head, smooth="round", matrix=Matrix.Translation((0, 0.115, 0.232)))
    add(between((0.075, -0.155, 0.24), (0.075, -0.155, 0.36), 0.0055, 0.003, 10), "dark", head, smooth="round")
    add(rings([(0, 0.004), (0.006, 0.008), (0.014, 0.008), (0.020, 0.003)], 12), "cyan", head, smooth=True, matrix=Matrix.Translation((0.075, -0.155, 0.355)))

    # ── the barrels ──
    barrels = pivot("barrels", (0, 0.175, 0.125), head)
    add(profile([(-0.03, -0.045), (0.045, -0.040), (0.060, -0.015), (0.060, 0.020), (0.030, 0.042), (-0.03, 0.045)], 0.185), "dark", barrels, bevel=0.006)
    for x in (-0.055, 0.055):
        at = Matrix.Translation((x, 0, 0))
        # sleeve with cooling fins, bare barrel with glowing coils, muzzle brake
        sleeve = [(0.05, 0.030), (0.06, 0.036)]
        for k in range(5):
            y = 0.068 + k * 0.015
            sleeve += [(y, 0.036), (y, 0.029), (y + 0.007, 0.029), (y + 0.007, 0.036)]
        sleeve += [(0.150, 0.036), (0.158, 0.027)]
        if level.low:
            sleeve = [(0.05, 0.034), (0.150, 0.034), (0.158, 0.027)]
        add(lathe(sleeve, 28), "hull", barrels, smooth="round", matrix=at)
        add(lathe([(0.15, 0.025 if level.low else 0.019), (0.335, 0.025 if level.low else 0.019)], 28), "dark", barrels, smooth="round", matrix=at)
        for y in (0.176, 0.200, 0.224, 0.248):
            add(lathe([(y - 0.007, 0.021), (y - 0.004, 0.027), (y + 0.004, 0.027), (y + 0.007, 0.021)], 28), "cyan", barrels, smooth="round", matrix=at, fine=True)
        for k in range(3):  # rails that hold the coils
            a = math.pi / 2 + k * 2 * math.pi / 3
            add(box((0.007, 0.115, 0.007), (0.030 * math.cos(a), 0.212, 0.030 * math.sin(a))), "hull", barrels, matrix=at, fine=True)
        add(lathe([(0.268, 0.024), (0.274, 0.034), (0.300, 0.034), (0.300, 0.026), (0.312, 0.026), (0.312, 0.034), (0.340, 0.034), (0.348, 0.028), (0.348, 0.017), (0.325, 0.016)], 28), "dark", barrels, smooth="round", matrix=at)
        add(lathe([(0.32, 0.0155), (0.328, 0.0155)], 20), "cyan", barrels, matrix=at)

    for x in (0, 1):
        pivot(f"muzzle_{x}", (0.055 * (2 * x - 1), 0.350, 0), barrels)

    # ── level 2: a second pair of barrels, outside the cheeks ──
    more = grown(2, barrels)
    for x in (-1, 1):
        gun(more, move(x * 0.232, -0.09, 0.012), 0.92)
        add(profile([(-0.16, -0.055), (0.02, -0.055), (0.05, -0.03), (0.05, 0.03), (0.02, 0.055), (-0.13, 0.055), (-0.16, 0.03)], 0.075), "hull", more, bevel=0.006, matrix=move(x * 0.232, -0.09, 0.012))
        add(box((0.012, 0.10, 0.018), (x * 0.271, -0.145, 0.012)), "cyan", more)
    # ── level 3: cooling fins at the back, and armour on the foot ──
    more = grown(3, head)
    for x in (-1, 1):
        for k in range(3):
            add(profile([(-0.02, 0), (0.09, 0), (0.02, 0.150 - k * 0.022), (-0.055, 0.165 - k * 0.022)], 0.012), "dark", more, bevel=0.003, matrix=move(x * (0.075 + k * 0.034), -0.215, 0.225 - k * 0.02))
            add(profile([(-0.055, 0.165 - k * 0.022), (0.02, 0.150 - k * 0.022), (0.013, 0.168 - k * 0.022), (-0.060, 0.183 - k * 0.022)], 0.016), "cyan", more, matrix=move(x * (0.075 + k * 0.034), -0.215, 0.225 - k * 0.02))
    more = grown(3)
    for i in range(6):
        at = turned(i) @ move(0, 0.375, 0.085) @ tilt(-38)
        add(box((0.25, 0.075, 0.035)), "hull", more, bevel=0.010, matrix=at)
        add(box((0.17, 0.018, 0.010), (0, 0, 0.018)), "cyan", more, matrix=at)
    # ── level 4: a third, heavier pair on top, in white armour ──
    more = grown(4, barrels)
    for x in (-0.062, 0.062):
        gun(more, move(x, -0.02, 0.155), 1.12)
    add(profile([(-0.235, -0.045), (0.06, -0.045), (0.09, -0.01), (0.07, 0.035), (-0.02, 0.055), (-0.20, 0.060), (-0.26, 0.02)], 0.235, lambda y, z: 1 - 0.25 * max(0, z) / 0.06), "pale", more, bevel=0.008, matrix=move(0, -0.02, 0.160))
    add(box((0.045, 0.17, 0.014), (0, -0.115, 0.216)), "cyan", more)
    more = grown(4, head)
    for x in (-1, 1):
        add(profile([(-0.215, 0.10), (-0.02, 0.10), (0.02, 0.15), (-0.02, 0.255), (-0.19, 0.27), (-0.245, 0.20)], 0.026), "pale", more, bevel=0.006, matrix=move(x * 0.212, -0.02, 0.0))


def gun(parent, at, k=1.0):
    """One barrel along +y: a finned sleeve, glowing coils on bare barrel, a muzzle brake."""
    at = at @ Matrix.Scale(k, 4)
    sleeve = [(-0.02, 0.030), (0.06, 0.036)]
    for i in range(4):
        y = 0.068 + i * 0.019
        sleeve += [(y, 0.036), (y, 0.029), (y + 0.009, 0.029), (y + 0.009, 0.036)]
    add(lathe([*sleeve, (0.150, 0.036), (0.158, 0.027)], 20), "hull", parent, smooth="round", matrix=at)
    add(lathe([(0.15, 0.019), (0.30, 0.019)], 12), "dark", parent, smooth="round", matrix=at)
    for y in (0.176, 0.200, 0.224, 0.248):
        add(lathe([(y - 0.007, 0.021), (y - 0.004, 0.027), (y + 0.004, 0.027), (y + 0.007, 0.021)], 18), "cyan", parent, smooth="round", matrix=at)
    add(lathe([(0.268, 0.024), (0.274, 0.034), (0.300, 0.034), (0.300, 0.026), (0.312, 0.026), (0.312, 0.034), (0.340, 0.034), (0.348, 0.028), (0.348, 0.017), (0.325, 0.016)], 20), "dark", parent, smooth="round", matrix=at)


make("pulse", build, height=0.34, distance=2.35)
