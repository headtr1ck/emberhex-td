"""Reyes, ship's engineer: about 40, tousled brown hair, stubble, soot on his cheek. An orange jacket with blue pads, a harness, a headset,
and a left forearm he built himself."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import moves
from people import *

EYES = ((0.36, 0.25, 0.12), (0.07, 0.045, 0.03), (0.66, 0.48, 0.22))
ORANGE, NAVY, BROWN, SHIRT = (0.98, 0.45, 0.10), (0.17, 0.23, 0.37), (0.50, 0.32, 0.19), (0.22, 0.23, 0.24)
GLASS = 0.014  # so high the glass of the display lies above the frame's middle
STUMP = 0.30  # how far down the forearm the arm he was born with goes


def human():
    h = Human("male", {"caucasian": 0.85, "asian": 0.15}, 37, muscle=0.70, weight=0.58, height=0.52, proportions=0.75)
    h.shape(
        head_square=0.25, head_rectangular=0.15, head_fat=0.05, head_age=0.05,
        eye_scale=0.42, eye_height2=0.10, eye_eyefold_angle=-0.15, eye_bag=0.15, eye_corner2=-0.05,
        nose_scale_horiz=0.10, nose_hump=0.30, nose_volume=0.20, nose_width1=0.2, nose_scale_depth=0.1,
        mouth_scale_horiz=0.22, mouth_angles=0.20, mouth_laugh_lines=0.25, mouth_lowerlip_volume=0.1,
        cheek_bones=0.55, cheek_volume=-0.15, chin_width=0.40, chin_prominent=0.35, chin_bones=0.55, chin_cleft=0.4, chin_height=0.15, chin_jaw_drop=0.15,
        neck_scale_horiz=0.35, neck_scale_depth=0.15, neck_scale_vert=0.05, ear_scale=-0.05, eyebrows_trans=-0.25, eyebrows_angle=-0.2,
    )
    h.ground()
    return h


def skin():
    return pixels(SYSTEM / "skins/middleage_caucasian_male/middleage_lightskinned_male_diffuse.png")


def shoes(h):
    return boots(h, 0.30, 0.013)


def hairline(turn):
    """How high it is, in degrees seen from the middle of the skull."""
    return np.interp(np.abs(turn), [0, 28, 45, 60, 78, 86, 100, 116, 135, 180], [31, 33, 31, 20, 4, -3, 2, -12, -26, -32])


def hair(p, h, skull, mat):
    """Thick, brown, and up in the air in front: he runs his hand through it."""
    e = h.middle("joint-r-eye")
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    chance = np.random.default_rng(12)
    line = hairline
    front = lambda r: np.clip((r[1] - 0.15) * 1.6, 0, 1) * np.clip((r[2] - 0.45) * 3, 0, 1)
    top = lambda r: np.clip((r[2] - 0.35) * 2, 0, 1)

    def flow(p, n):
        d = (p - mid) / np.linalg.norm(p - mid)
        up = max(0, d[2])
        side = np.array([0.30 if d[0] > 0 else 0.22, -0.55, -1.0])
        crown = np.array([0.55, -0.75 + 0.5 * max(0, d[1]), 0.25])
        k = np.clip((up - 0.35) * 2.2, 0, 1)
        return side * (1 - k) + crown * k

    # combed hair below, so that nothing shines through between the locks
    low, high, skull = mass("hair", skull, mid, line, lambda r: 0.0030 + 0.0035 * top(r), chance, flow, 3200, mat, tone=(0.150, 0.066, 0.030), wide=0.0023, columns=44, rows=11, sunk=0.0)
    p.part(low, high, "hair", 1.0, bone="head", reach=0.014, ao=0.5)

    rough = scattered(300, chance, lambda a, u: u > line(a) + 1.0 + 4 * (abs(a) < 45))
    under, s1 = locks("locks", skull, mid, rough, flow, lambda r: 0.030 + 0.026 * top(r), lambda r: 0.0085 + 0.0035 * top(r), lambda r: 0.002 + 0.010 * top(r) + 0.006 * front(r), chance, steps=3, curl=0.004, flat=True)

    def tousled(p, n):
        return flow(p, n) + np.array([chance.normal(0, 0.5), chance.normal(0.2, 0.4), 0.8])

    more = scattered(95, chance, lambda a, u: u > max(line(a) + 1, 34))
    over, s2 = locks("locks", skull, mid, more, tousled, lambda r: 0.040 + 0.016 * front(r), lambda r: 0.0085, lambda r: 0.011 + 0.008 * front(r), chance, flat=True, steps=3, curl=0.020, dark=0.6, ridge=0.5, colour=(1.12, 1.08, 1.04))
    fringe = [np.array([math.sin(a) * 0.82, math.cos(a) * 0.82, 0.565]) for a in np.radians(chance.uniform(-38, 38, 30))]
    lift, s3 = locks("locks", skull, mid, fringe, lambda p, n: np.array([0.55 + chance.normal(0, 0.3), -0.55, 1.0]), lambda r: 0.048, lambda r: 0.0085, lambda r: 0.019, chance, flat=True, steps=5, curl=0.026, dark=0.55, ridge=0.5, colour=(1.15, 1.1, 1.05))
    for o, shade in ((under, s1), (over, s2), (lift, s3)):
        p.part(o, None, "hair", placed=True, bone="head", shades=shade)


def bearded(q):
    """Where a beard grows, 0 to 1, for places seen from between the eyes: below a line from the ear to the corner of the mouth."""
    a = np.abs(q[:, 0])
    lip = np.hypot(q[:, 0] / 0.031, (q[:, 2] + 0.0805) / 0.0135)
    edge = np.interp(a, [0, 0.012, 0.03, 0.045, 0.06, 0.075], [-0.060, -0.060, -0.064, -0.066, -0.052, -0.020])
    k = step(edge + 0.008, edge - 0.016, q[:, 2]) * step(0.95, 1.25, lip) * step(-0.172, -0.108, q[:, 2]) * (0.55 + 0.45 * step(-0.085, -0.11, q[:, 2]))
    return k * step(-0.078, -0.052, q[:, 1])


def slim(v, neck):
    """The neck widens towards the shoulders; the collar lies close to it there, so it stays slim instead."""
    d = (v - (neck + [0, 0.045, -0.012])) @ (np.array([0, 0.42, 1.0]) / math.hypot(1, 0.42))
    wide = 0.074 - 0.016 * step(0.045, -0.005, d)
    x, start = np.abs(v[:, 0]), wide - 0.018
    x = np.where((x > start) & (d < 0.045), start + 0.018 * np.tanh((x - start) / 0.018), x)
    return np.column_stack([np.sign(v[:, 0]) * x, v[:, 1:]])


def stubble(h, surface, mat):
    """Short hairs over jaw, lip and throat, dense enough to be a shadow."""
    chance = np.random.default_rng(7)
    e = h.middle("joint-r-eye")
    roots, ways, outs, lengths, colours = [], [], [], [], []
    for _ in range(70000):
        x, z = chance.uniform(-0.085, 0.085), chance.uniform(-0.172, -0.045)
        side = abs(x) > 0.055
        start, way = ((x, e[1] + 0.12, e[2] + z), (0, -1, 0)) if not side else ((math.copysign(0.14, x), e[1] - 0.02 + chance.uniform(-0.055, 0.03), e[2] + z), (-math.copysign(1, x), 0, 0))
        hit = surface.ray_cast(Vector(start), Vector(way))
        if not hit[0]:
            continue
        p, n = np.array(hit[0]), np.array(hit[1])
        q = p - [0, e[1], e[2]]
        if chance.uniform() > bearded(q[None])[0]:
            continue
        roots.append(p), outs.append(n)
        ways.append(np.array([q[0] * 4 + chance.normal(0, 0.3), 0.1, -1 + chance.normal(0, 0.25)]))
        lengths.append(0.0028 * chance.uniform(0.5, 1.2))
        colours.append(np.array([0.33, 0.22, 0.155]) * chance.uniform(0.8, 1.5))
    return strokes("stubble", roots, ways, outs, lengths, 0.00026, linear(np.array(colours)), mat, lift=0.0007, segments=1)


def person():
    h = human()
    h.moves = settle(h, lids=0.02, warm=(0.24, 0.30), shut=0.30, mouthPress=-0.15, mouthClose=0.08, mouthLowerDown=-0.20, mouthUpperUp=-0.15, eyeWide=(0.14, 0.10))
    m = marks(h)
    e = m["r-eye"]
    p = Person("reyes", h, Bones(h))
    skull = scalp(h)
    base = skin()
    old = pixels(SYSTEM / "skins/old_caucasian_male/old_lightskinned_male_diffuse.png")
    rough = wrinkles(base * 0.65 + old * 0.35)
    grey = (base @ [0.3, 0.5, 0.2])[..., None]
    base = np.clip((grey + (base - grey) * 1.22) * [0.97, 0.90, 0.86], 0, 1)
    flesh = painted("flesh", image=picture("skin", base), bump=picture("rough", rough, False), relief=0.0012, grain=(1400, 0.00012))
    oil = (0.17, 0.16, 0.17)
    spots = (
        ((0, e[1] + 0.055, e[2] - 0.040), (0.022, 0.025, 0.018), (1.12, 0.88, 0.84)),
        ((0.047, e[1] + 0.01, e[2] - 0.042), (0.026, 0.03, 0.020), (1.14, 0.88, 0.82)),
        ((0.080, e[1] - 0.09, e[2] - 0.025), (0.016, 0.03, 0.035), (1.15, 0.82, 0.76)),
        ((e[0], e[1] + 0.01, e[2] - 0.019), (0.018, 0.02, 0.007), (0.98, 0.91, 0.91)),
        ((e[0], e[1] + 0.01, e[2] + 0.012), (0.020, 0.02, 0.006), (0.95, 0.87, 0.85)),
        ((0, e[1] + 0.03, e[2] - 0.110), (0.060, 0.05, 0.022), (0.86, 0.86, 0.88)),
    )
    hairs = painted("hairs")

    def smudges(v):
        c = np.ones((len(v), 3))
        # oil, wiped across the cheek with two fingers
        q = v - [0, e[1], e[2]]
        for (x0, z0), (x1, z1), wide, k in (((0.071, -0.036), (0.034, -0.052), 0.0042, 0.85), ((0.064, -0.047), (0.043, -0.057), 0.0034, 0.7), ((-0.044, 0.050), (-0.022, 0.055), 0.0040, 0.7)):
            way = np.array([x1 - x0, z1 - z0])
            long = np.linalg.norm(way)
            t = ((q[:, [0, 2]] - [x0, z0]) @ way) / long**2
            off = np.abs((q[:, 0] - x0) * way[1] - (q[:, 2] - z0) * way[0]) / long
            near = np.nonzero((t > -0.3) & (t < 1.3) & (off < wide * 2) & (q[:, 1] > -0.05))[0]
            w = np.array([noise.noise(Vector((t[i] * 2.5, off[i] * 900, k * 9))) * 0.55 + noise.noise(Vector(v[i]) * 500) * 0.25 for i in near])
            s = np.zeros(len(v))
            s[near] = step(1.0, 0.55, off[near] / wide + 0.5 * w) * step(-0.10, 0.03, t[near]) * step(1.15, 0.35, t[near] + 0.7 * w) * k
            c *= 1 + (np.array(oil) - 1) * s[:, None]
        c = c * under_hair(v, np.array([0, e[1] - 0.090, e[2] + 0.015]), hairline, (0.21, 0.21, 0.19))
        beard = bearded(v - [0, e[1], e[2]])[:, None]
        return c * (1 + (np.array([0.60, 0.57, 0.58]) - 1) * beard)

    fine_hair = lambda s: fuzz(h, s, np.array([0, e[1] - 0.090, e[2] + 0.015]), hairline, (0.26, 0.16, 0.09), hairs, 3200, spread=3.0, long=0.012)
    extra = [fine_hair, lambda s: brows(h, s, (0.21, 0.13, 0.08), (0.34, 0.215, 0.125), line=((-0.98, 1.27), (-0.25, 1.46), (0.85, 1.66), (1.90, 1.20)), thick=0.0072, long=0.0098, n=330, mat=hairs, width=0.00042), lambda s: stubble(h, s, hairs)]
    light = face(p, h, flesh, spots, extra, count=5780, below=-0.060, paint=smudges, throat=True)  # his open collar shows the neck
    moved(light, slim(points(light), m["neck"]))
    sunk(light, m["neck"] + [0, 0.055, -0.024], (0, 0.5, 1))  # under the shirt
    # the scalp under his hair lies lower, or it comes through here and there
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    v = points(light)
    q = v - mid
    high = np.degrees(np.arctan2(q[:, 2], np.hypot(q[:, 0], q[:, 1]))) - hairline(np.degrees(np.arctan2(q[:, 0], q[:, 1])))
    far = np.linalg.norm(q, axis=1)
    for i in np.nonzero(high > 1)[0]:  # and some of its few corners stand far out
        d = q[i] / far[i]
        hit = skull.ray_cast(Vector(mid + d * 0.4), Vector(-d))
        far[i] = min(far[i], np.linalg.norm(np.array(hit[0]) - mid)) - 0.007 * step(12, 24, high[i])
    moved(light, mid + q * (far / np.linalg.norm(q, axis=1))[:, None])

    hair(p, h, skull, hairs)
    dress(p, h, m, light)
    return p


def dress(p, h, m, light):
    neck, hip, elbow, wrist, shoulder, knee, e = (m[n] for n in ("neck", "pelvis", "r-elbow", "r-hand", "r-shoulder", "r-knee", "r-eye"))
    cloth = lambda name, c, g=0.0007: painted(name, c, grain=(430, g), stain=(((0.72, 0.62, 0.55), 7, 0.55), ((0.55, 0.45, 0.40), 23, 0.40)))
    orange, navy, brown = cloth("orange", ORANGE), cloth("navy", NAVY), painted("brown", BROWN, grain=(230, 0.0012), stain=(((0.6, 0.5, 0.42), 26, 0.7), ((1.0, 0.95, 0.85), 60, 0.2)))
    steel = painted("steel", (0.68, 0.70, 0.72), stain=(((0.70, 0.67, 0.64), 40, 0.45),), grain=(120, 0.0004))
    iron = painted("iron", (0.30, 0.31, 0.33), stain=(((0.6, 0.5, 0.45), 60, 0.7),))
    brass = painted("brass", (0.80, 0.58, 0.27), stain=(((0.5, 0.40, 0.32), 70, 0.8),))
    rubber = painted("rubber", (0.10, 0.10, 0.11))
    cyan, green, amber = painted("cyan", (0.25, 0.92, 1.0), tint=False), painted("green", (0.35, 1.0, 0.50), tint=False), painted("amber", (1.0, 0.55, 0.10), tint=False)

    # trousers: blue, orange down the outside, with seams between
    o = kept(h, trousers)
    fine = finer(o, 1)
    v, n = points(fine), normals(fine)
    c = np.ones((len(v), 3))
    out = np.abs(v[:, 0]) - (0.150 + 0.030 * step(0.6, 0.95, v[:, 2]) - 0.012 * step(0.6, 0.3, v[:, 2])) - 0.35 * np.maximum(0, np.abs(v[:, 1] - 0.02) - 0.09)
    side = step(-0.002, 0.003, out)
    c = c * (1 - side[:, None]) + (linear(np.array(ORANGE)) / linear(np.array(NAVY)))[None] * side[:, None]
    v = v + n * (0.0012 * side - 0.0022 * np.exp(-((out / 0.004) ** 2)))[:, None]
    moved(fine, v)
    fine.data.materials.append(navy)
    p.part(fewer(o, 1050), tinted(fine, c), "cloth", 0.55)
    o = kept(h, shoes)
    o.data.materials.append(painted("boots", (0.24, 0.20, 0.17), grain=(160, 0.0010), stain=(((0.6, 0.5, 0.4), 14, 0.8),)))
    p.part(fewer(o, 500), o, "leather", 0.30)

    # the shirt, seen in the collar only
    shirt = tights(h, lambda c: (c[:, 2] > 1.24) & (np.abs(c[:, 0]) < 0.12) & (c[:, 1] > 0.0), 1, 0.005, "shirt")
    cut(shirt, neck + [0, 0.055, -0.018], (0, 0.5, 1))
    drop(shirt, lambda c: np.abs(c[:, 0]) > 0.030 + 0.062 * step(1.27, 1.42, c[:, 2]))
    v = points(shirt)
    k = step(neck[2] - 0.085, neck[2] - 0.040, v[:, 2])[:, None]
    moved(shirt, v * (1 - k) + slim(v, neck) * k)
    fine = finer(shirt, 2)
    fine.data.materials.append(painted("shirt", SHIRT, grain=(500, 0.0008)))
    p.part(fewer(shirt, 260), fine, "cloth", 0.7)

    # the jacket: blue shoulders, elbows and flanks, grey bands that shine
    o = kept(h, jacket)
    hem(o, width=0.014, inward=0.005)
    fine = finer(o, 1)
    v, n = points(fine), normals(fine)
    q = folded(v)
    up = along(q, shoulder, elbow)
    arm = step(0.17, 0.20, q[:, 0])
    yoke = q[:, 2] - (neck[2] - 0.075 + 0.10 * np.maximum(0, 0.10 - q[:, 0]) + 0.02 * (v[:, 1] < 0.03))
    flank = 0.105 + 0.05 * step(1.05, 1.30, v[:, 2]) - np.abs(v[:, 0])
    blue = np.zeros(len(v))
    seam = np.zeros(len(v))
    for d, where in ((yoke, np.ones(len(v))), (-flank - 0.004, (1 - arm) * (v[:, 2] < 1.27))):
        blue = np.maximum(blue, step(-0.002, 0.003, d) * where)
        seam += np.exp(-((d / 0.0035) ** 2)) * where
    c = np.ones((len(v), 3)) * (1 - blue[:, None]) + (linear(np.array(NAVY) * 1.12) / linear(np.array(ORANGE)))[None] * blue[:, None]
    on_arm = np.linalg.norm(q - shoulder - up[:, None] * (elbow - shoulder), axis=1) < 0.092
    band = step(0.030, 0.026, np.abs(up - 0.50) * np.linalg.norm(elbow - shoulder)) * on_arm
    shine = np.array([0.62, 0.66, 0.68])
    c = c * (1 - band[:, None]) + (linear(np.array(NAVY)) / linear(np.array(ORANGE)))[None] * band[:, None]
    stripe = step(0.012, 0.009, np.abs(up - 0.50) * np.linalg.norm(elbow - shoulder)) * on_arm
    c = c * (1 - stripe[:, None]) + (linear(shine) / linear(np.array(ORANGE)))[None] * stripe[:, None]
    middle = np.exp(-((v[:, 0] / 0.0035) ** 2)) * (v[:, 1] > 0) * (v[:, 2] < 1.27)
    v = v - n * (0.0022 * np.minimum(1, seam) + 0.003 * middle)[:, None] + n * (0.0014 * band)[:, None]
    moved(fine, v)
    fine.data.materials.append(orange)
    low = fewer(o, 2450)
    v = points(low)
    up = np.array([0, 0.42, 1.0]) / math.hypot(1, 0.42)
    high = (v - (neck + [0, 0.045, -0.012])) @ up  # nothing of it stands up through the collar
    moved(low, v - up * (np.maximum(0, high + 0.004) * (np.abs(v[:, 0]) < 0.14))[:, None])
    p.part(low, tinted(fine, c), "cloth", 0.72)
    coat, legs = tree(o), tree(bpy.data.objects["trousers_low"])
    def add(o, fine, kind, density=0.8, layer="gear", at=None, bone=None, **more):
        w = None if at is None else weights_at(p, o, at)
        p.part(o, fine, kind, density, layer=layer, weights=w, bone=bone, **more)

    # a high collar, open, orange inside and out
    up = np.array([0, 0.42, 1.0]) / math.hypot(1, 0.42)
    a = np.linspace(math.radians(30), math.radians(330), 38)
    band = collar("collar", coat, neck + [0, 0.045, -0.012], up, a, [(-0.004, -0.034), (0.002, 0.004), (0.008, 0.032), (0.016, 0.054), (0.018, 0.0575), (0.013, 0.058), (0.007, 0.052), (0.000, 0.028), (-0.006, 0.004)], orange, loops=10)
    facing_out(band, neck)
    add(band, finer(band), "cloth", 0.95, "collar")
    zipper = patch("zip", coat, lambda u, t: (0.007 * (u * 2 - 1), 0.5, 1.02 + 0.245 * t), 12, 2, 0.003, painted("zip", (0.55, 0.56, 0.56), grain=(900, 0.0016)), thick=0.003)
    add(facing(zipper, (0, 1, 0)), None, "metal", 0.9, "zip")
    pull = block("pull", (0.008, 0.003, 0.024), placed_on(coat, (0, 0.5, 1.262), (0, -1, 0))[0] + [0, 0.007, -0.010], steel)
    add(pull, None, "metal", 1.0, at=(0, 0.12, 1.26))

    for s in (1, -1):  # its open edges, turned, with the teeth of the zip on them
        zs = np.linspace(1.265, neck[2] - 0.030, 14)
        line = front(o, s, zs, 0.010)
        outs = [np.array(coat.find_nearest(Vector(q))[1]) for q in line]
        strip_ = [[q + n * a + np.array([-s * b, 0, 0]) for q, n in zip(line, outs)] for a, b in ((-0.004, 0.0060), (0.0070, 0.0070), (0.0095, 0.0010), (0.0085, -0.013), (0.0000, -0.017))]
        add(facing(grid("edge", np.array(strip_), navy), (0, 1, 0)), None, "cloth", 0.9, "collar")
        teeth = [[q + n * a + np.array([-s * b, 0, 0]) for q, n in zip(line, outs)] for a, b in ((0.003, 0.0115), (0.0062, 0.0110), (0.0062, 0.0065))]
        add(facing(grid("teeth", np.array(teeth), bpy.data.materials["zip"]), (0, 1, 0)), None, "metal", 0.9, "zip")

    # pads on shoulders, elbows and knees
    for s in (1, -1):
        c = shoulder * [s, 1, 1] + [s * 0.045, 0, 0.0]
        way = np.array([-s * 0.62, 0.0, -0.78])
        x, y = np.array([s * 0.78, 0, -0.62]), np.array([0, 1.0, 0])
        round_ = lambda u, t: (lambda a, b: (a * math.sqrt(1 - b * b * 0.42), b * math.sqrt(1 - a * a * 0.42)))(u * 2 - 1, t * 2 - 1)
        def at(u, t, c=c, way=way, x=x, y=y):
            a, b = round_(u, t)
            return c - way * 0.3 + x * a * 0.062 + y * b * 0.060
        pad = patch("pad", coat, at, 7, 7, lambda u, t: 0.010 + 0.003 * math.sin(math.pi * u) * math.sin(math.pi * t), navy, way=way, thick=0.010)
        add(facing(pad, -way), finer(pad), "cloth", 0.75, "pads")
        if s == 1:
            c, d = elbow * [s, 1, 1], elbow * [s, 1, 1] - shoulder * [s, 1, 1]
            x = d / np.linalg.norm(d)
            way = np.array([-0.25, 0.92, 0.30])
            way -= x * (way @ x)
            y = np.cross(way, x)
            def at(u, t, c=c, way=way, x=x, y=y):
                a, b = round_(u, t)
                return c - way * 0.3 + x * a * 0.050 + y * b * 0.036
            pad = patch("pad", coat, at, 7, 6, lambda u, t: 0.007, navy, way=way, thick=0.009)
            add(facing(pad, -way), finer(pad), "cloth", 0.75, "pads")
        c = knee * [s, 1, 1]
        def at(u, t, c=c):
            a, b = round_(u, t)
            return c + np.array([a * 0.055, 0.5, b * 0.075 + 0.005])
        pad = patch("pad", legs, at, 7, 6, lambda u, t: 0.012 + 0.012 * math.sin(math.pi * u) * math.sin(math.pi * t), steel, thick=0.011)
        add(facing(pad, (0, 1, 0)), finer(pad), "metal", 0.4, "pads", at=c + [0, 0.05, -0.02])

    # harness: over both shoulders, across the chest and down to the belt
    for s in (1, -1):
        b = webbing("strap", coat, over_shoulder(coat, (s * 0.114, s * 0.128, s * 0.050), hip[2] + 0.065, hip[2] + 0.065, neck[2] - 0.13), 0.036, brown, 0.0040, 30, over=0.011)
        add(b, None, "leather", 0.72, "straps", ao=0.5)
    b = webbing("strap", coat, [(-0.115, 0.2, 1.235), (-0.05, 0.2, 1.232), (0.05, 0.2, 1.232), (0.115, 0.2, 1.235)], 0.026, brown, 0.0040, 9, over=0.007)
    add(b, None, "leather", 0.72, "straps2", ao=0.5)
    c, n = placed_on(coat, (0, 0.5, 1.232), (0, -1, 0))
    add(block("clasp", (0.050, 0.010, 0.032), c + n * 0.009, steel, way=n, bevel=0.003), None, "metal", 0.8, at=c)
    add(block("clasp", (0.020, 0.012, 0.020), c + n * 0.010, iron, way=n, bevel=0.002), None, "metal", 0.8, at=c)
    # on his right a bag with a green display, on his left a lamp and a gauge
    c, n = placed_on(coat, (0.112, 0.5, 1.165), (0, -1, 0))
    n = n * [0.6, 1, 0.3]
    n /= np.linalg.norm(n)
    for x, kind in zip(pouch(c, n, (0.078, 0.036, 0.100), brown, brown, brass), ("leather", "leather", "metal")):
        add(x, None, kind, 0.8, at=c)
    s, u, w = frame(n)
    k = c + n * 0.037 + u * 0.033
    add(block("case", (0.060, 0.012, 0.030), k, iron, way=n, bevel=0.003), None, "metal", 0.8, at=c)
    add(block("display", (0.048, 0.003, 0.019), k + n * 0.0060, green, way=n, bevel=0), None, "glow", 0.9, at=c)
    c, n = placed_on(coat, (-0.112, 0.5, 1.215), (0, -1, 0))
    n = n * [0.6, 1, 0.3]
    n /= np.linalg.norm(n)
    s, u, w = frame(n)
    add(block("box", (0.056, 0.022, 0.108), c + n * 0.012 - u * 0.018, iron, way=n, bevel=0.005), None, "metal", 0.8, at=c)
    k = c + n * 0.022 + u * 0.012
    add(turned_part("ring", k, n, [(0, 0.025), (0.008, 0.025), (0.010, 0.021), (0.007, 0.0175), (0.004, 0.0175)], steel, 16), None, "metal", 0.9, at=c)
    add(turned_part("lamp", k + n * 0.004, n, [(0, 0.0178), (0.004, 0.012), (0.0055, 0.0)], cyan, 12), None, "glow", 1.0, at=c)
    for i in range(3):
        add(block("key", (0.009, 0.004, 0.007), c + n * 0.024 - u * 0.036 + s * (i - 1) * 0.014, (amber, steel, steel)[i], way=n, bevel=0), None, ("glow", "metal", "metal")[i], 1.0, at=c)
    hose = curve([c + n * 0.012 - u * 0.070, c + n * 0.022 - u * 0.105, c + n * 0.018 - u * 0.135 + s * 0.004, c + n * 0.008 - u * 0.165], 9)
    add(tube("hose", hose, 0.0055, 6, rubber), None, "leather", 0.8, at=c - [0, 0, 0.08])

    # the belt and what hangs on it
    z = hip[2] + 0.062
    a = np.linspace(0, 2 * math.pi, 41)
    belt = collar("belt", tree(o, bpy.data.objects["trousers_low"]), (0, 0.02, z), (0, 0.05, 1), a, [(0.003, -0.025), (0.015, -0.023), (0.016, 0.023), (0.003, 0.025)], brown, loops=14)
    facing_out(belt, np.zeros(3))
    add(belt, None, "leather", 0.7, "belt", ao=0.5)
    girdle = tree(belt)
    c, n = placed_on(girdle, (0, 0.6, z), (0, -1, 0))
    add(block("buckle", (0.062, 0.010, 0.044), c + n * 0.006, steel, way=n, bevel=0.004), None, "metal", 0.8, bone="pelvis")
    add(block("buckle", (0.030, 0.012, 0.024), c + n * 0.008, iron, way=n, bevel=0.003), None, "metal", 0.8, bone="pelvis")
    for deg, size, drop_ in ((38, (0.070, 0.040, 0.085), -0.020), (80, (0.085, 0.048, 0.110), -0.035), (-38, (0.066, 0.038, 0.080), -0.018), (-84, (0.09, 0.05, 0.11), -0.03)):
        r = math.radians(deg)
        c, n = placed_on(girdle, (math.sin(r) * 0.6, 0.02 + math.cos(r) * 0.6, z), (-math.sin(r), -math.cos(r), 0))
        n = np.array([math.sin(r), math.cos(r), 0.05])
        for x, kind in zip(pouch(c + [0, 0, drop_], n, size, brown, brown, brass), ("leather", "leather", "metal")):
            add(x, None, kind, 0.6, bone="pelvis")
    # the holster on his right thigh with a spanner and two drivers
    c, n = placed_on(legs, (0.7, 0.03, 0.80), (-1, 0, 0))
    side = weights_at(p, belt, np.array([0.17, 0.03, 0.78]))[:1]
    def on_leg(o, kind, d=0.6):
        p.part(o, None, kind, d, layer="gear", weights=np.repeat(side, len(o.data.vertices), 0))
    on_leg(block("holster", (0.095, 0.042, 0.150), c + n * 0.020, brown, way=n, bevel=0.007, taper=1.12), "leather")
    on_leg(block("holster", (0.080, 0.020, 0.085), c + n * 0.045 + [0, 0, -0.018], brown, way=n, bevel=0.005, taper=1.1), "leather")
    s, u, w = frame(n)
    for x, col in ((-0.028, painted("red", (0.85, 0.16, 0.08))), (-0.006, painted("yellow", (0.95, 0.68, 0.12)))):
        on_leg(turned_part("driver", c + n * 0.032 + s * x + u * 0.060, u + n * 0.08, [(0, 0.007), (0.024, 0.0105), (0.044, 0.0105), (0.050, 0.006), (0.051, 0)], col, 8), "leather")
    on_leg(block("spanner", (0.014, 0.006, 0.075), c + n * 0.026 + s * 0.024 + u * 0.090, steel, way=n, up=u, bevel=0.002), "metal")
    on_leg(ring("spanner", c + n * 0.026 + s * 0.024 + u * 0.136, n, 0.012, 0.005, steel, 10, 5), "metal")
    turn_ = np.linspace(0, 2 * math.pi, 19)
    thigh = collar("thigh", legs, (0.118, 0.025, 0.745), (0, 0, 1), turn_, [(0.001, -0.015), (0.006, -0.014), (0.006, 0.014), (0.001, 0.015)], brown, start=0.112)
    add(facing_out(thigh, np.array([0.118, 0.025, 0])), None, "leather", 0.5, "straps")

    glove(p, h, elbow, wrist, brown, iron)
    forearm(p, h, elbow * [-1, 1, 1], coat, steel, iron, brass, rubber, brown, cyan, amber)
    headset(p, h, light, steel, iron, rubber, cyan, brass)


def glove(p, h, elbow, wrist, brown, iron):
    """A thick leather glove with a wide cuff, plates on the knuckles."""
    low, high, used = bodypart(h, "glove", lambda c: c[0] > 0.2 and along(c, elbow, wrist) > 0.70, 2)
    for o in (low, high):
        v = points(o)
        t = along(v, elbow, wrist)
        n = normals(o)
        thick = 0.0036 * step(0.75, 0.95, t)
        v = v + n * thick[:, None]
        if o is high:
            # it creases at the wrist and across the palm
            v = v + n * (0.0014 * np.exp(-(((t - 1.02) / 0.10) ** 2)) * np.sin(t * 190 + 3 * np.sin(v[:, 1] * 70)))[:, None]
        moved(o, v)
    light = fewer(low, 1050)
    bpy.data.objects.remove(low)
    light.name = "glove"
    high.data.materials.append(brown)
    p.part(light, high, "leather", 1.15)
    axis = (wrist - elbow) / np.linalg.norm(wrist - elbow)
    long = np.linalg.norm(wrist - elbow)
    shape_ = [(0.50, 0.050), (0.505, 0.054), (0.53, 0.055), (0.56, 0.053), (0.75, 0.044), (0.90, 0.039), (0.94, 0.0405), (0.97, 0.037)]
    cuff = turned_part("cuff", elbow, axis, [(t * long, r) for t, r in shape_], brown, 18)
    w = np.where((along(points(cuff), elbow, wrist) > 0.6)[:, None], p.bones.only(len(cuff.data.vertices), "twist_r"), 0.5 * p.bones.only(len(cuff.data.vertices), "twist_r") + 0.5 * p.bones.only(len(cuff.data.vertices), "lowerarm_r"))
    p.part(cuff, finer(cuff, 1), "leather", 1.0, weights=w)
    hand = tree(light)
    back = -np.cross(p.bones.head["index_01_r"] - wrist, p.bones.head["pinky_01_r"] - wrist)
    back /= np.linalg.norm(back)
    for f in ("index", "middle", "ring", "pinky"):
        k = p.bones.head[f"{f}_01_r"]
        c, n = placed_on(hand, k + back * 0.1, -back)
        o = turned_part("knuckle", c - n * 0.002, n, [(0, 0.0105), (0.004, 0.0095), (0.0065, 0.005), (0.007, 0)], iron, 8)
        p.part(o, None, "metal", 1.0, layer="gear", bone="hand_r")
    c, n = placed_on(hand, (wrist * 0.45 + p.bones.head["middle_01_r"] * 0.55) + back * 0.1, -back)
    s = (p.bones.head["middle_01_r"] - wrist) / np.linalg.norm(p.bones.head["middle_01_r"] - wrist)
    p.part(block("plate", (0.050, 0.006, 0.044), c + n * 0.002, brown, way=n, up=s, bevel=0.003), None, "leather", 1.0, layer="gear", bone="hand_r")


def display(elbow, wrist):
    """The middle of the glass on the back of his left forearm, and the ways to the side (to the wrist), up and out of it."""
    elbow, wrist = np.array(elbow), np.array(wrist)
    long = np.linalg.norm(wrist - elbow)
    axis = (wrist - elbow) / long
    fore = np.array([0, 1.0, 0]) - axis * axis[1]
    fore /= np.linalg.norm(fore)
    over = np.cross(axis, fore)
    over *= 1 if over[2] > 0 else -1
    s, u, _ = (np.array(x) for x in frame(over, fore if fore[2] > 0 else -fore))
    return elbow + axis * long * 0.52 + over * (0.047 + GLASS), s, u, over


def forearm(p, h, elbow, coat, steel, iron, brass, rubber, brown, cyan, amber):
    """What he built when he lost his own: struts and a piston, hoses, a display, a wrist of brass, and fingers with a joint for each."""
    b = p.bones
    wrist = b.head["hand_l"]
    axis = (wrist - elbow) / np.linalg.norm(wrist - elbow)
    long = np.linalg.norm(wrist - elbow)
    at = lambda t: elbow + axis * long * t
    fore = np.array([0, 1.0, 0]) - axis * axis[1]
    fore /= np.linalg.norm(fore)
    over = np.cross(axis, fore)
    over *= 1 if over[2] > 0 else -1  # out of the back of the forearm, up
    def add(o, kind, bone, density=1.0, **more):
        p.part(outward(o) if kind != "leather" else o, None, kind, density, layer="arm", bone=bone, reach=0.006, **more)
    near, far = "lowerarm_l", "twist_l"
    # the socket his own arm sits in
    add(turned_part("socket", at(0), axis, [(0.13 * long, 0.040), (0.14 * long, 0.054), (0.20 * long, 0.056), (0.33 * long, 0.052), (0.36 * long, 0.047), (0.37 * long, 0.030)], brown, 16), "leather", near)
    for t, r in ((0.17, 0.0575), (0.32, 0.0545)):
        add(ring("clamp", at(t), axis, r, 0.0035, brass, 14, 4, tall=1.0), "metal", near)
    # housing, waist, wrist
    add(turned_part("housing", at(0), axis, [(0.36 * long, 0.028), (0.37 * long, 0.042), (0.52 * long, 0.044), (0.55 * long, 0.040), (0.56 * long, 0.026)], steel, 12), "metal", near)
    add(turned_part("core", at(0), axis, [(0.55 * long, 0.019), (0.90 * long, 0.017)], iron, 10), "metal", far)
    for i, q in enumerate((0.6, 2.3, 3.9, 5.4)):
        d = fore * math.cos(q) + over * math.sin(q)
        rod = np.array([at(0.53) + d * 0.033, at(0.90) + d * 0.024])
        if i % 2:
            add(tube("strut", np.linspace(*rod, 3), 0.0055, 6, steel), "metal", far)
        else:
            add(turned_part("piston", rod[0], rod[1] - rod[0], [(0, 0.0085), (0.052, 0.0085), (0.054, 0.0045), (np.linalg.norm(rod[1] - rod[0]), 0.0042)], brass if i else iron, 8), "metal", far)
    for q, r, col in ((1.4, 0.0045, rubber), (3.1, 0.0045, rubber), (4.6, 0.0036, painted("red", (0.75, 0.14, 0.08)))):
        d = fore * math.cos(q) + over * math.sin(q)
        path = curve([at(0.34) + d * 0.050, at(0.45) + d * 0.060, at(0.66) + d * 0.052, at(0.86) + d * 0.034, at(0.95) + d * 0.024], 10)
        add(tube("hose", path, r, 6, col), "leather", far, weights=None)
    add(turned_part("wrist", at(0), axis, [(0.88 * long, 0.018), (0.885 * long, 0.030), (0.93 * long, 0.032), (0.955 * long, 0.029), (0.96 * long, 0.024), (0.99 * long, 0.026), (1.02 * long, 0.022), (1.025 * long, 0.0)], brass, 14), "metal", far)
    # the display, on the back of the forearm where he can read it
    c, s, u, _ = display(elbow, wrist)
    c, up = c - over * GLASS, u
    add(block("frame", (0.088, 0.016, 0.060), c + over * 0.004, steel, way=over, up=up, bevel=0.005), "metal", far)
    screen = block("screen", (0.066, 0.003, 0.042), c + over * 0.0125, cyan, way=over, up=up, bevel=0)
    add(screen, "glow", far)
    for k in range(3):
        add(block("line", (0.020 + 0.012 * k, 0.001, 0.0026), c + over * 0.0144 + u * (0.012 - 0.009 * k) - s * (0.018 - 0.006 * k), iron, way=over, up=up, bevel=0), "metal", far)
    for k, col in ((-1, amber), (1, brass)):
        add(turned_part("knob", c + over * 0.010 + s * 0.039 + u * 0.013 * k, over, [(0, 0.005), (0.005, 0.005), (0.006, 0.0)], col, 8), "glow" if col is amber else "metal", far)
    # the hand
    f, n = b.head["middle_01_l"] - wrist, None
    n = -np.cross(b.head["index_01_l"] - wrist, b.head["pinky_01_l"] - wrist)
    n /= np.linalg.norm(n)  # out of the palm
    across = b.head["index_01_l"] - b.head["pinky_01_l"]
    wide = np.linalg.norm(across)
    f /= np.linalg.norm(f)
    mid = (wrist + (b.head["index_01_l"] + b.head["pinky_01_l"]) / 2) / 2
    size = np.linalg.norm((b.head["index_01_l"] + b.head["pinky_01_l"]) / 2 - wrist)
    add(block("palm", (wide * 1.22, 0.024, size * 0.92), mid + f * 0.006, iron, way=n, up=f, bevel=0.006, taper=1.08), "metal", "hand_l")
    add(block("back", (wide * 0.98, 0.010, size * 0.62), mid - n * 0.014 + f * 0.004, steel, way=-n, up=f, bevel=0.004), "metal", "hand_l")
    add(turned_part("eye", mid - n * 0.018, -n, [(0, 0.011), (0.004, 0.011), (0.005, 0.008), (0.0035, 0.007)], brass, 10), "metal", "hand_l")
    add(turned_part("eye", mid - n * 0.0185, -n, [(0, 0.0072), (0.003, 0.004), (0.0035, 0.0)], cyan, 8), "glow", "hand_l")
    for name, r in (("index", 0.0088), ("middle", 0.0092), ("ring", 0.0088), ("pinky", 0.0078), ("thumb", 0.0102)):
        for j in (1, 2, 3):
            bone = f"{name}_0{j}_l"
            a, z = b.head[bone], b.tail[bone]
            d = (z - a) / np.linalg.norm(z - a)
            l = np.linalg.norm(z - a) + (0.004 if j == 3 else 0)
            k = r * (1.06 - 0.09 * j)
            hinge = np.cross(d, n)
            hinge /= np.linalg.norm(hinge)
            add(turned_part("joint", a - hinge * k * 0.98, hinge, [(0, 0), (0, k * 0.80), (k * 1.96, k * 0.80), (k * 1.96, 0)], brass, 6), "metal", bone, 0.8)
            prof = [(k * 0.55, 0), (k * 0.55, k * 0.72), (k * 0.9, k), (l - k * 0.9, k * 0.92), (l - k * 0.5, k * 0.6), (l - k * 0.5, 0)] if j < 3 else [(k * 0.55, 0), (k * 0.55, k * 0.72), (k * 0.9, k), (l - k, k * 0.86), (l - k * 0.3, k * 0.55), (l, 0)]
            add(turned_part("link", a, d, prof, steel if j < 3 else rubber, 6), "metal" if j < 3 else "leather", bone, 0.8)


def headset(p, h, light, steel, iron, rubber, cyan, brass):
    e = h.middle("joint-r-eye")
    b = h.on[h.groups["body"]]
    ears = {}
    for s in (1, -1):
        q = b[(b[:, 0] * s > 0.070) & (np.abs(b[:, 2] - e[2] + 0.018) < 0.045)]
        ears[s] = np.array([s * (np.percentile(np.abs(q[:, 0]), 90)), q[:, 1].mean(), q[:, 2].mean()])
    def add(o, kind, **more):
        p.part(outward(o), None, kind, 1.2, layer="headset", bone="head", reach=0.006, **more)
    top = np.array([0, ears[1][1] + 0.012, e[2] + 0.150])
    r = ears[1]
    arc = curve([ears[-1] + [-0.012, 0, 0.040], [-0.098, r[1] + 0.006, e[2] + 0.075], [-0.060, r[1] + 0.012, e[2] + 0.128], top, [0.060, r[1] + 0.012, e[2] + 0.128], [0.098, r[1] + 0.006, e[2] + 0.075], ears[1] + [0.012, 0, 0.040]], 19)
    ups = arc - [0, r[1], e[2] + 0.03]
    band = tube("band", arc, 0.0125, 6, iron, flat=0.36, up=ups)
    add(band, "leather")
    pad = tube("band", curve(arc[5:14] - (ups[5:14] / np.linalg.norm(ups[5:14], axis=1, keepdims=True)) * 0.006, 9), 0.014, 6, rubber, flat=0.45, up=ups[5:14])
    add(pad, "leather")
    for s in (1, -1):
        c, w = ears[s], np.array([s * 1.0, 0.10, 0.06])
        add(turned_part("cushion", c - w * 0.012, w, [(0, 0.028), (0.002, 0.036), (0.012, 0.038), (0.018, 0.033)], rubber, 16), "leather")
        add(turned_part("cup", c + w * 0.004, w, [(0, 0.033), (0.012, 0.0335), (0.020, 0.028), (0.022, 0.021), (0.019, 0.0195)], steel, 16), "metal")
        add(turned_part("glow", c + w * 0.020, w, [(0.0, 0.020), (0.003, 0.0195), (0.003, 0.0125), (0.001, 0.012)], cyan, 16), "glow")
        add(turned_part("cap", c + w * 0.019, w, [(0, 0.0125), (0.006, 0.0115), (0.0075, 0.009), (0.008, 0)], brass if s == 1 else iron, 12), "metal")
        add(block("arm", (0.016, 0.009, 0.050), c + [s * 0.013, 0, 0.034], steel, way=w, bevel=0.003), "metal")
    c = ears[1]
    lips = h.middle("joint-mouth")
    end = np.array([0.036, lips[1] + 0.050, e[2] - 0.088])
    path = curve([c + [0.012, 0.012, -0.026], c + [0.008, 0.045, -0.052], end + [0.028, -0.026, 0.004], end], 12)
    add(tube("boom", path, 0.0021, 5, iron), "metal")
    d = path[-1] - path[-2]
    add(turned_part("mike", end - d * 0.3, d, [(0, 0.004), (0.003, 0.0062), (0.014, 0.0062), (0.018, 0.004), (0.019, 0)], rubber, 8), "leather")
    add(turned_part("dot", end + d / np.linalg.norm(d) * 0.004, d, [(0, 0.0066), (0.003, 0.0066)], cyan, 8), "glow")


REST = {
    "hips": (0.0, 0, -0.014, 0, 1.0, 2), "chest": (2, -1, 0), "head": (3, 0, -9), "with": 0.85, "eyes": (0.43, 2.0, 1.37),
    "shoulder_l": (-3, 2), "shoulder_r": (-3, 2), "elbow_l": (-0.75, -0.55, -0.35), "elbow_r": (0.80, -0.60, -0.25),
    "hand_r": (0.235, 0.165, 1.045, -0.62, 0.62, -0.48, -0.55, -0.62, -0.10), "hand_l": (-0.285, 0.190, 0.965, 0.12, 0.62, -0.78, 0.96, -0.15, 0.03),
    "touch": (0, 0, 0, 0.06, -0.25, -0.88, -0.40, 0, 0.40, -0.90),  # over the display, the finger flat across it, the palm down
    "fingers_l": moves.HANDS["hold"], "fingers_r": moves.HANDS["hold"], "foot_l": (-0.03, 0.02, 0, 12), "foot_r": (0.02, 0, 0, 14),
}


def animate(arm):
    b = moves.Body(arm)
    b.display = ("twist_l", *display(b.head["lowerarm_l"], b.head["hand_l"]))
    me = (0.43, 2.0, 1.37)  # both cameras of his room stand to his right
    turret = (-2.2, -1.2, 2.3)
    moves.act(b, "idle", 11, {
        "hips": [(0, REST["hips"]), (2.8, (0.032, 0, -0.018, 0, 2.2, 4)), (5.8, (0.028, 0.004, -0.018, 0, 2, 3)), (8.6, (-0.026, 0, -0.018, 0, -1.8, -2))],
        "chest": [(0, (2, -1, 0)), (3.2, (1, -3, -3)), (5.4, (3, -2, 6)), (7.0, (4, -1, 5)), (9, (2, 1, 0))],
        "head": [(0, (3, 0, -9)), (2.4, (1, 3, -11)), (3.9, (2, 2, -9)), (5.0, (-4, 1, 28)), (6.1, (-5, 1, 30)), (7.2, (5, -3, -8)), (8.8, (2, -4, -9)), (10, (3, 0, -10))],
        "eyes": [(0, me), (4.4, me), (4.55, turret), (6.3, turret), (6.45, me)],
        "hand_l": [(0, REST["hand_l"]), (5.2, REST["hand_l"]), (6.2, (-0.245, 0.30, 1.075, 0.35, 0.90, 0.10, 0.55, -0.15, -0.80)), (7.5, (-0.245, 0.30, 1.080, 0.35, 0.90, 0.10, 0.55, -0.15, -0.80)), (8.8, REST["hand_l"])],
        "fingers_l": [(0, "hold"), (5.6, "hold"), (6.2, "open"), (6.7, "fist"), (7.2, "open"), (7.7, "calm"), (8.8, "hold")],
        "fingers_r": [(0, "hold"), (4, "calm"), (6, "hold")],
    }, REST, breath=3.7, seed=41)
    show = (-0.80, -0.30, 0.42, 0.18, 0.62, 0.76)  # an open hand towards what stands behind him
    higher = (-0.72, -0.35, 0.60, 0.15, 0.75, 0.64)
    front_r, front_l = (0.20, 0.92, 0.15, -0.55, -0.02, 0.84), (-0.20, 0.92, 0.15, 0.55, -0.02, 0.84)
    moves.act(b, "talk", 13, {
        "hips": [(0, REST["hips"]), (1.0, (0.0, 0.018, -0.02, 2, 0, 0)), (3.0, (-0.022, 0, -0.018, 0, -2, 7)), (5.4, (0.018, 0.015, -0.02, 2, 1, -2)), (8.0, (-0.022, 0, -0.018, 0, -2, 8)), (10.6, (0.008, 0.016, -0.02, 1, 0, 0)), (12.4, REST["hips"])],
        "chest": [(0, (2, -1, 0)), (0.9, (6, 0, -2)), (2.0, (4, 1, 0)), (3.0, (1, -3, 14)), (4.6, (3, -2, 10)), (5.6, (8, 1, -6)), (7.0, (6, 1, -5)), (8.0, (-1, -3, 17)), (9.6, (1, -2, 11)), (10.6, (5, 1, -1)), (12.3, (2, -1, 0))],
        "head": [(0, (3, 0, -9)), (0.6, (-2, 1, -9)), (1.2, (5, 3, -9)), (1.8, (0, 2, -9)), (2.9, (-2, 3, -16)), (3.7, (1, 4, -19)), (4.2, (1, 3, -17)), (4.8, (0, 4, -16)), (5.5, (6, -3, -6)), (6.0, (0, -3, -5)), (6.5, (5, -4, -6)), (7.1, (0, -2, -7)), (7.9, (-7, 0, 20)), (8.5, (-8, 1, 22)), (9.2, (0, 4, -19)), (10.1, (-1, 4, -18)), (10.7, (0, -6, -8)), (11.3, (5, -5, -9)), (12.3, (3, 0, -9))],
        "eyes": [(0, me), (7.6, me), (7.7, turret), (8.7, turret), (8.8, me)],
        "shoulder_l": [(0, (-3, 2)), (0.9, (0, 5)), (2.9, (5, -6)), (4.8, (4, -4)), (5.6, (-1, 3)), (8.0, (7, -7)), (9.8, (5, -4)), (10.7, (7, 4)), (11.4, (3, 3)), (12.4, (-3, 2))],
        "shoulder_r": [(0, (-3, 2)), (0.9, (0, 5)), (2.9, (-3, 0)), (5.5, (3, 8)), (7.1, (2, 7)), (8.2, (-3, 0)), (10.7, (7, 4)), (11.4, (3, 3)), (12.4, (-3, 2))],
        "elbow_l": [(0, REST["elbow_l"]), (0.9, (-0.7, -0.4, -0.6)), (3.0, (-0.35, -0.45, -0.85)), (4.9, (-0.4, -0.45, -0.8)), (5.7, REST["elbow_l"]), (8.0, (-0.35, -0.45, -0.85)), (9.8, (-0.4, -0.45, -0.8)), (12.4, REST["elbow_l"])],
        "elbow_r": [(0, REST["elbow_r"]), (0.9, (0.75, -0.4, -0.5)), (2.8, REST["elbow_r"]), (5.5, (0.8, -0.2, -0.55)), (8.0, REST["elbow_r"]), (10.7, (0.75, -0.4, -0.5)), (12.4, REST["elbow_r"])],
        "hand_l": [(0, REST["hand_l"]), (0.95, (-0.215, 0.36, 1.18, *front_l)), (1.5, (-0.235, 0.38, 1.13, *front_l)), (2.0, (-0.24, 0.36, 1.19, *front_l)),
                   (2.9, (-0.495, 0.24, 1.335, *show)), (3.5, (-0.515, 0.22, 1.360, *show)), (4.1, (-0.490, 0.24, 1.315, *show)), (4.7, (-0.495, 0.24, 1.34, *show)),
                   (5.7, (-0.265, 0.24, 1.04, 0.2, 0.85, -0.45, 0.85, -0.2, -0.1)), (7.0, (-0.265, 0.24, 1.04, 0.2, 0.85, -0.45, 0.85, -0.2, -0.1)),
                   (7.9, (-0.490, 0.20, 1.475, *higher)), (8.5, (-0.505, 0.18, 1.51, *higher)), (9.1, (-0.490, 0.20, 1.47, *higher)), (9.7, (-0.48, 0.21, 1.44, *higher)),
                   (10.7, (-0.29, 0.33, 1.20, -0.45, 0.80, 0.20, 0.10, -0.15, 0.95)), (11.3, (-0.285, 0.33, 1.17, -0.45, 0.80, 0.20, 0.10, -0.15, 0.95)), (12.5, REST["hand_l"])],
        "hand_r": [(0, REST["hand_r"]), (0.9, (0.205, 0.37, 1.19, *front_r)), (1.45, (0.225, 0.39, 1.13, *front_r)), (2.0, (0.215, 0.36, 1.18, *front_r)), (2.9, REST["hand_r"]), (4.7, REST["hand_r"]),
                   (5.5, (0.155, 0.40, 1.29, -0.12, 0.85, 0.42, -0.95, -0.15, 0.05)), (5.8, (0.150, 0.43, 1.23, -0.12, 0.95, 0.10, -0.95, -0.15, 0.05)), (6.15, (0.165, 0.40, 1.30, -0.12, 0.85, 0.42, -0.95, -0.15, 0.05)), (6.45, (0.155, 0.43, 1.235, -0.12, 0.95, 0.10, -0.95, -0.15, 0.05)), (7.0, (0.17, 0.39, 1.27, -0.12, 0.85, 0.42, -0.95, -0.15, 0.05)),
                   (8.1, REST["hand_r"]), (9.8, REST["hand_r"]), (10.7, (0.29, 0.33, 1.20, 0.45, 0.80, 0.20, -0.10, -0.15, 0.95)), (11.3, (0.285, 0.33, 1.17, 0.45, 0.80, 0.20, -0.10, -0.15, 0.95)), (12.5, REST["hand_r"])],
        "fingers_l": [(0, "hold"), (0.9, "open"), (2.0, "calm"), (2.8, "open"), (4.8, ("open", "calm", 0.5)), (5.6, "hold"), (7.0, "hold"), (7.8, ("open", "point", 0.25)), (8.6, "open"), (9.7, "calm"), (10.6, "open"), (11.4, "calm"), (12.5, "hold")],
        "fingers_r": [(0, "hold"), (0.9, "open"), (2.0, "calm"), (2.9, "hold"), (5.4, ("open", "calm", 0.35)), (7.0, "calm"), (8.1, "hold"), (10.6, "open"), (11.4, "calm"), (12.5, "hold")],
    }, REST, breath=3.3, calm=1.1, seed=53)
    # the left forearm across his chest, the display up; the forefinger of the glove taps on it and strokes over it
    across, lower = (-0.045, 0.395, 1.165, 0.80, 0.55, 0.20, 0.09, -0.15, -0.97), (-0.055, 0.395, 1.145, 0.80, 0.55, 0.20, 0.09, -0.15, -0.97)
    near = (-0.030, 0.38, 1.33, -0.75, 0.30, -0.58, -0.35, -0.35, -0.87)
    on, off = 0.0053, 0.026  # the tip of the bone: the finger is a little thicker
    over = (1, 0.0, 0.0, 0.045)
    high = (1, 0.0, 0.0, 0.09)
    touch = [(0, (0, *high[1:])), (0.25, (0, *high[1:])), (1.05, high), (1.3, (1, -0.010, 0.005, off))]
    for t, x, y in ((1.60, -0.012, 0.006), (2.12, 0.012, -0.004), (2.62, -0.012, 0.006), (7.40, 0.016, 0.006), (7.95, -0.002, 0.006), (8.45, 0.014, -0.006)):
        touch += [(t, (1, x, y, on)), (t + 0.15, (1, x, y, on)), (t + 0.34, (1, x + 0.002, y + 0.002, off))]
    for t, x, y, x2, y2 in ((3.20, 0.018, 0.002, -0.018, 0.000), (9.00, 0.002, -0.009, 0.000, 0.006)):
        touch += [(t, (1, x, y, on)), (t + 0.08, (1, x, y, on)), (t + 0.50, (1, x2, y2, on)), (t + 0.72, (1, x2, y2, off))]
    touch += [(4.9, over), (6.5, over), (7.12, (1, 0.014, 0.006, off)), (10.3, over), (11.3, over), (11.55, high), (12.5, (0, *high[1:]))]
    moves.act(b, "work", 13, {
        "with": [(0, 0.85), (1.0, 0.6), (11.6, 0.6), (12.6, 0.85)],
        "hips": [(0, REST["hips"]), (1.4, (0.02, 0.008, -0.018, 1, 1.5, 2)), (5.2, (-0.02, 0, -0.018, 0, -1.5, 8)), (7.4, (-0.015, 0.008, -0.018, 1, -1, 1)), (10.0, (-0.02, 0, -0.018, 0, -1.5, 8)), (12.4, REST["hips"])],
        "chest": [(0, (2, -1, 0)), (1.3, (9, 1, 2)), (4.0, (10, 0, 3)), (5.1, (0, -2, 13)), (6.4, (0, -2, 13)), (7.4, (9, 1, 1)), (9.2, (10, 1, 2)), (10.0, (0, -3, 14)), (11.2, (1, -2, 12)), (12.4, (2, -1, 0))],
        "head": [(0, (3, 0, -9)), (1.1, (15, 2, 7)), (2.6, (17, 3, 6)), (3.9, (16, 1, 8)), (4.35, (4, 0, 14)), (4.95, (-9, 0, 36)), (5.7, (-12, 2, 40)), (6.4, (-10, 1, 36)), (6.9, (2, 1, 14)), (7.35, (16, 2, 6)), (8.9, (17, 0, 8)), (9.35, (4, 0, 14)), (9.95, (-10, 1, 37)), (10.8, (-8, 2, 38)), (11.4, (-10, 1, 36)), (12.5, (3, 0, -9))],  # first up, then round: his chin is above the collar
        "eyes": [(0, me), (0.5, me), (0.62, (-0.16, 0.42, 1.20)), (4.35, (-0.16, 0.42, 1.20)), (4.48, turret), (6.75, turret), (6.88, (-0.16, 0.42, 1.20)), (9.3, (-0.16, 0.42, 1.20)), (9.42, turret), (11.7, turret), (11.85, me)],
        "shoulder_l": [(0, (-3, 2)), (1.2, (2, 8)), (11.4, (2, 8)), (12.5, (-3, 2))], "shoulder_r": [(0, (-3, 2)), (1.2, (3, 10)), (11.4, (2, 8)), (12.5, (-3, 2))],
        "elbow_l": [(0, REST["elbow_l"]), (1.2, (-0.80, -0.15, -0.55)), (11.5, (-0.80, -0.15, -0.55)), (12.6, REST["elbow_l"])],
        "elbow_r": [(0, REST["elbow_r"]), (1.2, (0.85, 0.0, -0.27)), (11.5, (0.85, 0.0, -0.27)), (12.6, REST["elbow_r"])],
        "hand_l": [(0, REST["hand_l"]), (1.2, across), (4.2, across), (5.1, lower), (6.4, lower), (7.1, across), (9.6, across), (10.4, lower), (11.4, lower), (12.6, REST["hand_l"])],
        "hand_r": [(0, REST["hand_r"]), (0.15, REST["hand_r"]), (1.15, near), (11.4, near), (12.6, REST["hand_r"])],
        "touch": touch,
        "fingers_r": [(0, "hold"), (1.1, "tap"), (4.0, "tap"), (5.1, "calm"), (6.4, "calm"), (7.1, "tap"), (9.7, "tap"), (10.6, "calm"), (12.5, "hold")],
        "fingers_l": [(0, "hold"), (1.2, "calm"), (5.0, "claw"), (7.0, "calm"), (10, "claw"), (12.5, "hold")],
    }, REST, breath=3.3, seed=61)
    moves.act(b, "glad", 2.25, {
        "hips": [(0, REST["hips"]), (0.22, (0.0, 0, -0.045, 0, 1, 2)), (0.52, (0, 0.012, 0.0, 0, 0, 0)), (0.85, (0, 0.012, -0.028, 0, 0, 0)), (2.1, REST["hips"])],
        "chest": [(0, (2, -1, 0)), (0.22, (7, 0, 0)), (0.55, (-4, -3, 4)), (0.88, (6, -1, 2)), (1.4, (3, -1, 0)), (2.1, (2, -1, 0))],
        "head": [(0, (3, 0, -9)), (0.22, (8, 0, -9)), (0.55, (-6, 2, -7)), (0.90, (8, 4, -9)), (1.35, (-1, 5, -9)), (2.1, (3, 0, -9))],
        "shoulder_l": [(0, (-3, 2)), (0.5, (10, 5)), (0.9, (0, 4)), (2.1, (-3, 2))],
        "hand_l": [(0, REST["hand_l"]), (0.50, (-0.285, 0.34, 1.50, 0.12, 0.25, 0.95, 0.40, -0.90, 0.15)), (0.80, (-0.265, 0.30, 1.29, 0.12, 0.40, 0.90, 0.40, -0.85, 0.25)), (1.35, (-0.265, 0.30, 1.31, 0.12, 0.40, 0.90, 0.40, -0.85, 0.25)), (2.15, REST["hand_l"])],
        "elbow_l": [(0, REST["elbow_l"]), (0.5, (-0.85, -0.1, -0.5)), (1.3, (-0.7, -0.4, -0.6)), (2.1, REST["elbow_l"])],
        "fingers_l": [(0, "hold"), (0.4, "fist"), (1.4, "fist"), (2.1, "hold")],
    }, REST, loop=False, breath=2.25)


HAIR = ((0.17, 0.10, 0.06), (0.41, 0.265, 0.16), (0.68, 0.49, 0.32))

if __name__ == "__main__":
    if "moves" in sys.argv:  # only the animations, on what was built last
        bpy.ops.wm.open_mainfile(filepath=str(ROOT / "target" / "scratch" / "reyes.blend"))
        moving("reyes", animate)
    else:
        made(person(), (EYES, HAIR), animate)
