"""Varga, captain: about 62, lean, short silver hair, a tired and decent face, a dark blue coat with worn gold piping."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import moves
from people import *

BLUE, GOLD, GREY = (0.125, 0.195, 0.39), (0.86, 0.62, 0.24), (0.50, 0.52, 0.54)
EYES = ((0.36, 0.44, 0.46), (0.08, 0.10, 0.12), (0.80, 0.72, 0.50), 1.5)


def human():
    h = Human("female", {"caucasian": 1.0}, 58, muscle=0.45, weight=0.34, height=0.60, proportions=0.7)
    h.shape(
        head_rectangular=0.12, head_oval=0.35, head_fat=-0.25, head_age=0.25,
        eye_scale=0.80, eye_height2=0.20, eye_eyefold_angle=-0.25, eye_bag=0.25, eye_corner2=-0.10, eye_eyefold=-0.20,
        nose_hump=0.32, nose_scale_horiz=-0.15, nose_scale_vert=0.20, nose_point=-0.1, nose_scale_depth=0.2, nose_width2=-0.2,
        mouth_scale_horiz=0.12, mouth_upperlip_volume=0.10, mouth_lowerlip_volume=0.22, mouth_laugh_lines=0.35, mouth_angles=0.28,
        cheek_bones=0.70, cheek_volume=-0.35, cheek_inner=-0.2, chin_width=-0.15, chin_prominent=0.20, chin_bones=0.12, chin_height=0.10,
        neck_scale_vert=0.45, neck_scale_horiz=-0.1, ear_scale=0.05, eyebrows_trans=0.15,
    )
    # a head a little larger than life, for a face that is read on a phone above a wide coat
    neck, chin = h.middle("joint-neck"), h.middle("joint-r-eye")[2] - 0.115
    h.v = neck + (h.v - neck) * (1 + 0.07 * step(neck[2] + 0.01, chin, h.v[:, 2]))[:, None]
    # and shoulders that carry it
    x = np.abs(h.v[:, 0])
    k = step(0.06, 0.17, x) * np.maximum(step(1.05, 1.25, h.v[:, 2]), step(0.21, 0.27, x))
    h.v[:, 0] += np.sign(h.v[:, 0]) * 0.016 * k
    h.ground()
    return h


def skin():
    return pixels(SYSTEM / "skins/old_caucasian_female/old_lightskinned_female_diffuse.png")


CUFF = 0.88
BELT = 0.115  # how high above the hips


def trousers(h):
    m = marks(h)
    o = tights(h, lambda c: (c[:, 2] < m["pelvis"][2] + 0.10) & (c[:, 2] > 0.22) & (np.abs(c[:, 0]) < 0.26), 2, 0.008, "trousers")
    even(o, 14)
    drape(o, [dummy(h)], lambda v: np.maximum(step(m["pelvis"][2] + 0.02, m["pelvis"][2] + 0.05, v[:, 2]), step(0.32, 0.28, v[:, 2])), 40, 0.05, stiff=18, bend=4, gap=0.004)
    even(o, 2)
    return o


def coat(h):
    """Heavy cloth, close at the waist, long to the knee. It hangs still."""
    m = marks(h)
    neck, low, elbow, wrist, arm = m["neck"], m["pelvis"][2] + 0.035, m["r-elbow"], m["r-hand"], m["r-shoulder"]
    o = tights(h, lambda c: c[:, 2] > low - 0.06, 2, lambda v: 0.016 + 0.006 * step(1.35, 1.10, v[:, 2]) * (np.abs(v[:, 0]) < 0.24), "coat")
    even(o, 30)
    cut(o, neck + [0, 0.04, 0.000], (0, 0.42, 1))
    cut(o, (0, 0, low), (0, 0, -1))
    for s in (1, -1):
        e, w = elbow * [s, 1, 1], wrist * [s, 1, 1]
        cut(o, e + (w - e) * CUFF, w - e)
    drawn(o, lambda m: m[2] < low + 0.02 and abs(m[0]) < 0.05, [lambda p, k=k: p * [1 + 0.013 * k, 1 + 0.018 * k, 1] - [0, 0, 0.022 * k] for k in range(1, 23)])
    opened(o, lambda z: 0.010 + 0.034 * step(neck[2] - 0.13, neck[2] - 0.01, z) + 0.035 * step(low + 0.05, low - 0.35, z))

    def held(v):
        q = folded(v)
        t = along(q, elbow, wrist) - 3 * (q[:, 0] < elbow[0] - 0.12)
        front = (q[:, 0] < 0.03) * (v[:, 1] > 0) * step(low + 0.02, low + 0.06, v[:, 2])
        return np.maximum.reduce([step(neck[2] - 0.07, neck[2] - 0.04, v[:, 2]) * (q[:, 0] < 0.16), step(CUFF - 0.12, CUFF - 0.06, t), front])

    def much(v):
        q = folded(v)
        t = along(q, elbow, wrist) - 3 * (q[:, 0] < elbow[0] - 0.12)
        return 0.028 + 0.055 * np.exp(-(((t + 0.02) / 0.35) ** 2))

    drape(o, [dummy(h)], held, 50, much, stiff=28, bend=12, gap=0.006, mass=0.45)
    v = points(o)
    pit = np.exp(-(((np.abs(v) - np.abs(arm + [-0.015, 0.01, -0.09])) * [1, 0.35, 1] / 0.055) ** 2).sum(1))
    even(o, 25, hold=1 - pit)
    even(o, 3)
    straight(o, 0.45, neck[2] - 0.02)
    # padded shoulders
    v = points(o)
    k = np.exp(-(((folded(v) - arm - [0.012, 0, 0.050]) / [0.050, 0.065, 0.050]) ** 2).sum(1))[:, None]
    v = v + k * np.column_stack([np.sign(v[:, 0]) * 0.012, np.zeros(len(v)), np.full(len(v), 0.017)])
    moved(o, v)
    # and the belt draws it in
    z = m["pelvis"][2] + BELT
    a = np.linspace(0, 2 * math.pi, 61)
    at, _, _ = round_body(tree(o), (0, 0.02, z), (0, 0, 1), a)
    ring_ = np.hypot(at[:, 0], at[:, 1] - 0.02)
    ring_ = smooth_row(ring_[:-1, None], 40, True)[:, 0] - 0.011
    turn, far = np.arctan2(v[:, 0], v[:, 1] - 0.02) % (2 * math.pi), np.hypot(v[:, 0], v[:, 1] - 0.02)
    want = np.interp(turn, a, np.append(ring_, ring_[0]))
    k = np.exp(-(((v[:, 2] - z) / 0.030) ** 2)) * (far < 0.26)
    v[:, :2] = [0, 0.02] + (v[:, :2] - [0, 0.02]) * (1 + k * (want / np.maximum(far, 1e-6) - 1))[:, None]
    moved(o, v)
    return o


def padded(p, v, w):
    """The pads stay where they are when the arm goes down: that is what makes the shoulders square."""
    arm = p.bones.head["upperarm_r"]
    k = np.exp(-(((folded(v) - arm - [-0.005, 0, 0.055]) / [0.055, 0.075, 0.040]) ** 2).sum(1)) ** 0.7
    for s in SIDES:
        a, b = (p.bones.names.index(n + s) for n in ("upperarm_", "clavicle_"))
        w[:, b] += w[:, a] * k
        w[:, a] *= 1 - k
    return w


def shoes(h):
    return boots(h, 0.36, 0.009)


def hairline(turn):
    """How high it is, in degrees seen from the middle of the skull."""
    return np.interp(np.abs(turn), [0, 14, 32, 46, 58, 70, 80, 90, 100, 114, 135, 180], [25, 23.5, 25, 22, 11, 1, -5, -1, 4, -16, -33, -39])


def hair(p, h, skull, mat):
    """Short and grey, parted on her left and combed over to her right, close at the sides, darker at the root."""
    e = h.middle("joint-r-eye")
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    chance = np.random.default_rng(21)
    top = lambda r: float(step(0.25, 0.70, r[2]))
    front = lambda r: float(step(-0.1, 0.6, r[1]) * step(0.25, 0.55, r[2]))

    def flow(q, n):
        d = (q - mid) / np.linalg.norm(q - mid)
        side = np.array([0.15 * np.sign(d[0]), -0.85, -0.65]) if d[1] > -0.5 else np.array([-0.15 * np.sign(d[0]), -0.3, -1.0])
        over = np.array([1.0, -0.55 - 0.25 * d[0], 0.20]) if d[0] > -0.40 else np.array([-0.75, -0.60, -0.5])
        k = float(step(0.25, 0.60, d[2] + 0.12 * (d[0] < -0.40)))
        return side * (1 - k) + over * k

    thick = lambda r: 0.0075 + 0.0105 * top(r) + 0.0070 * front(r) * float(step(-0.45, 0.15, r[0]))
    low, high, lies = mass("hair", skull, mid, hairline, thick, chance, flow, 5200, mat, tone=(0.46, 0.46, 0.47))
    p.part(low, high, "hair", 1.35, bone="head", reach=0.006, ao=0.5)

    def loose(q, n):
        return flow(q, n) + chance.normal(0, 0.13, 3)

    def add(ways, *how, **more):
        o, shade = locks("locks", lies, mid, ways, loose, *how, chance, flat=True, hug=0.0006, **more)
        p.part(o, None, "hair", placed=True, bone="head", shades=shade)

    add(scattered(330, chance, lambda a, u: u > hairline(a) + 3), lambda r: 0.034 + 0.012 * top(r), lambda r: 0.0048, lambda r: 0.0012 + 0.0022 * top(r), steps=3, dark=0.66, curl=0.0015, colour=(1.12, 1.12, 1.12))
    add(scattered(90, chance, lambda a, u: u > max(hairline(a) + 6, 30)), lambda r: 0.046, lambda r: 0.0042, lambda r: 0.0040 + 0.0020 * front(r), steps=4, dark=0.72, curl=0.004, colour=(1.25, 1.25, 1.25))
    edge = []
    for a in np.linspace(-62, 62, 84):  # the first ones, that rise from the forehead and lie down to the side
        u, w = math.radians(float(hairline(a)) + chance.uniform(-1.2, 2.6)), math.radians(a)
        edge.append(np.array([math.sin(w) * math.cos(u), math.cos(w) * math.cos(u), math.sin(u)]))
    add(edge, lambda r: 0.040, lambda r: 0.0036, lambda r: 0.0042, steps=4, dark=0.60, curl=0.001, colour=(1.15, 1.15, 1.15))


def person():
    h = human()
    h.moves = settle(h, lids=(0.17, 0.22), warm=(0.25, 0.18), speech=0.62, shut=0.50, mouthPress=-0.25, mouthClose=0.08, mouthLowerDown=-0.20, mouthUpperUp=-0.15, browDown=(0.16, 0.24))
    m = marks(h)
    e = m["r-eye"]
    bones = Bones(h, [(f"coat_{f}{s}", "pelvis", (x * 0.11, y, 0.90), (x * 0.14, y * 1.4, 0.52)) for s, x in SIDES.items() for f, y in (("f", 0.12), ("b", -0.10))])
    p = Person("varga", h, bones)
    skull = scalp(h)
    young = pixels(SYSTEM / "skins/middleage_caucasian_female/middleage_lightskinned_female_diffuse.png")
    base = skin()
    base = base * 0.42 + young * 0.58
    rough = wrinkles(base)
    grey = (base @ [0.3, 0.5, 0.2])[..., None]
    base = np.clip((grey + (base - grey) * 1.12) * [0.98, 0.93, 0.90], 0, 1)
    flesh = painted("flesh", image=picture("skin", base), bump=picture("rough", rough, False), relief=0.0014, grain=(1400, 0.00012))
    spots = (
        ((0, e[1] + 0.055, e[2] - 0.040), (0.020, 0.025, 0.018), (1.06, 0.88, 0.86)),
        ((0.045, e[1] + 0.01, e[2] - 0.040), (0.026, 0.03, 0.018), (1.10, 0.88, 0.85)),
        ((0.078, e[1] - 0.09, e[2] - 0.025), (0.016, 0.03, 0.035), (1.12, 0.84, 0.80)),
        ((e[0], e[1] + 0.01, e[2] - 0.017), (0.018, 0.02, 0.006), (1.04, 0.98, 1.00)),
        ((e[0], e[1] + 0.01, e[2] + 0.014), (0.027, 0.03, 0.014), (1.55, 1.70, 1.92)),
        ((0, e[1] + 0.03, e[2] - 0.079), (0.024, 0.03, 0.009), (1.06, 0.76, 0.76)),
    )
    hairs = painted("hairs")

    def laughed(v):
        """Fine folds that fan out from the outer corners of her eyes."""
        q = (v - e) * [1, 1, 1]
        q[:, 0] = np.abs(v[:, 0]) - e[0] - 0.0165
        q[:, 2] += 0.001
        out, turn = np.hypot(q[:, 0], q[:, 2]), np.degrees(np.arctan2(q[:, 2], q[:, 0]))
        k = np.zeros(len(v))
        for a, long in ((34, 0.013), (15, 0.018), (-6, 0.019), (-27, 0.015)):
            off = np.radians(turn - a - 260 * out * np.sign(a)) * out
            k += np.exp(-((off / 0.00075) ** 2)) * step(0.002, 0.005, out) * step(long, long * 0.55, out)
        return -0.00055 * k * (v[:, 1] > e[1] - 0.06)

    white = lambda s: brows(h, s, (0.42, 0.40, 0.39), (0.66, 0.65, 0.64), line=((-0.95, 1.30), (-0.2, 1.44), (0.80, 1.54), (1.85, 1.12)), thick=0.0050, long=0.0082, n=190, mat=hairs, width=0.00045)
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    down = lambda s: fuzz(h, s, mid, hairline, (0.62, 0.61, 0.60), hairs, 3000, spread=3.0, long=0.012)
    light = face(p, h, flesh, spots, [white, down], count=5900, below=-0.055, lash=dict(long=0.70), ao=0.5, sculpt=laughed, paint=lambda v: under_hair(v, mid, hairline, (0.42, 0.66, 0.95)))
    sunk(light, m["neck"] + [0, 0.02, -0.012], (0, 0.32, 1), 0.009)  # under the jersey
    hair(p, h, skull, hairs)
    dress(p, h, m, skull, flesh)
    return p


def dress(p, h, m, skull, flesh):
    neck, hip, elbow, wrist, shoulder, e = (m[n] for n in ("neck", "pelvis", "r-elbow", "r-hand", "r-shoulder", "r-eye"))
    blue = painted("blue", BLUE, grain=(520, 0.0006), stain=(((0.72, 0.72, 0.78), 6, 0.6), ((0.7, 0.68, 0.7), 26, 0.35)))
    gold = painted("gold", GOLD, grain=(600, 0.0006), stain=(((0.62, 0.50, 0.42), 45, 0.75),))
    grey = painted("grey", GREY, grain=(700, 0.0012), stain=(((0.8, 0.8, 0.82), 9, 0.5),))
    dark = painted("dark", (0.17, 0.18, 0.22), grain=(420, 0.0006), stain=(((0.7, 0.7, 0.7), 9, 0.5),))
    brass = painted("brass", (0.88, 0.66, 0.32), stain=(((0.55, 0.42, 0.35), 90, 0.7),))

    # hands
    for s, x in SIDES.items():
        a, b = elbow * [x, 1, 1], wrist * [x, 1, 1]
        low, high, used = bodypart(h, "hand_" + s, lambda c: c[0] * x > 0.2 and along(c, a, b) > CUFF - 0.10, 2)
        high.data.materials.append(flesh)
        v = points(high)
        near = np.min([np.linalg.norm(v - p.bones.head[f"{f}_0{j}_{s}"], axis=1) for f in ("index", "middle", "ring", "pinky") for j in (1, 2, 3)], axis=0)
        tinted(high, 1 + (np.array([1.04, 0.84, 0.80]) - 1) * np.exp(-((near / 0.011) ** 2))[:, None])
        light = fewer(low, 1700)
        bpy.data.objects.remove(low)
        light.name = "hand_" + s
        p.part(light, high, "skin", 1.0)

    o = kept(h, trousers)
    o.data.materials.append(dark)
    drop(o, lambda c: (c[:, 2] > 0.60) & ((c[:, 1] < 0.03) | (np.abs(c[:, 0]) > 0.085)))  # the coat hides that
    p.part(fewer(o, 900), o, "cloth", 0.34)
    o = kept(h, shoes)
    o.data.materials.append(painted("boots", (0.13, 0.12, 0.125), grain=(160, 0.0007), stain=(((0.7, 0.65, 0.6), 14, 0.7),)))
    p.part(fewer(o, 600), o, "leather", 0.30)

    # the jersey: a chest and a high soft collar
    jersey = tights(h, lambda c: (c[:, 2] > neck[2] - 0.15) & (np.abs(c[:, 0]) < 0.075) & (c[:, 1] > 0.0), 1, 0.004, "jersey")
    cut(jersey, neck + [0, 0.05, 0.018], (0, 0.42, 1))
    fine = finer(jersey, 3)
    v = points(fine)
    moved(fine, v + normals(fine) * (0.0012 * np.sin(v[:, 0] * 1300))[:, None])
    fine.data.materials.append(grey)
    low = fewer(jersey, 220)
    p.part(low, fine, "cloth", 0.8, weights=p.worn(points(low), 0.3))  # knitted, and tight on her neck
    a = np.linspace(math.pi, 3 * math.pi, 31)
    up = (0, 0.32, 1)
    roll = collar("roll", skull, neck + [0, 0.02, 0.004], up, a, [(0.012, -0.022), (0.011, 0.0), (0.0125, 0.020), (0.0125, 0.038), (0.009, 0.043), (0.004, 0.036)], grey, loops=10)
    facing_out(roll, neck)
    fine = finer(roll, 3)
    v = points(fine)
    turn = np.arctan2(v[:, 0], v[:, 1] - neck[1])
    moved(fine, v + normals(fine) * (0.0017 * np.sin(turn * 64))[:, None])
    p.part(roll, fine, "cloth", 0.9, ao=0.3, weights=p.worn(points(roll), 0.3))

    # the coat
    o = kept(h, coat)
    hem(o, width=0.014, inward=0.006)
    fine = finer(o, 1)
    v, n = points(fine), normals(fine)
    q = folded(v)
    t = along(q, elbow, wrist)
    chest = (v[:, 1] > 0) & (q[:, 0] < 0.25)
    line = q[:, 0] - (0.070 + 0.35 * np.maximum(0, v[:, 2] - 1.22))  # a seam from the shoulder down the front
    back = np.exp(-((v[:, 0] / 0.0035) ** 2)) * (v[:, 1] < 0)
    seams = np.exp(-((line / 0.0035) ** 2)) * chest + back
    c = np.ones((len(v), 3))
    # worn where it is handled
    for at, r, k in (((0.05, 0.14, 1.10), 0.05, 0.35), ((0.03, 0.15, 1.30), 0.05, 0.3)):
        c += (k * np.exp(-((np.linalg.norm(q - np.array(at), axis=1) / r) ** 2)))[:, None] * [0.5, 0.45, 0.35]
    ratio = (linear(np.array(GOLD)) / linear(np.array(BLUE)))[None]
    cuffs = np.zeros(len(v))
    long = np.linalg.norm(wrist - elbow)
    for at in (CUFF - 0.115, CUFF - 0.175):
        cuffs = np.maximum(cuffs, step(0.0050, 0.0030, np.abs(t - at) * long) * (q[:, 0] > 0.3))
    c = c * (1 - cuffs[:, None]) + ratio * cuffs[:, None]
    v = v - n * (0.0020 * np.minimum(1, seams))[:, None] + n * (0.0012 * cuffs)[:, None]
    moved(fine, v)
    fine.data.materials.append(blue)
    low = fewer(o, 4600)
    p.part(low, tinted(fine, c), "cloth", 0.66, weights=padded(p, points(low), hanging(p, points(low), 0.93, 0.62)))
    cloth = tree(o)
    def add(x, fine, kind, density=0.9, layer="gear", at=None, bone=None, **more):
        p.part(x, fine, kind, density, layer=layer, weights=None if at is None else weights_at(p, x, at), bone=bone, **more)

    # a high collar, open in front, with a gold edge
    up = np.array([0, 0.42, 1.0]) / math.hypot(1, 0.42)
    a = np.linspace(math.radians(27), math.radians(333), 38)
    shape_ = [(0.001, -0.010), (0.005, 0.008), (0.010, 0.029), (0.016, 0.047), (0.0165, 0.0500), (0.012, 0.0500), (0.006, 0.043), (-0.002, 0.021), (-0.006, 0.0)]
    band = collar("collar", cloth, neck + [0, 0.045, -0.010], up, a, shape_, blue, loops=10)
    facing_out(band, neck)
    add(band, finer(band), "cloth", 0.95, "collar")
    at, way, u = round_body(cloth, neck + [0, 0.045, -0.010], up, a)
    at = smooth_row(at, 10)
    edge = at + way * 0.0148 + u * 0.0495
    first, last = [np.array([at[i] + way[i] * out + u * high for out, high in ((0.004, 0.0), (0.0075, 0.019), (0.0125, 0.038))]) for i in (0, -1)]
    pipe = np.concatenate([first, edge, last[::-1]])
    add(tube("piping", pipe, 0.0028, 5, gold), None, "leather", 0.8, "collar")

    # the front: one side over the other, edged in gold, with buttons
    top, low_ = neck[2] - 0.070, hip[2] + 0.02
    def front(u, t):
        z = low_ + (top - low_) * t
        return (0.034 - 0.074 * u + 0.012 * step(0.8, 1.0, t) * (1 - 2 * u), 0.5, z)
    flap = patch("front", cloth, front, 15, 5, lambda u, t: 0.0085, blue, thick=0.006)
    facing(flap, (0, 1, 0))
    add(flap, finer(flap), "cloth", 0.9, "front", ao=0.5)
    over = tree(flap)
    k = points(flap).reshape(17, 7, 3)
    line = k[1:-1, 5] + [0, 0.0015, 0]
    line = line if line[:, 0].mean() < k[1:-1, 1][:, 0].mean() else k[1:-1, 1] + [0, 0.0015, 0]
    line = smooth_row(line, 8)
    for q in line:
        hit = tree(o, flap).ray_cast(Vector((q[0], 0.5, q[2])), Vector((0, -1, 0)))
        q[1] = max(q[1], hit[0][1] + 0.0015)
    add(tube("piping", line, 0.0026, 5, gold), None, "leather", 0.8, "piping")
    for i, z in enumerate(np.linspace(low_ + 0.03, top - 0.035, 5)):
        c, n = placed_on(over, (0.016, 0.5, z), (0, -1, 0))
        add(turned_part("button", c - n * 0.001, n, [(0, 0.0085), (0.003, 0.0085), (0.0045, 0.0068), (0.004, 0.005), (0.005, 0.0)], brass, 10), None, "metal", 1.2, at=c)

    # boards on the shoulders with two bars
    for s in (1, -1):
        c = shoulder * [s, 1, 1] + [-s * 0.036, 0.0, 0.0]
        way = np.array([-s * 0.14, 0.0, -0.99])
        x = np.array([s * 0.99, 0, -0.14])
        def at(u, t, c=c, way=way, x=x):
            return c - way * 0.3 + x * (u - 0.5) * 0.104 + np.array([0, (t - 0.5) * 0.050 * (1 - 0.25 * (1 - u)), 0])
        board = patch("board", cloth, at, 4, 7, 0.0085, blue, way=way, thick=0.007)
        facing(board, -way)
        carried = lambda o: padded(p, points(o), p.worn(points(o)))
        p.part(board, finer(board), "cloth", 0.8, layer="boards", ao=0.4, weights=carried(board))
        t = tree(board)
        for d in (0.030, 0.012, -0.006):
            c2, n = placed_on(t, c - way * 0.2 + x * d, way)
            bar = block("bar", (0.0085, 0.042, 0.003), c2 + n * 0.001, brass, way=(0, 1, 0), up=n, bevel=0.0006)
            p.part(bar, None, "metal", 1.0, layer="gear", weights=carried(bar))
    # belt with a plain buckle
    z = hip[2] + BELT
    a = np.linspace(0, 2 * math.pi, 41)
    belt = collar("belt", tree(o, flap), (0, 0.02, z), (0, 0.04, 1), a, [(-0.002, -0.021), (0.0065, -0.019), (0.0070, 0.019), (-0.002, 0.021)], painted("belt", (0.20, 0.15, 0.13), grain=(260, 0.0008)), loops=12, clear=True)
    facing_out(belt, np.zeros(3))
    add(belt, None, "leather", 0.75, "belt", ao=0.5)
    c, n = placed_on(tree(belt), (0, 0.6, z), (0, -1, 0))
    add(block("buckle", (0.050, 0.007, 0.040), c + n * 0.004, brass, way=n, bevel=0.003), None, "metal", 0.9, at=c)
    add(block("buckle", (0.030, 0.008, 0.022), c + n * 0.0045, painted("inner", (0.20, 0.15, 0.13)), way=n, bevel=0.002), None, "leather", 0.9, at=c)
    # a small pin on her heart: the ship, and beside it a light that shows the sleepers are well
    c, n = placed_on(cloth, (-0.095, 0.5, 1.285 + (neck[2] - 1.42)), (0, -1, 0))
    add(block("pin", (0.026, 0.004, 0.012), c + n * 0.003, brass, way=n, bevel=0.0015), None, "metal", 1.2, at=c)
    add(block("light", (0.006, 0.003, 0.006), c + n * 0.003 + [-0.022, 0, 0], painted("cyan", (0.35, 0.90, 1.0), tint=False), way=n, bevel=0), None, "glow", 1.2, at=c)


# arms folded: her right over her left, whose fingers are bent between arm and chest, or they would come out of the other sleeve
FOLD_R, FOLD_L = (-0.055, 0.235, 1.300, -0.86, -0.48, 0.16, 0.42, -0.90, -0.10), (0.050, 0.195, 1.225, 0.95, -0.25, 0.10, -0.05, -0.97, -0.05)
REST = {
    "hips": (0.0, 0, -0.008, 0, 0, 0), "chest": (-3, 0, 0), "head": (-8, 0, 0), "neck": 9, "with": 1.0, "eyes": (0.0, 1.4, 1.88),
    "shoulder_l": (-3, -3), "shoulder_r": (-3, -3), "elbow_l": (-0.80, -0.25, -0.55), "elbow_r": (0.80, -0.20, -0.55),
    "hand_r": FOLD_R, "hand_l": FOLD_L,
    "fingers_l": moves.HANDS["tucked"], "fingers_r": moves.HANDS["calm"], "foot_l": (0.03, 0, 0, 9), "foot_r": (-0.03, 0, 0, 9),
}


def animate(arm):
    b = moves.Body(arm)
    me = (0.0, 1.4, 1.88)  # where the player looks from: both cameras of the bridge are higher than her eyes
    moves.act(b, "idle", 12, {
        "hips": [(0, REST["hips"]), (3.2, (0.020, 0, -0.011, 0, 1.2, 2)), (7.2, (0.018, 0, -0.011, 0, 1.0, 1)), (9.8, (-0.016, 0, -0.011, 0, -1.0, -2))],
        "chest": [(0, (-3, 0, 0)), (3.4, (-3, -1.5, -3)), (6.4, (-1, -1, -2)), (7.6, (-4, 0, 0)), (10, (-3, 1, 1))],
        "head": [(0, (-8, 1.5, 0)), (2.4, (-9, 2, -1)), (4.9, (-10, 1, -20)), (6.3, (-9, 1, -21)), (7.5, (-8, -2, 1)), (9.2, (-9, -3, 2)), (10.8, (-8, 0, 0))],
        "eyes": [(0, me), (4.5, me), (4.65, (1.6, 1.8, 1.7)), (6.5, (1.7, 1.8, 1.7)), (6.65, me)],
        "shoulder_l": [(0, (-3, -3)), (6.4, (-1, -2)), (7.6, (-5, -3)), (9, (-3, -3))], "shoulder_r": [(0, (-3, -3)), (6.4, (-1, -2)), (7.6, (-5, -3)), (9, (-3, -3))],
        "fingers_r": [(0, "calm"), (8.0, "calm"), (8.25, "flat"), (8.5, "calm"), (8.75, "flat"), (9.0, "calm")],
    }, REST, breath=4.0, calm=0.7, seed=71)
    palm = (-0.60, 0.72, 0.30, -0.30, -0.45, 0.84)  # before her heart: the near camera sees no lower and no further out
    both_r, both_l = (0.20, 0.92, 0.25, -0.35, -0.10, 0.93), (-0.20, 0.92, 0.25, 0.35, -0.10, 0.93)
    moves.act(b, "talk", 13, {
        "hips": [(0, REST["hips"]), (1.4, (0.006, 0.015, -0.010, 1, 0, 0)), (4.6, (-0.014, 0.004, -0.010, 0, -1, -2)), (8.4, (0.012, 0.014, -0.010, 1, 1, 1)), (12, REST["hips"])],
        "chest": [(0, (-3, 0, 0)), (1.3, (1, 0, 2)), (3.6, (-2, -1, -1)), (5.4, (2, 0, 0)), (8.0, (-1, 0, 2)), (9.6, (1, 0, -1)), (12, (-3, 0, 0))],
        "head": [(0, (-9, 1, 0)), (0.7, (-11.8, 1, 0)), (1.4, (-7.2, 2, 0)), (2.2, (-10.6, 2, 1)), (3.0, (-7.6, 1, 0)), (3.7, (-11.2, -1, -3)), (4.5, (-8.8, -4, -4)), (5.4, (-10.6, 3, 2)), (6.3, (-6.6, 3, 1)), (7.0, (-10.6, 3, 2)), (7.9, (-8.2, 2, 2)), (8.8, (-6.2, -2, 2)), (9.5, (-9.4, -2, 1)), (10.2, (-11.8, 0, 0)), (11.0, (-8.2, 1, 0)), (12.2, (-9, 1, 0))],
        "shoulder_r": [(0, (-3, -3)), (1.0, (-1, 1)), (3.2, (-3, -2)), (5.4, (0, 2)), (7.6, (-2, 0)), (9.0, (-1, 1)), (11.4, (-3, -3))],
        "shoulder_l": [(0, (-3, -3)), (4.6, (-3, -3)), (5.4, (0, 2)), (7.4, (-3, -3))],
        "hand_r": [(0, FOLD_R), (0.25, FOLD_R), (1.0, (0.105, 0.325, 1.45, *palm)), (1.5, (0.12, 0.345, 1.415, *palm)), (2.1, (0.1, 0.325, 1.46, *palm)), (2.8, (0.11, 0.315, 1.43, *palm)), (3.6, FOLD_R), (4.2, FOLD_R),
                   (5.0, (0.115, 0.35, 1.435, *both_r)), (5.9, (0.125, 0.37, 1.395, *both_r)), (6.8, (0.115, 0.35, 1.44, *both_r)), (7.8, FOLD_R), (8.3, FOLD_R),
                   (9.0, (0.11, 0.34, 1.485, -0.35, 0.80, 0.48, -0.85, -0.45, 0.15)), (9.4, (0.115, 0.365, 1.445, -0.35, 0.90, 0.22, -0.85, -0.45, 0.15)), (9.85, (0.11, 0.34, 1.49, -0.35, 0.80, 0.48, -0.85, -0.45, 0.15)), (10.3, (0.115, 0.36, 1.455, -0.35, 0.90, 0.22, -0.85, -0.45, 0.15)), (11.4, FOLD_R)],
        "hand_l": [(0, FOLD_L), (4.65, FOLD_L), (5.5, (-0.115, 0.34, 1.415, *both_l)), (6.0, (-0.125, 0.36, 1.375, *both_l)), (6.3, (-0.115, 0.34, 1.42, *both_l)), (7.1, FOLD_L)],
        "fingers_r": [(0, "calm"), (0.9, ("open", "calm", 0.5)), (2.8, "calm"), (4.5, "calm"), (5.3, ("open", "calm", 0.3)), (6.6, "calm"), (8.5, "calm"), (9.0, "pinch"), (10.3, "pinch"), (11.2, "calm")],
        "fingers_l": [(0, "tucked"), (4.5, "tucked"), (5.3, ("open", "calm", 0.3)), (6.6, "calm"), (7.4, "tucked")],
    }, REST, breath=4.3, calm=0.7, seed=83)
    # hands on the rail, looking out
    r, l = (0.245, 0.43, 1.085, -0.20, 0.86, -0.38, 0.02, -0.40, -0.92), (-0.245, 0.43, 1.085, 0.20, 0.86, -0.38, -0.02, -0.40, -0.92)
    by_r, by_l = (0.190, 0.37, 1.22, -0.30, 0.92, -0.10, 0.0, -0.10, -0.99), (-0.190, 0.35, 1.18, 0.30, 0.92, -0.10, 0.0, -0.10, -0.99)
    moves.act(b, "work", 15, {
        "with": [(0, 1.0), (1.2, 0.5), (1.9, 0.0), (12.6, 0.0), (13.4, 0.5), (14.2, 1.0)],
        "hips": [(0, REST["hips"]), (2.0, (0, 0.045, -0.012, 5, 0, 0)), (6.0, (0.018, 0.045, -0.014, 5, 1, 0)), (9.6, (-0.014, 0.048, -0.014, 5, -1, 0)), (12.6, (0, 0.04, -0.012, 4, 0, 0)), (14.2, REST["hips"])],
        "chest": [(0, (-3, 0, 0)), (2.0, (5, 0, 0)), (5.0, (4, -1, -5)), (8.2, (9, 0, 0)), (9.2, (6, 0, 1)), (11.0, (3, 1, 5)), (14.0, (-3, 0, 0))],
        "head": [(0, (-8, 0, 0)), (2.0, (-12, 0, 0)), (3.6, (-14, 1, -20)), (5.6, (-15, 1, -22)), (7.4, (2, 0, -2)), (8.4, (10, 0, 0)), (9.2, (7, 0, 0)), (10.4, (-15, -1, 16)), (12.4, (-14, -1, 18)), (14.0, (-8, 0, 0))],
        "eyes": [(0, me), (0.8, me), (1.0, (0.3, 6, 2.4)), (3.0, (0.3, 6, 2.4)), (3.15, (2.6, 5, 2.3)), (6.6, (2.6, 5, 2.3)), (6.75, (0, 1.2, 0.9)), (9.4, (0, 1.2, 0.9)), (9.55, (-2.4, 5, 2.4)), (12.9, (-2.4, 5, 2.4)), (13.1, me)],
        "shoulder_r": [(0, (-3, -3)), (1.8, (-4, 0)), (8.4, (-2, 1)), (9.4, (-6, -1)), (12.8, (-4, 0)), (14.2, (-3, -3))], "shoulder_l": [(0, (-3, -3)), (1.8, (-4, 0)), (8.4, (-2, 1)), (9.4, (-6, -1)), (12.8, (-4, 0)), (14.2, (-3, -3))],
        "elbow_r": [(0, REST["elbow_r"]), (1.8, (0.62, -0.60, -0.50)), (12.8, (0.62, -0.60, -0.50)), (14.2, REST["elbow_r"])], "elbow_l": [(0, REST["elbow_l"]), (1.8, (-0.62, -0.60, -0.50)), (12.8, (-0.62, -0.60, -0.50)), (14.2, REST["elbow_l"])],
        "hand_r": [(0, REST["hand_r"]), (0.75, by_r), (1.8, r), (12.6, r), (13.5, by_r), (14.5, REST["hand_r"])], "hand_l": [(0, REST["hand_l"]), (0.2, REST["hand_l"]), (1.1, by_l), (2.0, l), (12.5, l), (13.2, by_l), (14.0, REST["hand_l"])],
        "fingers_r": [(0, "calm"), (1.2, "open"), (2.1, "grip"), (6.4, "hold"), (7.0, "grip"), (12.4, "grip"), (12.9, "calm"), (14.3, "calm")], "fingers_l": [(0, "tucked"), (1.2, "open"), (2.1, "grip"), (12.4, "grip"), (12.9, "calm"), (14.3, "tucked")],
    }, REST, breath=5.0, calm=0.6, seed=97)
    moves.act(b, "glad", 2.4, {
        "chest": [(0, (-3, 0, 0)), (0.45, (-6, 0, 0)), (1.0, (0, 0, 0)), (2.2, (-3, 0, 0))],
        "head": [(0, (-8, 1, 0)), (0.35, (-13, 0, 0)), (0.85, (6, 3, 0)), (1.45, (-10, 4, 0)), (2.2, (-8, 0, 0))],
        "shoulder_l": [(0, (-3, -3)), (0.4, (3, -2)), (1.0, (-5, -3)), (2.2, (-3, -3))], "shoulder_r": [(0, (-3, -3)), (0.4, (3, -1)), (1.0, (-3, 0)), (2.2, (-3, -3))],
        "hand_r": [(0, FOLD_R), (0.55, (0.110, 0.330, 1.455, *palm)), (1.25, (0.120, 0.335, 1.435, *palm)), (2.15, FOLD_R)],
        "fingers_r": [(0, "calm"), (0.5, "open"), (1.3, "calm"), (2.1, "calm")],
        "hips": [(0, REST["hips"]), (0.45, (0, 0, 0.002)), (1.0, (0.008, 0.012, -0.012, 0, 0.6, 0)), (2.2, REST["hips"])],
    }, REST, loop=False, breath=2.4)


HAIR = ((0.24, 0.24, 0.25), (0.64, 0.64, 0.65), (0.94, 0.94, 0.93))

if __name__ == "__main__":
    if "moves" in sys.argv:  # only the animations, on what was built last
        bpy.ops.wm.open_mainfile(filepath=str(ROOT / "target" / "scratch" / "varga.blend"))
        moving("varga", animate)
    else:
        made(person(), (EYES, HAIR), animate)
