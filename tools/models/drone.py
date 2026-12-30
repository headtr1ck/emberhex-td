"""The drone: four rotors in rings round a wedge with one eye and a gun under it."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from machines import *

ROTORS = [(x * 0.088, y * 0.082, 0.052) for y in (1, -1) for x in (-1, 1)]


def drone(parent, at, k=1.0, turning=None):
    """`turning(i)` gives the parent of rotor i, when the rotors are to turn."""
    at = at @ Matrix.Scale(k, 4)
    add(profile([(-0.090, 0.040), (-0.040, 0.026), (0.050, 0.026), (0.098, 0.044), (0.060, 0.070), (-0.030, 0.082), (-0.085, 0.066)], 0.074, lambda y, z: 1 - 4.2 * max(0, y)), "pale", parent, bevel=0.005, matrix=at)
    add(box((0.022, 0.060, 0.006), (0, -0.030, 0.0805)), "cyan", parent, matrix=at @ move(0, 0, 0.0))
    add(ball(0.0165, (0, 0.082, 0.050), (8, 6)), "cyan", parent, smooth=True, matrix=at)
    add(lathe([(0.0, 0.010), (0.095, 0.009), (0.095, 0.013), (0.120, 0.013)], 6), "dark", parent, matrix=at @ move(0, 0.030, 0.020))
    add(lathe([(0.1195, 0.008), (0.1215, 0.008)], 6), "cyan", parent, matrix=at @ move(0, 0.030, 0.020))
    add(box((0.024, 0.060, 0.020), (0, 0.010, 0.020)), "dark", parent, matrix=at)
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
    drone(None, move(), 1.0, lambda i: pivot(f"spin_{i}"))
    pivot("muzzle_0", (0, 0.152, 0.020))


if __name__ == "__main__":
    make("drone", build, height=0.04, distance=0.75, small=True, pose={f"spin_{i}": (0, 0, 0, 40) for i in range(4)})
