"""The crawler: a low, six-legged beetle that glows between its shell plates.

    flatpak run org.blender.Blender --background --python $PWD/tools/models/crawler.py

The game moves `leg_0` to `leg_5` (right front to back, then left), the `shin_…` at each knee,
`head`, and `jaw_0` and `jaw_1`.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from kit import *
from mathutils import noise

start()
body = pivot("body", (0, 0, 0.175))


def bump(x, width):
    return math.exp(-((x / width) ** 2))


class Plate:
    """A curved shell plate across the back. `at(u, v)` is a point on it: u from -1 to 1 across,
    v from 0 to 1, front to back."""

    def __init__(self, y, width, length, height, tip, seed, reach=98):
        self.y, self.w, self.l, self.h, self.seed, self.reach = y, width, length, height, seed, reach
        self.turn = Matrix.Translation((0, y, 0)) @ Matrix.Rotation(math.radians(tip), 4, "X")

    def at(self, u, v, lift=0.0):
        a = math.radians(self.reach) * u
        # tucked in at the front, swelling, then a raised lip at the back
        size = 0.80 + 0.20 * math.sin(min(v / 0.62, 1) * math.pi / 2) - 0.05 * max(0, v - 0.62) + 0.055 * bump(v - 0.93, 0.07)
        # a keel along the middle and a lesser one on each side, growing towards the back
        size += v * (0.095 * bump(a, 0.10) + 0.050 * bump(abs(a) - 0.72, 0.09) + 0.03 * bump(abs(a) - 1.25, 0.08))
        # furrows between them, and a rough skin
        size -= 0.022 * bump(abs(a) - 0.40, 0.08) * math.sin(v * math.pi)
        p = Vector((u * 5.5, v * 3.2, self.seed * 7.3))
        size += 0.020 * noise.noise(p) + 0.011 * noise.noise(p * 3.1)
        # the back edge is ragged: a point behind each keel
        back = v**3 * (0.030 * bump(a, 0.14) + 0.022 * bump(abs(a) - 0.72, 0.13) + 0.016 * bump(abs(a) - 1.25, 0.12))
        x = self.w * math.sin(a) * size
        z = self.h * math.cos(a) * size
        out = Vector((math.sin(a) * lift, 0, math.cos(a) * lift))
        return self.turn @ (Vector((x, self.l * (0.5 - v) - back, z)) + out)

    def shell(self, across=44, along=13):
        bm = bmesh.new()
        grid = []
        for lift in (0, -0.012):
            grid.append([[bm.verts.new(self.at(i / across * 2 - 1, j / along, lift)) for i in range(across + 1)] for j in range(along + 1)])
        outer, inner = grid
        for j in range(along):
            for i in range(across):
                bm.faces.new((outer[j][i], outer[j][i + 1], outer[j + 1][i + 1], outer[j + 1][i]))
                # what lies under the plate is seen only near its edges
                if j >= along - 3 or j == 0 or i < 3 or i >= across - 3:
                    bm.faces.new((inner[j][i], inner[j + 1][i], inner[j + 1][i + 1], inner[j][i + 1]))
        for i in range(across):
            bm.faces.new((outer[0][i], inner[0][i], inner[0][i + 1], outer[0][i + 1]))
            bm.faces.new((outer[along][i], outer[along][i + 1], inner[along][i + 1], inner[along][i]))
        for j in range(along):
            bm.faces.new((outer[j][0], outer[j + 1][0], inner[j + 1][0], inner[j][0]))
            bm.faces.new((outer[j][across], inner[j][across], inner[j + 1][across], outer[j + 1][across]))
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
        return bm

    def vein(self, way, thick=0.0042):
        """A glowing line on the plate through (u, v) points, thinning out."""
        n = len(way)
        return cable([self.at(u, v, 0.0014) for u, v in way], [thick * (1 - 0.75 * i / (n - 1)) for i in range(n)], 6, 4)


# ── the body inside: glowing between the plates, ringed flesh below ──
add(dome((0.128, 0.205, 0.112), (0, -0.062, 0.012), cut=-0.4, detail=(32, 14)), "orange", body, smooth=True)
# a ringed neck, and a stump under the last plate
add(rings([(0.10, 0.100), (0.125, 0.104), (0.135, 0.090), (0.155, 0.094), (0.165, 0.080), (0.185, 0.083), (0.200, 0.066), (0.225, 0.060)], 28), "flesh", body, smooth=True, matrix=Matrix.Translation((0, 0, 0.012)) @ Matrix.Diagonal((1.08, 1, 0.86, 1)) @ Matrix.Rotation(-math.pi / 2, 4, "X"))
add(dome((0.088, 0.085, 0.074), (0, -0.245, 0.004), cut=-0.9, detail=(26, 14)), "flesh", body, smooth=True)
belly = []
for i in range(37):
    t = i / 36
    belly.append((t, (0.055 + 0.085 * math.sin(math.pi * min(1, t * 1.05)) ** 0.7) * (1 + 0.06 * math.cos(t * math.pi * 18))))
under = rings([(0.52 * (t - 0.5), r) for t, r in belly], 20)
under.transform(Matrix.Translation((0, -0.045, -0.018)) @ Matrix.Diagonal((1.05, 1, 0.62, 1)) @ Matrix.Rotation(-math.pi / 2, 4, "X"))
add(under, "flesh", body, smooth=True)

plates = [
    Plate(0.125, 0.148, 0.150, 0.125, 7, 1),
    Plate(0.022, 0.182, 0.140, 0.158, 3, 2),
    Plate(-0.083, 0.186, 0.140, 0.160, -3, 3),
    Plate(-0.183, 0.160, 0.130, 0.138, -9, 4),
    Plate(-0.268, 0.112, 0.120, 0.100, -17, 5),
]
for n, plate in enumerate(plates):
    add(plate.shell(), "shell", body, smooth="round")
    # a spine at the end of each keel
    for u, long, thick in ((0, 0.062, 0.014), (-0.42, 0.036, 0.010), (0.42, 0.036, 0.010)):
        k = plate.h / 0.16
        foot, top = plate.at(u, 0.72, -0.004), plate.at(u, 0.80, long * k)
        add(cable([foot, foot.lerp(top, 0.5) + Vector((0, 0.004, 0)), top - Vector((0, 0.030 * k, 0.004))], [thick * k, thick * 0.62 * k, 0.0008], 9, 4), "horn", body, smooth=True)
    # veins that run from the glow under the next plate forward, and branch
    if n < 5:
        for s in (-1, 1):
            add(plate.vein([(s * 0.20, 0.99), (s * 0.22, 0.80), (s * 0.18, 0.62), (s * 0.23, 0.44), (s * 0.20, 0.28)]), "orange", body, smooth=True)
            add(plate.vein([(s * 0.215, 0.74), (s * 0.27, 0.62), (s * 0.29, 0.48), (s * 0.34, 0.38)], 0.0030), "orange", body, smooth=True)
            add(plate.vein([(s * 0.58, 0.99), (s * 0.60, 0.78), (s * 0.55, 0.58), (s * 0.59, 0.40)], 0.0038), "orange", body, smooth=True)
            add(plate.vein([(s * 0.595, 0.72), (s * 0.66, 0.60), (s * 0.68, 0.46)], 0.0026), "orange", body, smooth=True)
# glowing breathing holes low on each side
for s in (-1, 1):
    for y in (0.070, -0.030, -0.132, -0.222):
        w = 0.150 if y > -0.2 else 0.118
        at = Matrix.Translation((s * w, y, -0.030)) @ Matrix.Rotation(s * math.radians(100), 4, "Y")
        add(rings([(-0.012, 0.022), (0.004, 0.020), (0.008, 0.015), (0.002, 0.012)], 12), "shell", body, smooth=True, matrix=at)
        add(dome((0.0125, 0.0125, 0.007), (0, 0, 0.001), cut=-0.2, detail=(12, 6)), "orange", body, smooth=True, matrix=at)
# tail prongs
for s in (-1, 1):
    add(cable([(s * 0.035, -0.29, 0.005), (s * 0.062, -0.345, 0.022), (s * 0.052, -0.395, 0.060)], [0.016, 0.011, 0.001], 14, 7), "horn", body, smooth=True)

# ── the head ──
head = pivot("head", (0, 0.185, -0.008), body)
add(dome((0.088, 0.105, 0.062), (0, 0.030, -0.006), cut=-0.95, detail=(26, 14)), "flesh", head, smooth=True)
brow = Plate(0.045, 0.112, 0.178, 0.088, -5, 8, reach=88)
# (turned round: its ragged edge points forward, over the eyes)
add(brow.shell(36, 12), "shell", head, smooth="round", matrix=Matrix.Translation((0, 0.090, 0)) @ Matrix.Rotation(math.pi, 4, "Z"))
for s in (-1, 1):
    # a horn over each eye
    add(cable([(s * 0.050, 0.062, 0.068), (s * 0.070, 0.100, 0.104), (s * 0.064, 0.165, 0.122)], [0.016, 0.011, 0.001], 14, 7), "horn", head, smooth=True)
    # a cluster of eyes in dark sockets
    for x, y, z, r in ((0.046, 0.126, 0.012, 0.0165), (0.071, 0.104, 0.014, 0.0120), (0.026, 0.137, 0.022, 0.0085), (0.064, 0.118, -0.008, 0.0085)):
        add(dome((r, r, r), (s * x, y, z), cut=-1, detail=(14, 9)), "orange", head, smooth=True)
        out = Vector((s * x * 1.2, 0.09, 0.0)).normalized()
        socket = lathe([(-0.010, r * 1.40), (0.002, r * 1.32), (0.004, r * 1.05), (-0.002, r * 0.95)], 14)
        add(socket, "shell", head, smooth=True, matrix=Matrix.Translation((s * x, y, z)) @ out.to_track_quat("Y", "Z").to_matrix().to_4x4())
    # feelers
    add(cable([(s * 0.032, 0.125, 0.036), (s * 0.075, 0.190, 0.085), (s * 0.130, 0.245, 0.070), (s * 0.165, 0.275, 0.035)], [0.006, 0.0045, 0.003, 0.001], 8, 7), "flesh", head, smooth=True)
    # small mouth parts
    add(cable([(s * 0.018, 0.120, -0.034), (s * 0.026, 0.155, -0.048), (s * 0.012, 0.172, -0.066)], [0.009, 0.007, 0.002], 10, 5), "flesh", head, smooth=True)
# the glow in its throat
add(dome((0.030, 0.014, 0.017), (0, 0.124, -0.026), cut=-1, detail=(20, 12)), "orange", head, smooth=True)

for n, s in enumerate((-1, 1)):
    jaw = pivot(f"jaw_{n}", (s * 0.056, 0.098, -0.028), head)
    curve = [(0, 0, 0), (s * 0.034, 0.045, -0.004), (s * 0.026, 0.100, -0.010), (-s * 0.018, 0.142, -0.016)]
    add(cable(curve, [0.021, 0.019, 0.013, 0.001], 16, 8), "shell", jaw, smooth=True)
    for at, to in (((0.026, 0.055, -0.006), (-0.002, 0.066, -0.008)), ((0.027, 0.080, -0.008), (0.001, 0.092, -0.010)), ((0.018, 0.106, -0.011), (-0.006, 0.113, -0.013))):
        a, b = Vector((s * at[0], *at[1:])), Vector((s * to[0], *to[1:]))
        add(between(a, b, 0.009, 0.0006, 12), "horn", jaw, smooth=True)

# ── the legs ──
n = 0
for s in (1, -1):
    for y, swing in ((0.105, 0.62), (-0.020, 0.02), (-0.145, -0.60)):
        leg = pivot(f"leg_{n}", (s * 0.112, y, -0.030), body)
        way = Matrix.Rotation(s * swing, 4, "Z")
        # hip, and a thigh swollen in the middle
        add(dome((0.034, 0.030, 0.028), (s * 0.010, 0, 0), cut=-1, detail=(14, 9)), "flesh", leg, smooth=True, matrix=way)
        thigh = [(s * 0.015, 0, 0), (s * 0.060, 0, 0.048), (s * 0.112, 0, 0.092), (s * 0.150, 0, 0.108)]
        add(cable(thigh, [0.017, 0.027, 0.023, 0.014], 12, 5), "shell", leg, smooth=True, matrix=way)
        for t, z in ((0.062, 0.076), (0.092, 0.102), (0.120, 0.119)):
            add(between((s * t, 0, z - 0.010), (s * (t - 0.010), 0, z + 0.022), 0.008, 0.0006, 6), "horn", leg, smooth=True, matrix=way)
        knee = way @ Vector((s * 0.153, 0, 0.106))
        shin = pivot(f"shin_{n}", knee, leg)
        n += 1
        add(dome((0.020, 0.020, 0.020), (0, 0, 0), cut=-1, detail=(14, 8)), "flesh", shin, smooth=True)
        add(lathe([(-0.012, 0.0205), (-0.006, 0.0235), (0.006, 0.0235), (0.012, 0.0205)], 14), "orange", shin, smooth=True, matrix=way @ Matrix.Scale(0.93, 4))
        lower = [(s * 0.004, 0, -0.004), (s * 0.046, 0, -0.060), (s * 0.068, 0, -0.140), (s * 0.074, 0, -0.205)]
        add(cable(lower, [0.014, 0.021, 0.013, 0.006], 12, 5), "shell", shin, smooth=True, matrix=way)
        for x, z in ((0.050, -0.055), (0.064, -0.090), (0.072, -0.125)):
            add(between((s * x, 0, z), (s * (x + 0.034), 0, z - 0.010), 0.0075, 0.0006, 6), "horn", shin, smooth=True, matrix=way)
        # two claws, on the ground
        for c in (-1, 1):
            add(cable([(s * 0.074, 0, -0.198), (s * 0.090, c * 0.012, -0.222), (s * 0.108, c * 0.020, -0.250)], [0.007, 0.006, 0.0008], 7, 4), "horn", shin, smooth=True, matrix=way)

finish("crawler", height=0.13, distance=1.75)
