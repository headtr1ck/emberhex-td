"""The mortar: a short, fat tube that points up, with its shells standing ready beside it.

One slim tube, then a fat one, then two; then a siege gun, a star of five tubes, or a crucible; and in the
end what each of those becomes."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

STUFF["lava"] = ((1.0, 0.11, 0.002), 0.0, 0.4, 0.45)
STUFF["iron"] = ((0.125, 0.140, 0.180), 0.4, 0.42, 0)
STUFF["basalt"] = ((0.075, 0.058, 0.062), 0.0, 0.85, 0)


def path(p, parent):
    """The parent of what a machine only has at level 4 in path p, as an ending replaces it."""
    return pivot(f"{parent.name}_path_{p}", (0, 0, 0), parent)


def ending(p, e, parent=None):
    """The parent of what a machine only has at level 5, in ending e of path p."""
    return pivot(f"{parent.name}_end_{p}_{e}" if parent else f"end_{p}_{e}", (0, 0, 0), parent)


def shell(parent, at, k=1.0):
    """A bomb standing on its tail: fins, fat body, yellow nose."""
    at = at @ Matrix.Scale(k, 4)
    for turn in around(4, 45):
        add(plate([(0.012, 0), (0.050, 0), (0.050, 0.035), (0.020, 0.065)], 0.006), "steel", parent, matrix=at @ turn @ move(0, 0.003, 0) @ tilt(90))
    add(rings([(0.0, 0.016), (0.045, 0.020), (0.075, 0.050), (0.15, 0.056), (0.165, 0.056)], 18), "steel", parent, smooth="round", matrix=at)
    add(rings([(0.165, 0.056), (0.185, 0.054)], 18), "black", parent, smooth="round", matrix=at)
    add(rings([(0.185, 0.054), (0.215, 0.044), (0.245, 0.024), (0.258, 0.008)], 18), "yellow", parent, smooth="round", matrix=at)


def cheeks(parent, x, k=1.0, stuff="hull"):
    """The two walls that carry the tube, with their trunnions."""
    for s in (-1, 1):
        side = [(-0.20, 0.03), (0.17, 0.03), (0.155, 0.10), (0.06, 0.235), (-0.05, 0.245), (-0.17, 0.12)]
        add(profile([(y * k, 0.03 + (z - 0.03) * k) for y, z in side], 0.045), stuff, parent, bevel=0.007, matrix=move(s * x))
        axle = move(s * (x + 0.030), 0.0, 0.03 + 0.135 * k) @ roll(90 * s)
        add(rings([(-0.012, 0.070 * k), (0.012, 0.070 * k), (0.020, 0.058 * k)], 20), "dark", parent, smooth="round", matrix=axle)
        add(rings([(0.018, 0.028 * k), (0.024, 0.028 * k)], 6), "cyan", parent, matrix=axle)


def mouth(parent, at, r, bore, y, light="cyan"):
    """The lit rim of a tube and the soot in it."""
    add(band(bore + (r - bore) * 0.62, bore + (r - bore) * 0.25, 0.0, 0.004, 32), light, parent, matrix=at @ move(0, y, 0) @ tilt(-90))
    add(lathe([(y * 0.55, bore * 0.995), (y - 0.012, bore * 0.995)], 32), "black", parent, smooth="round", matrix=at)


def rams(parent, x, top=0.31):
    """What raises the tube: two rams in front."""
    for s in (-1, 1):
        add(between((s * x, 0.235, 0.045), (s * x, 0.185, 0.20), 0.020, 0.020, 12), "dark", parent, smooth="round")
        add(between((s * x, 0.20, 0.15), (s * x, 0.150, top), 0.012, 0.012, 10), "steel", parent, smooth="round")


def rack(parent, xs, y, k):
    """Shells standing in a row."""
    wide = max(xs) - min(xs) + 0.115
    add(box((wide, 0.10, 0.022), (0, y, 0.045)), "dark", parent, bevel=0.005)
    add(box((wide, 0.020, 0.018), (0, y - 0.050, 0.125)), "hull", parent, bevel=0.004)
    for x in xs:
        shell(parent, move(x, y, 0.055), k)


def build():
    # ── the foot: a round plate that takes the blow, on broad pads ──
    add(rings([(0, 0.43), (0.040, 0.43), (0.075, 0.39), (0.075, 0.30)], 40), "hull", smooth="round")
    add(band(0.402, 0.388, 0.05, 0.080), "cyan", smooth="round")
    for turn in around(8, 22.5):
        add(profile([(0.36, 0), (0.495, 0), (0.495, 0.03), (0.45, 0.065), (0.36, 0.105)], 0.13), "dark", bevel=0.008, matrix=turn)
        add(bolt((0, 0.465, 0.052), (0, 0.6, 0.8), 0.014), "steel", matrix=turn)
    add(rings([(0.07, 0.36), (0.115, 0.34), (0.135, 0.30)], 8, math.pi / 8), "hull", bevel=0.006)
    bearing(0.13, 0.27, high=0.035, teeth=24)

    head = pivot("head", (0, 0, 0.18))
    add(rings([(0, 0.29), (0.022, 0.29), (0.032, 0.275)], 40), "hull", head, smooth="round")
    bolts(12, 0.262, 0.034, head)
    barrels = pivot("barrels", (0, -0.02, 0.150), head)
    barrels.rotation_euler = (math.radians(70), 0, 0)  # +y is along the tube
    upright = tilt(-70)  # and this takes it back

    # ── level 1: a slim tube, three shells ──
    on = until(2, head)
    cheeks(on, 0.130, 0.85)
    rams(on, 0.055, 0.27)
    rack(on, (-0.095, 0.0, 0.095), -0.265, 0.72)
    on = until(2, barrels)
    add(lathe([(-0.12, 0.04), (-0.10, 0.075), (-0.06, 0.098), (0.06, 0.100), (0.07, 0.090)], 28), "dark", on, smooth="round")
    tube(0.31, 0.082, 0.062, "hull", on, move(), 28, lip=0.018, deep=0.18)
    add(lathe([(0.145, 0.0855), (0.160, 0.0855)], 28), "cyan", on, smooth="round")
    mouth(on, move(), 0.100, 0.062, 0.31)
    pivot("muzzle_0", (0, 0.32, 0), barrels)

    # ── level 2: a tube twice as fat with a flared mouth, shells on both sides ──
    on = grown(2, until(3, head))
    cheeks(on, 0.205)
    rams(on, 0.10)
    rack(on, (-0.10, 0.0, 0.10), -0.300, 0.80)
    for x in (-1, 1):
        add(box((0.085, 0.25, 0.022), (x * 0.315, -0.02, 0.030)), "dark", on, bevel=0.005)
        add(box((0.018, 0.25, 0.018), (x * 0.360, -0.02, 0.115)), "hull", on, bevel=0.004)
        for y in (-0.08, 0.04):
            shell(on, move(x * 0.313, y, 0.042), 0.92)
    on = grown(2, until(3, barrels))
    add(lathe([(-0.13, 0.05), (-0.11, 0.11), (-0.06, 0.150), (0.09, 0.155), (0.10, 0.140)], 32), "dark", on, smooth="round")
    add(lathe([(0.10, 0.132), (0.26, 0.132), (0.32, 0.175), (0.40, 0.190), (0.40, 0.138), (0.20, 0.120)], 32), "hull", on, smooth="round")
    add(lathe([(0.21, 0.1195), (0.212, 0.1195)], 32), "black", on)
    add(lathe([(0.15, 0.1355), (0.170, 0.1355)], 32), "cyan", on, smooth="round")
    add(lathe([(0.23, 0.128), (0.385, 0.1365)], 32), "black", on, smooth="round")
    add(band(0.176, 0.160, 0.0, 0.004, 32), "cyan", on, matrix=move(0, 0.400, 0) @ tilt(-90))
    pivot("level_2_muzzle_0", (0, 0.41, 0), on)

    # ── level 3: two tubes in one cradle, on a wider turntable ──
    on = grown(3, until(4, head))
    add(plate([(-0.38, -0.13), (-0.30, -0.22), (0.30, -0.22), (0.38, -0.13), (0.38, 0.13), (0.30, 0.22), (-0.30, 0.22), (-0.38, 0.13)], 0.035), "hull", on, bevel=0.008, matrix=move(0, 0, 0.012))
    cheeks(on, 0.345, 1.0)
    add(profile([(-0.16, 0.03), (0.13, 0.03), (0.04, 0.20), (-0.05, 0.20)], 0.040), "dark", on, bevel=0.006)
    rams(on, 0.17)
    rack(on, (-0.24, -0.12, 0.0, 0.12, 0.24), -0.285, 0.95)
    on = grown(3, until(4, barrels))
    add(between((-0.36, 0, 0), (0.36, 0, 0), 0.045, 0.045, 16), "steel", on, smooth="round")
    for i, x in enumerate((-0.165, 0.165)):
        at = move(x, 0, 0)
        add(lathe([(-0.13, 0.05), (-0.11, 0.10), (-0.06, 0.140), (0.10, 0.145), (0.11, 0.130)], 32), "dark", on, smooth="round", matrix=at)
        tube(0.44, 0.120, 0.098, "hull", on, at, 32, lip=0.028, deep=0.22)
        for y in (0.17, 0.29):
            add(lathe([(y - 0.014, 0.12), (y - 0.010, 0.134), (y + 0.010, 0.134), (y + 0.014, 0.12)], 32), "dark", on, smooth="round", matrix=at)
        add(lathe([(0.222, 0.1235), (0.240, 0.1235)], 32), "cyan", on, smooth="round", matrix=at)
        mouth(on, at, 0.148, 0.098, 0.44)
        pivot(f"level_3_muzzle_{i}", (x, 0.45, 0), on)
    add(box((0.13, 0.06, 0.10), (0, 0.29, 0)), "dark", on, bevel=0.008)

    # ── form 0, Siege Shell: one enormous gun, and its next shell lying ready behind ──
    on = form(0, head)
    add(plate([(-0.36, -0.30), (-0.26, -0.40), (0.26, -0.40), (0.36, -0.30), (0.36, 0.13), (0.26, 0.24), (-0.26, 0.24), (-0.36, 0.13)], 0.035), "hull", on, bevel=0.008, matrix=move(0, 0, 0.012))
    cheeks(on, 0.270, 1.15, "pale")
    on = path(0, head)
    rams(on, 0.17, 0.33)
    for x in (-0.15, 0.13):
        add(profile([(-0.42, 0.04), (-0.23, 0.04), (-0.23, 0.10), (-0.27, 0.075), (-0.38, 0.075), (-0.42, 0.11)], 0.035), "dark", on, bevel=0.005, matrix=move(x))
    giant = move(-0.27, -0.325, 0.150) @ spin_z(-90)
    add(lathe([(0.0, 0.060), (0.02, 0.085), (0.30, 0.088)], 24), "steel", on, smooth="round", matrix=giant)
    add(lathe([(0.05, 0.091), (0.075, 0.091)], 24), "copper", on, smooth="round", matrix=giant)
    add(lathe([(0.30, 0.089), (0.33, 0.089)], 24), "black", on, smooth="round", matrix=giant)
    add(lathe([(0.33, 0.088), (0.42, 0.070), (0.50, 0.038), (0.54, 0.010)], 24), "yellow", on, smooth="round", matrix=giant)
    on = path(0, barrels)
    at = tilt(-7) @ move(0, -0.02, 0)
    add(lathe([(-0.16, 0.08), (-0.14, 0.15), (-0.08, 0.195), (0.10, 0.200), (0.12, 0.180)], 36), "dark", on, smooth="round", matrix=at)
    add(lathe([(0.12, 0.172), (0.36, 0.160), (0.38, 0.150)], 36), "hull", on, smooth="round", matrix=at)
    add(lathe([(0.17, 0.176), (0.195, 0.175)], 36), "cyan", on, smooth="round", matrix=at)
    add(lathe([(0.26, 0.18), (0.30, 0.18)], 36), "dark", on, smooth="round", matrix=at)
    add(lathe([(0.36, 0.16), (0.39, 0.215), (0.43, 0.235), (0.55, 0.235), (0.57, 0.220), (0.57, 0.165), (0.38, 0.150)], 36), "pale", on, smooth="round", matrix=at)
    add(lathe([(0.40, 0.155), (0.555, 0.164)], 36), "black", on, smooth="round", matrix=at)
    add(band(0.208, 0.186, 0.0, 0.005, 36), "cyan", on, matrix=at @ move(0, 0.570, 0) @ tilt(-90))
    for k in range(8):
        add(box((0.050, 0.095, 0.026), (0, 0.49, 0.236)), "dark", on, bevel=0.005, matrix=at @ roll(k * 45 + 22.5))
    for a in (40, -40, 140, -140):
        add(lathe([(-0.04, 0.034), (0.20, 0.034), (0.21, 0.024)], 14), "dark", on, smooth="round", matrix=at @ roll(a) @ move(0, 0, 0.215))
        add(lathe([(0.20, 0.018), (0.40, 0.018)], 10), "steel", on, smooth="round", matrix=at @ roll(a) @ move(0, 0, 0.215))
    pivot("form_0_muzzle_0", at @ Vector((0, 0.58, 0)), on)

    # ── form 1, Cluster: five short tubes that open like a flower, a bomb looking out of each ──
    on = form(1, head)
    add(rings([(0.03, 0.27), (0.07, 0.25), (0.11, 0.16)], 10), "pale", on, bevel=0.006)
    add(band(0.232, 0.205, 0.075, 0.092, 32), "cyan", on, smooth="round")
    on = path(1, barrels)
    add(ball(0.165, detail=(20, 12)), "dark", on, smooth=True, matrix=upright)
    add(rings([(0.15, 0.10), (0.185, 0.085), (0.195, 0.05)], 10), "pale", on, bevel=0.005, matrix=upright)
    add(rings([(0.19, 0.040), (0.205, 0.036)], 10), "cyan", on, matrix=upright)
    for i, turn in enumerate(around(5, 0)):
        at = upright @ turn @ tilt(48)
        add(lathe([(0.10, 0.075), (0.17, 0.106), (0.24, 0.108), (0.25, 0.095)], 20), "dark", on, smooth="round", matrix=at)
        add(lathe([(0.25, 0.088), (0.36, 0.088), (0.37, 0.108), (0.43, 0.110), (0.43, 0.082), (0.36, 0.080)], 20), "pale", on, smooth="round", matrix=at)
        add(lathe([(0.285, 0.0905), (0.305, 0.0905)], 20), "cyan", on, smooth="round", matrix=at)
        add(lathe([(0.37, 0.079), (0.415, 0.081)], 20), "black", on, smooth="round", matrix=at)
        bomb(loaded(i, at @ move(0, 0.22, 0), 0.28, on, "form_1_"), 0.28)
    feed(0.15, 0, on, "form_1_")

    # ── form 2, Magma Shell: a crucible full of glowing rock ──
    on = path(2, head)
    cheeks(on, 0.275, 1.1, "pale")
    for x in (-1, 1):  # what feeds it
        at = move(x * 0.170, -0.315, 0.03)
        add(rings([(0, 0.080), (0.02, 0.088), (0.20, 0.088), (0.235, 0.070), (0.25, 0.03)], 18), "dark", on, smooth="round", matrix=at)
        add(rings([(0.065, 0.0895), (0.160, 0.0895)], 18), "lava", on, smooth="round", matrix=at)
        for turn in around(6, 30):
            add(box((0.016, 0.014, 0.12), (0, 0.089, 0.112)), "dark", on, matrix=at @ turn)
        add(cable([(x * 0.170, -0.315, 0.27), (x * 0.170, -0.30, 0.33), (x * 0.150, -0.22, 0.34), (x * 0.12, -0.12, 0.26)], 0.024, 10, 5), "copper", on, smooth=True)
    on = path(2, barrels)
    at = upright @ tilt(-8)
    add(rings([(-0.14, 0.10), (-0.10, 0.17), (0.0, 0.225), (0.10, 0.235), (0.18, 0.21), (0.21, 0.20)], 28), "dark", on, smooth="round", matrix=at)
    for turn in around(8, 22.5):  # glowing cracks between its ribs
        add(profile([(0.19, -0.05), (0.232, 0.02), (0.243, 0.10), (0.225, 0.165), (0.19, 0.165)], 0.030), "lava", on, matrix=at @ turn)
    for turn in around(8, 0):
        add(profile([(0.16, -0.10), (0.20, -0.09), (0.252, 0.0), (0.265, 0.10), (0.24, 0.21), (0.18, 0.21)], 0.060), "hull", on, bevel=0.006, matrix=at @ turn)
    # an open bowl, the molten rock well below its rim
    add(band(0.272, 0.205, 0.19, 0.300, 32), "pale", on, bevel=0.012, matrix=at)
    add(rings([(0.20, 0.206), (0.235, 0.206)], 32), "lava", on, matrix=at)
    add(rings([(0.234, 0.120), (0.240, 0.110)], 14), "amber", on, matrix=at @ move(0.035, 0.045))
    for x, y, r in ((-0.085, 0.075, 0.042), (0.060, 0.030, 0.056), (-0.030, -0.045, 0.034), (0.105, -0.075, 0.026)):  # it boils
        add(ball(r, (x, y, 0.235), (12, 8)), "lava" if r < 0.05 else "gold", on, smooth=True, matrix=at)
    for a, x, y, r in ((0, -0.135, -0.060, 0.055), (40, -0.045, -0.140, 0.045), (100, 0.045, 0.165, 0.035)):  # crust
        rough = [(r * k * math.cos(math.radians(a + 51 * i)), r * k * math.sin(math.radians(a + 51 * i))) for i, k in enumerate((1.0, 0.7, 1.05, 0.85, 1.1, 0.65, 0.95))]
        add(plate(rough, 0.014), "black", on, matrix=at @ move(x, y, 0.232))
    for a, long, wide in ((-140, 0.20, 0.080), (-95, 0.11, 0.050), (60, 0.19, 0.080)):  # running over
        add(profile([(0.19, 0.230), (0.20, 0.312), (0.262, 0.312), (0.288, 0.290), (0.286, 0.280 - long), (0.262, 0.270 - long), (0.262, 0.290)], wide, lambda y, z: 1.0 if z > 0.2 else 0.6), "lava", on, matrix=at @ spin_z(a))
    pivot("form_2_muzzle_0", at @ Vector((0, 0, 0.32)), on)

    earthshaker(ending(0, 0), ending(0, 0, head), ending(0, 0, barrels))
    bunker_buster(ending(0, 1, head), ending(0, 1, barrels))
    carpet(ending(1, 0, head), ending(1, 0, barrels), upright)
    sleepers(ending(1, 1, head), ending(1, 1, barrels), upright)
    eruption(ending(2, 0, head), ending(2, 0, barrels), upright)


def bomb(parent, long, r=0.064):
    """A small yellow bomb along +y; in its tube only the tip looks out."""
    add(lathe([(0.0, r * 0.5), (0.015, r * 0.95), (long * 0.45, r), (long - 0.070, r * 0.97), (long - 0.030, r * 0.69), (long, r * 0.19)], 14), "yellow", parent, smooth="round")
    add(lathe([(long * 0.28, r * 1.05), (long * 0.42, r * 1.05)], 14), "dark", parent, smooth="round")
    for k in range(4):
        add(plate([(r * 0.4, -0.030), (r * 1.1, -0.045), (r * 1.1, 0.020), (r * 0.8, 0.050)], 0.008), "dark", parent, matrix=roll(45 + 90 * k) @ move(0, 0, -0.004))


# ── the endings ──
def earthshaker(foot, head, barrels):
    """The widest mouth of all: an eight-sided anvil of a muzzle on four great dampers, and feet that hold it down."""
    for turn in around(4, 45):
        add(profile([(0.27, 0.02), (0.50, 0.0), (0.50, 0.075), (0.44, 0.150), (0.33, 0.190), (0.27, 0.190)], 0.215), "pale", foot, bevel=0.012, matrix=turn)
        add(box((0.120, 0.020, 0.020), (0, 0.468, 0.122)), "cyan", foot, matrix=turn)
    for turn in around(4, 45):
        add(between((0, 0.315, 0.02), (0, 0.300, 0.24), 0.058, 0.058, 14), "dark", head, smooth="round", matrix=turn)
        add(between((0, 0.300, 0.22), (0, 0.285, 0.44), 0.034, 0.034, 12), "steel", head, smooth="round", matrix=turn)
    at = tilt(9)
    eight = math.pi / 8
    add(lathe([(-0.15, 0.10), (-0.12, 0.19), (0.05, 0.215), (0.12, 0.20)], 28), "dark", barrels, smooth="round", matrix=at)
    for k in range(3):  # it is built up in steps, each wider than the last
        add(lathe([(0.10 + k * 0.065, 0.20 + k * 0.045), (0.150 + k * 0.065, 0.215 + k * 0.045)], 28), "hull", barrels, smooth="round", matrix=at)
        add(lathe([(0.150 + k * 0.065, 0.205 + k * 0.045), (0.166 + k * 0.065, 0.205 + k * 0.045)], 28), "cyan", barrels, smooth="round", matrix=at)
    top = at @ tilt(-90)
    add(band(0.395, 0.245, 0.29, 0.44, 8, eight), "pale", barrels, bevel=0.018, matrix=top)
    add(band(0.300, 0.262, 0.43, 0.449, 32), "cyan", barrels, matrix=top)
    add(band(0.260, 0.200, 0.30, 0.462, 32), "dark", barrels, bevel=0.006, matrix=top)
    add(lathe([(0.27, 0.205), (0.32, 0.205)], 28), "black", barrels, matrix=at)
    for turn in around(8, 0):
        add(box((0.130, 0.080, 0.085), (0, 0.362, 0.365)), "hull", barrels, bevel=0.010, matrix=top @ turn)
    pivot("end_0_0_muzzle_0", at @ Vector((0, 0.46, 0)), barrels)


def thread(low, high, r1, r2, turns, wide, deep):
    """The ridge of a screw that winds up a cone along +y."""
    bm = bmesh.new()
    loops, n = [], round(turns * 14)
    for i in range(n + 1):
        t = i / n
        a, y, r = 2 * math.pi * turns * t, low + (high - low) * t, r1 + (r2 - r1) * t
        k = 1 - 0.55 * t
        loops.append([bm.verts.new((q * math.cos(a), y + d, q * math.sin(a))) for q, d in ((r - 0.004, -wide * k), (r + deep * k, 0), (r - 0.004, wide * k))])
    for a, b in zip(loops, loops[1:]):
        for i in range(3):
            bm.faces.new((a[i], b[i], b[(i + 1) % 3], a[(i + 1) % 3]))
    bm.faces.new(loops[0])
    bm.faces.new(loops[-1])
    return bm


def penetrator(parent, at, k=1.0):
    """A long bomb with a drill for a nose, standing along +y."""
    at = at @ Matrix.Scale(k, 4)
    add(lathe([(-0.06, 0.060), (0.0, 0.105), (0.36, 0.110), (0.38, 0.150), (0.42, 0.158), (0.44, 0.140)], 20), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.10, 0.114), (0.15, 0.114)], 20), "copper", parent, smooth="round", matrix=at)
    add(lathe([(0.43, 0.138), (0.80, 0.012)], 18), "dark", parent, smooth="round", matrix=at)
    add(thread(0.455, 0.775, 0.130, 0.020, 3.6, 0.034, 0.034), "yellow", parent, matrix=at)


def bunker_buster(head, barrels):
    """A penetrator as tall as the tower, with a drill for a nose, on an open launcher; two more stand ready."""
    at = tilt(-14) @ move(0, -0.13, 0)
    penetrator(loaded(0, at @ move(0, 0.10, 0), 0.93, barrels, "end_0_1_"), move(), 1.16)
    feed(0.93, 0, barrels, "end_0_1_")
    add(lathe([(0.120, 0.150), (0.124, 0.150)], 24), "black", barrels, matrix=at)
    add(lathe([(-0.10, 0.10), (-0.06, 0.18), (0.10, 0.195), (0.12, 0.175)], 28), "dark", barrels, smooth="round", matrix=at)
    for a in (45, 135, 225, 315):  # rails
        add(profile([(0.02, 0.150), (0.46, 0.150), (0.54, 0.185), (0.50, 0.235), (0.06, 0.235), (0.02, 0.20)], 0.062), "pale", barrels, bevel=0.008, matrix=at @ roll(a))
    ring = at @ tilt(-90)
    add(band(0.222, 0.180, 0.25, 0.31, 28), "hull", barrels, bevel=0.006, matrix=ring)
    add(band(0.227, 0.215, 0.27, 0.29, 28), "cyan", barrels, matrix=ring)
    for x in (-1, 1):
        add(rings([(0.0, 0.105), (0.10, 0.105), (0.12, 0.090)], 12), "dark", head, bevel=0.005, matrix=move(x * 0.255, -0.265, 0.03))
        penetrator(head, move(x * 0.255, -0.265, 0.09) @ tilt(90), 0.60)


def carpet(head, barrels, upright):
    """Two long rows of tubes, one behind the other, each aimed a little further than the last."""
    side = [(-0.47, 0.05), (-0.40, 0.02), (0.38, 0.02), (0.47, 0.07), (0.44, 0.13), (-0.38, 0.24), (-0.47, 0.22)]
    for x in (-1, 1):
        add(profile(side, 0.050), "pale", head, bevel=0.008, matrix=move(x * 0.245))
        add(profile([(-0.40, 0.135), (0.36, 0.070), (0.36, 0.090), (-0.40, 0.160)], 0.058), "cyan", head, matrix=move(x * 0.245))
    add(profile([(-0.45, 0.04), (0.43, 0.04), (0.43, 0.09), (-0.45, 0.17)], 0.45), "dark", head, bevel=0.006)
    for row in range(4):
        for i, x in enumerate((-0.118, 0.118)):
            at = upright @ move(x, 0.250 - row * 0.195, -0.115 + row * 0.028) @ tilt(46 + row * 12)
            add(lathe([(-0.02, 0.080), (0.02, 0.100), (0.13, 0.100), (0.14, 0.088)], 16), "dark", barrels, smooth="round", matrix=at)
            add(lathe([(0.13, 0.086), (0.27, 0.086), (0.28, 0.104), (0.335, 0.106), (0.335, 0.080), (0.28, 0.078)], 18), "pale", barrels, smooth="round", matrix=at)
            add(lathe([(0.175, 0.0885), (0.200, 0.0885)], 18), "cyan", barrels, smooth="round", matrix=at)
            add(lathe([(0.29, 0.077), (0.318, 0.079)], 18), "black", barrels, smooth="round", matrix=at)
            bomb(loaded(row * 2 + i, at @ move(0, 0.165, 0), 0.24, barrels, "end_1_0_"), 0.24)
    feed(0.13, 0, barrels, "end_1_0_")


def horned(parent, at, r):
    """A mine as large as a shell: a black ball with red horns all over it, and a lit seam."""
    add(ball(r, detail=(16, 10)), "iron", parent, smooth=True, matrix=at)
    add(rings([(-0.13 * r, r * 1.025), (0.13 * r, r * 1.025)], 16), "cyan", parent, smooth="round", matrix=at)
    for high, n, start in ((90, 1, 0), (38, 5, 0), (-14, 5, 36)):
        for turn in around(n, start):
            horn = at @ turn @ tilt(high)
            add(lathe([(r * 0.92, r * 0.30), (r * 1.12, r * 0.25)], 7), "steel", parent, smooth="round", matrix=horn)
            add(lathe([(r * 1.10, r * 0.23), (r * 1.48, r * 0.07)], 7), "red", parent, smooth="round", matrix=horn)


def sleepers(head, barrels, upright):
    """A wide tube with a horned mine in its mouth, and four more waiting round it."""
    for i, turn in enumerate(around(4, 45)):
        at = turn @ move(0, 0.300, 0.05)
        add(rings([(0.0, 0.095), (0.05, 0.120), (0.085, 0.128), (0.085, 0.105)], 14), "pale", head, smooth="round", matrix=at)
        add(rings([(0.085, 0.100), (0.088, 0.100)], 14), "black", head, matrix=at)
        horned(loaded(i + 1, at @ tilt(90), 0.30, head, "end_1_1_"), tilt(-90) @ move(0, 0, 0.150), 0.118)
    # (wide enough for the next one to come up in it)
    add(rings([(-0.20, 0.16), (-0.08, 0.185), (0.12, 0.17)], 20), "dark", barrels, smooth="round", matrix=upright)
    add(rings([(0.12, 0.125), (0.20, 0.180), (0.28, 0.190), (0.28, 0.150), (0.20, 0.12)], 24), "pale", barrels, smooth="round", matrix=upright)
    add(rings([(0.045, 0.186), (0.075, 0.183)], 20), "cyan", barrels, smooth="round", matrix=upright)
    add(rings([(0.200, 0.119), (0.203, 0.119)], 20), "black", barrels, matrix=upright)
    horned(loaded(0, upright @ move(0, 0, 0.145) @ tilt(90), 0.40, barrels, "end_1_1_"), tilt(-90) @ move(0, 0, 0.200), 0.158)
    feed(0.40, 0, barrels, "end_1_1_")


def crag(sections, sides, seed, top=0.0):
    """A rough cone through (z, radius) sections; `top` is how ragged its last edge is."""
    bm = bmesh.new()
    loops = []
    for j, (z, r) in enumerate(sections):
        last = j == len(sections) - 1
        loop = []
        for i in range(sides):
            a = 2 * math.pi * (i + 0.5 * (j % 2)) / sides
            n = noise.noise(Vector((3 * math.cos(a) + seed, 3 * math.sin(a), j * 1.7)))
            loop.append(bm.verts.new((r * (1 + 0.16 * n) * math.cos(a), r * (1 + 0.16 * n) * math.sin(a), z + (top * (0.5 * (-1) ** i + 1.2 * n) if last else 0))))
        loops.append(loop)
    for j, (a, b) in enumerate(zip(loops, loops[1:])):
        for i in range(sides):
            k = (i + 1) % sides
            if j % 2:
                bm.faces.new((a[i], a[k], b[k]))
                bm.faces.new((a[i], b[k], b[i]))
            else:
                bm.faces.new((a[i], a[k], b[i]))
                bm.faces.new((a[k], b[k], b[i]))
    bm.faces.new(reversed(loops[0]))
    bm.faces.new(loops[-1])
    return bm


def eruption(head, barrels, upright):
    """A volcano in a steel basin: a lake of lava in its top, and one all round its foot."""
    add(band(0.475, 0.415, 0.0, 0.115, 12, math.pi / 12), "pale", head, bevel=0.012)
    add(rings([(0.02, 0.42), (0.075, 0.42)], 24), "lava", head)
    for turn in around(6, 30):
        add(box((0.12, 0.080, 0.14), (0, 0.440, 0.065)), "dark", head, bevel=0.010, matrix=turn)
        add(box((0.070, 0.030, 0.010), (0, 0.440, 0.138)), "cyan", head, matrix=turn)
    add(crag([(-0.14, 0.365), (-0.05, 0.325), (0.06, 0.285), (0.17, 0.262)], 16, 4.2), "basalt", barrels, matrix=upright)
    # rocks stand on its rim, and where there are none it runs over
    streams = ((25, 0.13), (118, 0.09), (190, 0.14), (285, 0.11))
    for i, (a, k) in enumerate(((-32, 1.25), (-5, 0.7), (58, 1.0), (84, 1.45), (150, 1.35), (222, 0.8), (248, 1.5), (318, 0.9))):
        add(crag([(-0.13, 0.090 * k**0.4), (0.0, 0.080 * k**0.5), (0.10 * k, 0.030)], 6, i * 2.3), "basalt", barrels, matrix=upright @ spin_z(a) @ move(0, 0.268, 0.165) @ tilt(6))
    add(rings([(0.16, 0.245), (0.205, 0.235)], 24), "lava", barrels, matrix=upright)
    add(rings([(0.200, 0.150), (0.212, 0.140)], 14), "amber", barrels, matrix=upright)
    for a, wide in streams:  # down to the lake below
        add(profile([(0.18, 0.18), (0.20, 0.228), (0.275, 0.218), (0.315, 0.06), (0.350, -0.03), (0.400, -0.070), (0.400, -0.095), (0.25, -0.095)], wide, lambda y, z: 1.0 if z > 0 else 1.5), "lava", barrels, matrix=upright @ spin_z(a))
        add(profile([(0.14, 0.20), (0.14, 0.236), (0.281, 0.225), (0.322, 0.06), (0.356, -0.03), (0.30, -0.03)], wide * 0.42), "amber", barrels, matrix=upright @ spin_z(a))
    # the fountain
    for x, y, high, r in ((0.0, 0.0, 0.36, 0.080), (0.075, 0.035, 0.23, 0.050), (-0.070, 0.045, 0.27, 0.052), (0.01, -0.080, 0.20, 0.050)):
        add(crystal(r, 0.02, high, 7), "gold" if high > 0.3 else "flame", barrels, smooth=True, matrix=upright @ move(x, y, 0.20) @ roll(x * 160) @ tilt(-y * 160))
    for x, y, z, r in ((0.13, 0.06, 0.46, 0.030), (-0.12, 0.09, 0.50, 0.026), (0.05, -0.12, 0.44, 0.024), (-0.09, -0.07, 0.40, 0.020)):
        add(ball(r, (x, y, z), (8, 6)), "amber", barrels, smooth=True, matrix=upright)
    pivot("end_2_0_muzzle_0", upright @ Vector((0, 0, 0.45)), barrels)


if __name__ == "__main__":
    make("mortar", build, height=0.32, distance=2.3, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.07, 0, 0)})
