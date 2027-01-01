"""Dr. Nwosu, biologist: about 45, braids in a high bun, clear goggles pushed up, an apron over a padded jacket, one long yellow glove and one blue-green one."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import moves
from people import *

EYES = ((0.30, 0.165, 0.085), (0.07, 0.035, 0.03), (0.62, 0.36, 0.16))


def human():
    h = Human("female", {"african": 1.0}, 40, muscle=0.45, weight=0.50, height=0.52, proportions=0.75)
    h.shape(
        head_oval=0.45, head_fat=0.15, head_age=0.05, head_scale_vert=-0.10, forehead_scale_vert=-0.3,
        eye_scale=0.50, eye_height2=0.10, eye_corner2=0.30, eye_eyefold_angle=0.2, eye_bag=0.12,
        nose_scale_vert=-0.25, nose_point_width=0.15, nose_hump=-0.3, nose_scale_depth=-0.15, nose_scale_horiz=-0.12,
        mouth_scale_horiz=0.15, mouth_upperlip_volume=0.45, mouth_lowerlip_volume=0.40, mouth_angles=0.35, mouth_laugh_lines=0.12,
        cheek_bones=0.60, cheek_volume=0.15, chin_width=-0.50, chin_bones=-0.45, chin_prominent=0.12, chin_jaw_drop=-0.25,
        neck_scale_horiz=-0.40, neck_scale_depth=-0.2, neck_scale_vert=0.30, ear_scale=-0.25, eyebrows_trans=0.2,
        measure_shoulder_dist=-0.85, torso_vshape=-0.3, upperarm_shoulder_muscle=-0.7, upperarm_muscle=-0.5, upperarm_fat=-0.6,
    )
    h.ground()
    return h


def skin():
    return pixels(SYSTEM / "skins/middleage_african_female/middleage_darkskinned_female_diffuse.png")


CREAM, APRON, TEAL, ORANGE, BROWN = (0.94, 0.92, 0.86), (0.92, 0.85, 0.71), (0.12, 0.40, 0.42), (0.96, 0.46, 0.10), (0.46, 0.30, 0.18)
SLEEVES = {"r": 0.46, "l": 0.74}  # how far down the forearms the sleeves reach


def hairline(turn):
    """How high it is, in degrees seen from the middle of the skull."""
    return np.interp(abs(turn), [0, 30, 48, 62, 75, 90, 105, 120, 140, 180], [28, 27, 20, 8, -2, -8, -11, -22, -32, -36])


def hair(h, skull):
    """Two dozen braids from the hairline up into a bun of thicker ones, with a band of ochre cloth round it."""
    e = h.middle("joint-r-eye")
    mid = np.array([0, e[1] - 0.088, e[2] + 0.018])
    chance = np.random.default_rng(4)
    look = lambda a, u: np.array([math.sin(a) * math.cos(u), math.cos(a) * math.cos(u), math.sin(u)])
    top = look(math.pi, math.radians(64))
    hit = lambda d: skull.ray_cast(Vector(mid + d * 0.4), Vector(-d))
    base = np.array(hit(top)[0])
    dark = painted("braids", (0.21, 0.175, 0.165), grain=(900, 0.0006))
    lows, highs, starts = [], [], []
    n = 27
    for i in range(n):
        a = (i + 0.5) / n * 2 * math.pi - math.pi
        d = abs(math.degrees(a))
        u = math.radians(hairline(d))
        way = look(a, u)
        end = top + 0.30 * (way - top * (way @ top)) / np.linalg.norm(way - top * (way @ top))
        path, out = [], []
        for t in np.linspace(0, 1, 30):
            q = way * (1 - t) + end * t
            q = q / np.linalg.norm(q)
            at, nor, *_ = hit(q)
            path.append(np.array(at)), out.append(np.array(nor))
        path, out = smooth_row(path, 8), smooth_row(out, 8)
        long = np.linalg.norm(np.diff(path, axis=0), axis=1).sum()
        near = 0.0062 * (0.9 + 0.2 * chance.uniform())
        r = near * np.interp(np.linspace(0, 1, 30), [0, 0.05, 0.5, 1], [0.35, 0.9, 1.0, 0.72])
        path = path + out * (r * 0.42)[:, None]
        starts.append((path, out, r))
        grey = 1 + (1.1 if 50 < d < 95 else 0.15) * chance.uniform(0, 0.6)
        for line, w, up in braid(path, out, r, chance.uniform(0, 6)):
            q = tube("strand", line, w, 6, dark)
            highs.append(tinted(q, np.ones((len(q.data.vertices), 3)) * grey * chance.uniform(0.85, 1.15)))
        k = max(7, int(long / 0.016))
        pick = np.linspace(0, 29, k).round().astype(int)
        lows.append(grid("braid", half_pipe(path[pick], out[pick], r[pick])))
    # the bun: thick braids laid round and round
    x = np.array([1.0, 0, 0])
    y = np.cross(top, x)
    for ring, (rad, up, thick, tilt) in enumerate(((0.039, 0.013, 0.0145, 0.10), (0.036, 0.033, 0.0145, -0.13), (0.023, 0.049, 0.0135, 0.10), (0.004, 0.058, 0.0125, 0.0))):
        m = 48
        a = np.linspace(0, 2 * math.pi, m)
        circle = [base + top * (up + tilt * rad * math.sin(q + ring)) + (x * math.cos(q) + y * math.sin(q)) * rad for q in a]
        out = [(x * math.cos(q) + y * math.sin(q)) * (0.75 if ring < 3 else 0.1) + top * 0.65 for q in a]
        if ring == 3:
            circle = [base + top * (up - 0.004 * (q * 2 - 1) ** 2) + x * (q * 2 - 1) * 0.013 for q in np.linspace(0, 1, m)]
            out = [top] * m
        for line, w, _ in braid(circle, out, thick, ring, each=0.029, fine=7):
            q = tube("strand", line, w, 8, dark)
            highs.append(tinted(q, np.ones((len(q.data.vertices), 3)) * chance.uniform(0.9, 1.25)))
        k = 19 if ring < 3 else 5
        pick = np.linspace(0, m - 1, k).round().astype(int)
        lows.append(grid("coil", half_pipe(np.array(circle)[pick], np.array(out)[pick], thick, 5)))
    # the cloth it is tied with
    ochre = painted("band", (0.80, 0.50, 0.14), grain=(300, 0.0008), stain=(((0.55, 0.35, 0.3), 60, 0.7),))
    band = np.array([[base + top * (z + 0.0025 * math.sin(5 * q + z * 300)) + (x * math.cos(q) + y * math.sin(q)) * r for q in np.linspace(0, 2 * math.pi, 22, endpoint=False)] for r, z in ((0.047, -0.010), (0.053, -0.003), (0.053, 0.006), (0.046, 0.013))])
    lows.append(grid("band", band, ochre, closed=True))
    fine = grid("band", band, ochre, closed=True)
    fine.modifiers.new("s", "SUBSURF").levels = 3
    me = bpy.data.meshes.new_from_object(fine.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    fine.modifiers.clear()
    fine.data = me
    p = points(fine)
    c = np.array([math.atan2((q - base) @ y, (q - base) @ x) for q in p])
    hgt = np.array([(q - base) @ top for q in p])
    pattern = (np.sin(c * 14) * np.sin(hgt * 520) > 0.1)[:, None]
    highs.append(tinted(fine, np.where(pattern, [0.10, 0.25, 0.30], [1.0, 1.0, 1.0])))
    return joined("hair", lows), joined("hair_high", highs), starts, (base, top)


def person():
    h = human()
    h.moves = settle(h, warm=0.24)
    m = marks(h)
    e = m["r-eye"]
    bones = Bones(h, [(f"coat_{f}{s}", "pelvis", (x * 0.11, y, 0.86), (x * 0.14, y * 1.4, 0.48)) for s, x in SIDES.items() for f, y in (("f", 0.12),)])
    p = Person("nwosu", h, bones)
    skin = pixels(SYSTEM / "skins/middleage_african_female/middleage_darkskinned_female_diffuse.png")
    rough = wrinkles(skin)
    grey = (skin @ [0.3, 0.5, 0.2])[..., None]
    skin = np.clip((grey + (skin - grey) * 1.06) * [1.38, 1.44, 1.48], 0, 1)
    flesh = painted("flesh", image=picture("skin", skin), bump=picture("rough", rough, False), relief=0.0011, grain=(1400, 0.00012))

    skull = scalp(h)
    hairs = painted("hairs")
    brow = lambda s: brows(h, s, (0.085, 0.06, 0.055), (0.15, 0.11, 0.10), mat=hairs, n=230, thick=0.0050)
    down = lambda s: fuzz(h, s, np.array([0, e[1] - 0.088, e[2] + 0.018]), hairline, (0.10, 0.08, 0.075), hairs, 2600)
    light = face(p, h, flesh, (
        ((0, e[1] + 0.045, e[2] - 0.040), (0.022, 0.025, 0.018), (1.12, 0.93, 0.90)),
        ((0.045, e[1] + 0.01, e[2] - 0.042), (0.026, 0.03, 0.020), (1.16, 0.94, 0.88)),
        ((0.078, e[1] - 0.09, e[2] - 0.025), (0.016, 0.03, 0.035), (1.22, 0.88, 0.82)),
        ((e[0], e[1] + 0.01, e[2] - 0.019), (0.018, 0.02, 0.007), (0.88, 0.82, 0.84)),
        ((e[0], e[1] + 0.01, e[2] + 0.012), (0.020, 0.02, 0.007), (0.88, 0.80, 0.80)),
        ((0, e[1] + 0.03, e[2] + 0.06), (0.05, 0.05, 0.03), (1.07, 1.05, 1.03)),
        ((0, e[1] + 0.03, e[2] - 0.069), (0.026, 0.03, 0.010), (1.20, 0.86, 0.90)),
    ), [brow, down], count=6300, paint=lambda v: under_hair(v, np.array([0, e[1] - 0.088, e[2] + 0.018]), hairline, (0.34, 0.36, 0.42)))

    lows, highs, _, _ = hair(h, skull)
    p.part(lows, highs, "hair", 1.25, bone="head", reach=0.006)

    dress(p, h, m, tree(light, lows))
    return p


def sewn(name, colour, grain=0.0006):
    return painted(name, colour, grain=(430, grain), stain=(((0.90, 0.84, 0.76), 6, 0.5), ((0.76, 0.66, 0.54), 19, 0.28)))


def dress(p, h, m, head):
    """What she works in: a padded jacket, an apron over it, a harness, a belt full of tools, gloves, and goggles for later."""
    neck, hip, e = m["neck"], m["pelvis"], m["r-eye"]
    cream, linen, brown = sewn("cream", CREAM), sewn("linen", APRON, 0.0010), painted("brown", BROWN, grain=(230, 0.0012), stain=(((0.6, 0.5, 0.42), 26, 0.7),))
    steel = painted("steel", (0.62, 0.64, 0.65), stain=(((0.6, 0.6, 0.6), 80, 0.7),))
    brass = painted("brass", (0.80, 0.58, 0.27), stain=(((0.5, 0.42, 0.35), 90, 0.8),))
    dark = painted("dark", (0.15, 0.15, 0.16))
    ember, green = painted("ember", (1.0, 0.45, 0.07), tint=False), painted("green", (0.40, 1.0, 0.35), tint=False)

    def add(o, fine, kind, density=0.8, layer="gear", at=None, bone=None, **more):
        p.part(o, fine, kind, density, layer=layer, weights=None if at is None else weights_at(p, o, at), bone=bone, **more)

    o = kept(h, trousers)
    o.data.materials.append(painted("trousers", (0.15, 0.30, 0.34), grain=(430, 0.0007), stain=(((0.72, 0.68, 0.6), 7, 0.55),)))
    drop(o, lambda c: (c[:, 1] > 0.0) & (c[:, 2] > 0.63) & (c[:, 2] < hip[2] + 0.02) & (np.abs(c[:, 0]) < 0.165))  # behind the apron
    legs = fewer(o, 1000)
    p.part(legs, finer(o, 1), "cloth", 0.45)
    o = kept(h, shoes)
    o.data.materials.append(painted("boots", (0.30, 0.20, 0.13), grain=(160, 0.0010), stain=(((0.6, 0.5, 0.4), 14, 0.8),)))
    p.part(fewer(o, 600), o, "leather", 0.30)
    shirt = tights(h, lambda c: (c[:, 2] > 1.24) & (np.abs(c[:, 0]) < 0.075), 1, 0.003, "shirt")
    cut(shirt, neck + [0, 0.045, 0.006], (0, 0.4, 1))
    drop(shirt, lambda c: c[:, 1] < neck[1] - 0.01)
    fine = finer(shirt, 2)
    fine.data.materials.append(painted("shirt", TEAL, grain=(500, 0.0008)))
    p.part(fewer(shirt, 260), fine, "cloth", 0.7)

    o = kept(h, jacket, SLEEVES["r"], SLEEVES["l"], 0.011, 0.030, 0.045)
    hem(o, width=0.012, inward=0.004)
    fine = finer(o, 1)
    v, c = sleeves(p, points(fine), normals(fine), m)
    moved(fine, v)
    fine.data.materials.append(cream)
    low = fewer(o, 3900)
    p.part(low, tinted(fine, c), "cloth", 0.72)
    coat = tree(o)

    # a high padded collar, piped with orange
    up = np.array([0, 0.40, 1.0]) / math.hypot(1, 0.40)
    a = np.linspace(math.radians(30), math.radians(330), 42)
    band = collar("collar", coat, neck + [0, 0.045, -0.012], up, a, [(0.000, -0.012), (0.010, 0.000), (0.014, 0.018), (0.015, 0.040), (0.012, 0.055), (0.006, 0.0615), (-0.001, 0.058), (-0.002, 0.035), (-0.004, 0.004)], cream, loops=12)
    facing_out(band, neck)
    fine = finer(band)
    v = points(fine)
    high = (v - (neck + [0, 0.045, -0.012])) @ up
    pipe, seam = np.exp(-(((high - 0.0590) / 0.0034) ** 4)), np.exp(-(((high - 0.0195) / 0.0016) ** 2)) + np.exp(-(((high - 0.038) / 0.0016) ** 2))
    moved(fine, v + normals(fine) * (0.0015 * pipe - 0.0022 * seam)[:, None])
    add(band, tinted(fine, 1 + (linear(np.array(ORANGE)) / linear(np.array(CREAM)) - 1) * pipe[:, None]), "cloth", 0.95, "collar")
    zipper = patch("zip", coat, lambda u, t: (0.007 * (u * 2 - 1), 0.5, 1.30 + (neck[2] - 0.045 - 1.30) * t), 6, 2, 0.003, painted("zip", (0.55, 0.56, 0.56), grain=(900, 0.0016)))
    add(facing(zipper, (0, 1, 0)), None, "metal", 0.9, "zip")

    whole = kept(h, trousers)
    body = tree(o, whole)
    front = apron(p, body, hip[2], linen)
    over = tree(o, front)

    # the harness, with a buckle on each side
    for s in (1, -1):
        way = over_shoulder(over, (s * 0.128, s * 0.118, s * 0.045), hip[2] + 0.075, hip[2] + 0.075, neck[2] - 0.12)
        add(webbing("strap", over, way, 0.032, brown, 0.0040, 24, over=0.009), None, "leather", 0.75, "straps", ao=0.5)
        c, n = placed_on(over, (s * 0.119, 0.5, 1.225), (0, -1, 0))
        add(block("buckle", (0.042, 0.007, 0.028), c + n * 0.010, steel, way=n, bevel=0.003), None, "metal", 0.8, at=c)
        add(block("buckle", (0.028, 0.009, 0.015), c + n * 0.010, brown, way=n, bevel=0.001), None, "leather", 0.8, at=c)
        c, n = placed_on(over, (s * 0.088, 0.5, 1.292), (0, -1, 0))
        add(turned_part("button", c + n * 0.003, n, [(0, 0.0085), (0.003, 0.0085), (0.0045, 0.006), (0.0035, 0)], brass, 12), None, "metal", 1.0, at=c)

    # a pocket on the bib: two pens and an ember in a glass; opposite, her badge
    face_ = tree(front)
    add(facing(patch("pocket", face_, lambda u, t: (-0.082 + 0.070 * u, 0.5, 1.085 + 0.085 * t), 7, 6, lambda u, t: 0.004 + 0.005 * math.sin(math.pi * u) * t, linen), (0, 1, 0)), None, "cloth", 0.8, "patches")
    badge = patch("badge", face_, lambda u, t: (0.022 + 0.048 * u, 0.5, 1.175 + 0.034 * t), 4, 4, 0.004, painted("badge", TEAL, grain=(600, 0.0006)))
    add(facing(badge, (0, 1, 0)), None, "cloth", 1.0, "patches")
    badge = patch("badge", face_, lambda u, t: (0.027 + 0.026 * u, 0.5, 1.184 + 0.005 * t), 2, 2, 0.0055, painted("name", ORANGE))
    add(facing(badge, (0, 1, 0)), None, "cloth", 1.0, "patches")
    at = lambda x, z, off: placed_on(face_, (x, 0.5, z), (0, -1, 0))[0] + [0, off, 0]
    place = at(-0.05, 1.17, 0)
    for x, col, high, r in ((-0.074, dark, 0.030, 0.0044), (-0.062, painted("red", (0.80, 0.16, 0.10)), 0.022, 0.0040)):
        b = at(x, 1.160, 0.006)
        add(turned_part("pen", b, (0.03, -0.05, 1), [(-0.02, r), (high, r), (high + 0.002, r * 0.7), (high + 0.006, r * 0.5), (high + 0.007, 0)], col, 8), None, "metal", 1.0, at=place)
    b = at(-0.032, 1.160, 0.008)
    add(turned_part("ember", b, (-0.05, -0.05, 1), [(-0.01, 0.0078), (0.024, 0.0078), (0.026, 0.0)], ember, 10), None, "glow", 1.2, at=place)
    add(turned_part("cap", b, (-0.05, -0.05, 1), [(0.024, 0.0), (0.024, 0.0092), (0.036, 0.0092), (0.037, 0.0080), (0.038, 0)], steel, 10), None, "metal", 1.2, at=place)

    # the belt: bags, a roll of tools, two samples that glow
    z = hip[2] + 0.075
    a = np.linspace(0, 2 * math.pi, 41)
    belt = collar("belt", tree(o, whole, front), (0, 0.02, z), (0, 0.04, 1), a, [(0.003, -0.023), (0.012, -0.021), (0.013, 0.021), (0.003, 0.023)], brown, loops=14, start=0.3)
    facing_out(belt, np.zeros(3))
    add(belt, None, "leather", 0.7, "belt", ao=0.5)
    bpy.data.objects.remove(whole)
    girdle = tree(belt)
    c, n = placed_on(girdle, (0, 0.6, z), (0, -1, 0))
    add(block("buckle", (0.056, 0.008, 0.040), c + n * 0.005, brass, way=n, bevel=0.004), None, "metal", 0.8, bone="pelvis")
    add(block("buckle", (0.032, 0.010, 0.020), c + n * 0.006, dark, way=n, bevel=0.002), None, "metal", 0.8, bone="pelvis")

    def on_belt(deg):
        r = math.radians(deg)
        c, _ = placed_on(girdle, (math.sin(r) * 0.6, 0.02 + math.cos(r) * 0.6, z), (-math.sin(r), -math.cos(r), 0))
        return c, np.array([math.sin(r), math.cos(r), 0.05])

    for deg, size, low_ in ((44, (0.075, 0.040, 0.085), -0.022), (-40, (0.066, 0.038, 0.078), -0.018), (-104, (0.09, 0.05, 0.11), -0.03)):
        c, n = on_belt(deg)
        for x, kind in zip(pouch(c + [0, 0, low_], n, size, brown, brown, brass), ("leather", "leather", "metal")):
            add(x, None, kind, 0.6, bone="pelvis")
    c, n = on_belt(82)
    s, u, w = frame(n)
    add(block("roll", (0.092, 0.030, 0.105), c + n * 0.016 - u * 0.045, brown, way=n, bevel=0.006, taper=1.08), None, "leather", 0.7, bone="pelvis")
    for k, (col, tall, r) in enumerate(((steel, 0.050, 0.0045), (painted("yellow", (0.95, 0.68, 0.12)), 0.040, 0.0075), (steel, 0.062, 0.0040), (painted("mint", (0.20, 0.62, 0.56)), 0.044, 0.0070))):
        add(turned_part("tool", c + n * 0.018 + s * (k * 0.021 - 0.031), u + s * (k - 1.5) * 0.03, [(0, r), (tall * 0.8, r * 1.1), (tall, r * 0.7), (tall + 0.001, 0)], col, 7), None, "metal", 0.7, bone="pelvis")
    c, n = on_belt(-70)
    s, u, w = frame(n)
    add(block("holder", (0.058, 0.022, 0.045), c + n * 0.012 - u * 0.012, brown, way=n, bevel=0.004), None, "leather", 0.7, bone="pelvis")
    for k, col in ((-1, green), (1, ember)):
        add(turned_part("sample", c + n * 0.013 + s * k * 0.014 - u * 0.02, u, [(0.02, 0.0098), (0.052, 0.0098), (0.053, 0)], col, 10), None, "glow", 0.9, bone="pelvis")
        add(turned_part("cap", c + n * 0.013 + s * k * 0.014 - u * 0.02, u, [(0.052, 0), (0.052, 0.0112), (0.064, 0.0112), (0.066, 0.009), (0.066, 0)], steel, 10), None, "metal", 0.9, bone="pelvis")

    glove(p, h, "r", 0.36, (0.98, 0.70, 0.08), m)
    glove(p, h, "l", 0.64, (0.07, 0.50, 0.49), m)
    goggles(p, h, head, e)


def sleeves(p, v, n, m):
    """The coloured pieces of the jacket: orange along the seams of the shoulders, a blue-green patch and an orange one on each arm, elbows of cloth twice as thick."""
    neck, elbow, shoulder = m["neck"], m["r-elbow"], m["r-shoulder"]
    q = folded(v)
    axis = (elbow - shoulder) / np.linalg.norm(elbow - shoulder)
    t = (q - shoulder) @ axis  # metres down from the shoulder
    off = q - shoulder - t[:, None] * axis
    ahead = np.array([0, 1.0, 0]) - axis * axis[1]
    ahead /= np.linalg.norm(ahead)
    outside = np.cross(ahead, axis)
    outside *= 1 if outside[2] > 0 else -1
    turn = np.arctan2(off @ ahead, off @ outside) - 0.55  # 0: what one sees of the arm when it hangs
    side = turn * 0.052
    arm = q[:, 0] > shoulder[0] + 0.005
    c = np.ones((len(v), 3))
    lift = np.zeros(len(v))

    def piece(d, colour, raised=0.0014):
        """`d`: how far inside the piece a point is, in metres."""
        nonlocal c
        k = step(-0.0006, 0.0006, d)
        c = c * (1 - k[:, None]) + (linear(np.array(colour)) / linear(np.array(CREAM)))[None] * k[:, None]
        np.maximum(lift, raised * step(-0.001, 0.0012, d), out=lift)
        lift[:] -= 0.0008 * np.exp(-(((d - 0.004) / 0.0009) ** 2))

    box = lambda x, y, w, h_, r_=0.008: np.where(arm, r_ - np.hypot(np.maximum(np.abs(x) - w + r_, 0), np.maximum(np.abs(y) - h_ + r_, 0)), -1.0)
    piece(box(side, t - 0.050, 0.030, 0.034), TEAL)
    piece(box(side, t - 0.050, 0.020, 0.023), (0.30, 0.66, 0.66), 0.0018)
    piece(box(side, t - 0.050, 0.0045, 0.015, 0.002), ORANGE, 0.0022)
    piece(box(side, t - 0.108, 0.028, 0.012, 0.004), ORANGE)
    long = np.linalg.norm(elbow - shoulder)
    piece(np.where(arm, 0.045 - np.hypot(t - long, (side + 0.055) * 1.2), -1.0), (0.62, 0.50, 0.36))
    yoke = q[:, 2] - (neck[2] - 0.085 + 0.09 * np.maximum(0, 0.10 - q[:, 0]))
    hole = q[:, 0] - shoulder[0] + 0.012
    for d in (np.where(hole > 0, 1.0, yoke), np.where(q[:, 2] > shoulder[2] - 0.075, hole, 1.0)):
        k = np.exp(-((d / 0.0026) ** 4))
        c = c * (1 - k[:, None]) + (linear(np.array(ORANGE)) / linear(np.array(CREAM)))[None] * k[:, None]
        lift += 0.0012 * k - 0.0012 * np.exp(-(((np.abs(d) - 0.0042) / 0.0014) ** 2))
    return v + n * lift[:, None], c


def apron(p, body, hip, linen):
    """A bib that widens round the hips and hangs from there; amber has run down it."""
    wide = lambda z: np.radians(np.interp(z, [0.60, 1.03, 1.10, 1.19, 1.31], [74, 70, 52, 35, 33]))
    n, k = 24, 17
    zs, us = np.linspace(0.60, 1.31, n), np.linspace(-1, 1, k)
    line = hip - 0.02
    far = np.zeros((n, k))
    for i, z in enumerate(zs):
        for j, u in enumerate(us):
            d = Vector((math.sin(u * wide(z)), math.cos(u * wide(z)), 0))
            hit = body.ray_cast(Vector((0, 0, max(z, line))) + d * 0.29, -d)
            far[i, j] = 0.29 - hit[3] if hit[0] else np.nan
            if z < line:
                far[i, j] += (line - z) * 0.17 + 0.010 * math.sin(u * 8.5 + 0.6) * min(1, (line - z) / 0.15)
    far = np.where(np.isnan(far), np.nanmean(far), far)
    lying = far + 0.011
    for _ in range(12):  # it spans what is hollow
        far[1:-1] = far[1:-1] * 0.5 + (far[:-2] + far[2:]) * 0.25
        far[:, 1:-1] = far[:, 1:-1] * 0.5 + (far[:, :-2] + far[:, 2:]) * 0.25
        far = np.maximum(far, lying)
    out = np.zeros((n + 2, k + 2, 3))
    for i in range(n + 2):
        for j in range(k + 2):
            a, b = np.clip(i - 1, 0, n - 1), np.clip(j - 1, 0, k - 1)
            r = far[a, b] - (0.006 if i in (0, n + 1) or j in (0, k + 1) else 0)
            t = us[b] * wide(zs[a])
            out[i, j] = [math.sin(t) * r, math.cos(t) * r, zs[a]]
    o = facing(grid("apron", out, linen), (0, 1, 0))
    fine = finer(o, 3)
    v = points(fine)
    r = np.hypot(v[:, 0], v[:, 1])
    t = np.abs(np.arctan2(v[:, 0], v[:, 1]))
    rim = np.minimum.reduce([(wide(v[:, 2]) - t) * r, 1.31 - v[:, 2], v[:, 2] - 0.60])
    pipe = step(0.0062, 0.0048, rim)
    c = 1 + (linear(np.array(ORANGE)) / linear(np.array(APRON)) - 1) * pipe[:, None]
    for x, z, size, col in ((0.055, 1.02, 0.026, (0.96, 0.52, 0.03)), (0.078, 0.985, 0.012, (0.96, 0.52, 0.03)), (0.030, 0.99, 0.008, (0.94, 0.48, 0.03)), (0.012, 1.125, 0.011, (0.95, 0.52, 0.05)), (0.034, 1.145, 0.006, (0.95, 0.52, 0.05)), (-0.075, 0.96, 0.034, (0.62, 0.55, 0.22)), (0.02, 0.86, 0.040, (0.93, 0.50, 0.06)), (-0.03, 1.265, 0.010, (0.88, 0.48, 0.12))):
        d = np.hypot(v[:, 0] - x, (v[:, 2] - z) * np.where(v[:, 2] < z, 0.62, 1.0)) / size
        near = np.nonzero(d < 2.2)[0]
        rough = np.array([noise.noise(Vector((q[0], q[2], size)) * 55) * 0.55 + noise.noise(Vector((q[0], q[2], size)) * 170) * 0.2 for q in v[near]])
        w = np.zeros(len(v))
        e = d[near] + rough
        w[near] = step(1.0, 0.86, e) * (0.70 + 0.28 * np.exp(-(((e - 0.84) / 0.10) ** 2)))  # it dried darker at its edge
        c = c * (1 - w[:, None]) + c * (linear(np.array(col)) / linear(np.array(APRON)))[None] * w[:, None]
    folds = np.array([noise.noise(Vector((q[0] * 16, 3.1, q[2] * 6))) * 0.0032 + noise.noise(Vector((q[0] * 45, 8.0, q[2] * 14))) * 0.0010 for q in v])
    moved(fine, v + normals(fine) * (folds * step(0.0, 0.03, rim) + 0.0016 * pipe - 0.0011 * np.exp(-(((rim - 0.0085) / 0.0014) ** 2)))[:, None])
    p.part(o, tinted(fine, c), "cloth", 0.8, layer="apron", weights=hanging(p, points(o), 0.90, 0.60), ao=0.6)
    return o


def glove(p, h, side, start, colour, m):
    """A long glove of rubber, with a rolled rim, over the sleeve."""
    x = SIDES[side]
    a, b = m["r-elbow"] * [x, 1, 1], m["r-hand"] * [x, 1, 1]
    axis, long = (b - a) / np.linalg.norm(b - a), np.linalg.norm(b - a)
    end = SLEEVES[side] + 0.05
    low, high, _ = bodypart(h, "glove", lambda c: c[0] * x > 0.2 and along(c, a, b) > end, 2)
    for o in (low, high):
        v, t = points(o), along(points(o), a, b)
        n = normals(o)
        v = v + n * (0.0026 * step(end, end + 0.15, t))[:, None]
        if o is high:
            v = v + n * (0.0013 * np.exp(-(((t - 1.0) / 0.12) ** 2)) * np.sin(t * 170 + 3 * np.sin(v[:, 1] * 70 + v[:, 2] * 40)))[:, None]
        moved(o, v)
    rubber = painted("rubber", colour, grain=(170, 0.0008), stain=(((0.72, 0.62, 0.5), 20, 0.45),))
    high.data.materials.append(rubber)
    light = fewer(low, 1450)
    bpy.data.objects.remove(low)
    light.name = "glove"
    p.part(light, high, "leather", 1.15)
    near = np.mean([np.linalg.norm(q - a - axis * ((q - a) @ axis)) for q in points(light) if end + 0.02 < along(q, a, b) < end + 0.14])
    ts = np.linspace(start, end + 0.12, 9)
    rs = np.interp(ts, [start, start + 0.10, end, end + 0.12], [0.054, 0.0495, near + 0.0075, near + 0.0015])
    profile = [(start * long + 0.002, 0.0505), (start * long - 0.004, 0.0555), (start * long + 0.001, 0.0590), (start * long + 0.007, 0.0560)] + [(t * long, r) for t, r in zip(ts[1:], rs[1:])]
    cuff = turned_part("cuff", a, axis, profile, rubber, 20)
    fine = finer(cuff, 2)
    v = points(fine)
    t = along(v, a, b)
    out = v - a - ((v - a) @ axis)[:, None] * axis
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    turn = np.arctan2(out[:, 1], out[:, 2])
    moved(fine, v + out * (0.0018 * np.sin((t - start) * 60 + 1.6 * np.sin(turn * 2 + 1) + 0.8 * np.sin(turn * 5)) * step(start + 0.05, start + 0.12, t))[:, None])
    q = p.bones.only(len(cuff.data.vertices), "twist_" + side) * 0.6 + p.bones.only(len(cuff.data.vertices), "lowerarm_" + side) * 0.4
    p.part(cuff, fine, "leather", 1.0, layer="cuffs", weights=q)


def goggles(p, h, head, e):
    """Clear ones, pushed up on her forehead."""
    mid, up = np.array([0, e[1] - 0.088, e[2] + 0.050]), np.array([0, -0.24, 1.0]) / math.hypot(1, 0.24)
    grey, dark = painted("frame", (0.66, 0.76, 0.75)), painted("seal", (0.13, 0.17, 0.18))
    def add(o, kind, density=1.3, **more):
        p.part(o, None, kind, density, layer="goggles", bone="head", reach=0.004, **more)
    a = np.linspace(math.radians(46), math.radians(314), 36)
    strap = collar("strap", head, mid, up, a, [(0.0005, -0.0115), (0.0040, -0.0105), (0.0046, 0.0), (0.0040, 0.0105), (0.0005, 0.0115)], painted("strap", TEAL, grain=(500, 0.0010)), loops=14)
    p.part(facing_out(strap, mid), None, "cloth", 1.0, layer="strap", bone="head", reach=0.004)
    most, m = math.radians(46), 30
    ring_ = np.linspace(0, 2 * math.pi, m, endpoint=False)

    def at(x, y):  # x, y: -1 to 1 across the goggles; returns where the head is there, and which way is out
        q, w, u = round_body(head, mid + up * y * 0.0225, up, [x * most])
        return q[0], w[0]

    fields = np.array([[at(x, y)[0] for x in np.linspace(-1, 1, 15)] for y in np.linspace(-1, 1, 5)])
    ways = np.array([at(x, 0)[1] for x in np.linspace(-1, 1, 15)])
    dist = ((fields - mid) * ways).sum(2)
    row = np.maximum.accumulate(smooth_row(dist.max(0), 3)[:8][::-1])[::-1]
    row = np.concatenate([row, row[:7][::-1]])  # the same on both sides, and as far out as the hair needs

    def place(x, y, out):
        w = np.array([np.interp(x, np.linspace(-1, 1, 15), ways[:, k]) for k in range(3)])
        w /= np.linalg.norm(w)
        return mid + up * y * 0.0225 + w * (np.interp(x, np.linspace(-1, 1, 15), row) + out), w

    def outline(q):
        c, s = math.cos(q), math.sin(q)
        x, y = math.copysign(abs(c) ** 0.62, c), math.copysign(abs(s) ** 0.62, s)
        if y < 0:  # room for the nose
            y *= 1 - 0.42 * math.exp(-((x / 0.36) ** 2))
        return x, y

    bulge = lambda x: 0.017 * (1 - abs(x) ** 3) + 0.004
    rows = []
    for k, out in ((1.0, -0.004), (1.0, 0.3), (0.985, 0.75), (0.95, 1.0)):
        rows.append([place(x * k, y * k, out if out < 0 else bulge(x) * out)[0] for x, y in map(outline, ring_)])
    skirt = grid("seal", np.array(rows), dark, closed=True)
    add(facing_out(skirt, mid), "leather")
    rim = [place(x * 0.965, y * 0.955, bulge(x))[0] for x, y in map(outline, ring_)]
    rim = np.array(rim + rim[:1])
    add(outward(tube("rim", rim, 0.0036, 5, grey, up=(0, 0, 1), caps=False)), "leather")
    clear = painted("clear", (0.80, 0.96, 1.0))
    inner = []
    for y in np.linspace(-0.94, 0.94, 5):
        row_ = []
        for x in np.linspace(-0.95, 0.95, 15):
            t = y * (1 - abs(x) ** 3.4) ** (1 / 3.4)
            t *= 1 - 0.42 * math.exp(-((x / 0.36) ** 2)) if y < 0 else 1
            row_.append(place(x, t, bulge(x) + 0.0020 * (1 - y * y))[0])
        inner.append(row_)
    pane = facing(grid("lens", np.array(inner), clear), (0, 1, 0.2))
    v = points(pane) @ up
    tinted(pane, np.array([0.75, 0.85, 0.9]) + 0.5 * step(v.min(), v.max(), v)[:, None])
    p.part(pane, None, "glass", 1.3, layer="lens", bone="head", reach=0.004, ao=0)
    for s in (1, -1):
        q, w = place(s * 0.99, 0, 0.004)
        add(outward(block("hinge", (0.014, 0.010, 0.026), q, grey, way=w, up=up, bevel=0.003)), "leather")
    gold = painted("gold", (0.98, 0.76, 0.34))
    for x in (1, -1):  # gold in her ears
        lobe = max((q for q in h.on[h.groups["body"]] if q[0] * x > 0.06 and abs(q[2] - (e[2] - 0.045)) < 0.004), key=lambda q: q[0] * x)
        add(outward(turned_part("stud", lobe - [x * 0.001, 0, 0], (x, 0.35, 0), [(0, 0.0036), (0.0018, 0.0036), (0.0034, 0.0022), (0.004, 0)], gold, 8)), "metal")
        add(outward(turned_part("drop", lobe + [x * 0.003, 0.001, -0.006], (0, 0, -1), [(0, 0.0008), (0.010, 0.0010), (0.013, 0.0042), (0.020, 0.0056), (0.026, 0.0036), (0.028, 0)], gold, 8)), "metal")


def shoes(h):
    return boots(h, 0.30, 0.012)


# her right hand lies on the back of her left: wrist, fingers and palm of each, a hair's breadth between them. So they stay together,
# wherever `hands_at` puts them, and never go into each other.
LEFT = ((-0.060, 0.235, 1.070), (0.90, 0.28, -0.20), (0.05, -0.88, 0.40))
RIGHT = ((0.072, 0.300, 1.095), (-0.93, 0.05, -0.30), (0.0, -0.98, 0.0))
ON, UNDER = (8, 10, 12, 15, -8, 0, -5), (24, 28, 32, 36, 14, 12, -3)  # how the fingers are bent: of the hand on top, and of the one under it


def hands_at(x, y, z, bend=0, lean=0, turn=0):
    """Both hands on each other, left and right: the middle between the wrists, and how the two are turned from how she stands at rest."""
    way = moves.turned((0, 0, 1), turn) @ moves.turned((0, 1, 0), lean) @ moves.turned((1, 0, 0), -bend)
    middle = (Vector(LEFT[0]) + Vector(RIGHT[0])) / 2
    return [(*(Vector((x, y, z)) + way @ (Vector(at) - middle)), *(way @ Vector(f)), *(way @ Vector(n))) for at, f, n in (LEFT, RIGHT)]


HAND_L, HAND_R = hands_at(0.006, 0.2675, 1.0825)
# All animations begin and end with the hands beside each other, each on its own side. The game goes over from any moment of one into the
# beginning of another, and hands that lay on each other there would have to pass through each other on the way.
NEAR_L, NEAR_R = (-0.110, 0.252, 1.085, 0.85, 0.38, -0.30, 0.10, -0.80, -0.55), (0.160, 0.320, 1.095, -0.74, 0.56, -0.38, -0.20, -0.75, -0.62)
REST = {
    "hips": (0, 0, -0.012, 0, 0, 0), "chest": (3, 0, 0), "head": (1, 0, 0), "with": 0.85, "eyes": (-0.06, 1.8, 1.60), "folded": 0,
    "shoulder_l": (-6, 1), "shoulder_r": (-6, 1), "elbow_l": (-0.62, -0.5, -0.6), "elbow_r": (0.62, -0.5, -0.6),
    "hand_r": NEAR_R, "hand_l": NEAR_L,
    "fingers_l": UNDER, "fingers_r": ON, "foot_l": (0.02, 0, 0, 6), "foot_r": (-0.02, 0, 0, 8),
}


def animate(arm):
    b = moves.Body(arm)
    me = (-0.06, 1.8, 1.60)
    off = (0.145, 0.385, 1.130, -0.80, 0.40, -0.40, -0.15, -0.90, -0.40)  # the hand on top goes first when they part, and comes last
    seen = hands_at(0.004, 0.285, 1.110, -10, 4, 0)  # she looks down at her hands, and the fingers on top stir
    lifted = (1, 4, 8, 13, -8, 0, -5)
    moves.act(b, "idle", 10, {
        "hips": [(0, (0, 0, -0.012)), (2.6, (0.028, 0, -0.016, 0, 1.6, 3)), (6.0, (0.024, 0.006, -0.016, 0, 1.2, 2)), (8.2, (-0.024, 0, -0.016, 0, -1.6, -3))],
        "chest": [(0, (3, 0, 0)), (3.0, (2, -2.5, -4)), (5.6, (5, -1, 3)), (8.4, (3, 2, 1))],
        "head": [(0, (1, 0, 0)), (1.6, (0, 2, 0)), (3.3, (2, 3, 24)), (4.6, (3, 3, 22)), (5.6, (17, -2, -5)), (7.0, (15, -3, -8)), (8.0, (0, -3, 0)), (9.4, (0, -1, 0))],
        "eyes": [(0, me), (2.9, me), (3.05, (-1.3, 1.6, 1.5)), (4.9, (-1.2, 1.6, 1.4)), (5.05, (0.08, 0.6, 1.0)), (6.0, (0.08, 0.6, 1.0)), (6.12, (-0.12, 0.6, 1.02)), (7.4, (-0.12, 0.6, 1.02)), (7.55, me)],
        "folded": [(0, 0), (0.6, 0), (1.2, 1), (8.5, 1), (9.1, 0)],
        "hand_r": [(0, NEAR_R), (0.65, off), (1.35, HAND_R), (4.4, HAND_R), (5.5, seen[1]), (6.9, seen[1]), (7.9, HAND_R), (8.3, HAND_R), (8.95, off), (9.7, NEAR_R)],
        "hand_l": [(0, NEAR_L), (0.15, NEAR_L), (0.9, HAND_L), (4.4, HAND_L), (5.5, seen[0]), (6.9, seen[0]), (7.9, HAND_L), (8.7, HAND_L), (9.5, NEAR_L)],
        "fingers_r": [(0, ON), (5.4, ON), (5.75, lifted), (6.1, ON), (6.45, lifted), (6.8, ON)],
    }, REST, seed=11)
    up = (0.02, 0.62, 0.78, -0.86, -0.30, 0.30)
    tips, tips_l = (-0.35, 0.70, 0.62, -0.80, -0.55, 0.15), (0.35, 0.70, 0.62, 0.80, -0.55, 0.15)  # the fingertips of both hands towards each other, as round something small
    moves.act(b, "talk", 11, {
        "hips": [(0, (0, 0, -0.012)), (1.0, (0.012, 0.025, -0.02, 2, 0, 2)), (4.2, (-0.02, 0.005, -0.014, 0, -1, -2)), (7.0, (0.015, 0.03, -0.02, 2, 1, 1)), (9.6, (0, 0, -0.012))],
        "chest": [(0, (3, 0, 0)), (1.1, (10, 1, 4)), (3.2, (9, 2, 5)), (4.4, (2, -2, -3)), (6.2, (3, -1, -5)), (7.3, (11, 1, 0)), (9.0, (9, 2, 2)), (10, (3, 0, 0))],
        "head": [(0, (1, 0, 0)), (0.7, (-4, 0, 0)), (1.2, (-3, 6, -3)), (1.9, (2, 6, -3)), (2.4, (-3, 5, -2)), (3.2, (-1, 4, 0)), (4.3, (-1, -5, 5)), (4.9, (4, -5, 3)), (5.4, (-1, -4, 4)), (6.2, (1, -2, 8)), (7.0, (6, 2, 0)), (7.6, (-6, 5, 0)), (8.3, (0, 6, 0)), (8.8, (-4, 4, 0)), (10, (1, 0, 0))],
        "eyes": [(0, me), (1.5, me), (1.6, (0.17, 0.4, 1.33)), (2.2, (0.17, 0.4, 1.33)), (2.32, me), (6.9, me), (7.0, (0, 0.42, 1.25)), (7.6, (0, 0.42, 1.25)), (7.72, me)],
        "shoulder_r": [(0, (-6, 1)), (1.2, (3, 6)), (3.4, (2, 5)), (4.4, (0, 0)), (7.4, (3, 8)), (10, (-6, 1))],
        "shoulder_l": [(0, (-6, 1)), (4.4, (1, 0)), (5.5, (3, 0)), (7.4, (3, 8)), (10, (-6, 1))],
        "elbow_r": [(0, REST["elbow_r"]), (1.2, (0.7, -0.2, -0.75)), (4.4, (0.75, -0.3, -0.6)), (10, REST["elbow_r"])],
        "elbow_l": [(0, REST["elbow_l"]), (4.4, (-0.75, -0.3, -0.6)), (10, REST["elbow_l"])],
        "hand_r": [(0, NEAR_R), (1.1, (0.185, 0.36, 1.405, *up)), (1.6, (0.175, 0.375, 1.425, *up)), (2.0, (0.185, 0.37, 1.395, *up)), (2.5, (0.17, 0.38, 1.43, *up)), (3.2, (0.18, 0.37, 1.405, *up)),
                   (4.3, (0.25, 0.36, 1.39, 0.30, 0.90, 0.12, -0.25, -0.05, 0.95)), (4.9, (0.27, 0.38, 1.34, 0.35, 0.88, -0.05, -0.2, 0.05, 0.97)), (5.4, (0.25, 0.37, 1.4, 0.30, 0.90, 0.12, -0.25, -0.05, 0.95)), (6.2, (0.23, 0.35, 1.36, 0.2, 0.92, 0.1, -0.3, 0, 0.95)),
                   (7.2, (0.140, 0.4, 1.4, *tips)), (7.7, (0.122, 0.41, 1.415, *tips)), (8.3, (0.160, 0.4, 1.405, *tips)), (8.8, (0.124, 0.41, 1.41, *tips)), (10.1, NEAR_R)],
        "hand_l": [(0, NEAR_L), (1.2, (-0.06, 0.245, 1.10)), (3.4, (-0.07, 0.245, 1.09)),
                   (4.4, (-0.24, 0.35, 1.37, -0.30, 0.90, 0.12, 0.25, -0.05, 0.95)), (5.0, (-0.26, 0.37, 1.32, -0.35, 0.88, -0.05, 0.2, 0.05, 0.97)), (5.5, (-0.25, 0.36, 1.38, -0.30, 0.90, 0.12, 0.25, -0.05, 0.95)), (6.2, (-0.23, 0.35, 1.34, -0.2, 0.92, 0.1, 0.3, 0, 0.95)),
                   (7.2, (-0.140, 0.4, 1.4, *tips_l)), (7.7, (-0.122, 0.41, 1.415, *tips_l)), (8.3, (-0.160, 0.4, 1.405, *tips_l)), (8.8, (-0.124, 0.41, 1.41, *tips_l)), (10.1, NEAR_L)],
        "fingers_r": [(0, ON), (1.0, "pinch"), (1.6, ("pinch", "small", 0.4)), (2.0, "pinch"), (2.5, ("pinch", "small", 0.5)), (3.3, "pinch"), (4.2, "open"), (6.2, ("open", "calm", 0.4)), (7.1, "pinch"), (8.8, "pinch"), (9.9, ON)],
        "fingers_l": [(0, UNDER), (3.4, UNDER), (4.3, "open"), (6.2, ("open", "calm", 0.4)), (7.1, "pinch"), (8.8, "pinch"), (9.7, UNDER)],
    }, REST, breath=3.7, seed=23)
    down = (-0.38, 0.72, -0.58, -0.42, -0.52, -0.74)
    left = (0.42, 0.80, -0.42, 0.40, -0.45, -0.80)
    moves.act(b, "work", 12, {
        "with": [(0, 0.85), (1.0, 0.1), (10.4, 0.1), (11.4, 0.85)],
        "hips": [(0, (0, 0, -0.012)), (1.2, (0.01, 0.03, -0.02, 4, 0, 0)), (5.5, (-0.018, 0.035, -0.02, 4, -1, -2)), (9.0, (0.015, 0.03, -0.02, 4, 1, 2)), (11.4, (0, 0, -0.012))],
        "chest": [(0, (3, 0, 0)), (1.2, (13, 0, -2)), (3.6, (17, 2, -4)), (6.5, (16, -3, 3)), (8.4, (9, 0, 0)), (9.4, (15, 1, -2)), (11.3, (3, 0, 0))],
        "head": [(0, (1, 0, 0)), (1.0, (18, 0, 0)), (2.6, (22, 7, -4)), (4.4, (24, 8, -5)), (5.6, (21, -5, 5)), (7.6, (22, -7, 6)), (8.4, (2, 2, 0)), (9.0, (1, 3, 0)), (9.7, (20, 4, -3)), (10.6, (18, 0, 0)), (11.6, (1, 0, 0))],
        "eyes": [(0, me), (0.3, me), (0.45, (0.03, 0.62, 1.05)), (2.6, (0.05, 0.6, 1.05)), (2.75, (0.0, 0.62, 1.03)), (5.2, (0.0, 0.62, 1.03)), (5.35, (-0.07, 0.6, 1.05)), (7.8, (-0.07, 0.6, 1.05)), (7.95, me), (9.1, me), (9.25, (0.03, 0.62, 1.05)), (11, (0.03, 0.62, 1.05)), (11.15, me)],
        "elbow_r": [(0, REST["elbow_r"]), (1.2, (0.85, -0.25, -0.45)), (10.6, (0.85, -0.25, -0.45)), (11.6, REST["elbow_r"])],
        "elbow_l": [(0, REST["elbow_l"]), (1.2, (-0.85, -0.25, -0.45)), (10.6, (-0.85, -0.25, -0.45)), (11.6, REST["elbow_l"])],
        "hand_r": [(0, NEAR_R), (1.15, (0.165, 0.47, 1.13, *down)), (1.9, (0.130, 0.49, 1.105, *down)), (2.7, (0.110, 0.50, 1.10, *down)), (3.3, (0.125, 0.50, 1.115, *down)), (3.9, (0.105, 0.51, 1.10, *down)), (4.6, (0.135, 0.49, 1.12, *down)), (5.5, (0.185, 0.46, 1.16, *down)), (6.4, (0.095, 0.48, 1.105, *down)), (7.2, (0.085, 0.50, 1.10, *down)), (8.2, (0.155, 0.45, 1.13, *down)), (9.6, (0.125, 0.49, 1.105, *down)), (10.4, (0.135, 0.48, 1.11, *down)), (11.5, NEAR_R)],
        "hand_l": [(0, NEAR_L), (1.2, (-0.160, 0.46, 1.08, *left)), (4.8, (-0.150, 0.47, 1.075, *left)), (5.6, (-0.170, 0.45, 1.10, *left)), (6.4, (-0.130, 0.48, 1.08, *left)), (9.6, (-0.150, 0.47, 1.075, *left)), (10.4, (-0.150, 0.46, 1.08, *left)), (11.5, NEAR_L)],
        "fingers_r": [(0, ON), (0.3, ON), (1.2, "pinch"), (2.7, "small"), (3.3, "pinch"), (3.9, "small"), (5.5, "pinch"), (6.4, "small"), (7.4, "pinch"), (9.7, "small"), (10.5, "pinch"), (11.5, ON)],
        "fingers_l": [(0, UNDER), (1.3, "claw"), (5.0, "claw"), (5.6, "open"), (6.4, "claw"), (10.4, "claw"), (11.1, UNDER)],
        "shoulder_r": [(0, (-6, 1)), (1.2, (2, 8)), (10.4, (2, 8)), (11.5, (-6, 1))], "shoulder_l": [(0, (-6, 1)), (1.2, (1, 8)), (10.4, (1, 8)), (11.5, (-6, 1))],
    }, REST, seed=31)
    heart = hands_at(-0.010, 0.285, 1.320, -12, 12, 0)  # both hands up to her heart
    before = (0.135, 0.390, 1.290, -0.72, 0.45, 0.20, -0.25, -0.92, -0.20)
    moves.act(b, "glad", 2.25, {
        "hips": [(0, (0, 0, -0.012)), (0.25, (0, 0, -0.032)), (0.60, (0.01, 0.02, 0.0, 0, 1, 0)), (0.95, (0.012, 0.02, -0.014, 0, 1, 0)), (2.1, (0, 0, -0.012))],
        "chest": [(0, (3, 0, 0)), (0.25, (8, 0, 0)), (0.65, (-3, 2, 3)), (1.4, (0, 2, 3)), (2.1, (3, 0, 0))],
        "head": [(0, (1, 0, 0)), (0.25, (6, 0, 0)), (0.65, (-7, 5, 2)), (1.0, (0, 7, 2)), (1.35, (-3, 6, 2)), (2.1, (1, 0, 0))],
        "shoulder_l": [(0, (-6, 1)), (0.6, (8, 7)), (1.4, (4, 6)), (2.1, (-6, 1))], "shoulder_r": [(0, (-6, 1)), (0.6, (8, 7)), (1.4, (4, 6)), (2.1, (-6, 1))],
        "folded": [(0, 0), (0.4, 0), (0.7, 1), (1.35, 1), (1.6, 0)],
        "hand_r": [(0, NEAR_R), (0.38, before), (0.75, heart[1]), (1.35, heart[1]), (1.62, before), (2.05, NEAR_R)], "hand_l": [(0, NEAR_L), (0.55, heart[0]), (1.45, heart[0]), (2.0, NEAR_L)],
    }, REST, loop=False, breath=2.25)


HAIR = ((0.06, 0.05, 0.05), (0.13, 0.105, 0.10), (0.24, 0.20, 0.19))

if __name__ == "__main__":
    if "moves" in sys.argv:  # only the animations, on what was built last
        bpy.ops.wm.open_mainfile(filepath=str(ROOT / "target" / "scratch" / "nwosu.blend"))
        moving("nwosu", animate)
    else:
        made(person(), (EYES, HAIR), animate)
