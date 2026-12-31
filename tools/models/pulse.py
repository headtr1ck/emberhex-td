"""The pulse turret: two short barrels, then a pod of two on each side, then a heavy pair above them.
Then a gatling, a red hot cannon, or three guns spread like a fork; and in the end what each of those becomes.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/pulse.py

The game turns `head` and kicks `barrels` back along y.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["heat"] = ((1.0, 0.74, 0.34), 0.0, 0.3, 1)


def path(p, parent):
    """The parent of what a machine only has at level 4 in path p, as an ending replaces it."""
    return pivot(f"{parent.name}_path_{p}", (0, 0, 0), parent)


def ending(p, e, parent):
    """The parent of what a machine only has at level 5, in ending e of path p."""
    return pivot(f"{parent.name}_end_{p}_{e}", (0, 0, 0), parent)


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

    # ── the head: a small turret that everything else is bolted to ──
    head = pivot("head", (0, 0, 0.36))
    add(rings([(0, 0.185), (0.012, 0.20), (0.035, 0.20), (0.045, 0.185)], 40), "hull", head, smooth="round")
    side = [(-0.20, 0.045), (0.12, 0.045), (0.205, 0.085), (0.215, 0.135), (0.135, 0.225), (-0.03, 0.265), (-0.16, 0.255), (-0.215, 0.20), (-0.225, 0.09)]
    narrow = lambda y, z: (1 - 0.35 * max(0, y) / 0.215) * (1 - 0.22 * max(0, z - 0.13) / 0.135)
    add(panels(profile(side, 0.25, narrow), lambda f: f.calc_area() > 0.012, 0.012, 0.008), "hull", head, bevel=0.004)
    # the power cell in its cradle, wound with coils
    lying = Matrix.Translation((0, -0.262, 0.150)) @ Matrix.Rotation(math.pi / 2, 4, "Y")
    add(rings([(-0.10, 0.046), (0.10, 0.046)], 32), "cyan", head, smooth="round", matrix=lying)
    for k in range(5):
        add(rings([(-0.006, 0.054), (0.006, 0.054)], 32), "dark", head, smooth="round", matrix=lying @ move(0, 0, (k - 2) * 0.036))
    for z in (-0.115, 0.115):
        add(rings([(-0.020, 0.052), (-0.014, 0.062), (0.014, 0.062), (0.020, 0.052)], 32), "hull", head, smooth="round", matrix=lying @ move(0, 0, z))
    barrels = pivot("barrels", (0, 0.175, 0.125), head)

    first(until(2, head), until(2, barrels))
    guns = until(4, barrels)
    second(grown(2, guns))
    third(grown(3, until(4, head)), grown(3, guns))
    more = grown(3)  # armour on the foot, for good
    for i in range(6):
        at = turned(i) @ move(0, 0.375, 0.085) @ tilt(-38)
        add(box((0.25, 0.075, 0.035)), "hull", more, bevel=0.010, matrix=at)
        add(box((0.17, 0.018, 0.010), (0, 0, 0.018)), "cyan", more, matrix=at)
    gatling(path(0, head), path(0, barrels))
    bullet_storm(ending(0, 0, head), ending(0, 0, barrels))
    ricochet(ending(0, 1, head), ending(0, 1, barrels))
    ember_rounds(path(1, head), path(1, barrels))
    white_heat(ending(1, 0, head), ending(1, 0, barrels))
    powder_keg(ending(1, 1, head), ending(1, 1, barrels))
    trident(form(2, barrels), path(2, barrels))
    hydra(ending(2, 0, barrels))


def gun(parent, at, thick=1.0, long=0.35):
    """One barrel along +y: a finned sleeve, glowing coils on bare barrel, a muzzle brake."""
    at = at @ Matrix.Diagonal((thick, long / 0.35, thick, 1))
    sleeve = [(-0.02, 0.030), (0.06, 0.036)]
    for i in range(3):
        y = 0.072 + i * 0.025
        sleeve += [(y, 0.036), (y, 0.029), (y + 0.012, 0.029), (y + 0.012, 0.036)]
    add(lathe([*sleeve, (0.150, 0.036), (0.158, 0.027)], 12), "hull", parent, smooth="round", matrix=at)
    add(lathe([(0.15, 0.019), (0.30, 0.019)], 8), "dark", parent, smooth="round", matrix=at)
    for y in (0.180, 0.213, 0.246):
        add(lathe([(y - 0.010, 0.022), (y - 0.006, 0.029), (y + 0.006, 0.029), (y + 0.010, 0.022)], 12), "cyan", parent, smooth="round", matrix=at)
    add(lathe([(0.268, 0.024), (0.274, 0.036), (0.342, 0.036), (0.350, 0.029), (0.350, 0.017), (0.325, 0.016)], 12), "dark", parent, smooth="round", matrix=at)


# ── the levels ──
def first(head, barrels):
    """Two short barrels close together, and a lens to aim with."""
    add(profile([(-0.03, -0.045), (0.045, -0.040), (0.060, -0.015), (0.060, 0.020), (0.030, 0.042), (-0.03, 0.045)], 0.185), "dark", barrels, bevel=0.006)
    for x in (-1, 1):
        gun(barrels, move(x * 0.052), 0.95, 0.31)
        pivot(f"muzzle_{(x + 1) // 2}", (x * 0.052, 0.31, 0), barrels)
    add(lathe([(0.0, 0.028), (0.045, 0.028), (0.045, 0.022), (0.030, 0.021)], 28), "dark", head, smooth="round", matrix=move(0, 0.115, 0.232))
    add(lathe([(0, 0.0205), (0.034, 0.0205)], 28), "cyan", head, smooth="round", matrix=move(0, 0.115, 0.232))
    add(rings([(0, 0.062), (0.012, 0.062), (0.018, 0.052)], 8, math.pi / 8), "dark", head, bevel=0.003, matrix=move(0, -0.095, 0.262) @ tilt(4))


def second(barrels):
    """A pod on each side with two longer barrels, and nothing in the middle any more."""
    add(box((0.36, 0.075, 0.060), (0, -0.16, 0.010)), "dark", barrels, bevel=0.006)
    add(profile([(0, -0.05), (0.03, -0.03), (0.03, 0.02), (0, 0.035)], 0.13), "dark", barrels, bevel=0.005)
    add(box((0.075, 0.010, 0.018), (0, 0.030, -0.004)), "cyan", barrels)
    for x in (-1, 1):  # (they turn inwards, to where both aim)
        pod = arm(f"level_2_arm_{(x + 1) // 2}", move(x * 0.245, -0.16, 0.012), barrels)
        at = move(0, 0.10)
        add(profile([(-0.20, -0.065), (0.03, -0.065), (0.065, -0.03), (0.065, 0.03), (0.03, 0.070), (-0.17, 0.070), (-0.22, 0.03), (-0.22, -0.04)], 0.165), "hull", pod, bevel=0.009, matrix=at)
        add(box((0.030, 0.150, 0.012), (0, -0.075, 0.072)), "cyan", pod, matrix=at)
        for k in (-1, 1):
            gun(pod, at @ move(k * 0.042, 0.03), 1.05, 0.38)
            pivot(f"level_2_muzzle_{(x + 1) + (k + 1) // 2}", (k * 0.042, 0.51, 0), pod)
            pivot(f"level_3_muzzle_{3 + x + (k + 1) // 2}", (k * 0.042, 0.51, 0), pod)  # (they go on firing then)
    hinges("level_2_", barrels, rear=0.07)


def third(head, barrels):
    """A second storey: a long, heavy pair above the pods, and wings that cool it."""
    add(profile([(-0.12, 0.0), (0.05, 0.0), (0.02, 0.11), (-0.10, 0.11)], 0.15), "dark", head, bevel=0.006, matrix=move(0, -0.03, 0.22))
    at = move(0, -0.09, 0.225)
    add(profile([(-0.22, -0.055), (0.10, -0.060), (0.135, -0.02), (0.12, 0.035), (0.04, 0.070), (-0.18, 0.075), (-0.25, 0.02)], 0.255, lambda y, z: 1 - 0.25 * max(0, z) / 0.075), "hull", barrels, bevel=0.010, matrix=at)
    add(box((0.050, 0.20, 0.014), (0, -0.075, 0.076)), "cyan", barrels, matrix=at)
    for x in (-1, 1):
        gun(barrels, at @ move(x * 0.068, 0.08), 1.65, 0.55)
        pivot(f"level_3_muzzle_{(x + 1) // 2}", (x * 0.068, 0.54, 0.225), barrels)
        wing = move(x * 0.225, -0.285, 0.185) @ roll(-x * 22) @ tilt(12)
        add(plate([(-x * 0.075, 0.06), (x * 0.115, 0.02), (x * 0.150, -0.13), (x * 0.060, -0.13), (-x * 0.075, -0.05)][::x], 0.024), "dark", head, bevel=0.005, matrix=wing)
        for k in range(3):
            add(box((0.022, 0.095, 0.012), (x * (-0.030 + k * 0.052), -0.020 - k * 0.022, 0.028)), "cyan", head, matrix=wing)
        add(between((x * 0.09, -0.19, 0.15), (x * 0.20, -0.275, 0.18), 0.018, 0.018, 8), "steel", head, smooth="round")
    hinges("level_3_", barrels, rear=0.25)


# ── the paths ──
def bundle(barrels, at, name, spin, long=0.54, k=1.0):
    """Six barrels that turn, and the motor behind them. `spin` is what the game turns."""
    at = at @ Matrix.Diagonal((k, 1, k, 1))
    add(lathe([(-0.27, 0.075), (-0.24, 0.110), (-0.20, 0.110), (-0.19, 0.142), (-0.02, 0.142), (0.01, 0.125), (0.04, 0.125)], 24), "pale", barrels, smooth="round", matrix=at)
    for y in (-0.155, -0.06):
        add(lathe([(y - 0.012, 0.150), (y + 0.012, 0.150)], 24), "dark", barrels, smooth="round", matrix=at)
    add(lathe([(-0.122, 0.146), (-0.093, 0.146)], 24), "cyan", barrels, smooth="round", matrix=at)
    axis = pivot(name, at.translation, barrels)
    axis.rotation_euler = (-math.pi / 2, 0, 0)
    turning = pivot(spin, (0, 0, 0), axis)
    thin = Matrix.Diagonal((k, k, 1, 1))
    add(rings([(0.02, 0.034), (long - 0.04, 0.034)], 8), "black", turning, smooth="round", matrix=thin)
    for turn in around(6):
        add(rings([(long - 0.005, 0.034), (long + 0.04, 0.034), (long + 0.04, 0.018), (long + 0.01, 0.018)], 10), "dark", turning, smooth="round", matrix=thin @ turn @ move(0, 0.088))
        add(rings([(0.03, 0.031), (long, 0.031)], 10), "pale", turning, smooth="round", matrix=thin @ turn @ move(0, 0.088))
    for z, r in ((0.13, 0.130), (long * 0.61, 0.130), (long - 0.04, 0.134)):
        add(rings([(z - 0.016, r - 0.008), (z - 0.010, r), (z + 0.010, r), (z + 0.016, r - 0.008)], 24), "dark", turning, smooth="round", matrix=thin)
    add(rings([(long * 0.61 + 0.015, 0.128), (long * 0.61 + 0.042, 0.128)], 24), "cyan", turning, smooth="round", matrix=thin)


def gatling(head, barrels):
    """One thick bundle of six barrels that turns, fed from two round drums."""
    bundle(barrels, move(0, -0.06, 0.115), "form_0_axis", "form_0_spin")
    pivot("form_0_muzzle_0", (0, 0.52, 0.203), barrels)  # (whichever of them is on top)
    hinges("form_0_", barrels, rear=0.26)
    for x in (-1, 1):
        at = move(x * 0.270, -0.150, 0.055)
        add(rings([(0, 0.120), (0.015, 0.135), (0.125, 0.135), (0.140, 0.120)], 24), "hull", head, smooth="round", matrix=at)
        add(band(0.112, 0.080, 0.135, 0.150, 24), "cyan", head, smooth="round", matrix=at)
        add(rings([(0.13, 0.045), (0.165, 0.045), (0.172, 0.036)], 8), "pale", head, bevel=0.004, matrix=at)
        # the belt from the drum up into the gun
        for k in range(6):
            t = k / 5
            add(box((0.030, 0.085, 0.018)), "gold" if k % 2 else "dark", head, matrix=move(x * (0.215 - 0.105 * t), 0.02 - 0.03 * t, 0.17 + 0.12 * math.sin(t * 1.8)) @ roll(x * (50 - 55 * t)))


def ember_rounds(head, barrels):
    """One short, fat cannon, red hot inside its jacket, with its shells standing beside it."""
    at = move(0, -0.06, 0.115)
    add(profile([(-0.27, -0.09), (0.05, -0.10), (0.10, -0.05), (0.10, 0.06), (0.05, 0.115), (-0.20, 0.115), (-0.28, 0.05)], 0.27, lambda y, z: 1 - 0.25 * max(0, z) / 0.115), "pale", barrels, bevel=0.012, matrix=at)
    for k in range(4):  # the furnace shows through its lid
        add(box((0.150, 0.026, 0.012), (0, -0.165 + k * 0.052, 0.116)), "flame", barrels, matrix=at)
    add(lathe([(0.08, 0.076), (0.46, 0.076)], 16), "flame", barrels, smooth="round", matrix=at)
    for turn in range(8):  # staves round the hot barrel
        add(box((0.034, 0.36, 0.022), (0, 0.27, 0.088)), "dark", barrels, bevel=0.004, matrix=at @ roll(turn * 45 + 22.5))
    for y in (0.12, 0.27):
        add(lathe([(y - 0.018, 0.092), (y - 0.012, 0.108), (y + 0.012, 0.108), (y + 0.018, 0.092)], 16), "hull", barrels, smooth="round", matrix=at)
    add(lathe([(0.40, 0.095), (0.43, 0.130), (0.52, 0.142), (0.545, 0.128), (0.545, 0.088), (0.46, 0.075)], 20), "hull", barrels, smooth="round", matrix=at)
    add(lathe([(0.47, 0.079), (0.50, 0.079)], 16), "amber", barrels, matrix=at)
    pivot("form_1_muzzle_0", (0, 0.485, 0.115), barrels)
    hinges("form_1_", barrels, rear=0.27)
    for x in (-1, 1):
        add(box((0.125, 0.42, 0.075), (x * 0.235, -0.06, 0.085)), "dark", head, bevel=0.010)
        for k in range(3):
            shell = move(x * 0.240, -0.195 + k * 0.135, 0.10)
            add(rings([(0, 0.054), (0.095, 0.054), (0.10, 0.046)], 14), "hull", head, smooth="round", matrix=shell)
            add(rings([(0.095, 0.045), (0.135, 0.036), (0.165, 0.012)], 12), "amber", head, smooth=True, matrix=shell)


def trident(barrels, fork):
    """Three guns spread out like a fork, each with an eye of its own."""
    middle = Vector((0, -0.215, 0.115))
    add(rings([(-0.09, 0.150), (0.035, 0.165), (0.065, 0.140)], 12), "hull", barrels, bevel=0.006, matrix=move(*middle))
    add(rings([(0.060, 0.080), (0.085, 0.066)], 12), "cyan", barrels, matrix=move(*middle))
    for n, (turn, up, far) in enumerate(((44, 0, 0.0), (0, 0.045, 0.06), (-44, 0, 0.0))):
        # each turns where it leaves the hub
        guns = arm(f"form_2_arm_{n}", move(*middle) @ spin_z(turn) @ move(0, far + 0.24, up), fork)
        at = move(0, -0.24)
        add(profile([(0.10, -0.050), (0.36, -0.055), (0.41, -0.02), (0.40, 0.040), (0.30, 0.075), (0.12, 0.075), (0.06, 0.02)], 0.145, lambda y, z: 1 - 0.35 * max(0, z) / 0.075), "pale", guns, bevel=0.010, matrix=at)
        add(box((0.032, 0.150, 0.014), (0, 0.215, 0.076)), "cyan", guns, matrix=at)
        gun(guns, at @ move(0, 0.36), 1.45, 0.36)
        for x in (-1, 1):  # the barbs that make it a fork
            add(plate([(x * 0.040, 0.60), (x * 0.085, 0.545), (x * 0.085, 0.63), (x * 0.048, 0.70)][::x], 0.030), "pale", guns, bevel=0.004, matrix=at @ move(0, 0, -0.015))
        pivot(f"form_2_muzzle_{n}", at @ Vector((0, 0.72, 0)), guns)


# ── the endings ──
def bullet_storm(head, barrels):
    """Two gatlings side by side, and behind them the great flywheel that speeds them up."""
    for i, x in enumerate((-0.170, 0.170)):
        side = arm(f"end_0_0_arm_{i}", move(x, -0.12, 0.085), barrels)
        bundle(side, move(0, 0.10), f"end_0_0_axis_{i}", f"end_0_0_spin_{i}", 0.50, 1.06)
        pivot(f"end_0_0_muzzle_{i}", (0, 0.64, 0.093), side)
    hinges("end_0_0_", barrels, rear=0.16)
    add(box((0.20, 0.16, 0.10), (0, -0.12, 0.060)), "dark", barrels, bevel=0.010)
    # the wheel lies flat, where it is seen best
    at = move(0, -0.215, 0.285)
    add(rings([(-0.10, 0.12), (-0.03, 0.16), (0.0, 0.20)], 16), "dark", head, bevel=0.006, matrix=at)
    add(band(0.255, 0.215, -0.01, 0.075, 30), "pale", head, bevel=0.008, matrix=at)
    add(band(0.214, 0.198, 0.0, 0.060, 30), "cyan", head, matrix=at)
    wheel = pivot("end_0_0_spin_2", at.translation, head)
    add(rings([(0.0, 0.060), (0.085, 0.060), (0.100, 0.045)], 12), "pale", wheel, smooth="round")
    add(rings([(0.098, 0.032), (0.106, 0.026)], 12), "cyan", wheel)
    for turn in around(7):
        add(box((0.060, 0.150, 0.014)), "steel", wheel, bevel=0.003, matrix=turn @ move(0, 0.120, 0.045) @ roll(32))


def diamond(parent, at, long, wide, frame="pale"):
    """A mirror: a cut stone lying flat in its setting."""
    rim = [(0, long / 2), (wide / 2, 0), (0, -long / 2), (-wide / 2, 0)]
    add(plate(rim, 0.030), frame, parent, bevel=0.006, matrix=at)
    bm = bmesh.new()
    low = [bm.verts.new((x * 0.74, y * 0.74, 0.029)) for x, y in rim]
    top = bm.verts.new((0, 0, 0.062))
    for a, b in zip(low, low[1:] + low[:1]):
        bm.faces.new((a, b, top))
    bm.faces.new(reversed(low))
    add(bm, "cyan", parent, matrix=at)


def ricochet(head, barrels):
    """The gatling shoots through a great cut stone, between two wings of mirrors in a zigzag."""
    bundle(barrels, move(0, -0.10, 0.115), "end_0_1_axis", "end_0_1_spin", 0.34)
    at = move(0, 0.235, 0.115)
    for turn in (0, 90, 180, 270):  # what holds the stone
        add(profile([(-0.05, 0.135), (0.02, 0.150), (0.16, 0.165), (0.26, 0.090), (0.17, 0.130), (0.02, 0.120), (-0.05, 0.110)], 0.040), "pale", barrels, bevel=0.004, matrix=at @ roll(turn + 45))
    add(lathe([(0.02, 0.012), (0.14, 0.120), (0.18, 0.120), (0.345, 0.008)], 6), "cyan", barrels, matrix=at)
    add(lathe([(-0.045, 0.145), (-0.035, 0.160), (-0.005, 0.160), (0.005, 0.145)], 20), "dark", barrels, smooth="round", matrix=at)
    pivot("end_0_1_muzzle_0", at @ Vector((0, 0.345, 0)), barrels)
    hinges("end_0_1_", barrels, rear=0.27)
    for x in (-1, 1):
        spots = ((0.225, 0.040, -36), (0.345, -0.085, 36), (0.465, 0.030, -36))
        add(between((0, -0.10, 0.12), (x * 0.215, -0.02, 0.215), 0.034, 0.028, 8), "dark", head)
        for (ax, ay, _), (bx, by, _) in zip(spots, spots[1:]):
            add(between((x * ax, ay, 0.205), (x * bx, by, 0.205), 0.020, 0.020, 6), "dark", head)
        for mx, my, turn in spots:
            diamond(head, move(x * mx, my, 0.215) @ spin_z(x * turn) @ roll(x * 8), 0.33, 0.185)


def white_heat(head, barrels):
    """A lance: a thick, white hot core that shows between a few cooling rings and burns at its open point."""
    at = move(0, -0.06, 0.115)
    add(lathe([(-0.25, 0.06), (-0.22, 0.12), (-0.05, 0.150), (-0.02, 0.135)], 20), "pale", barrels, smooth="round", matrix=at)
    add(lathe([(-0.03, 0.120), (0.10, 0.112), (0.34, 0.082), (0.44, 0.066), (0.53, 0.052), (0.63, 0.006)], 16), "heat", barrels, smooth="round", matrix=at)
    for i, (y, r) in enumerate(((0.035, 0.215), (0.145, 0.185), (0.245, 0.157), (0.335, 0.131))):
        add(lathe([(y - 0.013, r - 0.008), (y - 0.008, r), (y + 0.008, r), (y + 0.013, r - 0.008)], 22), "dark", barrels, smooth="round", matrix=at)
        add(lathe([(y - 0.007, r + 0.007), (y + 0.007, r + 0.007)], 22), "flame", barrels, smooth="round", matrix=at)
    for turn in (90, 210, 330):  # claws that hold the point
        add(profile([(0.33, 0.085), (0.33, 0.135), (0.43, 0.130), (0.54, 0.070), (0.43, 0.090)], 0.036), "pale", barrels, bevel=0.004, matrix=at @ roll(turn))
    for turn in (0, 120, 240):  # tail fins, with a hot edge
        fin = at @ roll(turn)
        add(profile([(-0.02, 0.13), (-0.13, 0.15), (-0.30, 0.31), (-0.36, 0.31), (-0.29, 0.08), (-0.20, 0.08)], 0.034), "pale", barrels, bevel=0.006, matrix=fin)
        add(profile([(-0.10, 0.15), (-0.27, 0.315), (-0.33, 0.323), (-0.28, 0.26), (-0.14, 0.13)], 0.046), "flame", barrels, matrix=fin)
    for x in (-1, 1):  # furnaces that feed it
        cell = move(x * 0.215, -0.06, 0.070)
        add(lathe([(-0.17, 0.045), (-0.14, 0.075), (0.14, 0.075), (0.17, 0.045)], 16), "dark", head, smooth="round", matrix=cell)
        add(lathe([(-0.09, 0.078), (0.09, 0.078)], 16), "heat", head, smooth="round", matrix=cell)
        for y in (-0.045, 0.0, 0.045):
            add(lathe([(y - 0.010, 0.084), (y + 0.010, 0.084)], 16), "dark", head, smooth="round", matrix=cell)
    pivot("end_1_0_muzzle_0", at @ Vector((0, 0.62, 0)), barrels)
    hinges("end_1_0_", barrels, rear=0.19)


def keg(parent, at, k=1.0):
    """A keg lying along y: fat staves, hoops, and a glowing charge at each end."""
    at = at @ Matrix.Scale(k, 4)
    add(lathe([(-0.175, 0.090), (-0.175, 0.108), (-0.09, 0.140), (0.0, 0.150), (0.09, 0.140), (0.175, 0.108), (0.175, 0.090)], 20), "fuel", parent, smooth="round", matrix=at)
    for y, r in ((-0.150, 0.123), (-0.065, 0.150), (0.065, 0.150), (0.150, 0.123)):
        add(lathe([(y - 0.014, r), (y + 0.014, r)], 20), "dark", parent, smooth="round", matrix=at)
    add(lathe([(-0.016, 0.1535), (0.016, 0.1535)], 20), "amber", parent, smooth="round", matrix=at)
    add(lathe([(-0.185, 0.070), (0.185, 0.070)], 14), "flame", parent, matrix=at)


def powder_keg(head, barrels):
    """A blunderbuss: a short gun with a huge bell for a mouth, among kegs of powder."""
    at = move(0, 0.0, 0.115)
    add(lathe([(-0.19, 0.08), (-0.16, 0.135), (0.02, 0.140), (0.04, 0.120)], 20), "dark", barrels, smooth="round", matrix=at)
    add(lathe([(0.03, 0.105), (0.16, 0.110), (0.28, 0.150), (0.38, 0.225), (0.42, 0.250), (0.45, 0.250), (0.45, 0.215), (0.36, 0.165), (0.26, 0.100)], 24), "hull", barrels, smooth="round", matrix=at)
    add(lathe([(0.30, 0.10), (0.37, 0.168)], 24), "black", barrels, matrix=at)
    add(lathe([(0.35, 0.095), (0.376, 0.095)], 16), "flame", barrels, matrix=at)
    add(band(0.258, 0.246, 0.418, 0.446, 24), "amber", barrels, smooth="round", matrix=at @ tilt(-90))
    for y, r in ((0.10, 0.122), (0.21, 0.138)):
        add(lathe([(y - 0.014, r), (y + 0.014, r)], 20), "flame" if y > 0.2 else "dark", barrels, smooth="round", matrix=at)
    pivot("end_1_1_muzzle_0", at @ Vector((0, 0.45, 0)), barrels)
    hinges("end_1_1_", barrels, rear=0.14)
    for x in (-1, 1):
        add(box((0.20, 0.26, 0.040), (x * 0.255, -0.06, 0.055)), "dark", head, bevel=0.008)
        keg(head, move(x * 0.285, -0.06, 0.205))
    keg(head, move(0, -0.255, 0.330) @ spin_z(90), 1.05)
    add(box((0.24, 0.14, 0.10), (0, -0.23, 0.205)), "dark", head, bevel=0.008)


def hydra(barrels):
    """Five necks that rise from one body, each with a head that looks its own way."""
    middle = Vector((0, -0.215, 0.115))
    for n, (turn, high, far) in enumerate(((0, 0.19, 0.10), (50, 0.10, 0.04), (-50, 0.10, 0.04), (104, 0.13, -0.05), (-104, 0.13, -0.05))):
        at = move(*middle) @ spin_z(turn)
        way = [Vector((0, y, z)) for y, z in ((0.08, 0.0), (0.17, 0.07 + high * 0.6), (0.27 + far * 0.5, 0.10 + high), (0.38 + far, 0.05 + high))]
        spine = []
        for i in range(8):  # (a curve through the four)
            t = i / 7
            u = 1 - t
            spine.append(way[0] * u**3 + way[1] * 3 * u * u * t + way[2] * 3 * u * t * t + way[3] * t**3)
        add(cable([spine[0], spine[2], spine[5], spine[7]], [0.050, 0.046, 0.040, 0.036], 8, 4), "cyan", barrels, smooth=True, matrix=at)
        for i, (a, b) in enumerate(zip(spine, spine[1:])):  # scales, with the light between them
            r = 0.074 - 0.0035 * i
            add(between(a, a.lerp(b, 0.72), r, r * 0.84, 10), "hull" if i % 2 else "pale", barrels, smooth="round", matrix=at)
        # the head turns on its neck
        jaw = arm(f"end_2_0_arm_{n}", at @ move(0, 0.36 + far, 0.05 + high), barrels)
        snake = lambda y, z: 0.62 if y < -0.02 else 1.0 if y < 0.09 else 0.52
        add(profile([(-0.07, 0.015), (-0.07, 0.055), (0.0, 0.088), (0.08, 0.084), (0.24, 0.030), (0.24, 0.005), (0.05, -0.008)], 0.200, snake), "pale", jaw, bevel=0.007)
        add(profile([(-0.03, -0.055), (0.18, -0.062), (0.20, -0.042), (0.05, -0.022), (-0.03, -0.010)], 0.150, snake), "hull", jaw, bevel=0.005)
        add(lathe([(0.0, 0.030), (0.25, 0.030), (0.262, 0.020)], 8), "cyan", jaw, smooth="round", matrix=move(0, 0, -0.020))
        for x in (-1, 1):  # eyes, and horns that point back
            add(plate([(x * 0.018, 0.085), (x * 0.040, 0.105), (x * 0.074, 0.020), (x * 0.062, -0.012)][::x], 0.016), "cyan", jaw, matrix=move(0, 0.080, 0.080) @ tilt(-18.6))
            add(between((x * 0.060, 0.0, 0.055), (x * 0.115, -0.135, 0.120), 0.028, 0.004, 6), "dark", jaw)
        pivot(f"end_2_0_muzzle_{n}", (0, 0.262, -0.020), jaw)


make("pulse", build, height=0.36, distance=2.8, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0), "form_0_spin": (0, 0, 0, 25)})
