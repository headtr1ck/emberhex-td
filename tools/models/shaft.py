"""The way down to where they live: a shaft in the ground with a ramp up to the field, under a hood of rock.

The cave and the rift are both made of it. The field begins at the origin and lies towards +y. The shaft
takes up three hexes: the one before the field and the two behind that, whose ground the game leaves out.
"""
from kit import *

LONG = 1.40  # as far as the shaft reaches
DEEP = 2.0


def hole(x, y):
    """How far inside the shaft a place is: above 0 within, about 1 in the middle."""
    v = min(1.0, max(0.0, -y / LONG))
    # (at the sides two hexes of the land reach in, a third of the way along)
    wide = 0.31 + 0.33 * smooth_step(0.20, 0.75, v) + 0.06 * noise.noise(Vector((x * 2.2, y * 2.2, 2))) * smooth_step(0.4, 0.6, v)
    back = 1 - smooth_step(0.60, 1.0, v) ** 2 * 0.9
    side = 1 - abs(x) / (wide * max(back, 0.05))
    return min(side, (LONG + y) / 0.60)


def height(x, y):
    """The ground: a ramp that falls into the dark, broken rock heaped up round it."""
    v = -y / LONG
    rough = noise.noise(Vector((x * 2.8, y * 2.8, 7))) * 0.13 + noise.noise(Vector((x * 8, y * 8, 3))) * 0.05
    ramp = -DEEP * smooth_step(0.0, 0.92, v) ** 1.2 + rough * 0.4 * min(1, v * 3)
    ramp += 0.045 * abs(math.sin(v * 21)) * smooth_step(0.0, 0.2, v)  # ledges, worn by many feet
    out = math.hypot(x / 1.30, (y + 0.80) / 1.22)
    rim = 0.12 + 0.36 * smooth_step(0.05, 0.55, v) * smooth_step(1.05, 0.62, out) + rough * 1.3
    rim *= smooth_step(1.08, 0.85, out)
    k = smooth_step(-0.09, 0.13, hole(x, y))
    if y > 0:
        k = max(k, smooth_step(0.42, 0.30, abs(x)))
    return rim * (1 - k) + ramp * k - 0.25 * smooth_step(1.0, 1.10, out)


def ground(across=150, along=130):
    """All of it as one solid block."""
    bm = bmesh.new()
    top, foot = [], []
    for j in range(along + 1):
        y = 0.05 - 2.13 * j / along
        top.append([])
        foot.append([])
        for i in range(across + 1):
            x = -1.34 + 2.68 * i / across
            top[j].append(bm.verts.new((x, y, height(x, y) - 0.012)))
            foot[j].append(bm.verts.new((x, y, -DEEP - 0.15)))
    for j in range(along):
        for i in range(across):
            bm.faces.new((top[j][i], top[j + 1][i], top[j + 1][i + 1], top[j][i + 1]))
            bm.faces.new((foot[j][i], foot[j][i + 1], foot[j + 1][i + 1], foot[j + 1][i]))
    rim = [(j, 0) for j in range(along)] + [(along, i) for i in range(across)] + [(j, across) for j in range(along, 0, -1)] + [(0, i) for i in range(across, 0, -1)]
    for (a, b), (c, d) in zip(rim, rim[1:] + rim[:1]):
        bm.faces.new((top[a][b], foot[a][b], foot[c][d], top[c][d]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def hood(u, v):
    """A roof of rock over the far end of the shaft; u from side to side, v from its lip backwards."""
    a = u * math.radians(84)
    p = Vector((u * 2.4, v * 2.0, 4))
    r = 1 + 0.12 * noise.noise(p * 1.6) + 0.05 * noise.noise(p * 5)
    lip = 0.14 * noise.noise(Vector((u * 5, 1, 1))) - 0.22 * u * u
    low = 1 - 0.75 * v**2
    return Vector((0.86 * math.sin(a) * r * (1 - 0.35 * v * v), -1.06 - lip - v * (0.80 - lip), 0.05 + (0.62 * math.cos(a) * r) * low))


def cave(put, stone, tooth):
    put("ground", stone, ground())
    put("hood", stone, grown(hood, 60, 26, 0.12))
    rocks = ((-0.62, -0.28, 0.17), (0.64, -0.32, 0.16), (-0.86, -0.66, 0.24), (0.88, -0.72, 0.25), (-0.95, -1.12, 0.27), (0.94, -1.20, 0.29), (-0.62, -1.62, 0.27), (0.56, -1.68, 0.25), (-0.46, -0.03, 0.10), (0.47, -0.05, 0.11), (-0.02, -1.80, 0.22))
    for k, (x, y, r) in enumerate(rocks):
        put("hood", stone, boulder((x, y, 0.16 + r * 0.3), (r, r, r * 1.25), k, 13, k * 1.3))
    # teeth of stone hang from the lip, others stand at the sides
    for k in range(9):
        u = -0.82 + 1.64 * k / 8
        at = hood(u, 0.03)
        put("tooth", tooth, thorn(at + Vector((0, 0, 0.02)), (-0.25 * u, 0.75, -0.65), 0.20 + 0.10 * (k % 2), 0.048, 0.1))
    for k, (x, y, long) in enumerate(((-0.50, -0.20, 0.34), (0.52, -0.24, 0.36), (-0.68, -0.50, 0.50), (0.70, -0.56, 0.52), (-0.80, -0.88, 0.62), (0.82, -0.94, 0.60))):
        put("tooth", tooth, thorn((x, y, 0.12), (-0.30 * x, 0.2, 1), long, 0.066, -0.15))


def depth(p):
    """How brightly the deep shines on a place in the shaft."""
    if hole(p.x, p.y) < -0.12 or p.z > -0.05:
        return 0.0
    # it lights the walls half way down; below that it is too deep to see anything
    return smooth_step(-0.10, -0.45, p.z) * smooth_step(-1.25, -0.55, p.z)
