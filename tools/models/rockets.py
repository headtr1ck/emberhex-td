"""The rocket launcher: an open box of white rockets with red tips, aimed at the sky.

A box of four, a broad one of eight, then two boxes with a dish between them; at last a fan of six
large rockets, a single huge one, or two round pods of burning ones round a fuel tank.
The fan ends as a crown of twelve small ones that point everywhere (Hornets) or a turning barrel between
two drums (Barrage), the huge one as a fat bomb (Cataclysm) or a lance in a sight (Headhunter), and the
pods as one great pot of fire with horns (Hellfire).
Every rocket is a piece of its own: it is the one that flies, and another one slides in after it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


STUFF["blaze"] = ((1.0, 0.13, 0.004), 0.0, 0.4, 0.5)
STUFF["sight"] = ((1.0, 0.012, 0.030), 0.0, 0.3, 0.9)
STUFF["fuse"] = ((1.0, 0.60, 0.02), 0.1, 0.4, 0.12)


def path(p, parent=None):
    """The parent of what a machine only has at level 4 in path p: an ending puts something else there."""
    return pivot(f"{parent.name}_path_{p}" if parent else f"path_{p}", (0, 0, 0), parent)


def end(p, e, parent=None):
    """The parent of what a machine only has at level 5, in ending e of path p."""
    return pivot(f"{parent.name}_end_{p}_{e}" if parent else f"end_{p}_{e}", (0, 0, 0), parent)


def missile(parent, at, r=0.040, long=0.42, sides=16):
    """A rocket along +y: engine bell, fins, white body with a dark band, red nose."""
    add(lathe([(-0.022, r * 0.75), (0.0, r * 0.5), (0.004, r)], sides), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.0, r), (long * 0.66, r)], sides), "pale", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.58, r * 1.03), (long * 0.62, r * 1.03)], sides), "black", parent, smooth="round", matrix=at)
    add(lathe([(long * 0.66, r * 1.01), (long * 0.80, r * 0.92), (long * 0.92, r * 0.58), (long * 0.985, r * 0.20), (long, r * 0.04)], sides), "red", parent, smooth="round", matrix=at)
    for k in range(4):
        add(plate([(r * 0.9, 0.0), (r * 1.75, -0.012), (r * 1.75, 0.035), (r * 0.9, 0.085)], 0.007), "red", parent, matrix=at @ roll(45 + 90 * k) @ move(0, 0, -0.0035))


def rack(parent, at, across, up, order, step="", r=0.043, long=0.44, gap=0.103):
    """An open box: floor, walls, a frame in front that the tips look out of. `order` gives the number of the
    rocket in each column, from the top down."""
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
    # the breech behind it, which new ones come out of: each has a dark mouth there
    add(box((w + 0.050, 0.125, h + 0.050), (0, -0.0745, 0)), "hull", parent, bevel=0.012, matrix=at)
    add(box((w + 0.060, 0.026, h + 0.060), (0, -0.030, 0)), "dark", parent, bevel=0.005, matrix=at)
    add(box((w + 0.060, 0.022, h + 0.060), (0, -0.118, 0)), "dark", parent, bevel=0.005, matrix=at)
    add(box((w * 0.7, 0.020, 0.008), (0, -0.074, h / 2 + 0.026)), "cyan", parent, matrix=at)
    for i in range(across):
        for j in range(up):
            place = at @ move((i - (across - 1) / 2) * gap, -0.01, ((up - 1) / 2 - j) * gap)
            hole(parent, place @ move(0, -0.007, 0), 0.040)
            missile(loaded(order[i][j], place, long, parent, step), move(), r * 0.93, long)


def burning(parent, long, r=0.036):
    """A rocket along +y that is full of fire: only its head looks out of the pod."""
    add(lathe([(-0.012, r * 0.75), (0.0, r * 0.5), (0.004, r)], 12), "dark", parent, smooth="round")
    add(lathe([(0.0, r), (long * 0.42, r)], 12), "fuel", parent, smooth="round")
    add(lathe([(long * 0.42, r), (long - 0.110, r), (long - 0.060, r * 0.8), (long - 0.025, r * 0.39)], 12), "blaze", parent, smooth="round")
    add(lathe([(long - 0.030, r * 0.45), (long, r * 0.08)], 12), "amber", parent, smooth="round")
    for k in range(4):
        add(plate([(r * 0.9, 0.0), (r * 1.6, -0.010), (r * 1.6, 0.030), (r * 0.9, 0.070)], 0.007), "dark", parent, matrix=roll(45 + 90 * k) @ move(0, 0, -0.0035))


def hole(parent, at, r, sides=12):
    """The mouth of a tube, seen when no rocket is in it."""
    add(lathe([(-0.004, r * 1.22), (0.006, r * 1.22)], sides), "dark", parent, matrix=at)
    add(lathe([(0.006, r * 1.05), (0.0065, r * 1.05)], sides), "black", parent, matrix=at)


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
    rack(on, move(0, -0.13, 0.045), 2, 2, ((0, 3), (2, 1)))
    feed(0.47, 0, on)

    # ── level 2: a box twice as broad, raised on a stand ──
    on = grown(2, until(3, head))
    arms(on, 0.252, 1.25)
    add(box((0.54, 0.20, 0.030), (0, -0.03, 0.030)), "hull", on, bevel=0.007)
    on = grown(2, until(3, barrels))
    at = higher(0, 0.045) @ move(0, -0.14, 0.045)
    rack(on, at, 4, 2, ((0, 5), (6, 3), (2, 7), (4, 1)), "level_2_")
    feed(0.47, 0, on, "level_2_")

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
        side = int(x > 0)  # (from one box and from the other in turn)
        rack(on, at, 2, 3, ((side, 6 + side, 8 + side), (4 + side, 2 + side, 10 + side)), "level_3_")
    feed(0.47, 0, on, "level_3_")

    # ── form 0, Salvo: six large rockets side by side, spread like a fan ──
    on = path(0, head)
    arms(on, 0.110, 0.75)
    add(box((0.30, 0.16, 0.030), (0, -0.03, 0.030)), "hull", on, bevel=0.007)
    on = path(0, barrels)
    middle = higher(0, 0.03) @ move(0, -0.40, 0.0)
    fan = lambda r, a: (r * math.sin(math.radians(a)), r * math.cos(math.radians(a)))
    add(plate([fan(0.60, a) for a in range(-48, 49, 12)] + [fan(0.27, a) for a in range(48, -49, -16)], 0.026), "pale", on, bevel=0.007, matrix=middle @ move(0, 0, -0.030))
    add(plate([fan(0.585, a) for a in range(-46, 47, 4)] + [fan(0.565, a) for a in range(46, -47, -4)], 0.012), "cyan", on, matrix=middle)
    for i, a in enumerate((-40, -24, -8, 8, 24, 40)):
        at = middle @ spin_z(-a) @ move(0, 0.285, 0.062)
        missile(loaded(i, at, 0.54, on, "form_0_"), move(), 0.050, 0.54)
    for a in (-48, -32, -16, 0, 16, 32, 48):  # walls between them
        add(box((0.014, 0.27, 0.075), (0, 0.425, 0.030)), "hull", on, bevel=0.004, matrix=middle @ spin_z(-a))
    add(plate([fan(0.30, a) for a in range(-50, 51, 10)] + [fan(0.235, a) for a in range(50, -51, -10)], 0.150), "dark", on, bevel=0.007, matrix=middle @ move(0, 0, -0.020))
    # the drum they are fed from
    add(rings([(-0.020, 0.238), (0.140, 0.238), (0.152, 0.215)], 28), "hull", on, smooth="round", matrix=middle)
    add(rings([(0.150, 0.150), (0.170, 0.135)], 20), "dark", on, smooth="round", matrix=middle)
    add(torus(0.172, 0.008, 28, 6), "cyan", on, smooth=True, matrix=middle @ move(0, 0, 0.152))
    feed(0.50, 0, on, "form_0_")

    # ── form 1, Warhead: a single huge rocket with a charged head, on a cradle ──
    on = path(1, head)
    for x in (-1, 1):
        add(profile([(-0.20, 0.02), (0.17, 0.02), (0.20, 0.10), (0.16, 0.34), (0.10, 0.34), (0.02, 0.17), (-0.18, 0.12)], 0.040), "pale", on, bevel=0.008, matrix=move(x * 0.185))
        add(box((0.010, 0.12, 0.024), (x * 0.207, 0.03, 0.085)), "violet", on)
        add(between((x * 0.29, -0.06, 0.0), (x * 0.29, -0.06, 0.15), 0.050, 0.042, 14), "dark", on, smooth="round")
        for z in (0.055, 0.095, 0.135):
            add(torus(0.050, 0.009, 18, 6), "violet", on, smooth=True, matrix=move(x * 0.29, -0.06, z))
        add(ball(0.048, (x * 0.29, -0.06, 0.190), (14, 8)), "spark", on, smooth=True)
    on = path(1, barrels)
    at = tilt(8) @ move(0, -0.33, 0.105)
    warhead(loaded(0, at, 0.99, on, "form_1_"), move())
    feed(1.07, 0, on, "form_1_")
    # the breech it comes out of, wide enough for its fins
    add(box((0.345, 0.130, 0.345), (0, -0.125, 0)), "pale", on, bevel=0.020, matrix=at)
    add(box((0.362, 0.034, 0.362), (0, -0.080, 0)), "dark", on, bevel=0.010, matrix=at)
    add(box((0.318, 0.006, 0.318), (0, -0.0625, 0)), "black", on, matrix=at)
    add(torus(0.120, 0.010, 24, 6), "violet", on, smooth=True, matrix=at @ move(0, -0.192, 0) @ tilt(90))
    add(box((0.20, 0.030, 0.010), (0, -0.135, 0.174)), "violet", on, matrix=at)
    for x in (-1, 1):
        add(box((0.030, 0.58, 0.040), (x * 0.090, 0.36, -0.105)), "hull", on, bevel=0.006, matrix=at)
    for y in (0.17, 0.52):
        add(torus(0.128, 0.017, 24, 6, 200, 170), "dark", on, smooth=True, matrix=at @ move(0, y, 0) @ tilt(90))

    # ── form 2, Firestorm: two round pods of burning rockets, a fuel tank between them ──
    on = path(2, head)
    add(profile([(-0.15, 0.02), (0.11, 0.02), (0.05, 0.20), (-0.11, 0.20)], 0.15), "hull", on, bevel=0.010)
    on = path(2, barrels)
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
            place = at @ (move() if k == 6 else roll(60 * k + 30) @ move(0, 0, 0.098))
            hole(on, place @ move(0, 0.402, 0), 0.036)
            burning(loaded(2 * k + i, place @ move(0, 0.17, 0), 0.38, on, "form_2_"), 0.38)
    feed(0.17, 0, on, "form_2_")

    hornets(head)
    barrage(head, barrels)
    cataclysm(head, barrels)
    headhunter(head, barrels)
    hellfire(head, barrels, higher)


def hornets(head):
    """Salvo, its end: twelve small rockets in cells of a comb, each looking somewhere else."""
    on = end(0, 0, head)
    add(rings([(0.02, 0.170), (0.07, 0.150), (0.13, 0.115), (0.20, 0.115)], 28), "hull", on, smooth="round")
    add(rings([(0.075, 0.156), (0.095, 0.147)], 28), "cyan", on, smooth="round")
    add(ball(0.165, (0, 0, 0.235), (18, 12)), "dark", on, smooth=True)
    n = 0
    for count, start, up in ((8, 22.5, 17), (4, 0, 58)):
        for turn in around(count, start):
            place, k = move(0, 0, 0.250) @ turn @ tilt(up), Matrix.Scale(1.13, 4)
            at = place @ k
            add(lathe([(0.09, 0.060), (0.205, 0.060), (0.205, 0.048), (0.18, 0.046)], 6), "hull", on, matrix=at @ roll(30))
            add(lathe([(0.180, 0.0625), (0.198, 0.0625), (0.198, 0.055), (0.180, 0.055)], 6), "cyan", on, matrix=at @ roll(30))
            add(lathe([(0.180, 0.046), (0.182, 0.046)], 6), "black", on, matrix=at @ roll(30))
            hornet(loaded((n * 5) % 12, place @ move(0, 0.21, 0), 0.29, on, "end_0_0_"), k @ move(0, -0.186, 0))
            n += 1
    feed(0.28, 0, on, "end_0_0_")


def hornet(parent, at):
    """A small rocket, striped like the insect."""
    r, a, b = 0.036, 0.17, 0.43
    add(lathe([(a + 0.018, r * 0.75), (a + 0.036, r * 0.5), (a + 0.045, r)], 12), "dark", parent, smooth="round", matrix=at)
    for k in range(4):
        y = a + 0.045 + k * 0.036
        add(lathe([(y, r), (y + 0.036, r)], 12), "black" if k % 2 else "fuse", parent, smooth="round", matrix=at)
    add(lathe([(b - 0.082, r), (b - 0.070, r * 1.12), (b - 0.045, r * 0.98), (b - 0.015, r * 0.45), (b + 0.015, 0.002)], 12), "red", parent, smooth="round", matrix=at)
    for k in range(4):
        add(plate([(r * 0.9, 0.235), (r * 2.0, 0.232), (r * 1.7, 0.262), (r * 0.9, 0.300)], 0.007), "pale", parent, matrix=at @ roll(45 + 90 * k))


def barrage(head, barrels):
    """Salvo, its other end: a barrel of six tubes that turns while it fires, between two drums full of rockets."""
    on = end(0, 1, head)
    for s in (-1, 1):
        add(profile([(-0.16, 0.02), (0.11, 0.02), (0.05, 0.20), (-0.02, 0.27), (-0.10, 0.27), (-0.15, 0.17)], 0.040), "hull", on, bevel=0.007, matrix=move(s * 0.155))
        add(box((0.010, 0.10, 0.024), (s * 0.178, -0.02, 0.09)), "cyan", on)
    on = end(0, 1, barrels)
    axis = 0.060
    # the motor behind and the housing it turns in
    add(lathe([(-0.275, 0.070), (-0.265, 0.105), (-0.20, 0.130), (-0.19, 0.155), (-0.03, 0.155), (-0.015, 0.140)], 26), "hull", on, smooth="round", matrix=move(0, 0, axis))
    add(lathe([(-0.165, 0.160), (-0.140, 0.160)], 26), "yellow", on, smooth="round", matrix=move(0, 0, axis))
    add(lathe([(-0.085, 0.160), (-0.060, 0.160)], 26), "yellow", on, smooth="round", matrix=move(0, 0, axis))
    face = pivot("end_0_1_face", (0, 0, axis), on)
    face.rotation_euler = (-math.pi / 2, 0, 0)
    turning = pivot("end_0_1_spin", (0, 0, 0), face)
    add(rings([(-0.02, 0.040), (0.44, 0.040)], 14), "dark", turning, smooth="round")
    for z, thick in ((0.10, 0.030), (0.40, 0.045)):
        add(rings([(z, 0.142), (z + thick, 0.142)], 26), "dark", turning, smooth="round")
    for i, turn in enumerate(around(6)):
        at = turn @ move(0, 0.093, 0)
        add(rings([(-0.02, 0.043), (0.50, 0.043), (0.50, 0.050), (0.54, 0.050), (0.54, 0.038), (0.45, 0.036)], 14), "pale", turning, smooth="round", matrix=at)
        add(rings([(0.45, 0.0365), (0.452, 0.0365)], 14), "black", turning, matrix=at)
        # (the one on top is the first, and the next comes up as the barrel turns)
        slug(loaded((i + 3) % 6, at @ move(0, 0, 0.16) @ tilt(90), 0.445, turning, "end_0_1_"), 0.445)
    feed(0.22, 0, on, "end_0_1_")
    # the drums: rockets stand in a ring in each, and are fed in from the side
    for s in (-1, 1):
        drum = move(s * 0.330, -0.080, -0.015)
        add(rings([(-0.05, 0.150), (-0.035, 0.165), (0.065, 0.165), (0.080, 0.150)], 28), "hull", on, smooth="round", matrix=drum)
        add(rings([(0.0, 0.170), (0.025, 0.170)], 28), "cyan", on, smooth="round", matrix=drum)
        add(rings([(0.078, 0.140), (0.084, 0.140)], 28), "black", on, matrix=drum)
        for turn in around(8):
            add(rings([(0.08, 0.036), (0.115, 0.036), (0.150, 0.022), (0.175, 0.003)], 10), "red", on, smooth="round", matrix=drum @ turn @ move(0, 0.098, 0))
        add(rings([(0.08, 0.050), (0.120, 0.050), (0.130, 0.040)], 16), "yellow", on, smooth="round", matrix=drum)
        add(box((0.14, 0.125, 0.095), (s * 0.185, -0.085, 0.035)), "dark", on, bevel=0.010)
        stripes(on, 0.115, 0.050, move(s * 0.185, -0.085, 0.083), 3, 0.005)


def slug(parent, long, r=0.034):
    """A rocket along +y that fits into a barrel: its fins are folded."""
    add(lathe([(-0.015, r * 0.75), (0.0, r * 0.5), (0.004, r)], 12), "dark", parent, smooth="round")
    add(lathe([(0.0, r), (long - 0.095, r)], 12), "pale", parent, smooth="round")
    for y in (0.05, 0.22):
        add(lathe([(y, r * 1.04), (y + 0.045, r * 1.04)], 12), "yellow", parent, smooth="round")
    add(lathe([(long - 0.095, r * 1.04), (long - 0.055, r), (long - 0.020, r * 0.6), (long, r * 0.06)], 12), "red", parent, smooth="round")


def cataclysm(head, barrels):
    """Warhead, its end: a bomb so fat that it hides the carriage, with a skull on it."""
    on = end(1, 0, head)
    for x in (-1, 1):
        add(profile([(-0.22, 0.02), (0.15, 0.02), (0.20, 0.10), (0.20, 0.27), (0.13, 0.33), (0.05, 0.23), (-0.08, 0.13), (-0.20, 0.12)], 0.060), "hull", on, bevel=0.010, matrix=move(x * 0.265))
        add(box((0.010, 0.20, 0.030), (x * 0.297, 0.02, 0.075)), "violet", on)
        add(between((x * 0.355, -0.13, 0.03), (x * 0.300, 0.10, 0.28), 0.030, 0.030, 12), "dark", on, smooth="round")
        add(between((x * 0.325, 0.00, 0.17), (x * 0.285, 0.15, 0.34), 0.018, 0.018, 10), "steel", on, smooth="round")
    add(rings([(0.030, 0.185), (0.036, 0.185)], 24), "black", on)
    add(torus(0.190, 0.012, 24, 6), "violet", on, smooth=True, matrix=move(0, 0, 0.034))
    on = end(1, 0, barrels)
    at = tilt(6) @ move(0, -0.30, 0.165)
    bomb(loaded(0, at, 0.86, on, "end_1_0_"))
    # it comes up out of the carriage, between the arms
    feed(0, 1.0, on, "end_1_0_")


def bomb(parent):
    """As fat as the tower, along +y, with a skull that looks up."""
    r = 0.235
    add(lathe([(-0.06, 0.100), (-0.03, 0.115), (0.02, 0.105), (0.10, 0.150), (0.20, 0.200), (0.30, 0.228), (0.38, r), (0.46, r)], 34), "pale", parent, smooth="round")
    add(lathe([(0.445, r + 0.004), (0.455, r + 0.012), (0.515, r + 0.012), (0.525, r + 0.004)], 34), "dark", parent, smooth="round")
    for k in range(12):
        add(box((0.066, 0.050, 0.010), (0, 0.485, r + 0.009)), "violet" if k % 2 else "yellow", parent, matrix=roll(30 * k))
    add(lathe([(0.515, r), (0.57, 0.228), (0.65, 0.192), (0.715, 0.140), (0.755, 0.082), (0.77, 0.045)], 34), "red", parent, smooth="round")
    add(lathe([(0.765, 0.050), (0.80, 0.050), (0.81, 0.030), (0.85, 0.022), (0.86, 0.010)], 16), "yellow", parent, smooth="round")
    # a tail in a square box
    for k in range(4):
        add(plate([(0.07, -0.13), (0.245, -0.13), (0.245, 0.03), (0.150, 0.15), (0.10, 0.11)], 0.018), "red", parent, bevel=0.003, matrix=roll(45 + 90 * k) @ move(0, 0, -0.009))
        add(box((0.345, 0.095, 0.018), (0, -0.080, 0.172)), "red", parent, bevel=0.004, matrix=roll(90 * k))
    add(lathe([(0.115, 0.163), (0.140, 0.176)], 30), "dark", parent, smooth="round")
    skull(parent, "black", "pale", move(0, 0.315, r - 0.012) @ tilt(6), 0.215)


def headhunter(head, barrels):
    """Warhead, its other end: a long thin lance with a barbed head, lying in a sight as wide as the tower."""
    on = end(1, 1, head)
    for x in (-1, 1):
        add(profile([(-0.17, 0.02), (0.12, 0.02), (0.06, 0.20), (-0.02, 0.25), (-0.12, 0.16)], 0.036), "pale", on, bevel=0.007, matrix=move(x * 0.095))
        add(between((x * 0.13, 0.12, 0.03), (x * 0.13, 0.12, 0.23), 0.020, 0.016, 12), "dark", on, smooth="round")
    on = end(1, 1, barrels)
    # the rail
    add(box((0.075, 0.80, 0.045), (0, 0.03, -0.030)), "hull", on, bevel=0.008)
    for y in (-0.30, -0.12, 0.08, 0.28):
        add(box((0.125, 0.040, 0.060), (0, y, -0.030)), "dark", on, bevel=0.006)
    # the sight
    centre, big = 0.12, 0.315
    add(torus(big, 0.030, 44, 8), "dark", on, smooth=True, matrix=move(0, centre, -0.005))
    add(torus(big, 0.017, 44, 8), "sight", on, smooth=True, matrix=move(0, centre, 0.020))
    for a in (90, -90):
        add(profile([(0.10, -0.016), (big + 0.09, -0.016), (big + 0.09, 0.022), (0.10, 0.010)], 0.040), "dark", on, bevel=0.005, matrix=move(0, centre) @ spin_z(a))
        add(box((0.018, 0.27, 0.012), (0, 0.255, 0.026)), "sight", on, matrix=move(0, centre) @ spin_z(a))
    for a in (45, 135, 225, 315):
        add(box((0.060, 0.070, 0.055), (0, big, 0.0)), "hull", on, bevel=0.008, matrix=move(0, centre) @ spin_z(a))
    at = move(0, -0.42, 0.062)
    lance(loaded(0, at, 1.16, on, "end_1_1_"))
    feed(1.27, 0, on, "end_1_1_")
    # the breech it comes out of, as wide as its fins
    add(lathe([(-0.190, 0.120), (-0.180, 0.165), (-0.160, 0.190), (-0.095, 0.190)], 32), "pale", on, smooth="round", matrix=at)
    add(lathe([(-0.125, 0.198), (-0.092, 0.198), (-0.092, 0.180)], 32), "dark", on, smooth="round", matrix=at)
    add(lathe([(-0.0945, 0.182), (-0.0940, 0.182)], 32), "black", on, matrix=at)
    add(torus(0.196, 0.008, 32, 6), "sight", on, smooth=True, matrix=at @ move(0, -0.145, 0) @ tilt(90))


def lance(parent):
    """Long and thin along +y, with a barbed head."""
    r = 0.050
    add(lathe([(-0.05, r * 1.25), (-0.01, r * 0.8), (0.0, r)], 18), "dark", parent, smooth="round")
    add(lathe([(0.0, r), (0.90, r * 0.88)], 18), "pale", parent, smooth="round")
    for y in (0.24, 0.50, 0.76):
        add(lathe([(y, r * 1.12), (y + 0.035, r * 1.12)], 18), "black", parent, smooth="round")
    add(lathe([(0.80, r * 1.02), (0.83, r * 1.25), (0.88, r * 1.25), (0.90, r * 1.0)], 18), "violet", parent, smooth="round")
    add(lathe([(0.89, r * 1.0), (0.97, r * 0.95), (1.08, r * 0.45), (1.16, 0.002)], 16), "red", parent, smooth="round")
    for k in range(4):
        way = roll(90 * k)
        add(plate([(0.02, 1.155), (0.075, 1.02), (0.125, 0.885), (0.045, 0.930), (0.02, 0.93)], 0.018), "red", parent, bevel=0.003, matrix=way @ move(0, 0, -0.009))
        add(plate([(r * 0.9, -0.05), (0.180, -0.11), (0.180, -0.01), (r * 0.9, 0.17)], 0.014), "red", parent, bevel=0.003, matrix=way @ move(0, 0, -0.007))


def hellfire(head, barrels, higher):
    """Firestorm, its end: one great pot full of burning rockets, with horns, fed from a tank on each side."""
    on = end(2, 0, head)
    add(profile([(-0.18, 0.02), (0.13, 0.02), (0.08, 0.16), (-0.13, 0.16)], 0.36), "hull", on, bevel=0.012)
    on = end(2, 0, barrels)
    at = higher(0, 0.05) @ move(0, -0.215, 0.080)
    r = 0.262
    add(lathe([(-0.045, 0.13), (-0.01, 0.215), (0.05, r + 0.008), (0.065, r)], 34), "dark", on, smooth="round", matrix=at)
    add(lathe([(0.060, r), (0.34, r), (0.355, r + 0.022), (0.42, r + 0.022), (0.42, r - 0.012), (0.38, r - 0.020)], 34), "fuel", on, smooth="round", matrix=at)
    add(lathe([(0.366, r + 0.027), (0.408, r + 0.027)], 34), "dark", on, smooth="round", matrix=at)
    add(lathe([(0.395, r - 0.014), (0.400, r - 0.014)], 30), "black", on, matrix=at)
    for y in (0.085, 0.310):
        add(lathe([(y, r + 0.007), (y + 0.024, r + 0.007)], 34), "dark", on, smooth="round", matrix=at)
    add(plate(FLAME, 0.034, 0.215), "amber", on, matrix=at @ move(0, 0.210, r - 0.022))
    for a in (-62, -38, 38, 62):  # heat shows through its slots
        add(box((0.034, 0.150, 0.012), (0, 0.210, r)), "blaze", on, matrix=at @ roll(a))
    n = 0
    for count, far, more in ((1, 0, 0.04), (6, 0.098, 0.025), (12, 0.193, 0.0)):
        for k in range(count):
            place = at @ roll(360 * k / count + 15) @ move(0, 0, far)
            hole(on, place @ move(0, 0.410, 0), 0.036, 10)
            # (those that go one after the other are far apart)
            burning(loaded(n * 11 % 19, place @ move(0, 0.21 + more, 0), 0.365, on, "end_2_0_"), 0.365)
            n += 1
    feed(0.20, 0, on, "end_2_0_")
    for x in (-1, 1):
        # a horn, and the tank below it
        horn = [at @ Vector(p) for p in ((x * 0.235, 0.20, 0.06), (x * 0.345, 0.24, 0.07), (x * 0.425, 0.36, 0.09), (x * 0.420, 0.50, 0.12), (x * 0.345, 0.64, 0.15))]
        add(cable(horn, [0.070, 0.066, 0.052, 0.034, 0.003], 14, 7), "pale", on, smooth=True)
        add(lathe([(0, 0.02), (0.012, 0.05), (0.05, 0.074), (0.25, 0.074), (0.288, 0.05), (0.30, 0.02)], 18), "pale", on, smooth="round", matrix=at @ move(x * 0.345, -0.05, -0.02))
        for y in (0.02, 0.17):
            add(lathe([(y, 0.080), (y + 0.022, 0.080)], 18), "dark", on, smooth="round", matrix=at @ move(x * 0.345, 0, -0.02))
        add(cable([at @ Vector(p) for p in ((x * 0.345, -0.04, -0.02), (x * 0.33, -0.12, -0.01), (x * 0.20, -0.12, 0.0), (x * 0.12, -0.02, 0.02))], 0.022, 10, 5), "black", on, smooth=True)


if __name__ == "__main__":
    make("rockets", build, height=0.36, distance=2.45, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0)})
