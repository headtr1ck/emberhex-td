"""The drone: four rotors in rings round a wedge with one eye and a gun under it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

HINGE = (0, 0.010, 0.022)  # of the guns
ROTORS = [(x * 0.088, y * 0.082, 0.052) for y in (1, -1) for x in (-1, 1)]


def drone(parent, at, k=1.0, turning=None, barrels=None):
    """`turning(i)` gives the parent of rotor i, when the rotors are to turn, and `barrels` that of the guns."""
    at = at @ Matrix.Scale(k, 4)
    guns, under = (barrels, at @ move(*HINGE).inverted()) if barrels else (parent, at)
    add(profile([(-0.090, 0.040), (-0.040, 0.026), (0.050, 0.026), (0.098, 0.044), (0.060, 0.070), (-0.030, 0.082), (-0.085, 0.066)], 0.074, lambda y, z: 1 - 4.2 * max(0, y)), "pale", parent, bevel=0.005, matrix=at)
    add(box((0.022, 0.060, 0.006), (0, -0.030, 0.0805)), "cyan", parent, matrix=at @ move(0, 0, 0.0))
    add(ball(0.0165, (0, 0.082, 0.050), (8, 6)), "cyan", parent, smooth=True, matrix=at)
    for x in (-1, 1):  # two guns that reach past the rotors, light enough to be seen from above
        gun = under @ move(x * 0.021, 0.030, 0.026)
        add(lathe([(0.0, 0.012), (0.110, 0.010), (0.112, 0.014), (0.150, 0.014)], 6), "pale", guns, matrix=gun)
        add(lathe([(0.149, 0.011), (0.160, 0.007)], 6), "cyan", guns, matrix=gun)
    add(box((0.064, 0.060, 0.022), (0, 0.010, 0.022)), "dark", guns, matrix=under)
    for i, (x, y, z) in enumerate(ROTORS):
        add(between((x * 0.15, y * 0.35, 0.052), (x * 0.95, y * 0.95, 0.050), 0.010, 0.007, 6), "dark", parent, matrix=at)
        add(band(0.061, 0.053, z - 0.010, z + 0.010, 14), "hull", parent, smooth="round", matrix=at @ move(x, y))
        add(rings([(z - 0.012, 0.012), (z + 0.010, 0.009)], 6), "dark", parent, matrix=at @ move(x, y))
        place = at @ move(x, y, z)
        if turning:
            own, place = turning(i), at @ move()
            own.location = (at @ Vector((x, y, z)))
        for a in (0, 90):
            add(box((0.104, 0.013, 0.003)), "steel", own if turning else parent, matrix=place @ spin_z(a + 35 * i))
    for x in (-1, 1):  # skids
        add(box((0.007, 0.090, 0.007), (x * 0.036, 0, 0.0035)), "dark", parent, matrix=at)
        add(between((x * 0.036, 0, 0.004), (x * 0.024, 0, 0.030), 0.004, 0.004, 4), "dark", parent, matrix=at)


def build():
    barrels = pivot("barrels", HINGE)  # they hang there, and look down while it hovers level
    drone(None, move(), 1.0, lambda i: pivot(f"spin_{i}"), barrels)
    pivot("muzzle_0", (0, 0.182, 0.004), barrels)


if __name__ == "__main__":
    make("drone", build, height=0.04, distance=0.75, small=True, pose={f"spin_{i}": (0, 0, 0, 40) for i in range(4)})
