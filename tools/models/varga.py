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
        mouth_scale_horiz=0.12, mouth_upperlip_volume=0.10, mouth_lowerlip_volume=0.22, mouth_laugh_lines=0.35, mouth_angles=0.24,
        cheek_bones=0.70, cheek_volume=-0.35, cheek_inner=-0.2, chin_width=-0.15, chin_prominent=0.20, chin_bones=0.12, chin_height=0.10,
        neck_scale_vert=0.45, neck_scale_horiz=-0.1, ear_scale=0.05, eyebrows_trans=0.15,
    )
    # a head a little larger than life, for a face that is read on a phone above a wide coat
    neck, chin = h.middle("joint-neck"), h.middle("joint-r-eye")[2] - 0.115
    h.v = neck + (h.v - neck) * (1 + 0.07 * step(neck[2] + 0.01, chin, h.v[:, 2]))[:, None]
    h.ground()
    return h


def skin():
    return pixels(SYSTEM / "skins/old_caucasian_female/old_lightskinned_female_diffuse.png")


CUFF = 0.88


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
    return o


def shoes(h):
    return boots(h, 0.36, 0.009)


def hairline(turn):
    """How high it is, in degrees seen from the middle of the skull."""
    return np.interp(np.abs(turn), [0, 14, 32, 46, 58, 70, 80, 90, 100, 114, 135, 180], [35, 33, 33, 29, 17, 5, -4, -2, 4, -12, -28, -33])


def hair(h, skull):
    """Short and grey, swept back from the forehead and a little to her right, close at the sides, lighter where it ends."""
    e = h.middle("joint-r-eye")
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    chance = np.random.default_rng(21)
    line = hairline
    top = lambda r: np.clip((r[2] - 0.35) * 2.2, 0, 1)
    front = lambda r: np.clip((r[1] - 0.15) * 1.6, 0, 1) * np.clip((r[2] - 0.45) * 3, 0, 1)

    def flow(p, n):
        d = (p - mid) / np.linalg.norm(p - mid)
        k = np.clip((d[2] - 0.35) * 2.2, 0, 1)
        side = np.array([0.0, -1.0, -0.55 - 0.5 * max(0, -d[1])]) if d[1] > -0.45 else np.array([-0.25 * np.sign(d[0]), -0.3, -1.0])
        crown = np.array([0.42, -1.0, 0.10])
        return side * (1 - k) + crown * k

    ways = scattered(330, chance, lambda a, u: u > line(a) + 0.5)
    under, s1 = locks("hair", skull, mid, ways, flow, lambda r: 0.030 + 0.020 * top(r), lambda r: 0.0090 + 0.004 * top(r), lambda r: 0.0025 + 0.010 * top(r), chance, steps=3, dark=0.40, curl=0.002, ridge=0.45)

    def loose(p, n):
        return flow(p, n) + np.array([chance.normal(0, 0.28), chance.normal(0, 0.15), chance.normal(0.25, 0.25)])

    ways = scattered(120, chance, lambda a, u: u > max(line(a) + 2, 26))
    over, s2 = locks("hair", skull, mid, ways, loose, lambda r: 0.046 + 0.012 * front(r), lambda r: 0.0085, lambda r: 0.013 + 0.007 * front(r), chance, steps=4, dark=0.45, curl=0.008, ridge=0.5, colour=(1.10, 1.10, 1.10))
    brow = []
    for a in np.radians(np.linspace(-46, 46, 27)):  # those that stand up from the forehead before they fall back
        u = math.radians(float(line(math.degrees(a))) + 1.0 + chance.uniform(0, 3))
        brow.append(np.array([math.sin(a) * math.cos(u), math.cos(a) * math.cos(u), math.sin(u)]))
    lift, s3 = locks("hair", skull, mid, brow, lambda p, n: np.array([0.40 + chance.normal(0, 0.18), -0.65, 1.0]), lambda r: 0.050, lambda r: 0.0095, lambda r: 0.015, chance, steps=5, dark=0.40, curl=0.010, ridge=0.5, colour=(1.12, 1.12, 1.12))
    return [(under, s1), (over, s2), (lift, s3)]


def person():
    h = human()
    h.moves = settle(h, lids=0.03, warm=0.15, speech=0.62, shut=0.50)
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

    white = lambda s: brows(h, s, (0.42, 0.40, 0.39), (0.66, 0.65, 0.64), line=((-0.95, 1.34), (-0.2, 1.56), (0.80, 1.74), (1.85, 1.22)), thick=0.0050, long=0.0082, n=190, mat=hairs, width=0.00045)
    mid = np.array([0, e[1] - 0.090, e[2] + 0.015])
    down = lambda s: fuzz(h, s, mid, hairline, (0.62, 0.61, 0.60), hairs, 3000, spread=3.0, long=0.012)
    face(p, h, flesh, spots, [white, down], count=5900, below=-0.055, lash=dict(long=0.70), ao=0.5, sculpt=laughed, paint=lambda v: under_hair(v, mid, hairline, (0.42, 0.66, 0.95)))
    for o, shade in hair(h, skull):
        p.part(o, None, "hair", placed=True, bone="head", shades=shade)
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
        light = fewer(low, 1300)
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
    p.part(fewer(jersey, 220), fine, "cloth", 0.8)
    a = np.linspace(math.pi, 3 * math.pi, 31)
    up = (0, 0.32, 1)
    roll = collar("roll", skull, neck + [0, 0.02, 0.004], up, a, [(0.012, -0.022), (0.011, 0.0), (0.0125, 0.020), (0.0125, 0.038), (0.009, 0.043), (0.004, 0.036)], grey, loops=10)
    facing_out(roll, neck)
    fine = finer(roll, 3)
    v = points(fine)
    turn = np.arctan2(v[:, 0], v[:, 1] - neck[1])
    moved(fine, v + normals(fine) * (0.0017 * np.sin(turn * 64))[:, None])
    p.part(roll, fine, "cloth", 0.9, ao=0.3)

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
    low = fewer(o, 3900)
    p.part(low, tinted(fine, c), "cloth", 0.66, weights=hanging(p, points(low), 0.93, 0.62))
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
        c = shoulder * [s, 1, 1] + [-s * 0.040, 0.0, 0.0]
        way = np.array([-s * 0.25, 0.0, -0.97])
        x = np.array([s * 0.97, 0, -0.25])
        def at(u, t, c=c, way=way, x=x):
            return c - way * 0.3 + x * (u - 0.5) * 0.115 + np.array([0, (t - 0.5) * 0.050 * (1 - 0.25 * (1 - u)), 0])
        board = patch("board", cloth, at, 4, 7, 0.0085, blue, way=way, thick=0.007)
        facing(board, -way)
        add(board, finer(board), "cloth", 0.8, "boards", ao=0.4)
        t = tree(board)
        for d in (0.030, 0.012, -0.006):
            c2, n = placed_on(t, c - way * 0.2 + x * d, way)
            add(block("bar", (0.0085, 0.042, 0.003), c2 + n * 0.001, brass, way=(0, 1, 0), up=n, bevel=0.0006), None, "metal", 1.0, at=c2)
    # belt with a plain buckle
    z = hip[2] + 0.115
    a = np.linspace(0, 2 * math.pi, 41)
    belt = collar("belt", tree(o, flap), (0, 0.02, z), (0, 0.04, 1), a, [(0.002, -0.021), (0.013, -0.019), (0.014, 0.019), (0.002, 0.021)], painted("belt", (0.20, 0.15, 0.13), grain=(260, 0.0008)), loops=12, clear=True)
    facing_out(belt, np.zeros(3))
    add(belt, None, "leather", 0.75, "belt", ao=0.5)
    c, n = placed_on(tree(belt), (0, 0.6, z), (0, -1, 0))
    add(block("buckle", (0.050, 0.007, 0.040), c + n * 0.004, brass, way=n, bevel=0.003), None, "metal", 0.9, at=c)
    add(block("buckle", (0.030, 0.008, 0.022), c + n * 0.0045, painted("inner", (0.20, 0.15, 0.13)), way=n, bevel=0.002), None, "leather", 0.9, at=c)
    # a small pin on her heart: the ship, and beside it a light that shows the sleepers are well
    c, n = placed_on(cloth, (-0.095, 0.5, 1.285 + (neck[2] - 1.42)), (0, -1, 0))
    add(block("pin", (0.026, 0.004, 0.012), c + n * 0.003, brass, way=n, bevel=0.0015), None, "metal", 1.2, at=c)
    add(block("light", (0.006, 0.003, 0.006), c + n * 0.003 + [-0.022, 0, 0], painted("cyan", (0.35, 0.90, 1.0), tint=False), way=n, bevel=0), None, "glow", 1.2, at=c)


REST = {
    "hips": (0.0, 0, -0.008, 0, 0, 0), "chest": (-3, 0, 0), "head": (-8, 0, 0), "neck": 9, "with": 1.0, "eyes": (-0.07, 1.4, 1.88),
    "shoulder_l": (-9, -9), "shoulder_r": (-9, -9), "elbow_l": (-0.90, -0.45, -0.25), "elbow_r": (0.90, -0.45, -0.25),
    "hand_r": (0.075, -0.235, 1.005, -0.86, -0.12, -0.42, -0.05, -0.97, 0.20), "hand_l": (-0.070, -0.215, 0.985, 0.88, -0.10, -0.35, 0.05, -0.97, 0.20),
    "fingers_l": moves.HANDS["calm"], "fingers_r": moves.HANDS["hold"], "foot_l": (0.03, 0, 0, 9), "foot_r": (-0.03, 0, 0, 9),
}


def animate(arm):
    b = moves.Body(arm)
    me = (-0.07, 1.4, 1.88)  # where the player looks from: both cameras of the bridge are higher than her eyes
    moves.act(b, "idle", 12, {
        "hips": [(0, REST["hips"]), (3.2, (0.020, 0, -0.011, 0, 1.2, 2)), (7.2, (0.018, 0, -0.011, 0, 1.0, 1)), (9.8, (-0.016, 0, -0.011, 0, -1.0, -2))],
        "chest": [(0, (-3, 0, 0)), (3.4, (-3, -1.5, -4)), (6.4, (0, -1, -3)), (7.6, (-4, 0, 0)), (10, (-3, 1, 1))],
        "head": [(0, (-8, 0, 0)), (2.0, (-9, 0, 0)), (3.4, (-10, 1, -26)), (5.4, (-9, 1, -28)), (6.6, (7, 0, -6)), (7.6, (5, 0, -3)), (8.8, (-10, 0, 1)), (10.4, (-9, -1, 0))],
        "eyes": [(0, me), (3.0, me), (3.15, (1.6, 1.8, 1.7)), (5.7, (1.7, 1.8, 1.7)), (5.85, (0.1, 1.0, 0.7)), (7.8, (0.1, 1.0, 0.7)), (7.95, me)],
        "shoulder_l": [(0, (-9, -9)), (6.4, (-6, -7)), (7.6, (-11, -10)), (9, (-9, -9))], "shoulder_r": [(0, (-9, -9)), (6.4, (-6, -7)), (7.6, (-11, -10)), (9, (-9, -9))],
    }, REST, breath=4.0, calm=0.7, seed=71)
    palm = (-0.60, 0.72, 0.30, -0.30, -0.45, 0.84)  # before her heart: the near camera sees no lower and no further out
    moves.act(b, "talk", 13, {
        "hips": [(0, REST["hips"]), (1.4, (0.006, 0.015, -0.010, 1, 0, 0)), (4.6, (-0.014, 0.004, -0.010, 0, -1, -2)), (8.4, (0.012, 0.014, -0.010, 1, 1, 1)), (12, REST["hips"])],
        "chest": [(0, (-3, 0, 0)), (1.3, (1, 0, 1)), (4.4, (-2, -1, -3)), (5.4, (1, 1, 3)), (8.0, (-1, 0, 2)), (9.6, (1, 0, -1)), (12, (-3, 0, 0))],
        "head": [(0, (-10, 0, 0)), (0.7, (-11.8, 0, 0)), (1.4, (-8.2, 1, 0)), (2.2, (-10.6, 1, 1)), (3.0, (-7.6, 0, 0)), (3.7, (-11.2, -1, -3)), (4.5, (-8.8, -4, -6)), (5.4, (-10.6, 3, 2)), (6.3, (-7.6, 3, 1)), (7.0, (-10.6, 3, 2)), (7.9, (-8.2, 2, 3)), (8.8, (-5.2, 0, 5)), (9.5, (-6.4, 0, 4)), (10.2, (-11.8, 0, 0)), (11.0, (-8.2, 0, 0)), (12.2, (-10, 0, 0))],
        "eyes": [(0, me), (8.3, me), (8.45, (-0.35, 1.2, 0.9)), (9.7, (-0.35, 1.2, 0.9)), (9.85, me)],
        "with": [(0, 1.0)],
        "shoulder_r": [(0, (-9, -9)), (4.6, (-9, -9)), (5.6, (-6, -1)), (7.6, (-7, -2)), (9.0, (-9, -9))],
        "elbow_r": [(0, REST["elbow_r"]), (4.3, REST["elbow_r"]), (4.9, (0.80, -0.55, -0.35)), (5.8, (0.75, -0.20, -0.70)), (7.4, (0.75, -0.20, -0.70)), (8.3, (0.80, -0.55, -0.35)), (9.2, REST["elbow_r"])],
        "hand_r": [(0, REST["hand_r"]), (4.2, REST["hand_r"]), (4.85, (0.330, -0.02, 1.02, 0.1, 0.3, -0.95, -0.95, 0.0, -0.1)), (5.7, (0.060, 0.30, 1.415, *palm)), (6.3, (0.085, 0.33, 1.385, *palm)), (6.9, (0.055, 0.31, 1.420, *palm)), (7.4, (0.070, 0.29, 1.395, *palm)), (8.3, (0.330, -0.02, 1.02, 0.1, 0.3, -0.95, -0.95, 0.0, -0.1)), (9.2, REST["hand_r"])],
        "fingers_r": [(0, "hold"), (4.6, "calm"), (5.6, ("open", "calm", 0.5)), (7.4, "calm"), (9.2, "hold")],
    }, REST, breath=4.3, calm=0.7, seed=83)
    # hands on the rail, looking out
    r, l = (0.245, 0.43, 1.085, -0.20, 0.86, -0.38, 0.02, -0.40, -0.92), (-0.245, 0.43, 1.085, 0.20, 0.86, -0.38, -0.02, -0.40, -0.92)
    by_r, by_l = (0.340, 0.05, 1.00, 0.0, 0.35, -0.93, -0.96, 0.0, 0.0), (-0.340, 0.05, 1.00, 0.0, 0.35, -0.93, 0.96, 0.0, 0.0)
    moves.act(b, "work", 15, {
        "with": [(0, 1.0), (1.2, 0.5), (1.9, 0.0), (12.6, 0.0), (13.4, 0.5), (14.2, 1.0)],
        "hips": [(0, REST["hips"]), (2.0, (0, 0.045, -0.012, 5, 0, 0)), (6.0, (0.018, 0.045, -0.014, 5, 1, 0)), (9.6, (-0.014, 0.048, -0.014, 5, -1, 0)), (12.6, (0, 0.04, -0.012, 4, 0, 0)), (14.2, REST["hips"])],
        "chest": [(0, (-3, 0, 0)), (2.0, (5, 0, 0)), (5.0, (4, -1, -5)), (8.2, (9, 0, 0)), (9.2, (6, 0, 1)), (11.0, (3, 1, 5)), (14.0, (-3, 0, 0))],
        "head": [(0, (-8, 0, 0)), (2.0, (-12, 0, 0)), (3.6, (-14, 1, -20)), (5.6, (-15, 1, -22)), (7.4, (2, 0, -2)), (8.4, (10, 0, 0)), (9.2, (7, 0, 0)), (10.4, (-15, -1, 16)), (12.4, (-14, -1, 18)), (14.0, (-8, 0, 0))],
        "eyes": [(0, me), (0.8, me), (1.0, (0.3, 6, 2.4)), (3.0, (0.3, 6, 2.4)), (3.15, (2.6, 5, 2.3)), (6.6, (2.6, 5, 2.3)), (6.75, (0, 1.2, 0.9)), (9.4, (0, 1.2, 0.9)), (9.55, (-2.4, 5, 2.4)), (12.9, (-2.4, 5, 2.4)), (13.1, me)],
        "shoulder_r": [(0, (-9, -9)), (1.8, (-4, 0)), (8.4, (-2, 1)), (9.4, (-6, -1)), (12.8, (-4, 0)), (14.2, (-9, -9))], "shoulder_l": [(0, (-9, -9)), (1.8, (-4, 0)), (8.4, (-2, 1)), (9.4, (-6, -1)), (12.8, (-4, 0)), (14.2, (-9, -9))],
        "elbow_r": [(0, REST["elbow_r"]), (1.8, (0.62, -0.60, -0.50)), (12.8, (0.62, -0.60, -0.50)), (14.2, REST["elbow_r"])], "elbow_l": [(0, REST["elbow_l"]), (1.8, (-0.62, -0.60, -0.50)), (12.8, (-0.62, -0.60, -0.50)), (14.2, REST["elbow_l"])],
        "hand_r": [(0, REST["hand_r"]), (0.9, by_r), (1.9, r), (12.6, r), (13.4, by_r), (14.3, REST["hand_r"])], "hand_l": [(0, REST["hand_l"]), (0.9, by_l), (1.9, l), (12.6, l), (13.4, by_l), (14.3, REST["hand_l"])],
        "fingers_r": [(0, "hold"), (1.5, "open"), (2.1, "grip"), (6.4, "hold"), (7.0, "grip"), (12.4, "grip"), (12.9, "calm"), (14.3, "hold")], "fingers_l": [(0, "calm"), (1.5, "open"), (2.1, "grip"), (12.4, "grip"), (12.9, "calm"), (14.3, "calm")],
    }, REST, breath=5.0, calm=0.6, seed=97)
    moves.act(b, "glad", 2.4, {
        "chest": [(0, (-3, 0, 0)), (0.45, (-6, 0, 0)), (1.0, (0, 0, 0)), (2.2, (-3, 0, 0))],
        "head": [(0, (-8, 0, 0)), (0.35, (-13, 0, 0)), (0.85, (6, 3, 0)), (1.45, (-10, 4, 0)), (2.2, (-8, 0, 0))],
        "shoulder_l": [(0, (-9, -9)), (0.4, (-3, -8)), (1.0, (-12, -9)), (2.2, (-9, -9))], "shoulder_r": [(0, (-9, -9)), (0.4, (-3, -8)), (1.0, (-12, -9)), (2.2, (-9, -9))],
        "hips": [(0, REST["hips"]), (0.45, (0, 0, 0.002)), (1.0, (0.008, 0.012, -0.012, 0, 0.6, 0)), (2.2, REST["hips"])],
    }, REST, loop=False, breath=2.4)


HAIR = ((0.20, 0.20, 0.21), (0.57, 0.57, 0.58), (0.92, 0.92, 0.91))

if __name__ == "__main__":
    if "moves" in sys.argv:  # only the animations, on what was built last
        bpy.ops.wm.open_mainfile(filepath=str(ROOT / "target" / "scratch" / "varga.blend"))
        moving("varga", animate)
    else:
        made(person(), (EYES, HAIR), animate)
