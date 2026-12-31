"""The flak: long barrels pointing up at the sky, each with a wide muzzle, between drums of shells.

Four short ones, four long ones, then eight and a dish; at last two heavy guns, four barrels that
hold up a net of ice, or two rotary guns that can aim along the ground."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *


STUFF["web"] = ((0.22, 0.62, 1.0), 0.0, 0.3, 0.55)
STUFF["snow"] = ((0.30, 0.70, 1.0), 0.0, 0.35, 0.5)


def gun(parent, at, long=0.50, r=0.021, ring="yellow"):
    """A thin barrel with a spring round it and a cone at its mouth."""
    add(lathe([(-0.10, r * 1.6), (0.10, r * 1.6), (0.12, r * 1.2)], 10), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.10, r), (long - 0.05, r * 0.85)], 8), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.13 + 0.013 * k, r * (1.5 if k % 2 else 0.95)) for k in range(10)], 10), "hull", parent, smooth=True, matrix=at)
    add(lathe([(long - 0.075, r * 0.9), (long - 0.065, r * 1.35), (long, r * 2.1), (long, r * 1.5), (long - 0.045, r * 0.7)], 12), "steel", parent, smooth="round", matrix=at)
    add(band(r * 2.25, r * 1.55, 0, 0.012, 12), ring, parent, smooth="round", matrix=at @ move(0, long - 0.004, 0) @ tilt(-90))
    add(lathe([(long - 0.030, r * 1.05), (long - 0.022, r * 1.05)], 10), "black", parent, matrix=at)


def drum(parent, at, r=0.085, wide=0.07):
    """A round magazine lying on its side along x, with the shells showing."""
    lying = at @ roll(90)
    add(rings([(-wide / 2, r * 0.9), (-wide / 2 + 0.008, r), (-wide / 4, r), (-wide / 4, r * 0.86), (wide / 4, r * 0.86), (wide / 4, r), (wide / 2 - 0.008, r), (wide / 2, r * 0.9)], 24), "dark", parent, smooth="round", matrix=lying)
    for k in range(14):
        a = 2 * math.pi * k / 14
        add(between((-wide * 0.2, r * 0.90 * math.cos(a), r * 0.90 * math.sin(a)), (wide * 0.2, r * 0.90 * math.cos(a), r * 0.90 * math.sin(a)), 0.012, 0.012, 6), "yellow", parent, smooth=True, matrix=at)
    for x in (-1, 1):
        add(rings([(0, r * 0.5), (0.010, r * 0.45)], 8), "hull", parent, matrix=at @ move(x * wide / 2) @ roll(90 * x))


def cheeks(parent, x, stuff="hull", k=1.0):
    """The two walls that carry the guns."""
    for s in (-1, 1):
        add(profile([(y, 0.02 + (z - 0.02) * k) for y, z in ((-0.12, 0.02), (0.13, 0.02), (0.085, 0.12), (0.045, 0.20), (-0.045, 0.20), (-0.09, 0.12))], 0.032), stuff, parent, bevel=0.007, matrix=move(s * x))


def sight(parent, at):
    """Two rings to aim through."""
    for r, thick in ((0.058, 0.005), (0.028, 0.004)):
        add(torus(r, thick, 20, 6), "cyan", parent, smooth=True, matrix=at @ tilt(90))


def dish(parent, at):
    """A radar dish that looks along +z."""
    add(rings([(0.0, 0.020), (0.010, 0.060), (0.032, 0.098), (0.038, 0.098), (0.018, 0.056), (0.010, 0.012)], 22), "pale", parent, smooth="round", matrix=at)
    add(torus(0.098, 0.006, 22, 6), "cyan", parent, smooth=True, matrix=at @ move(0, 0, 0.037))
    add(rings([(0.010, 0.006), (0.055, 0.005)], 8), "steel", parent, matrix=at)
    add(ball(0.015, (0, 0, 0.060), (10, 6)), "cyan", parent, smooth=True, matrix=at)


def boxes(parent):
    """Four boxes of shells on the ring."""
    for turn in around(4, 45):
        add(box((0.17, 0.095, 0.11), (0, 0.335, 0.065)), "hull", parent, bevel=0.009, matrix=turn)
        for k in range(4):
            add(rings([(0.10, 0.015), (0.145, 0.015), (0.170, 0.004)], 10), "yellow", parent, smooth="round", matrix=turn @ move((k - 1.5) * 0.037, 0.335))


def heavy(parent, at):
    """A thick gun with a slotted brake at its mouth."""
    add(box((0.190, 0.30, 0.200), (0, -0.02, 0)), "hull", parent, bevel=0.014, matrix=at)
    add(box((0.110, 0.15, 0.014), (0, -0.05, 0.103)), "yellow", parent, bevel=0.003, matrix=at)
    add(lathe([(0.12, 0.085), (0.24, 0.085), (0.26, 0.066)], 24), "dark", parent, smooth="round", matrix=at)
    add(lathe([(0.25, 0.060), (0.50, 0.054)], 24), "steel", parent, smooth="round", matrix=at)
    add(lathe([(0.32, 0.069), (0.345, 0.069)], 24), "cyan", parent, smooth="round", matrix=at)
    add(lathe([(0.46, 0.056), (0.49, 0.095), (0.52, 0.102), (0.66, 0.102), (0.68, 0.092), (0.68, 0.062), (0.60, 0.060)], 24), "pale", parent, smooth="round", matrix=at)
    add(lathe([(0.60, 0.061), (0.67, 0.0625)], 24), "black", parent, smooth="round", matrix=at)
    add(band(0.104, 0.080, 0, 0.010, 24), "yellow", parent, matrix=at @ move(0, 0.676, 0) @ tilt(-90))
    for a in (0, 90, 180, 270):
        for y in (0.545, 0.600):
            add(box((0.085, 0.028, 0.020), (0, y, 0.097)), "black", parent, matrix=at @ roll(a + 45))


def rotary(parent, at, name):
    """Six barrels round an axle. They hang on a rotor whose vertical lies along them."""
    add(lathe([(-0.16, 0.090), (-0.13, 0.120), (0.10, 0.128), (0.15, 0.128), (0.17, 0.105)], 24), "hull", parent, smooth="round", matrix=at)
    add(lathe([(0.03, 0.1295), (0.065, 0.1305)], 24), "cyan", parent, smooth="round", matrix=at)
    lying = pivot(name.replace("spin", "axle"), (0, 0, 0), parent)  # (the game sets the turn of a rotor anew)
    lying.matrix_local = at @ tilt(-90)
    rotor = pivot(name, (0, 0, 0), lying)
    for turn in around(6):
        add(rings([(0.15, 0.034), (0.70, 0.030)], 12), "steel", rotor, smooth="round", matrix=turn @ move(0, 0.078))
        add(rings([(0.690, 0.021), (0.702, 0.021)], 10), "black", rotor, matrix=turn @ move(0, 0.078))
    for z, r, stuff in ((0.17, 0.122, "dark"), (0.38, 0.118, "dark"), (0.60, 0.124, "yellow")):
        add(rings([(z, r), (z + 0.045, r)], 24), stuff, rotor, smooth="round")
    add(rings([(0.12, 0.040), (0.66, 0.040)], 8), "dark", rotor, smooth="round")


def net(parent, at, far, high):
    """A web of ice hanging between four corners `far` out, its middle lower. Stands along +y."""
    at = at @ tilt(-90)  # now +z is up
    corner = lambda k, a: (k * math.sin(math.radians(a)), k * math.cos(math.radians(a)))
    out = lambda a: far if a % 90 else far * 0.78
    sag = lambda k: high - 0.10 * (1 - k)
    for a in range(0, 360, 45):
        x, y = corner(out(a), a)
        add(between((0, 0, sag(0)), (x, y, sag(1)), 0.010, 0.010, 6), "web", parent, smooth="round", matrix=at)
        for k in (0.36, 0.68, 1.0):
            one, two = corner(out(a) * k, a), corner(out(a + 45) * k, a + 45)
            thick = 0.013 if k == 1.0 else 0.008
            add(between((*one, sag(k)), (*two, sag(k)), thick, thick, 6), "snow" if k == 1.0 else "web", parent, smooth="round", matrix=at)
            add(ball(0.020 if k == 1.0 else 0.014, (*one, sag(k)), (8, 6)), "snow", parent, smooth=True, matrix=at)
    add(crystal(0.050, 0.06, 0.09), "snow", parent, matrix=at @ move(0, 0, sag(0)))


def build():
    # ── an open ring on the ground with a cross in it, as under old anti-aircraft guns ──
    add(band(0.45, 0.375, 0.0, 0.055, 8, math.pi / 8), "hull", bevel=0.008)
    add(band(0.425, 0.400, 0.050, 0.062, 8, math.pi / 8), "cyan")
    for turn in around(4, 0):
        add(profile([(0.0, 0.01), (0.40, 0.01), (0.40, 0.05), (0.17, 0.12), (0.0, 0.12)], 0.095), "hull", bevel=0.007, matrix=turn)
    for turn in around(8, 0):
        add(box((0.115, 0.075, 0.075), (0, 0.418, 0.0375)), "dark", bevel=0.010, matrix=turn)
        add(bolt((0, 0.418, 0.076), (0, 0, 1), 0.014), "steel", matrix=turn)
    add(rings([(0.02, 0.21), (0.11, 0.20), (0.135, 0.175)], 8, math.pi / 8), "dark", bevel=0.006)
    bearing(0.13, 0.165, high=0.030, teeth=18)

    head = pivot("head", (0, 0, 0.17))
    add(rings([(0, 0.185), (0.022, 0.185), (0.032, 0.17)], 32), "hull", head, smooth="round")
    barrels = pivot("barrels", (0, 0.0, 0.160), head)
    barrels.rotation_euler = (math.radians(62), 0, 0)

    # ── levels 1 and 2: a narrow stand with an aiming eye behind ──
    on = until(3, head)
    cheeks(on, 0.095)
    add(box((0.11, 0.09, 0.07), (0, -0.165, 0.065)), "hull", on, bevel=0.010)
    add(box((0.075, 0.012, 0.022), (0, -0.212, 0.070)), "cyan", on)
    early = on = until(3, barrels)
    add(profile([(-0.13, -0.065), (0.09, -0.065), (0.12, -0.04), (0.12, 0.04), (0.09, 0.065), (-0.13, 0.065)], 0.150), "hull", on, bevel=0.009)

    # ── level 1: four short barrels close together, one small drum ──
    on = until(2, barrels)
    for i, (x, z) in enumerate(((-0.045, 0.045), (0.045, 0.045), (-0.045, -0.045), (0.045, -0.045))):
        gun(on, move(x, 0.06, z), 0.36, 0.018)
        pivot(f"muzzle_{i}", (x, 0.42, z), barrels)
    add(between((0, 0, 0), (0.17, 0, 0), 0.030, 0.030, 14), "steel", on, smooth="round")
    drum(on, move(0.165, -0.01, 0.0), 0.080, 0.070)

    # ── level 2: four long barrels wide apart, a drum on each side ──
    on = grown(2, early)
    add(between((-0.20, 0, 0), (0.20, 0, 0), 0.034, 0.034, 16), "steel", on, smooth="round")
    sides = [arm(f"level_2_arm_{i}", move(x), on) for i, x in enumerate((-0.170, 0.170))]  # (they turn inwards, to where both aim)
    for i, z in enumerate((0.065, 0.065, -0.065, -0.065)):
        side = sides[i % 2]
        gun(side, move(0, 0.02, z), 0.56, 0.026)
        pivot(f"level_2_muzzle_{i}", (0, 0.58, z), side)
    for x, side in zip((-1, 1), sides):
        add(box((0.080, 0.16, 0.210), (0, -0.01, 0)), "hull", side, bevel=0.009)
        add(box((0.072, 0.026, 0.190), (0, 0.27, 0)), "dark", side, bevel=0.005)
        drum(side, move(x * 0.095, -0.03, 0.0), 0.115, 0.085)
    sight(on, move(0, 0.20, 0.085))
    add(between((0, 0.10, 0.03), (0, 0.20, 0.030), 0.008, 0.006, 8), "dark", on)

    # ── level 3: eight barrels in two blocks, and a dish that looks for flyers between them ──
    on = grown(3, until(4))
    boxes(on)
    on = grown(3, until(4, head))
    add(profile([(-0.13, 0.02), (0.13, 0.02), (0.07, 0.24), (-0.07, 0.24)], 0.16), "hull", on, bevel=0.010)
    add(between((0, -0.03, 0.22), (0, -0.05, 0.45), 0.030, 0.020, 12), "dark", on, smooth="round")
    add(box((0.075, 0.012, 0.022), (0, -0.118, 0.080)), "cyan", on)
    turning = pivot("level_3_spin", (0, -0.05, 0.46), on)
    dish(turning, tilt(-38) @ Matrix.Scale(1.45, 4))
    on = grown(3, until(4, barrels))
    add(between((-0.30, 0, 0), (0.30, 0, 0), 0.040, 0.040, 16), "steel", on, smooth="round")
    for x in (-1, 1):
        side = arm(f"level_3_arm_{(x + 1) // 2}", move(x * 0.215), on)
        add(box((0.175, 0.20, 0.190), (0, 0.01, 0)), "hull", side, bevel=0.012)
        add(box((0.155, 0.028, 0.170), (0, 0.30, 0)), "dark", side, bevel=0.005)
        add(box((0.120, 0.075, 0.012), (0, 0.0, 0.097)), "yellow", side, bevel=0.003)
        drum(side, move(x * 0.140, -0.02, 0.0), 0.125, 0.085)
        for i, (u, z) in enumerate(((-0.045, 0.050), (0.045, 0.050), (-0.045, -0.050), (0.045, -0.050))):
            gun(side, move(u, 0.05, z), 0.56, 0.024)
            pivot(f"level_3_muzzle_{2 * i + (x > 0)}", (u, 0.61, z), side)

    # ── form 0, Shrapnel: two guns as thick as trees, their shells on the ring ──
    on = form(0)
    for turn in around(4, 45):
        add(box((0.23, 0.115, 0.07), (0, 0.330, 0.065)), "hull", on, bevel=0.009, matrix=turn)
        for x in (-0.055, 0.055):
            add(rings([(0.08, 0.046), (0.165, 0.046), (0.170, 0.050), (0.180, 0.050)], 16), "copper", on, smooth="round", matrix=turn @ move(x, 0.330))
            add(rings([(0.180, 0.046), (0.215, 0.038), (0.255, 0.012)], 16), "yellow", on, smooth="round", matrix=turn @ move(x, 0.330))
    on = form(0, head)
    cheeks(on, 0.265, "pale", 1.1)
    add(box((0.48, 0.20, 0.035), (0, 0, 0.035)), "hull", on, bevel=0.008)
    on = form(0, barrels)
    at = tilt(-4)
    add(between((-0.27, 0, 0), (0.27, 0, 0), 0.050, 0.050, 16), "steel", on, smooth="round", matrix=at)
    for i, x in enumerate((-0.130, 0.130)):
        side = arm(f"form_0_arm_{i}", at @ move(x, 0, 0), on)
        heavy(side, move())
        pivot(f"form_0_muzzle_{i}", (0, 0.68, 0), side)

    # ── form 1, Wingbreaker: four barrels leaning outwards, a net of ice between their mouths ──
    on = form(1)
    for turn in around(4, 0):
        add(rings([(0.09, 0.060), (0.11, 0.066), (0.20, 0.066), (0.225, 0.045)], 16), "snow", on, smooth="round", matrix=turn @ move(0, 0.300))
        add(rings([(0.135, 0.069), (0.160, 0.069)], 16), "dark", on, smooth="round", matrix=turn @ move(0, 0.300))
    on = form(1, head)
    add(rings([(0.03, 0.15), (0.10, 0.13), (0.15, 0.085)], 8, math.pi / 8), "pale", on, bevel=0.007)
    on = form(1, barrels)
    upright = tilt(-62 + 84)
    add(ball(0.105, detail=(16, 10)), "dark", on, smooth=True, matrix=upright)
    lean = 40
    for turn in around(4, 45):
        at = upright @ tilt(-90) @ turn @ tilt(90 - lean)
        gun(on, at @ move(0, 0.10, 0), 0.52, 0.030, "ice")
        add(lathe([(0.30, 0.040), (0.38, 0.040)], 14), "snow", on, smooth="round", matrix=at)
    # (they point elsewhere: together they throw what they shoot out of the net)
    muzzle("form_1_muzzle_0", upright @ move(0, 0.46, 0), on)
    hinges("form_1_", on, front=0.12, at=upright)
    net(on, upright, math.sin(math.radians(lean)) * 0.60, math.cos(math.radians(lean)) * 0.60)

    # ── form 2, Low Fuse: one great rotary gun that aims level through a broad shield; a pair at its sides looks up ──
    on = form(2)
    boxes(on)
    on = form(2, head)
    add(profile([(-0.17, 0.02), (0.15, 0.02), (0.12, 0.09), (-0.14, 0.09)], 0.42), "hull", on, bevel=0.010)
    for x in (-1, 1):
        wing = [(0.10, -0.12), (0.36, -0.12), (0.46, -0.02), (0.40, 0.14), (0.22, 0.20), (0.115, 0.20), (0.145, 0.10), (0.145, 0.0)]
        add(plate(wing, 0.030), "pale", on, bevel=0.008, matrix=Matrix.Diagonal((x, 1, 1, 1)) @ move(0, 0.165, 0.170) @ tilt(42))
        add(box((0.14, 0.022, 0.010), (x * 0.285, 0.165, 0.205)), "cyan", on, matrix=move())
        add(profile([(-0.10, 0.05), (0.09, 0.05), (0.05, 0.20), (-0.05, 0.20)], 0.040), "hull", on, bevel=0.007, matrix=move(x * 0.150))
    on = form(2, barrels)
    level = tilt(-52)
    rotary(on, level @ move(0, 0.03, 0.045), "form_2_spin")
    muzzle("form_2_muzzle_0", level @ move(0, 0.75, 0.045), on)
    hinges("form_2_", on, rear=0.20, at=level)
    for x in (-1, 1):
        drum(on, level @ move(x * 0.215, -0.13, 0.0), 0.140, 0.120)
        gun(on, move(x * 0.330, 0.04, 0.05), 0.30, 0.024)


if __name__ == "__main__":
    make("flak", build, height=0.34, distance=2.4, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.05, 0, 0), "spin": (0, 0, 0, 100)})
