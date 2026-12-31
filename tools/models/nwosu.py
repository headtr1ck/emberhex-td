"""Dr. Nwosu, biologist: about 45, braids in a high bun, a lens on her headband, an open coat over a ship's suit."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import moves
from people import *

EYES = ((0.30, 0.165, 0.085), (0.07, 0.035, 0.03), (0.62, 0.36, 0.16))


def human():
    h = Human("female", {"african": 1.0}, 40, muscle=0.45, weight=0.50, height=0.52, proportions=0.75)
    h.shape(
        head_oval=0.35, head_fat=0.12, head_age=0.10,
        eye_scale=0.45, eye_height2=0.35, eye_height3=0.2, eye_corner2=0.25, eye_eyefold_angle=0.2, eye_bag=0.15,
        nose_scale_vert=-0.20, nose_point_width=0.25, nose_hump=-0.3, nose_scale_depth=-0.15,
        mouth_scale_horiz=0.18, mouth_upperlip_volume=0.25, mouth_lowerlip_volume=0.2, mouth_angles=0.35, mouth_laugh_lines=0.15,
        cheek_bones=0.55, cheek_volume=0.12, chin_width=-0.30, chin_prominent=0.12, chin_jaw_drop=-0.15,
        neck_scale_horiz=-0.25, neck_scale_vert=0.35, ear_scale=-0.25,
    )
    h.ground()
    return h


def skin():
    return pixels(SYSTEM / "skins/middleage_african_female/middleage_darkskinned_female_diffuse.png")


GREEN, WHITE, GLOVE = (0.16, 0.37, 0.27), (0.92, 0.92, 0.89), (0.27, 0.45, 0.60)
CUFF = 0.36  # how far down the forearm the sleeves reach


def marks(h):
    return {n: h.middle(f"joint-{n}") for n in ("neck", "pelvis", "r-elbow", "r-hand", "r-eye", "head", "r-knee", "r-ankle", "mouth", "r-shoulder")}


def suit(h):
    """The ship's suit: only where the coat leaves it to be seen."""
    neck = marks(h)["neck"]
    o = tights(h, lambda c: (np.abs(c[:, 0]) < 0.26) & (c[:, 2] > 0.16), 2, 0.004, "suit")
    even(o, 12)
    cut(o, neck + [0, 0.02, 0.012], (0, 0.35, 1))
    held = lambda v: np.maximum(step(neck[2] - 0.05, neck[2] - 0.02, v[:, 2]), np.maximum(step(0.24, 0.20, v[:, 2]), step(0.20, 0.23, np.abs(v[:, 0])) * (v[:, 2] > 1.1)))
    drape(o, [dummy(h)], held, 40, 0.07, stiff=15, bend=1.5, gap=0.003)
    even(o, 2)
    return o


def coat(h):
    """Down to the hips as the body is, then hanging. The sleeves are pushed up, so there is too much of them."""
    m = marks(h)
    neck, low, elbow, wrist = m["neck"], m["pelvis"][2] - 0.01, m["r-elbow"], m["r-hand"]
    o = tights(h, lambda c: c[:, 2] > low - 0.06, 2, lambda v: 0.009 + 0.018 * step(1.25, 1.05, v[:, 2]) * (np.abs(v[:, 0]) < 0.24) + 0.007 * step(0.22, 0.30, np.abs(v[:, 0])), "coat")
    even(o, 30)
    cut(o, neck + [0, 0.05, 0.004], (0, 0.45, 1))
    cut(o, (0, 0, low), (0, 0, -1))
    for s in (1, -1):
        e, w = elbow * [s, 1, 1], wrist * [s, 1, 1]
        cut(o, e + (w - e) * CUFF, w - e)
    drawn(o, lambda m: m[2] < low + 0.02 and abs(m[0]) < 0.05, [lambda p, k=k: p * [1 + 0.010 * k, 1 + 0.016 * k, 1] - [0, 0, 0.022 * k] for k in range(1, 23)])
    opened(o, lambda z: 0.050 + 0.012 * step(1.25, 1.40, z) + 0.05 * step(1.02, 0.55, z))

    def along(v):  # 0 at the elbow, 1 at the wrist
        e, w = elbow, wrist
        q = np.abs(v[:, 0:1]) * [1, 0, 0] + v * [0, 1, 1]
        return (q - e) @ (w - e) / ((w - e) @ (w - e)) - 2.0 * (np.abs(v[:, 0]) < elbow[0] - 0.12)

    def held(v):
        return np.maximum(step(neck[2] - 0.075, neck[2] - 0.045, v[:, 2]) * (np.abs(v[:, 0]) < 0.16), step(CUFF - 0.10, CUFF - 0.06, along(v)))

    def much(v):
        return 0.045 + 0.16 * step(-0.45, 0.05, along(v)) * step(CUFF + 0.02, CUFF - 0.12, along(v))

    drape(o, [dummy(h), kept(h, suit)], held, 50, much, stiff=20, bend=7, gap=0.005, mass=0.35)
    v = points(o)
    pit = np.exp(-(((np.abs(v) - np.abs(m["r-shoulder"] + [-0.015, 0.01, -0.09])) * [1, 0.35, 1] / 0.05) ** 2).sum(1))
    even(o, 25, hold=1 - pit)
    even(o, 2)
    return o


def clothes(h, body=None):
    return {"suit": kept(h, suit), "coat": kept(h, coat)}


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
        u = math.radians(np.interp(d, [0, 35, 62, 82, 100, 116, 135, 180], [27, 26, 13, 3, 2, -16, -30, -34]))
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
    h.moves = settle(h)
    m = marks(h)
    neck, e, elbow, wrist = m["neck"], m["r-eye"], m["r-elbow"], m["r-hand"]
    bones = Bones(h, [(f"coat_{f}{s}", "pelvis", (x * 0.11, y, 0.86), (x * 0.14, y * 1.4, 0.48)) for s, x in SIDES.items() for f, y in (("f", 0.12), ("b", -0.10))])
    p = Person("nwosu", h, bones)
    skin = pixels(SYSTEM / "skins/middleage_african_female/middleage_darkskinned_female_diffuse.png")
    rough = wrinkles(skin)
    grey = (skin @ [0.3, 0.5, 0.2])[..., None]
    skin = np.clip((grey + (skin - grey) * 1.06) * [1.38, 1.44, 1.48], 0, 1)
    flesh = painted("flesh", image=picture("skin", skin), bump=picture("rough", rough, False), relief=0.0011, grain=(1400, 0.00025))

    skull = scalp(h)
    hairs = painted("hairs")
    brow = lambda s: brows(h, s, (0.085, 0.06, 0.055), (0.15, 0.11, 0.10), mat=hairs, n=240, thick=0.0062)
    light = face(p, h, flesh, (
        ((0, e[1] + 0.045, e[2] - 0.040), (0.022, 0.025, 0.018), (1.12, 0.93, 0.90)),
        ((0.045, e[1] + 0.01, e[2] - 0.042), (0.026, 0.03, 0.020), (1.16, 0.94, 0.88)),
        ((0.078, e[1] - 0.09, e[2] - 0.025), (0.016, 0.03, 0.035), (1.22, 0.88, 0.82)),
        ((e[0], e[1] + 0.01, e[2] - 0.019), (0.018, 0.02, 0.007), (0.88, 0.82, 0.84)),
        ((e[0], e[1] + 0.01, e[2] + 0.012), (0.020, 0.02, 0.007), (0.88, 0.80, 0.80)),
        ((0, e[1] + 0.03, e[2] + 0.06), (0.05, 0.05, 0.03), (1.07, 1.05, 1.03)),
        ((0, e[1] + 0.03, e[2] - 0.069), (0.026, 0.03, 0.010), (1.20, 0.86, 0.90)),
    ), [brow])

    lows, highs, _, _ = hair(h, skull)
    p.part(lows, highs, "hair", 1.25, bone="head", reach=0.006)

    # forearms and gloves
    for s, x in SIDES.items():
        a, b = elbow * [x, 1, 1], wrist * [x, 1, 1]
        along = lambda q: (np.asarray(q) - a) @ (b - a) / ((b - a) @ (b - a))
        low, high, used = bodypart(h, "hand_" + s, lambda c: c[0] * x > 0.2 and along(c) > CUFF - 0.12, 2)
        v = points(high)
        rim = 0.80 + 0.02 * np.sin(v[:, 2] * 200) + 0.015 * np.sin(v[:, 1] * 330)
        glove = step(rim - 0.004, rim + 0.004, along(v))
        moved(high, v + normals(high) * (glove * 0.0012 + 0.0016 * np.exp(-(((along(v) - rim - 0.012) / 0.010) ** 2)))[:, None])
        high.data.materials.append(painted("glove", tint=True, grain=(170, 0.0022), image=None))
        tinted(high, linear(np.array([0.50, 0.32, 0.235]) * (1 - glove[:, None]) + np.array(GLOVE) * glove[:, None]))
        hand = fewer(low, 1500)
        bpy.data.objects.remove(low)
        hand.name = "hand_" + s
        p.part(hand, high, "leather", 0.95)

    # clothes
    c = clothes(h)
    cloth = {
        "suit": painted("suit", GREEN, grain=(420, 0.0007), stain=(((0.7, 0.75, 0.7), 9, 0.6),)),
        "coat": painted("coat", WHITE, grain=(520, 0.0005), stain=(((0.88, 0.85, 0.78), 5, 0.6), ((0.80, 0.72, 0.58), 14, 0.3))),
    }
    count = {"suit": 2300, "coat": 4300}
    for n, o in c.items():
        o.data.materials.append(cloth[n])
        v = points(o)
        t = np.ones((len(v), 3))
        if n == "coat":
            hem(o)
            v = points(o)
            t = np.ones((len(v), 3))
            chance = np.random.default_rng(8)
            for at, r, col in (((0.12, 0.17, 1.02), 0.030, (0.62, 0.42, 0.22)), ((0.15, 0.17, 0.96), 0.016, (0.55, 0.36, 0.20)), ((-0.13, 0.16, 0.90), 0.045, (0.70, 0.74, 0.55)), ((-0.10, 0.17, 1.10), 0.012, (0.50, 0.62, 0.45))):
                k = np.exp(-((np.linalg.norm(v - at, axis=1) + 0.35 * r * np.array([noise.noise(Vector(q) * 60) for q in v]) * 2) / r) ** 6)[:, None]
                t *= 1 + (np.array(col) - 1) * k * 0.7
            edge = step(0.62, 0.50, v[:, 2])[:, None]
            t *= 1 + (np.array([0.80, 0.76, 0.70]) - 1) * edge
        tinted(o, t)
        low = fewer(o, count[n])
        w = None
        if n == "coat":
            w = hanging(p, points(low), 0.90, 0.60)
        p.part(low, o, "cloth", 0.62 if n == "coat" else 0.5, weights=w, ao=0.7 if n == "coat" else 0.5)
    things(p, h, c, cloth, tree(light, lows), skull)
    return p


def things(p, h, c, cloth, head, skull):
    m = marks(h)
    neck, e = m["neck"], m["r-eye"]
    coat, suit = tree(c["coat"]), tree(c["suit"])
    dark, brass, steel = painted("dark", (0.16, 0.15, 0.15), grain=(300, 0.0006)), painted("brass", (0.62, 0.47, 0.26), stain=(((0.5, 0.42, 0.35), 90, 0.8),)), painted("steel", (0.55, 0.57, 0.58), stain=(((0.6, 0.6, 0.6), 80, 0.7),))
    glow, ember, glass = painted("green", (0.35, 1.0, 0.55), tint=False), painted("ember", (1.0, 0.42, 0.06), tint=False), painted("glass", (0.10, 0.17, 0.16))

    def edge(z):  # where the coat ends in front
        v = points(c["coat"])
        out = {}
        for s in (1, -1):
            k = (np.abs(v[:, 2] - z) < 0.02) & (v[:, 1] > 0.02) & (v[:, 0] * s > 0)
            out[s] = v[k][np.argmin(np.abs(v[k, 0]))][0] if k.any() else 0.06 * s
        return out

    # collar and lapels of the coat
    up = np.array([0, 0.45, 1.0]) / math.hypot(1, 0.45)
    a = np.linspace(math.radians(38), math.radians(322), 40)
    band = collar("collar", coat, neck + [0, 0.05, -0.004], up, a, [(0.001, -0.006), (-0.002, 0.012), (-0.001, 0.026), (0.005, 0.034), (0.013, 0.031), (0.019, 0.020), (0.030, 0.0), (0.042, -0.012)], cloth["coat"], (0.007, 0.006))
    facing_out(band, neck)
    parts = [band]
    top, low = neck[2] + 0.012, 1.15
    for s in (1, -1):
        zs = np.linspace(top, low, 9)
        xs = np.array([edge(z)[s] for z in zs])
        xs = np.interp(zs[::-1], zs[::-1], smooth_row(xs[:, None], 4)[::-1, 0])

        def where(u, t, xs=xs, s=s):
            x = np.interp(low + (top - low) * t, np.linspace(low, top, 9), xs)
            wide = np.interp(t, [0, 0.35, 0.72, 0.80, 0.84, 1.0], [0.004, 0.036, 0.062, 0.066, 0.050, 0.042])
            return (x + s * (wide * u - 0.002), 0.5, low + (top - low) * t - 0.012 * u * (t > 0.7))

        lap = patch("lapel", coat, where, 14, 7, lambda u, t: 0.006 + 0.006 * math.exp(-((u / 0.25) ** 2)), cloth["coat"], thick=0.004)
        parts.append(facing(lap, (0, 1, 0.2)))
    # pockets
    chest = lambda u, t: (-0.172 + 0.074 * u, 0.5, 1.115 + 0.095 * t + 0.004 * u)
    parts.append(facing(patch("pocket", coat, chest, 7, 6, lambda u, t: 0.004 + 0.004 * math.sin(math.pi * u) * t, cloth["coat"]), (0, 1, 0)))
    for s in (1, -1):
        parts.append(facing(patch("pocket", coat, lambda u, t, s=s: (s * (0.105 + 0.115 * u), 0.5, 0.80 + 0.145 * t), 8, 7, lambda u, t: 0.005 + 0.007 * math.sin(math.pi * u) * t, cloth["coat"]), (0, 1, 0)))
    for o in parts:
        w = hanging(p, points(o), 0.90, 0.60)
        fine = finer(o)
        p.part(o, fine, "cloth", 0.72, layer="collar", weights=w)

    # what is in the breast pocket: two pens, and ember in a glass
    at = lambda x, z, off: np.array(coat.ray_cast(Vector((x, 0.5, z)), Vector((0, -1, 0)))[0]) + [0, off, 0]
    place = at(-0.135, 1.20, 0)
    for x, col, high, r in ((-0.160, dark, 0.030, 0.0042), (-0.149, steel, 0.024, 0.0038)):
        b = at(x, 1.195, 0.005)
        pen = turned_part("pen", b, (0.03, -0.12, 1), [(-0.02, r), (high, r), (high + 0.002, r * 0.7), (high + 0.006, r * 0.5), (high + 0.007, 0)], col, 8)
        clip = block("clip", (0.002, 0.0015, 0.024), b + [0.0009, 0.0052, high - 0.012], steel, bevel=0)
        for o in (pen, clip):
            p.part(o, None, "metal", 1.0, layer="things", weights=weights_at(p, o, place))
    b = at(-0.118, 1.195, 0.008)
    for name, mat, kind, prof in (("ember", ember, "glow", [(-0.01, 0.0072), (0.020, 0.0072), (0.022, 0.0)]), ("cap", steel, "metal", [(0.020, 0.0), (0.020, 0.0084), (0.032, 0.0084), (0.033, 0.0072), (0.034, 0)])):
        o = turned_part(name, b, (-0.05, -0.1, 1), prof, mat, 10)
        p.part(o, None, kind, 1.2, layer="things", weights=weights_at(p, o, place))

    # the suit's own collar, its zip, the belt
    a = np.linspace(math.radians(9), math.radians(351), 34)
    own = collar("neckband", skull, neck + [0, 0.02, 0.004], (0, 0.35, 1), a, [(0.009, -0.012), (0.007, 0.006), (0.007, 0.022), (0.010, 0.036), (0.006, 0.0375), (0.0035, 0.030)], cloth["suit"], inward=True)
    facing_out(own, neck)
    p.part(own, finer(own), "cloth", 0.8, layer="neck")
    zipper = patch("zip", suit, lambda u, t: (0.0085 * (u * 2 - 1), 0.5, 0.94 + (neck[2] - 0.012 - 0.94) * t), 16, 2, 0.0025, painted("zip", (0.20, 0.21, 0.20), grain=(700, 0.0012)), thick=0.002)
    p.part(facing(zipper, (0, 1, 0)), None, "metal", 0.7, layer="neck")
    tag = block("tag", (0.007, 0.003, 0.022), np.array(suit.ray_cast(Vector((0, 0.5, 1.355)), Vector((0, -1, 0)))[0]) + [0, 0.006, -0.008], steel)
    p.part(tag, None, "metal", 1.0, layer="things", weights=weights_at(p, tag, (0, 0.15, 1.35)))
    a = np.linspace(math.radians(-70), math.radians(70), 22)
    belt = collar("belt", suit, (0, 0.02, 1.035), (0, 0.06, 1), a, [(0.001, -0.021), (0.006, -0.019), (0.0065, 0.019), (0.001, 0.021)], dark)
    p.part(facing_out(belt, np.zeros(3)), None, "leather", 0.7, layer="neck")
    front = np.array(suit.ray_cast(Vector((0, 0.5, 1.036)), Vector((0, -1, 0)))[0])
    buckle = block("buckle", (0.045, 0.006, 0.034), front + [0, 0.009, 0], steel, bevel=0.003)
    p.part(buckle, None, "metal", 0.8, layer="things", weights=weights_at(p, buckle, front))

    # boots
    o = kept(h, shoes)
    o.data.materials.append(painted("boots", (0.17, 0.155, 0.145), grain=(160, 0.0010), stain=(((0.7, 0.6, 0.5), 14, 0.8),)))
    p.part(fewer(o, 1300), o, "leather", 0.34)

    # the band round her head, and the lens that folds down from it
    a = np.linspace(0, 2 * math.pi, 41)
    tilt = np.array([0, 0.16, 1.0])
    mid = np.array([0, e[1] - 0.088, e[2] + 0.050])
    strap = collar("strap", head, mid, tilt, a, [(0.0005, -0.0115), (0.0042, -0.0105), (0.0048, 0.0), (0.0042, 0.0105), (0.0005, 0.0115)], painted("strap", (0.24, 0.20, 0.17), grain=(260, 0.0010)), loops=12)
    p.part(facing_out(strap, mid), None, "leather", 1.0, layer="strap", bone="head", reach=0.004)
    hits, ways, u = round_body(head, mid, tilt, [math.radians(-47)])
    q, w = hits[0], ways[0]
    fore = np.array([-0.18, 0.92, 0.35])
    centre = np.array([-0.040, e[1] + 0.036, e[2] + 0.078])
    lens_way = np.array([-0.22, 0.80, 0.56])
    s, v, w2 = frame(lens_way)
    bits = [(block("mount", (0.024, 0.010, 0.020), q + w * 0.008, steel, way=w, up=u, bevel=0.003), "metal")]
    bits.append((turned_part("knob", q + w * 0.012, w, [(0, 0.007), (0.007, 0.007), (0.008, 0.0055), (0.008, 0)], brass, 10), "metal"))
    side = centre - s * 0.0235 if (centre - s * 0.0235)[0] < centre[0] else centre + s * 0.0235
    bits.append((tube("arm", curve([q + w * 0.014, q + w * 0.020 + u * 0.012, side + (q - side) * 0.35 + w * 0.012 + u * 0.010, side], 9), 0.0026, 6, steel), "metal"))
    bits.append((ring("rim", centre, lens_way, 0.0225, 0.0030, brass, 20, 6), "metal"))
    lens = turned_part("lens", centre - w2 * 0.0018, lens_way, [(0.0, 0.0215), (0.0022, 0.016), (0.0034, 0.008), (0.0038, 0)], glass, 20)
    t = points(lens) - centre
    k = np.clip((t @ v) / 0.022 * 0.5 + 0.5, 0, 1)[:, None]
    tinted(lens, (np.array([0.5, 0.8, 0.7]) + k * np.array([2.2, 5.5, 3.6])))
    bits.append((lens, "glass"))
    bits.append((block("light", (0.012, 0.003, 0.003), centre + v * 0.0262, glow, way=lens_way, up=v, bevel=0), "glow"))
    bits.append((block("lamp", (0.017, 0.006, 0.006), centre + v * 0.0268 - w2 * 0.002, dark, way=lens_way, up=v), "metal"))
    for x in (1, -1):  # small gold studs in her ears
        lobe = max((q for q in h.on[h.groups["body"]] if q[0] * x > 0.06 and abs(q[2] - (e[2] - 0.045)) < 0.004), key=lambda q: q[0] * x)
        bits.append((turned_part("stud", lobe - [x * 0.001, 0, 0], (x, 0.35, 0), [(0, 0.0036), (0.0018, 0.0036), (0.0034, 0.0022), (0.004, 0)], painted("gold", (0.90, 0.68, 0.30)), 8), "metal"))
    for o, kind in bits:
        p.part(outward(o), None, kind, 1.5, layer="things", bone="head", reach=0.004)


def shoes(h):
    return boots(h, 0.27, 0.010)


REST = {
    "hips": (0, 0, -0.012, 0, 0, 0), "chest": (3, 0, 0), "head": (1, 0, 0), "with": 0.85, "eyes": (0, 1.8, 1.56),
    "shoulder_l": (-2, 3), "shoulder_r": (-2, 3), "elbow_l": (-0.62, -0.5, -0.6), "elbow_r": (0.62, -0.5, -0.6),
    "hand_r": (0.085, 0.27, 1.045, -0.86, 0.42, -0.05, -0.18, -0.45, -0.86), "hand_l": (-0.080, 0.255, 1.005, 0.86, 0.48, 0.02, 0.10, -0.35, 0.92),
    "fingers_l": moves.HANDS["hold"], "fingers_r": moves.HANDS["calm"], "foot_l": (0.02, 0, 0, 6), "foot_r": (-0.02, 0, 0, 8),
}


def animate(arm):
    b = moves.Body(arm)
    me = (0, 1.8, 1.56)
    moves.act(b, "idle", 10, {
        "hips": [(0, (0, 0, -0.012)), (2.6, (0.028, 0, -0.016, 0, 1.6, 3)), (6.0, (0.024, 0.006, -0.016, 0, 1.2, 2)), (8.2, (-0.024, 0, -0.016, 0, -1.6, -3))],
        "chest": [(0, (3, 0, 0)), (3.0, (2, -2.5, -4)), (5.6, (5, -1, 3)), (8.4, (3, 2, 1))],
        "head": [(0, (1, 0, 0)), (1.6, (0, 2, 0)), (3.3, (2, 3, 24)), (4.6, (3, 3, 22)), (5.6, (17, -2, -5)), (7.0, (15, -3, -8)), (8.0, (0, -3, 0)), (9.4, (0, -1, 0))],
        "eyes": [(0, me), (2.9, me), (3.05, (-1.3, 1.6, 1.5)), (4.9, (-1.2, 1.6, 1.4)), (5.05, (0.08, 0.6, 1.0)), (6.0, (0.08, 0.6, 1.0)), (6.12, (-0.12, 0.6, 1.02)), (7.4, (-0.12, 0.6, 1.02)), (7.55, me)],
        "hand_r": [(0, REST["hand_r"]), (4.6, (0.075, 0.27, 1.050)), (5.4, (0.055, 0.28, 1.056)), (6.2, (0.085, 0.27, 1.05)), (7.0, (0.06, 0.28, 1.056))],
        "fingers_r": [(0, "calm"), (3, "hold"), (5.4, "calm"), (7, "hold"), (8.5, "calm")],
    }, REST, seed=11)
    up = (0.02, 0.62, 0.78, -0.86, -0.30, 0.30)
    moves.act(b, "talk", 11, {
        "hips": [(0, (0, 0, -0.012)), (1.0, (0.012, 0.025, -0.02, 2, 0, 2)), (4.2, (-0.02, 0.005, -0.014, 0, -1, -2)), (7.0, (0.015, 0.03, -0.02, 2, 1, 1)), (9.6, (0, 0, -0.012))],
        "chest": [(0, (3, 0, 0)), (1.1, (10, 1, 4)), (3.2, (9, 2, 5)), (4.4, (2, -2, -3)), (6.2, (3, -1, -5)), (7.3, (11, 1, 0)), (9.0, (9, 2, 2)), (10, (3, 0, 0))],
        "head": [(0, (1, 0, 0)), (0.7, (-4, 0, 0)), (1.2, (-3, 6, -3)), (1.9, (2, 6, -3)), (2.4, (-3, 5, -2)), (3.2, (-1, 4, 0)), (4.3, (-1, -5, 5)), (4.9, (4, -5, 3)), (5.4, (-1, -4, 4)), (6.2, (1, -2, 8)), (7.0, (6, 2, 0)), (7.6, (-6, 5, 0)), (8.3, (0, 6, 0)), (8.8, (-4, 4, 0)), (10, (1, 0, 0))],
        "eyes": [(0, me), (1.5, me), (1.6, (0.17, 0.4, 1.33)), (2.2, (0.17, 0.4, 1.33)), (2.32, me), (6.9, me), (7.0, (0, 0.42, 1.25)), (7.6, (0, 0.42, 1.25)), (7.72, me)],
        "shoulder_r": [(0, (-2, 3)), (1.2, (3, 6)), (3.4, (2, 5)), (4.4, (0, 0)), (7.4, (3, 8)), (10, (-2, 3))],
        "shoulder_l": [(0, (-2, 3)), (4.4, (1, 0)), (5.5, (3, 0)), (7.4, (3, 8)), (10, (-2, 3))],
        "elbow_r": [(0, REST["elbow_r"]), (1.2, (0.7, -0.2, -0.75)), (4.4, (0.75, -0.3, -0.6)), (10, REST["elbow_r"])],
        "elbow_l": [(0, REST["elbow_l"]), (4.4, (-0.75, -0.3, -0.6)), (10, REST["elbow_l"])],
        "hand_r": [(0, REST["hand_r"]), (1.1, (0.185, 0.36, 1.31, *up)), (1.6, (0.175, 0.375, 1.33, *up)), (2.0, (0.185, 0.37, 1.30, *up)), (2.5, (0.17, 0.38, 1.335, *up)), (3.2, (0.18, 0.37, 1.31, *up)),
                   (4.3, (0.25, 0.36, 1.17, 0.30, 0.90, 0.12, -0.25, -0.05, 0.95)), (4.9, (0.27, 0.38, 1.13, 0.35, 0.88, -0.05, -0.2, 0.05, 0.97)), (5.4, (0.25, 0.37, 1.18, 0.30, 0.90, 0.12, -0.25, -0.05, 0.95)), (6.2, (0.23, 0.35, 1.15, 0.2, 0.92, 0.1, -0.3, 0, 0.95)),
                   (7.2, (0.075, 0.40, 1.24, -0.35, 0.70, 0.62, -0.80, -0.55, 0.15)), (7.7, (0.058, 0.41, 1.255, -0.35, 0.70, 0.62, -0.80, -0.55, 0.15)), (8.3, (0.10, 0.40, 1.245, -0.35, 0.70, 0.62, -0.80, -0.55, 0.15)), (8.8, (0.06, 0.41, 1.25, -0.35, 0.70, 0.62, -0.80, -0.55, 0.15)), (10.0, REST["hand_r"])],
        "hand_l": [(0, REST["hand_l"]), (1.2, (-0.06, 0.25, 1.03)), (3.4, (-0.07, 0.25, 1.02)),
                   (4.4, (-0.24, 0.35, 1.15, -0.30, 0.90, 0.12, 0.25, -0.05, 0.95)), (5.0, (-0.26, 0.37, 1.12, -0.35, 0.88, -0.05, 0.2, 0.05, 0.97)), (5.5, (-0.25, 0.36, 1.16, -0.30, 0.90, 0.12, 0.25, -0.05, 0.95)), (6.2, (-0.23, 0.35, 1.13, -0.2, 0.92, 0.1, 0.3, 0, 0.95)),
                   (7.2, (-0.075, 0.40, 1.24, 0.35, 0.70, 0.62, 0.80, -0.55, 0.15)), (7.7, (-0.058, 0.41, 1.255, 0.35, 0.70, 0.62, 0.80, -0.55, 0.15)), (8.3, (-0.10, 0.40, 1.245, 0.35, 0.70, 0.62, 0.80, -0.55, 0.15)), (8.8, (-0.06, 0.41, 1.25, 0.35, 0.70, 0.62, 0.80, -0.55, 0.15)), (10.0, REST["hand_l"])],
        "fingers_r": [(0, "calm"), (1.0, "pinch"), (1.6, ("pinch", "small", 0.4)), (2.0, "pinch"), (2.5, ("pinch", "small", 0.5)), (3.3, "pinch"), (4.2, "open"), (6.2, ("open", "calm", 0.4)), (7.1, "pinch"), (8.8, "pinch"), (10, "calm")],
        "fingers_l": [(0, "hold"), (3.4, "hold"), (4.3, "open"), (6.2, ("open", "calm", 0.4)), (7.1, "pinch"), (8.8, "pinch"), (10, "hold")],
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
        "hand_r": [(0, REST["hand_r"]), (1.1, (0.13, 0.47, 1.13, *down)), (1.9, (0.095, 0.49, 1.105, *down)), (2.7, (0.075, 0.50, 1.10, *down)), (3.3, (0.09, 0.50, 1.115, *down)), (3.9, (0.07, 0.51, 1.10, *down)), (4.6, (0.10, 0.49, 1.12, *down)), (5.5, (0.15, 0.46, 1.16, *down)), (6.4, (0.06, 0.48, 1.105, *down)), (7.2, (0.05, 0.50, 1.10, *down)), (8.2, (0.12, 0.45, 1.13, *down)), (9.6, (0.09, 0.49, 1.105, *down)), (10.4, (0.10, 0.48, 1.11, *down)), (11.5, REST["hand_r"])],
        "hand_l": [(0, REST["hand_l"]), (1.2, (-0.13, 0.46, 1.08, *left)), (4.8, (-0.12, 0.47, 1.075, *left)), (5.6, (-0.14, 0.45, 1.10, *left)), (6.4, (-0.10, 0.48, 1.08, *left)), (9.6, (-0.12, 0.47, 1.075, *left)), (10.4, (-0.12, 0.46, 1.08, *left)), (11.5, REST["hand_l"])],
        "fingers_r": [(0, "calm"), (1.0, "pinch"), (2.7, "small"), (3.3, "pinch"), (3.9, "small"), (5.5, "pinch"), (6.4, "small"), (7.4, "pinch"), (9.7, "small"), (10.5, "pinch"), (11.5, "calm")],
        "fingers_l": [(0, "hold"), (1.2, "claw"), (5.0, "claw"), (5.6, "open"), (6.4, "claw"), (10.4, "claw"), (11.5, "hold")],
        "shoulder_r": [(0, (-2, 3)), (1.2, (2, 8)), (10.4, (2, 8)), (11.5, (-2, 3))], "shoulder_l": [(0, (-2, 3)), (1.2, (1, 8)), (10.4, (1, 8)), (11.5, (-2, 3))],
    }, REST, seed=31)
    moves.act(b, "glad", 2.25, {
        "hips": [(0, (0, 0, -0.012)), (0.25, (0, 0, -0.032)), (0.60, (0.01, 0.02, 0.0, 0, 1, 0)), (0.95, (0.012, 0.02, -0.014, 0, 1, 0)), (2.1, (0, 0, -0.012))],
        "chest": [(0, (3, 0, 0)), (0.25, (8, 0, 0)), (0.65, (-3, 2, 3)), (1.4, (0, 2, 3)), (2.1, (3, 0, 0))],
        "head": [(0, (1, 0, 0)), (0.25, (6, 0, 0)), (0.65, (-7, 5, 2)), (1.0, (0, 7, 2)), (1.35, (-3, 6, 2)), (2.1, (1, 0, 0))],
        "shoulder_l": [(0, (-2, 3)), (0.6, (8, 7)), (1.4, (4, 6)), (2.1, (-2, 3))], "shoulder_r": [(0, (-2, 3)), (0.6, (8, 7)), (1.4, (4, 6)), (2.1, (-2, 3))],
        "hand_r": [(0, REST["hand_r"]), (0.55, (0.045, 0.25, 1.27, -0.45, 0.35, 0.82, -0.85, -0.10, -0.42)), (1.4, (0.045, 0.24, 1.25, -0.45, 0.35, 0.82, -0.85, -0.10, -0.42)), (2.15, REST["hand_r"])],
        "hand_l": [(0, REST["hand_l"]), (0.55, (-0.045, 0.26, 1.255, 0.35, 0.35, 0.87, 0.90, -0.10, -0.35)), (1.4, (-0.045, 0.25, 1.235, 0.35, 0.35, 0.87, 0.90, -0.10, -0.35)), (2.15, REST["hand_l"])],
        "fingers_r": [(0, "calm"), (0.6, "hold"), (1.4, "hold"), (2.1, "calm")], "fingers_l": [(0, "hold"), (0.6, "hold"), (2.1, "hold")],
    }, REST, loop=False, breath=2.25)


HAIR = ((0.06, 0.05, 0.05), (0.13, 0.105, 0.10), (0.24, 0.20, 0.19))

if __name__ == "__main__":
    if "moves" in sys.argv:  # only the animations, on what was built last
        bpy.ops.wm.open_mainfile(filepath=str(ROOT / "target" / "scratch" / "nwosu.blend"))
        moving("nwosu", animate)
    else:
        made(person(), (EYES, HAIR), animate)
