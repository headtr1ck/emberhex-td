"""The rocket launcher: an open box of white rockets with red tips, aimed at the sky.

A box of four, a broad one of eight, then two boxes with a dish between them; at last a fan of six
large rockets, a single huge one, or two round pods of burning ones round a fuel tank."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


STUFF["blaze"] = ((1.0, 0.13, 0.004), 0.0, 0.4, 0.5)


def missile(parent, at, r=0.040, long=0.42, sides=16):
    """A rocket along +y: engine bell, fins, white body with a dark band, red nose."""
    add(lathe([(-0.022, r * 0.75), (0.0, r * 0.5), (0.004, r)], sides), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.0, r), (long * 0.66, r)], sides), "pale", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.58, r * 1.03), (long * 0.62, r * 1.03)], sides), "black", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.66, r * 1.01), (long * 0.80, r * 0.92), (long * 0.92, r * 0.58), (long * 0.985, r * 0.20), (long, r * 0.04)], sides), "red", parent, smooth="round", matrix=at)
    for k in range(4):
        add(plate([(r * 0.9, 0.0), (r * 1.75, -0.012), (r * 1.75, 0.035), (r * 0.9, 0.085)], 0.007), "red", parent, matrix=at @ roll(45 + 90 * k) @ move(0, 0, -0.0035))


def rack(parent, at, across, up, r=0.043, long=0.44, gap=0.103):
    """An open box: floor, walls, a frame in front that the tips look out of, an exhaust block behind."""
    w, h = across * gap + 0.012, up * gap + 0.012
    add(box((w + 0.030, 0.31, 0.022), (0, 0.155, -h / 2 - 0.006)), "hull", parent, bevel=0.005, matrix=at)
    for x in (-1, 1):
        add(profile([(0.0, -h / 2), (0.31, -h / 2), (0.31, h / 2), (0.25, h / 2), (0.21, h * 0.12), (0.09, h * 0.12), (0.05, h / 2), (0.0, h / 2)], 0.020), "hull", parent, bevel=0.005, matrix=at @ move(x * (w / 2 + 0.006)))
    for y, stuff in ((0.012, "dark"), (0.290, "hull")):  # frames
        for x in (-1, 1):
            add(box((0.030, 0.040, h + 0.034), (x * (w / 2 + 0.006), y, 0)), stuff, parent, bevel=0.005, matrix=at)
            add(box((w + 0.030, 0.040, 0.020), (0, y, x * (h / 2 + 0.006))), stuff, parent, bevel=0.005, matrix=at)
        for i in range(1, across):
            add(box((0.012, 0.034, h), ((i - across / 2) * gap, y, 0)), stuff, parent, matrix=at)
        for i in range(1, up):
            add(box((w, 0.034, 0.012), (0, y, (i - up / 2) * gap)), stuff, parent, matrix=at)
    stripes(parent, w + 0.02, 0.028, at @ move(0, 0.290, h / 2 + 0.0165), 4, 0.004)
    for i in range(across):
        for j in range(up):
            missile(parent, at @ move((i - (across - 1) / 2) * gap, -0.01, (j - (up - 1) / 2) * gap), r * 0.93, long)


def arms(parent, x, k=1.0):
    """What carries a box: an arm on each side, and two rams in front."""
    for s in (-1, 1):
        add(profile([(y, 0.02 + (z - 0.02) * k) for y, z in ((-0.15, 0.02), (0.09, 0.02), (0.05, 0.16), (-0.01, 0.235), (-0.09, 0.235), (-0.13, 0.15))], 0.036), "hull", parent, bevel=0.007, matrix=move(s * x))
        axle = move(s * (x + 0.016), -0.05, 0.02 + 0.155 * k) @ roll(90 * s)
        add(rings([(0, 0.044), (0.012, 0.044), (0.018, 0.036)], 18), "dark", parent, smooth="round", matrix=axle)
        add(rings([(0.015, 0.018), (0.022, 0.018)], 8), "cyan", parent, matrix=axle)
        add(between((s * x * 0.5, 0.13, 0.03), (s * x * 0.5, 0.105, 0.16 * k), 0.018, 0.018, 12), "dark", parent, smooth="round")
        add(between((s * x * 0.5, 0.11, 0.13 * k), (s * x * 0.5, 0.09, 0.235 * k), 0.011, 0.011, 10), "steel", parent, smooth="round")


def dish(parent, at):
    """A radar dish that looks along +z."""
    add(rings([(0.0, 0.020), (0.012, 0.070), (0.040, 0.115), (0.046, 0.115), (0.022, 0.066), (0.012, 0.015)], 24), "pale", parent, smooth="round", matrix=at)
    add(rings([(0.012, 0.007), (0.070, 0.006)], 8), "steel", parent, matrix=at)
    add(ball(0.019, (0, 0, 0.078), (10, 6)), "cyan", parent, smooth=True, matrix=at)
    add(torus(0.115, 0.008, 24, 6), "cyan", parent, smooth=True, matrix=at @ move(0, 0, 0.044))


def warhead(parent, at):
    """A rocket as long as the tower is wide; its head is thicker than its body and full of current."""
    add(lathe([(-0.075, 0.105), (-0.02, 0.060), (0.0, 0.060)], 24), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.0, 0.095), (0.02, 0.112), (0.58, 0.112)], 28), "pale", parent, smooth="round", matrix=at)
    for y in (0.10, 0.44):
        add(lathe([(y, 0.115), (y + 0.035, 0.115)], 28), "black", parent, smooth="round", matrix=at)
    add(lathe([(0.58, 0.112), (0.62, 0.138), (0.65, 0.142), (0.66, 0.130)], 28), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.655, 0.132), (0.725, 0.132)], 28), "violet", parent, smooth="round", matrix=at)
    for k in range(8):
        add(box((0.026, 0.080, 0.018), (0, 0.690, 0.134)), "dark", parent, matrix=at @ roll(45 * k))
    add(lathe([(0.72, 0.130), (0.73, 0.144), (0.76, 0.142), (0.85, 0.112), (0.93, 0.062), (0.985, 0.020), (0.99, 0.004)], 28), "red", parent, smooth="round", matrix=at)
    for k in range(4):
        add(plate([(0.10, -0.03), (0.215, -0.065), (0.215, 0.060), (0.10, 0.190)], 0.016), "red", parent, bevel=0.003, matrix=at @ roll(45 + 90 * k) @ move(0, 0, -0.008))
    add(plate(BOLT, 0.010, 0.17), "violet", parent, matrix=at @ move(0, 0.30, 0.108))


def build():
    # ── a broad foot on tracks of steel, like a gun carriage ──
    add(plate([(-0.22, -0.40), (0.22, -0.40), (0.29, -0.25), (0.29, 0.25), (0.22, 0.40), (-0.22, 0.40), (-0.29, 0.25), (-0.29, -0.25)], 0.11), "hull", bevel=0.014)
    for x in (-1, 1):
        add(profile([(-0.29, 0), (0.29, 0), (0.335, 0.045), (0.29, 0.13), (-0.29, 0.13), (-0.335, 0.045)], 0.115), "dark", bevel=0.010, matrix=move(x * 0.335))
        for k in range(7):
            add(box((0.105, 0.040, 0.014), (x * 0.335, -0.255 + k * 0.085, 0.133)), "hull", bevel=0.004)
        add(box((0.012, 0.44, 0.030), (x * 0.396, 0, 0.065)), "cyan")
    for y in (-0.325, 0.325):
        add(box((0.30, 0.012, 0.022), (0, y * 1.235, 0.055)), "cyan")
    vent(move(0, -0.27, 0.113), None, 0.20, 0.09)
    add(rings([(0.10, 0.235), (0.145, 0.215)], 32), "hull", smooth="round")
    bearing(0.145, 0.195, high=0.035)

    head = pivot("head", (0, 0, 0.19))
    add(rings([(0, 0.21), (0.022, 0.21), (0.032, 0.195)], 32), "hull", head, smooth="round")
    barrels = pivot("barrels", (0, -0.05, 0.190), head)
    barrels.rotation_euler = (math.radians(38), 0, 0)

    def higher(y, z):
        """Moves something on the barrels back or up as the world sees it."""
        return tilt(-38) @ move(0, y, z) @ tilt(38)

    # ── level 1: one small box of four ──
    on = until(2, head)
    arms(on, 0.142)
    on = until(2, barrels)
    rack(on, move(0, -0.13, 0.045), 2, 2)
    for i in range(4):
        pivot(f"muzzle_{i}", ((i % 2 - 0.5) * 0.103, 0.30, 0.045 + (0.5 - i // 2) * 0.103), barrels)

    # ── level 2: a box twice as broad, raised on a stand ──
    on = grown(2, until(3, head))
    arms(on, 0.252, 1.25)
    add(box((0.54, 0.20, 0.030), (0, -0.03, 0.030)), "hull", on, bevel=0.007)
    on = grown(2, until(3, barrels))
    at = higher(0, 0.045) @ move(0, -0.14, 0.045)
    rack(on, at, 4, 2)
    for i in range(8):
        pivot(f"level_2_muzzle_{i}", at @ Vector((((i * 3) % 8 % 4 - 1.5) * 0.103, 0.43, (0.5 - i % 2) * 0.103)), on)

    # ── level 3: two tall boxes far apart, and a dish between them that finds the target ──
    on = grown(3, until(4, head))
    add(profile([(-0.15, 0.02), (0.11, 0.02), (0.05, 0.30), (-0.13, 0.30)], 0.13), "hull", on, bevel=0.010)
    add(box((0.012, 0.09, 0.022), (-0.066, -0.03, 0.10)), "cyan", on)
    add(box((0.012, 0.09, 0.022), (0.066, -0.03, 0.10)), "cyan", on)
    add(between((0, -0.06, 0.29), (0, -0.09, 0.44), 0.030, 0.022, 14), "dark", on, smooth="round")
    turning = pivot("level_3_spin", (0, -0.09, 0.44), on)
    dish(turning, tilt(38) @ Matrix.Scale(1.25, 4))
    on = grown(3, until(4, barrels))
    add(between((-0.20, 0, 0.02), (0.20, 0, 0.02), 0.045, 0.045, 16), "dark", on, smooth="round")
    for x in (-1, 1):
        at = higher(0, 0.03) @ move(x * 0.270, -0.15, 0.04)
        rack(on, at, 2, 3)
        for i in range(6):
            pivot(f"level_3_muzzle_{2 * i + (x > 0)}", at @ Vector(((i % 2 - 0.5) * 0.103, 0.43, (1 - i // 2) * 0.103)), on)

    # ── form 0, Salvo: six large rockets side by side, spread like a fan ──
    on = form(0, head)
    arms(on, 0.110, 0.75)
    add(box((0.30, 0.16, 0.030), (0, -0.03, 0.030)), "hull", on, bevel=0.007)
    on = form(0, barrels)
    middle = higher(0, 0.03) @ move(0, -0.40, 0.0)
    fan = lambda r, a: (r * math.sin(math.radians(a)), r * math.cos(math.radians(a)))
    add(plate([fan(0.60, a) for a in range(-48, 49, 12)] + [fan(0.27, a) for a in range(48, -49, -16)], 0.026), "pale", on, bevel=0.007, matrix=middle @ move(0, 0, -0.030))
    add(plate([fan(0.585, a) for a in range(-46, 47, 4)] + [fan(0.565, a) for a in range(46, -47, -4)], 0.012), "cyan", on, matrix=middle)
    for i, a in enumerate((-40, -24, -8, 8, 24, 40)):
        at = middle @ spin_z(-a) @ move(0, 0.285, 0.062)
        missile(on, at, 0.050, 0.54)
        pivot(f"form_0_muzzle_{i}", at @ Vector((0, 0.54, 0)), on)
    for a in (-48, -32, -16, 0, 16, 32, 48):  # walls between them
        add(box((0.014, 0.27, 0.075), (0, 0.425, 0.030)), "hull", on, bevel=0.004, matrix=middle @ spin_z(-a))
    add(plate([fan(0.30, a) for a in range(-50, 51, 10)] + [fan(0.235, a) for a in range(50, -51, -10)], 0.125), "dark", on, bevel=0.007, matrix=middle @ move(0, 0, -0.020))

    # ── form 1, Warhead: a single huge rocket with a charged head, on a cradle ──
    on = form(1, head)
    for x in (-1, 1):
        add(profile([(-0.20, 0.02), (0.17, 0.02), (0.20, 0.10), (0.16, 0.34), (0.10, 0.34), (0.02, 0.17), (-0.18, 0.12)], 0.040), "pale", on, bevel=0.008, matrix=move(x * 0.185))
        add(box((0.010, 0.12, 0.024), (x * 0.207, 0.03, 0.085)), "violet", on)
        add(between((x * 0.29, -0.06, 0.0), (x * 0.29, -0.06, 0.15), 0.050, 0.042, 14), "dark", on, smooth="round")
        for z in (0.055, 0.095, 0.135):
            add(torus(0.050, 0.009, 18, 6), "violet", on, smooth=True, matrix=move(x * 0.29, -0.06, z))
        add(ball(0.048, (x * 0.29, -0.06, 0.190), (14, 8)), "spark", on, smooth=True)
    on = form(1, barrels)
    at = tilt(8) @ move(0, -0.33, 0.105)
    warhead(on, at)
    for x in (-1, 1):
        add(box((0.030, 0.58, 0.040), (x * 0.090, 0.36, -0.105)), "hull", on, bevel=0.006, matrix=at)
    for y in (0.17, 0.52):
        add(torus(0.128, 0.017, 24, 6, 200, 170), "dark", on, smooth=True, matrix=at @ move(0, y, 0) @ tilt(90))
    pivot("form_1_muzzle_0", at @ Vector((0, 1.0, 0)), on)

    # ── form 2, Firestorm: two round pods of burning rockets, a fuel tank between them ──
    on = form(2, head)
    add(profile([(-0.15, 0.02), (0.11, 0.02), (0.05, 0.20), (-0.11, 0.20)], 0.15), "hull", on, bevel=0.010)
    on = form(2, barrels)
    add(between((-0.24, 0.02, 0.03), (0.24, 0.02, 0.03), 0.050, 0.050, 16), "dark", on, smooth="round")
    tank = higher(0, 0.02) @ move(0, -0.26, 0.085)
    r, long = 0.090, 0.44
    add(lathe([(0, r * 0.25), (r * 0.12, r * 0.62), (r * 0.38, r * 0.90), (r * 0.7, r), (long - r * 0.7, r), (long - r * 0.38, r * 0.90), (long - r * 0.12, r * 0.62), (long, r * 0.25)], 24), "fuel", on, smooth="round", matrix=tank)
    for y in (0.075, long - 0.075):
        add(lathe([(y - 0.013, r + 0.008), (y + 0.013, r + 0.008)], 24), "dark", on, smooth="round", matrix=tank)
    add(plate(FLAME, 0.010, 0.165), "amber", on, matrix=tank @ move(0, long / 2, r * 0.95))
    for i, x in enumerate((-1, 1)):
        at = higher(0, 0.03) @ move(x * 0.275, -0.20, 0.03)
        add(lathe([(-0.03, 0.09), (0.0, 0.150), (0.045, 0.165), (0.055, 0.155)], 24), "dark", on, smooth="round", matrix=at)
        add(lathe([(0.055, 0.155), (0.34, 0.155), (0.35, 0.168), (0.40, 0.168), (0.40, 0.150)], 24), "pale", on, smooth="round", matrix=at)
        add(lathe([(0.399, 0.150), (0.402, 0.150)], 24), "black", on, matrix=at)
        for y in (0.12, 0.26):
            add(lathe([(y, 0.1585), (y + 0.022, 0.1585)], 24), "dark", on, smooth="round", matrix=at)
        for a in (-60, -20, 20, 60):  # heat shows through its slots
            add(box((0.026, 0.085, 0.010), (0, 0.201, 0.156)), "blaze", on, matrix=at @ roll(a))
        add(cable([(x * 0.06, -0.20, 0.09), (x * 0.10, -0.31, 0.10), (x * 0.20, -0.33, 0.07), (x * 0.275, -0.23, 0.045)], 0.020, 10, 5), "black", on, smooth=True)
        for k in range(7):
            hole = at @ (move() if k == 6 else roll(60 * k + 30) @ move(0, 0, 0.098))
            add(lathe([(0.38, 0.036), (0.44, 0.036), (0.49, 0.029), (0.525, 0.014)], 12), "blaze", on, smooth="round", matrix=hole)
            add(lathe([(0.52, 0.016), (0.55, 0.003)], 12), "amber", on, smooth="round", matrix=hole)
            pivot(f"form_2_muzzle_{2 * k + i}", hole @ Vector((0, 0.55, 0)), on)


if __name__ == "__main__":
    make("rockets", build, height=0.36, distance=2.45, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0)})
