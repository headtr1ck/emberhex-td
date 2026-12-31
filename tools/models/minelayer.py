"""The minelayer: a drum full of mines that feeds a sling on a ramp.

One short ramp, two long ones, then three and a drum of two floors; at last a slip for a single huge
mine, two belts of charged ones between coils, or a heart of ice that lays frozen stars."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *
from mine import mine


STUFF["current"] = ((0.30, 0.07, 1.0), 0.0, 0.3, 0.6)
STUFF["glacier"] = ((0.20, 0.60, 1.0), 0.0, 0.18, 0.35)


def ramp(parent, at, long, wide=0.17, stuff="hull", thick=0.024):
    """Two rails with sleepers between them."""
    for x in (-1, 1):
        add(box((thick, long, 0.050), (x * wide / 2, long / 2, 0)), stuff, parent, bevel=0.006, matrix=at)
        add(box((0.010, long * 0.9, 0.010), (x * wide / 2, long / 2, 0.027)), "steel", parent, matrix=at)
    for k in range(3):
        add(box((wide, 0.026, 0.020), (0, long * (0.12 + 0.38 * k), -0.018)), "dark", parent, matrix=at)


def sled(parent, at, k=1.0, wide=0.150):
    """What throws: a plate with a yellow bar behind the mine."""
    add(box((wide, 0.150, 0.020), (0, 0, 0.018)), "dark", parent, bevel=0.005, matrix=at)
    add(box((wide, 0.022, 0.060), (0, -0.085, 0.040)), "yellow", parent, bevel=0.005, matrix=at)
    mine(parent, at @ move(0, 0, 0.028), k)


def prop(parent, x, far, high):
    """The wall that holds up a ramp, seen from the side."""
    add(profile([(0.05, 0.02), (far * 0.6, 0.02), (far, high - 0.03), (far - 0.03, high), (0.02, 0.105)], 0.026), "hull", parent, bevel=0.005, matrix=move(x))


def stored(parent, at, k=1.0):
    """The mine with fewer corners, for where there are many."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0, 0.082), (0.014, 0.086), (0.022, 0.074)], 10), "dark", parent, smooth=True, matrix=at)
    add(rings([(0.018, 0.074), (0.034, 0.066)], 10), "cyan", parent, smooth=True, matrix=at)
    add(rings([(0.034, 0.064), (0.052, 0.052), (0.070, 0.036)], 10), "hull", parent, smooth=True, matrix=at)
    add(rings([(0.068, 0.030), (0.092, 0.018)], 8), "cyan", parent, smooth=True, matrix=at)
    for turn in around(6, 30):
        add(rings([(0.012, 0.0165), (0.046, 0.004)], 5), "red", parent, smooth=True, matrix=at @ turn @ move(0, 0.052, 0.040) @ tilt(-58))


def drum(parent, r, n, k, z=0.0):
    """An open drum: mines all round, walls between them."""
    add(rings([(z, r - 0.010), (z + 0.030, r), (z + 0.045, r), (z + 0.050, r - 0.010)], 36), "dark", parent, smooth="round")
    add(band(r + 0.001, r - 0.011, z + 0.040, z + 0.062, 36), "hull", parent, smooth="round")
    for turn in around(n, 0):
        stored(parent, turn @ move(0, r * 0.60, z + 0.050), k)
        add(box((0.014, r * 0.5, 0.045), (0, r * 0.69, z + 0.065)), "hull", parent, bevel=0.003, matrix=turn @ spin_z(180 / n))


def hub(parent, z):
    add(rings([(z - 0.060, 0.052), (z - 0.010, 0.045), (z, 0.032)], 12), "hull", parent, smooth="round")
    add(rings([(z, 0.022), (z + 0.007, 0.022)], 8), "cyan", parent)


def charged(parent, at, k=1.0):
    """A mine full of current: a violet ring, prongs instead of horns."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0, 0.082), (0.016, 0.088), (0.026, 0.074)], 12), "dark", parent, smooth="round", matrix=at)
    add(rings([(0.026, 0.074), (0.046, 0.068)], 12), "current", parent, smooth="round", matrix=at)
    add(rings([(0.046, 0.066), (0.062, 0.054), (0.070, 0.044)], 12), "dark", parent, smooth="round", matrix=at)
    add(rings([(0.066, 0.040), (0.090, 0.032), (0.106, 0.012)], 10), "current", parent, smooth="round", matrix=at)
    add(rings([(0.100, 0.012), (0.114, 0.004)], 6), "spark", parent, matrix=at)


def star(parent, at, k=1.0):
    """A frozen mine: six blades of ice round a cold ball."""
    at = at @ Matrix.Scale(k, 4)
    add(rings([(0, 0.070), (0.020, 0.074), (0.030, 0.060)], 12), "dark", parent, smooth="round", matrix=at)
    for i, turn in enumerate(around(6)):
        add(crystal(0.030, 0.09, 0.105), "snow" if i % 2 else "frost", parent, matrix=at @ turn @ move(0, 0.070, 0.040) @ tilt(-90) @ spin_z(30))
        for s in (-1, 1):
            add(crystal(0.014, 0.02, 0.055, 5), "frost", parent, matrix=at @ turn @ move(0, 0.105, 0.040) @ spin_z(48 * s) @ tilt(-90))
    add(ball(0.050, (0, 0, 0.045), (12, 8)), "snow", parent, smooth=True, matrix=at)


def coil(parent, at):
    """A small coil with a ball of light on top."""
    add(rings([(0, 0.062), (0.03, 0.062), (0.05, 0.036), (0.24, 0.024)], 14), "dark", parent, smooth="round", matrix=at)
    for z, r in ((0.075, 0.056), (0.115, 0.051), (0.155, 0.046), (0.195, 0.041)):
        add(torus(r, 0.010, 18, 6), "current", parent, smooth=True, matrix=at @ move(0, 0, z))
    add(torus(0.060, 0.018, 20, 8), "pale", parent, smooth=True, matrix=at @ move(0, 0, 0.245))
    add(ball(0.042, (0, 0, 0.270), (14, 8)), "spark", parent, smooth=True, matrix=at)


def build():
    # ── a square foot with warning strips ──
    s = 0.36
    add(plate([(-s, -0.24), (-0.24, -s), (0.24, -s), (s, -0.24), (s, 0.24), (0.24, s), (-0.24, s), (-s, 0.24)], 0.060), "hull", bevel=0.010)
    for turn in around(4, 0):
        stripes(None, 0.42, 0.040, turn @ move(0, 0.330, 0.0605), 5)
    for turn in around(4, 45):
        add(profile([(0.32, 0.04), (0.38, 0), (0.49, 0), (0.49, 0.045), (0.45, 0.095), (0.32, 0.115)], 0.12), "dark", bevel=0.008, matrix=turn)
        add(bolt((0, 0.470, 0.072), (0, 0.8, 0.6), 0.014), "steel", matrix=turn)
    add(rings([(0.055, 0.27), (0.10, 0.25)], 32), "dark", smooth="round")
    bearing(0.10, 0.215, high=0.030)

    head = pivot("head", (0, 0, 0.14))
    add(rings([(0, 0.24), (0.022, 0.24), (0.032, 0.225)], 32), "hull", head, smooth="round")
    turning = pivot("spin", (0, -0.165, 0.035), head)
    barrels = pivot("barrels", (0, 0.015, 0.115), head)
    barrels.rotation_euler = (math.radians(28), 0, 0)
    flat_again = tilt(-28)

    # ── level 1: a small drum and one short ramp ──
    on = until(2, turning)
    drum(on, 0.175, 4, 0.72)
    hub(on, 0.105)
    on = until(2, head)
    ramp(on, move(0, 0.015, 0.115) @ tilt(28), 0.36)
    for x in (-0.112, 0.112):
        prop(on, x, 0.26, 0.205)
    on = until(2, barrels)
    sled(on, move(0, 0.24, 0.010), 0.95)
    pivot("muzzle_0", (0, 0.26, 0.08), barrels)

    # ── level 2: a larger drum, two long ramps side by side, white feet ──
    late = until(4, turning)
    on = grown(2, late)
    drum(on, 0.226, 5, 0.86)
    on = grown(2, until(3, turning))
    hub(on, 0.105)
    on = grown(2)
    for turn in around(4, 45):
        add(profile([(0.335, 0.090), (0.470, 0.050), (0.485, 0.075), (0.470, 0.098), (0.350, 0.138), (0.330, 0.128)], 0.135), "pale", on, bevel=0.008, matrix=turn)
    on = grown(2, until(3, head))
    for x in (-0.115, 0.115):
        ramp(on, move(x, 0.015, 0.115) @ spin_z(-x * 60) @ tilt(28), 0.54, 0.165)
    for x in (-0.225, 0.225):
        prop(on, x, 0.37, 0.275)
    add(profile([(0.05, 0.02), (0.20, 0.02), (0.33, 0.19), (0.24, 0.19)], 0.10), "dark", on, bevel=0.006)
    on = grown(2, until(3, barrels))
    for i, x in enumerate((-0.115, 0.115)):
        at = flat_again @ move(x) @ spin_z(-x * 60) @ tilt(28) @ move(0, 0.42, 0.010)
        sled(on, at, 1.0)
        pivot(f"level_2_muzzle_{i}", at @ Vector((0, 0.02, 0.07)), on)

    # ── level 3: a second floor on the drum, three ramps spread wide ──
    on = grown(3, late)
    add(rings([(0.05, 0.075), (0.150, 0.065)], 14), "hull", on, smooth="round")
    drum(on, 0.150, 3, 0.74, 0.140)
    hub(on, 0.240)
    on = grown(3, until(4, head))
    sides = ((0, 0, 0.0, 0.56, 1.10), (-0.19, 38, -0.02, 0.44, 0.95), (0.19, -38, -0.02, 0.44, 0.95))
    for x, turn, low, long, k in sides:
        at = move(x, 0.015) @ spin_z(turn)
        ramp(on, at @ move(0, 0, 0.115 + low) @ tilt(28), long, 0.180)
        add(profile([(0.05, 0.02), (long * 0.45, 0.02), (long * 0.75, 0.20 * long / 0.5), (long * 0.6, 0.22 * long / 0.5), (0.02, 0.07)], 0.10), "dark", on, bevel=0.005, matrix=at)
    on = grown(3, until(4, barrels))
    for i, (x, turn, low, long, k) in enumerate(sides):
        at = flat_again @ move(x, 0, low) @ spin_z(turn) @ tilt(28) @ move(0, long - 0.11, 0.010)
        sled(on, at, k)
        pivot(f"level_3_muzzle_{i}", at @ Vector((0, 0.02, 0.07)), on)

    # ── form 0, Heavy Mines: a broad slip with a single huge mine, the next one waiting behind ──
    on = form(0, head)
    slope = move(0, -0.02, 0.105) @ tilt(24)
    ramp(on, slope, 0.62, 0.330, "pale", 0.050)
    for k in range(5):
        add(box((0.29, 0.050, 0.014), (0, 0.10 + 0.105 * k, -0.008)), "hull", on, bevel=0.004, matrix=slope)
    for x in (-1, 1):
        add(profile([(-0.02, 0.02), (0.26, 0.02), (0.47, 0.235), (0.42, 0.265), (0.0, 0.095)], 0.045), "hull", on, bevel=0.008, matrix=move(x * 0.165))
        add(between((x * 0.235, -0.02, 0.09), (x * 0.235, 0.20, 0.19), 0.034, 0.034, 14), "dark", on, smooth="round")
        add(between((x * 0.235, 0.18, 0.18), (x * 0.235, 0.37, 0.265), 0.018, 0.018, 10), "steel", on, smooth="round")
    add(rings([(0.02, 0.225), (0.06, 0.235), (0.075, 0.225)], 8, math.pi / 8), "pale", on, bevel=0.007, matrix=move(0, -0.225))
    mine(on, move(0, -0.225, 0.075), 1.75)
    on = form(0, barrels)
    at = tilt(-4) @ move(0, 0.375, 0.010)
    add(box((0.270, 0.30, 0.026), (0, 0, 0.020)), "dark", on, bevel=0.006, matrix=at)
    stripes(on, 0.30, 0.050, at @ move(0, -0.185, 0.075), 4, 0.010)
    add(box((0.30, 0.050, 0.075), (0, -0.185, 0.038)), "dark", on, bevel=0.005, matrix=at)
    mine(on, at @ move(0, 0.0, 0.034), 2.05)
    pivot("form_0_muzzle_0", at @ Vector((0, 0.02, 0.15)), on)

    # ── form 1, Shock Mines: two belts full of charged mines, a coil on each side ──
    on = form(1, head)
    slope = move(0, -0.36, 0.060) @ tilt(15)
    for x in (-0.095, 0.095):
        at = slope @ move(x)
        add(box((0.150, 0.84, 0.036), (0, 0.42, 0.0)), "dark", on, bevel=0.010, matrix=at)
        for k in range(10):
            add(box((0.142, 0.020, 0.010), (0, 0.045 + 0.083 * k, 0.020)), "hull", on, matrix=at)
        for y in (0.012, 0.828):
            add(between((-0.078, y, 0), (0.078, y, 0), 0.030, 0.030, 14), "steel", on, smooth="round", matrix=at)
    for x in (-0.190, 0.0, 0.190):
        add(box((0.024, 0.80, 0.055), (x, 0.42, 0.006)), "pale", on, bevel=0.006, matrix=slope)
    for x in (-1, 1):
        add(profile([(0.02, 0.02), (0.20, 0.02), (0.36, 0.22), (0.30, 0.22)], 0.030), "hull", on, bevel=0.006, matrix=move(x * 0.185))
        add(box((0.14, 0.13, 0.05), (x * 0.265, -0.02, 0.045)), "pale", on, bevel=0.010)
        coil(on, move(x * 0.300, -0.02, 0.065))
    for x in (-0.095, 0.095):
        for y in (0.10, 0.28, 0.46):
            charged(on, slope @ move(x, y, 0.022), 0.80)
    on = form(1, barrels)
    for i, x in enumerate((-0.095, 0.095)):
        at = flat_again @ move(0, -0.015, -0.115) @ slope @ move(x, 0.70, 0.022)
        charged(on, at, 0.95)
        pivot(f"form_1_muzzle_{i}", at @ Vector((0, 0, 0.08)), on)

    # ── form 2, Cryo Mines: a heart of ice in a white ring, and a frozen star on the slip ──
    on = form(2, head)
    at = move(0, -0.165)
    add(band(0.245, 0.185, 0.02, 0.085, 12), "pale", on, bevel=0.010, matrix=at)
    add(band(0.190, 0.150, 0.03, 0.075, 24), "cyan", on, matrix=at)
    add(rings([(0.02, 0.185), (0.055, 0.180)], 16), "dark", on, matrix=at)
    for a, out, lean, r, high in ((0, 0.0, 0, 0.085, 0.42), (20, 0.095, 24, 0.055, 0.29), (92, 0.100, 30, 0.060, 0.25), (165, 0.095, 26, 0.052, 0.31), (232, 0.100, 32, 0.060, 0.24), (300, 0.095, 24, 0.050, 0.30)):
        add(crystal(r, 0.05, high), "glacier" if out else "snow", on, matrix=at @ spin_z(a) @ move(0, out, 0.060) @ tilt(-lean))
    slope = move(0, 0.055, 0.115) @ tilt(28)
    ramp(on, slope, 0.46, 0.230, "pale", 0.036)
    for x in (-1, 1):
        prop(on, x * 0.115, 0.36, 0.255)
        add(cable([(x * 0.215, -0.12, 0.06), (x * 0.275, 0.0, 0.10), (x * 0.24, 0.12, 0.13), (x * 0.135, 0.20, 0.16)], 0.020, 10, 5), "steel", on, smooth=True)
        for y, long in ((0.12, 0.05), (0.21, 0.09), (0.30, 0.07), (0.39, 0.11)):  # icicles
            add(rings([(-long, 0.002), (0.0, 0.018)], 6), "frost", on, matrix=slope @ move(x * 0.137, y, 0.0) @ tilt(-28))
    on = form(2, barrels)
    at = move(0, 0.33, 0.010)
    add(box((0.200, 0.150, 0.022), (0, 0, 0.018)), "dark", on, bevel=0.005, matrix=at)
    star(on, at @ move(0, 0, 0.030), 1.25)
    pivot("form_2_muzzle_0", at @ Vector((0, 0.02, 0.10)), on)


if __name__ == "__main__":
    make("minelayer", build, height=0.24, distance=2.2, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.22, 0, 0), "spin": (0, 0, 0, 36)})
