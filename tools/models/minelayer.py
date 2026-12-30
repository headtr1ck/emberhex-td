"""The minelayer: a drum full of mines that feeds a sling on a ramp."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *
from mine import mine


def ramp(parent, at, long, wide=0.17):
    """Two rails and a sled with a mine on it."""
    for x in (-1, 1):
        add(box((0.024, long, 0.050), (x * wide / 2, long / 2, 0)), "hull", parent, bevel=0.006, matrix=at)
        add(box((0.010, long * 0.9, 0.010), (x * wide / 2, long / 2, 0.027)), "cyan", parent, matrix=at)
    for k in range(3):
        add(box((wide, 0.026, 0.020), (0, long * (0.12 + 0.38 * k), -0.018)), "dark", parent, matrix=at)


def sled(parent, at, k=1.0):
    add(box((0.150, 0.150, 0.020), (0, 0, 0.018)), "dark", parent, bevel=0.005, matrix=at)
    add(box((0.150, 0.022, 0.060), (0, -0.085, 0.040)), "yellow", parent, bevel=0.005, matrix=at)
    mine(parent, at @ move(0, 0, 0.028), k)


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
    # ── the drum: open on top, mines all round ──
    turning = pivot("spin", (0, -0.165, 0.035), head)
    add(rings([(0, 0.215), (0.030, 0.225), (0.045, 0.225), (0.050, 0.215)], 36), "dark", turning, smooth="round")
    add(band(0.226, 0.214, 0.040, 0.062, 36), "hull", turning, smooth="round")
    for turn in around(5, 0):
        mine(turning, turn @ move(0, 0.135, 0.050), 0.82)
        add(box((0.014, 0.115, 0.045), (0, 0.155, 0.065)), "hull", turning, bevel=0.003, matrix=turn @ spin_z(36))
    add(rings([(0.045, 0.052), (0.095, 0.045), (0.105, 0.032)], 12), "hull", turning, smooth="round")
    add(rings([(0.105, 0.022), (0.112, 0.022)], 8), "cyan", turning)
    # ── the ramp, with the sled that is thrown forward ──
    slope = move(0, 0.015, 0.115) @ tilt(28)
    ramp(head, slope, 0.50)
    for x in (-1, 1):
        add(profile([(0.05, 0.02), (0.22, 0.02), (0.36, 0.235), (0.33, 0.265), (0.02, 0.105)], 0.026), "hull", head, bevel=0.005, matrix=move(x * 0.112))
    barrels = pivot("barrels", (0, 0.015, 0.115), head)
    barrels.rotation_euler = (math.radians(28), 0, 0)
    sled(barrels, move(0, 0.36, 0.010), 1.05)
    pivot("muzzle_0", (0, 0.36, 0.08), barrels)

    # ── level 2: mines ready in the front corners of the foot ──
    more = grown(2)
    for x in (-1, 1):
        for y in (-0.255, 0.255):
            add(rings([(0.055, 0.100), (0.075, 0.095)], 12), "hull", more, smooth="round", matrix=move(x * 0.255, y))
            mine(more, move(x * 0.255, y, 0.075), 0.95)
    # ── level 3: a ramp on each side ──
    more = grown(3, head)
    for x in (-1, 1):
        ramp(more, move(x * 0.215, 0.03, 0.070) @ spin_z(-14 * x) @ tilt(22), 0.36, 0.145)
        add(box((0.10, 0.10, 0.07), (x * 0.205, 0.06, 0.050)), "dark", more, bevel=0.007)
        add(box((0.10, 0.030, 0.12), (x * 0.265, 0.26, 0.090)), "dark", more, bevel=0.006)
    more = grown(3, barrels)
    for x in (-1, 1):
        sled(more, move(x * 0.262, 0.225, -0.090) @ spin_z(-14 * x) @ tilt(-6), 0.82)
    # ── level 4: white armour round the drum, and mines stacked on its middle ──
    more = grown(4, head)
    for a in (130, 180, 230):
        turn = move(0, -0.165) @ spin_z(a)
        add(profile([(0.232, 0.03), (0.258, 0.03), (0.275, 0.12), (0.262, 0.155), (0.245, 0.155), (0.240, 0.09)], 0.165), "pale", more, bevel=0.006, matrix=turn)
        add(box((0.10, 0.008, 0.018), (0, 0.270, 0.090)), "cyan", more, matrix=turn)
    more = grown(4, turning)
    add(rings([(0.10, 0.060), (0.150, 0.075), (0.165, 0.075)], 12), "pale", more, smooth="round")
    mine(more, move(0, 0, 0.165), 1.55)


if __name__ == "__main__":
    make("minelayer", build, height=0.24, distance=2.2, pose={"head": (0, 0, 0, 50), "barrels": (0, -0.22, 0, 0), "spin": (0, 0, 0, 36)})
