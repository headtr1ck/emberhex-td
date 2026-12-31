"""The holograms over the round table of the command cockpit: what each of the player's four powers does, in light.

Everything here has a colour and a transparency at each corner and no texture. `glow` is solid and bright, `veil`
lets through what is behind it and is seen from both sides, `ghost` too but only from outside, for bodies.
"""
import math
import random

import bmesh
import bpy
from kit import ROOT
from mathutils import Matrix, Vector

EYE = Vector((-0.36, -3.63, 0.85))  # from where one looks at the table, as seen from its middle
LAMP = Vector((-0.55, -0.35, 0.75)).normalized()  # and from where the bodies are lit, so that they have a shape


def linear(code):
    """A colour as one writes it for a screen, as light."""
    c = [int(code[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c)


class Ink:
    """Draws with light: gathers lines, sheets and bodies and makes one object of them."""

    def __init__(self):
        self.verts, self.colours, self.faces = [], [], []

    def add(self, points, colours, faces):
        n = len(self.verts)
        self.verts += [Vector(p) for p in points]
        self.colours += colours
        self.faces += [tuple(n + i for i in f) for f in faces]

    def line(self, points, wide, colour, alpha=1.0, closed=False, sides=3, fade=None):
        """A thin rod along the points. `fade(k)` changes its brightness along the way."""
        points = [Vector(p) for p in points]
        count = len(points)
        verts, tones, faces = [], [], []
        for i, p in enumerate(points):
            a = points[(i - 1) % count] if closed or i else p
            b = points[(i + 1) % count] if closed or i < count - 1 else p
            along = (b - a).normalized()
            side = along.cross(Vector((0.21, 0.13, 0.97))).normalized()
            up = side.cross(along)
            k = fade(i / max(1, count - 1)) if fade else 1.0
            for s in range(sides):
                w = 2 * math.pi * s / sides
                verts.append(p + wide * (math.cos(w) * side + math.sin(w) * up))
                tones.append((*[c * min(1, k * 1.0) for c in colour], alpha * k))
        for i in range(count if closed else count - 1):
            j = (i + 1) % count
            for s in range(sides):
                z = (s + 1) % sides
                faces.append((i * sides + s, i * sides + z, j * sides + z, j * sides + s))
        self.add(verts, tones, faces)

    def sheet(self, points, colour, alpha=0.2, alphas=None):
        self.add(points, [(*colour, a) for a in (alphas or [alpha] * len(points))], [tuple(range(len(points)))])

    def ring(self, r0, r1, z, colour, a0, a1, parts=48, middle=(0, 0)):
        """A flat ring, its transparency going from a0 inside to a1 outside."""
        verts = [(middle[0] + r * math.cos(2 * math.pi * i / parts), middle[1] + r * math.sin(2 * math.pi * i / parts), z) for r in (r0, r1) for i in range(parts)]
        self.add(verts, [(*colour, a0)] * parts + [(*colour, a1)] * parts, [(i, (i + 1) % parts, parts + (i + 1) % parts, parts + i) for i in range(parts)])

    def tube(self, r0, r1, z0, z1, colour, a0, a1, parts=24, middle=(0, 0)):
        verts = [(middle[0] + r * math.cos(2 * math.pi * i / parts), middle[1] + r * math.sin(2 * math.pi * i / parts), z) for r, z in ((r0, z0), (r1, z1)) for i in range(parts)]
        self.add(verts, [(*colour, a0)] * parts + [(*colour, a1)] * parts, [(i, (i + 1) % parts, parts + (i + 1) % parts, parts + i) for i in range(parts)])

    def body(self, bm, colour, bright=1.0, alpha=(0.30, 0.95), pale=0.35):
        """A thing as a ghost: its edges against what is behind it shine, its middle is thin."""
        bm.normal_update()
        bm.verts.index_update()
        tones = []
        low, high = min(v.co.z for v in bm.verts), max(v.co.z for v in bm.verts)
        for v in bm.verts:
            look = (EYE - v.co).normalized()
            rim = (1 - abs(v.normal.dot(look))) ** 1.4
            lit = 0.13 + 0.80 * rim + 0.55 * max(0, v.normal.dot(LAMP)) ** 1.5
            lit *= 0.45 + 0.75 * min(1, (v.co.z - low) / max(0.05, (high - low) * 0.7))  # it stands on the light and fades towards it
            tones.append((*[min(1, c * lit * bright + pale * rim * rim) for c in colour], alpha[0] + (alpha[1] - alpha[0]) * min(1, rim + 0.25 * max(0, v.normal.z))))
        self.add([v.co.copy() for v in bm.verts], tones, [tuple(v.index for v in f.verts) for f in bm.faces])

    def object(self, name, stuff, parent, at=(0, 0, 0)):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.verts, [], self.faces)
        paint = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
        for i, c in enumerate(self.colours):
            paint.data[i].color = c
        mesh.materials.append(bpy.data.materials[stuff])
        o = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(o)
        o.parent = parent
        o.location = at
        return o


def hexes(rounds, size):
    """The middles of a field of hexes, so many rounds about the one in the middle."""
    out = []
    for q in range(-rounds, rounds + 1):
        for r in range(max(-rounds, -q - rounds), min(rounds, -q + rounds) + 1):
            out.append((size * (q + r / 2), size * r * math.sqrt(3) / 2))
    return out


def corners(at, size, z=0.0, k=1.0):
    r = size / math.sqrt(3) * k
    return [(at[0] + r * math.cos(math.radians(30 + 60 * i)), at[1] + r * math.sin(math.radians(30 + 60 * i)), z) for i in range(6)]


def field(ink, veil, rounds, size, colour, lit=(), z=0.0, strong=0.55):
    for at in hexes(rounds, size):
        far = math.hypot(*at) / (rounds * size)
        k = strong * (1 - 0.45 * far)
        ink.line(corners(at, size, z, 0.93), 0.0011, [c * k for c in colour], closed=True)
        veil.sheet(corners(at, size, z - 0.001, 0.93), [c * 0.6 for c in colour], 0.42 if at in lit else 0.13)


def model(name, triangles, pose=None, spin=0.0, scale=1.0, at=(0, 0, 0)):
    """One of the game's own models as it is at first, with few triangles, standing at a place."""
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ROOT / "assets/models" / f"{name}.glb"))
    new = [o for o in bpy.data.objects if o not in before]
    if pose is not None:
        frames = next((o for o in new if o.type == "ARMATURE"), None)
        for a in bpy.data.actions:
            if frames and a.name.startswith("walk"):
                frames.animation_data_create()
                frames.animation_data.action = a
        bpy.context.scene.frame_set(pose)
    bpy.context.view_layer.update()
    whole = bmesh.new()
    graph = bpy.context.evaluated_depsgraph_get()

    def later(o):
        while o:
            if any(w in o.name for w in ("level_", "form_", "path_", "end_")) or o.name.startswith("Icosphere"):
                return True
            o = o.parent
        return False

    for o in new:
        if o.type == "MESH" and not later(o):
            mesh = bpy.data.meshes.new_from_object(o.evaluated_get(graph))
            mesh.transform(o.matrix_world)
            whole.from_mesh(mesh)
            bpy.data.meshes.remove(mesh)
    bmesh.ops.remove_doubles(whole, verts=whole.verts, dist=0.004)
    mesh = bpy.data.meshes.new("light")
    whole.to_mesh(mesh)
    o = bpy.data.objects.new("light", mesh)
    bpy.context.scene.collection.objects.link(o)
    thin = o.modifiers.new("fewer", "DECIMATE")
    thin.ratio = min(1.0, triangles / max(1, sum(len(p.vertices) - 2 for p in mesh.polygons)))
    bpy.context.view_layer.update()
    done = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    whole.free()
    bm = bmesh.new()
    bm.from_mesh(done)
    bm.transform(Matrix.Translation(at) @ Matrix.Rotation(spin, 4, "Z") @ Matrix.Scale(scale, 4))
    for each in [*new, o]:
        bpy.data.objects.remove(each)
    for a in list(bpy.data.actions):
        if a.name.startswith(("walk", "death")):
            bpy.data.actions.remove(a)
    return bm


def wave(t, k=1, shift=0.0):
    return math.sin(2 * math.pi * (k * t + shift))


def ease(a, b, x):
    x = min(1, max(0, (x - a) / (b - a)))
    return x * x * (3 - 2 * x)


def lance(root, moves):
    """The ship above, its beam, and the hexagons that it strikes."""
    cyan, white = linear("3fd8ff"), linear("e8fbff")
    size = 0.118
    lines, veil = Ink(), Ink()
    field(lines, veil, 3, size, cyan, lit=[(0.0, 0.0)])
    # a crater: the hexes in the middle are pressed down, and splinters stand round it
    chance = random.Random(3)
    for at in hexes(1, size):
        lines.line(corners(at, size, 0.002, 0.90), 0.0022, white, closed=True)
        veil.sheet(corners(at, size, 0.003, 0.90), cyan, 0.50)
    for i in range(15):
        a = 2 * math.pi * (i + chance.uniform(-0.3, 0.3)) / 15
        r, long = chance.uniform(0.10, 0.13), chance.uniform(0.05, 0.105)
        out = Vector((math.cos(a), math.sin(a), 0))
        lines.line([out * r + Vector((0, 0, 0.012)), out * (r + long * 0.75) + Vector((0, 0, 0.012 + long * 0.8))], 0.0022, white, fade=lambda k: 1 - 0.35 * k)
    lines.object("lance_field", "glow", root)
    veil.object("lance_ground", "veil", root)
    ship, over = Ink(), Vector((0, 0, 0.50))
    from command_view import ship_parts

    for _, bm in ship_parts():
        bm.transform(Matrix.Translation(over) @ Matrix.Rotation(math.radians(-16), 4, "Z") @ Matrix.Rotation(math.radians(20), 4, "X") @ Matrix.Scale(0.17, 4))
        ship.body(bm, cyan, 1.5, (0.5, 1.0))
    moves(ship.object("lance_ship", "ghost", root), lambda t: {"at": (0.004 * wave(t, 1), 0, 0.004 * wave(t, 2))})
    core, coat = Ink(), Ink()
    core.tube(0.013, 0.010, 0.002, 0.468, white, 1, 1, 12)
    coat.tube(0.034, 0.020, 0.002, 0.468, cyan, 0.62, 0.30, 20)
    coat.tube(0.072, 0.034, 0.002, 0.44, cyan, 0.30, 0.0, 24)
    coat.ring(0.0, 0.17, 0.006, cyan, 0.75, 0.0)

    # it strikes twice in one round of the animation, and is never quite gone
    def strike(t):
        t = t * 2 % 1
        return 0.30 + 0.70 * ease(0.10, 0.14, t) * (1 - ease(0.42, 0.62, t)) + (0.05 * wave(t, 9) if 0.14 < t < 0.45 else 0)

    moves(core.object("lance_beam", "glow", root), lambda t: {"size": (strike(t), strike(t), 1)})
    moves(coat.object("lance_light", "veil", root), lambda t: {"size": (strike(t), strike(t), 1)})
    shock = Ink()
    shock.ring(0.82, 1.0, 0, cyan, 0.0, 0.9, 60)
    shock.ring(1.0, 1.03, 0, cyan, 0.9, 0.0, 60)

    def spread(t):
        t = t * 2 % 1
        k = ease(0.12, 0.16, t) * (1 - ease(0.55, 0.60, t))
        r = 0.10 + 0.27 * (1 - (1 - min(1, max(0, (t - 0.12) / 0.45))) ** 2)
        return {"size": (r * k + 0.001, r * k + 0.001, 1)}

    moves(shock.object("lance_shock", "veil", root, (0, 0, 0.012)), spread)


def stasis(root, moves):
    """A dome of cold. What is in it stands still, what comes to it still walks."""
    ice, white, warm = linear("a9e4ff"), linear("f2fcff"), linear("ff8a3a")
    size = 0.118
    lines, veil = Ink(), Ink()
    field(lines, veil, 3, size, ice, lit=hexes(1, size), strong=0.42)
    # hoarfrost on the ground: the snowflake of its icon
    for i in range(6):
        a = math.radians(60 * i + 30)
        way = Vector((math.cos(a), math.sin(a), 0))
        base = Vector((0, 0, 0.004))
        lines.line([base, base + way * 0.225], 0.0026, white)
        for r, long in ((0.09, 0.055), (0.15, 0.045)):
            for turn in (-1, 1):
                b = a + turn * math.radians(50)
                lines.line([base + way * r, base + way * r + Vector((math.cos(b), math.sin(b), 0)) * long], 0.0020, white)
    lines.object("stasis_field", "glow", root)
    veil.object("stasis_ground", "veil", root)
    # the dome, of hexagons and pentagons
    ball = bmesh.new()
    bmesh.ops.create_icosphere(ball, subdivisions=2, radius=0.262)
    net, skin = Ink(), Ink()
    ball.verts.ensure_lookup_table()
    ball.faces.ensure_lookup_table()
    for e in ball.edges:
        a, b = [f.calc_center_median().normalized() * 0.262 for f in e.link_faces]
        if a.z > -0.005 and b.z > -0.005:
            net.line([a, b], 0.0014, ice, fade=lambda k: 0.8)
    for v in ball.verts:
        if v.co.z < 0.02:
            continue
        ring = sorted((f.calc_center_median().normalized() * 0.262 for f in v.link_faces), key=lambda p, n=v.co.normalized(), u=v.co.orthogonal().normalized(): math.atan2(p.dot(n.cross(u)), p.dot(u)))
        look = (EYE - v.co).normalized()
        rim = (1 - abs(v.co.normalized().dot(look))) ** 2
        skin.sheet([(p.x, p.y, max(0, p.z)) for p in ring], ice, 0.07 + 0.34 * rim)
    net.tube(0.263, 0.263, 0.0, 0.006, white, 1, 1, 60)
    moves(net.object("stasis_net", "glow", root), lambda t: {"size": (1 + 0.006 * wave(t, 3),) * 3})
    skin.object("stasis_dome", "veil", root)
    # five that were caught in the middle of a step
    still = Ink()
    for name, at, spin, scale, pose, count in (("crawler", (0.015, -0.08), 0.5, 0.235, 5, 640), ("crawler", (-0.115, 0.055), 2.5, 0.21, 12, 420), ("skitterer", (0.13, 0.045), -2.2, 0.23, 7, 420), ("skitterer", (0.005, 0.145), 1.2, 0.21, 2, 300)):
        still.body(model(name, count, pose, spin, scale, (*at, 0.004)), ice, 1.25, (0.5, 1.0))
    still.object("stasis_caught", "ghost", root)
    flakes = Ink()
    chance = random.Random(8)
    for _ in range(26):
        a, r, z = chance.uniform(0, 6.3), chance.uniform(0.04, 0.23), chance.uniform(0.03, 0.2)
        if r * r + z * z < 0.06:
            p, s = Vector((r * math.cos(a), r * math.sin(a), z)), chance.uniform(0.003, 0.006)
            for k in range(3):
                w = Vector((math.cos(k * math.pi / 3), 0.3 * math.cos(k * 2), math.sin(k * math.pi / 3))) * s
                flakes.line([p - w, p + w], 0.0007, white)
    moves(flakes.object("stasis_snow", "glow", root), lambda t: {"turn": 2 * math.pi * t})
    walker = Ink()
    walker.body(model("crawler", 420, 9, math.pi / 2 + 0.2, 0.20), warm, 1.3, (0.5, 1.0))

    # from outside, slower and slower, until the cold has it; then the next one comes
    def comes(t):
        t = t * 2 % 1
        x = 0.40 - 0.105 * (1 - (1 - min(1, t / 0.7)) ** 2.4)
        k = ease(0, 0.08, t) * (1 - ease(0.90, 0.98, t))
        return {"at": (x, -0.06 + 0.02 * x, 0.004 + 0.003 * abs(wave(t, 9)) * (1 - ease(0.3, 0.6, t))), "size": (max(k, 0.001),) * 3, "turn": 0.05 * wave(t, 7) * (1 - ease(0.3, 0.6, t))}

    moves(walker.object("stasis_walker", "ghost", root), comes)


def bolt(ink, a, b, chance, colour, wide=0.0036, high=0.040, parts=9):
    a, b = Vector(a), Vector(b)
    way = []
    for i in range(parts + 1):
        k = i / parts
        p = a.lerp(b, k) + Vector((0, 0, high * 4 * k * (1 - k)))
        if 0 < i < parts:
            p += Vector((chance.uniform(-1, 1), chance.uniform(-1, 1), chance.uniform(-1, 1))) * 0.016
        way.append(p)
    ink.line(way, wide, colour)
    for i in (3, 6):
        ink.line([way[i], way[i] + Vector((chance.uniform(-1, 1), chance.uniform(-1, 1), chance.uniform(-0.3, 1))).normalized() * 0.03], wide * 0.6, colour)


def surge(root, moves):
    """The reactor lets go, and lightning jumps from it to the towers round it."""
    gold, white = linear("ffc23c"), linear("fff6d8")
    size = 0.185
    lines, veil = Ink(), Ink()
    places = [p for p in hexes(1, size) if p != (0.0, 0.0)]
    field(lines, veil, 2, size, linear("3fd8ff"), lit=hexes(1, size), strong=0.45)
    for at in places:
        lines.line(corners(at, size, 0.003, 0.90), 0.0020, gold, closed=True)
    lines.object("surge_field", "glow", root)
    veil.object("surge_ground", "veil", root)
    bodies = Ink()
    bodies.body(model("reactor", 1500, None, 0, 0.150, (0, 0, 0.003)), linear("6fe0ff"), 1.25, (0.60, 1.0), 0.30)
    kinds = ["tesla", "laser", "pulse", "cryo", "pulse", "tesla"]
    for i, at in enumerate(places):
        away = math.atan2(-at[0], at[1])
        bodies.body(model(kinds[i], 560, None, away, 0.150, (*at, 0.003)), linear("35c4f0"), 0.95, (0.50, 1.0), 0.20)
    bodies.object("surge_towers", "ghost", root)
    chance = random.Random(21)
    top = (0, 0, 0.205)
    # four bundles of lightning that take turns
    for n in range(4):
        ink, shine = Ink(), Ink()
        for i, at in enumerate(places):
            if (i + n) % 2 == 0 or n == 3:
                bolt(ink, top, (at[0], at[1], 0.085), chance, white if (i + n) % 3 else gold)
                shine.ring(0.0, 0.055, 0.008, gold, 0.8, 0.0, 20, at)
        shine.ring(0.0, 0.10, 0.009, gold, 0.7, 0.0, 28)

        def flash(t, n=n):
            k = int(t * 144)
            on = (k * 7 + k // 3) % 5 == n or (n == 3 and k % 36 < 4)
            return {"size": (1, 1, 1) if on else (0.0001, 0.0001, 0.0001)}

        moves(ink.object(f"surge_bolt_{n}", "glow", root), flash, sharp=True)
        moves(shine.object(f"surge_shine_{n}", "veil", root), flash, sharp=True)
    heart = Ink()
    ball = bmesh.new()
    bmesh.ops.create_icosphere(ball, subdivisions=2, radius=0.017)
    heart.add([v.co.copy() for v in ball.verts], [(*white, 1)] * len(ball.verts), [tuple(v.index for v in f.verts) for f in ball.faces])
    moves(heart.object("surge_heart", "glow", root, (0, 0, 0.205)), lambda t: {"size": (1 + 0.22 * wave(t, 8) + 0.1 * wave(t, 23),) * 3})
    ring = Ink()
    ring.ring(0.86, 1.0, 0, gold, 0.0, 0.8, 60)
    moves(ring.object("surge_wave", "veil", root, (0, 0, 0.014)), lambda t: {"size": (0.05 + 0.31 * (t * 4 % 1),) * 2 + (1,)} if t * 4 % 1 < 0.97 else {"size": (0.001, 0.001, 1)})


def aegis(root, moves):
    """Plates of light close round the reactor, and open again."""
    violet, white = linear("9a7bff"), linear("ece4ff")
    size = 0.150
    lines, veil = Ink(), Ink()
    field(lines, veil, 2, size, violet, lit=[(0.0, 0.0)], strong=0.55)
    lines.object("aegis_field", "glow", root)
    veil.object("aegis_ground", "veil", root)
    middle = Ink()
    middle.body(model("reactor", 2000, None, 0, 0.175, (0, 0, 0.003)), linear("7fe4ff"), 1.3, (0.55, 1.0))
    middle.object("aegis_reactor", "ghost", root)
    radius = 0.235
    ball = bmesh.new()
    bmesh.ops.create_icosphere(ball, subdivisions=2, radius=radius)
    rows = {}
    for v in ball.verts:
        if v.co.z > 0.01:
            rows.setdefault(0 if v.co.z > radius * 0.95 else 1 if v.co.z > radius * 0.7 else 2 if v.co.z > radius * 0.35 else 3, []).append(v)
    for row, points in rows.items():
        edges, plates = Ink(), Ink()
        for v in points:
            n = v.co.normalized()
            u = v.co.orthogonal().normalized()
            rim = sorted((f.calc_center_median().normalized() * radius for f in v.link_faces), key=lambda p: math.atan2(p.dot(n.cross(u)), p.dot(u)))
            mid = sum(rim, Vector()) / len(rim)
            shape = [mid + (p - mid) * 0.90 for p in rim]
            shape = [Vector((p.x, p.y, max(0.004, p.z))) for p in shape]
            back = [p * 0.955 for p in shape]
            look = (EYE - v.co).normalized()
            glance = (1 - abs(n.dot(look))) ** 1.5
            front = n.dot(look) > 0
            edges.line(shape, 0.0021 if front else 0.0014, violet if front else [c * 0.5 for c in violet], closed=True)
            plates.sheet(shape, violet, 0.20 + 0.45 * glance)
            plates.sheet([mid + (p - mid) * 0.55 for p in shape], white, 0.10)
            for i in range(len(shape)):
                j = (i + 1) % len(shape)
                plates.sheet([shape[i], shape[j], back[j], back[i]], violet, 0.35)

        # shut most of the time; they come down one row after the other
        def close(t, row=row):
            late = row * 0.045
            out = 1 - ease(0.06 + late, 0.20 + late, t) + ease(0.84 + late * 0.6, 0.93 + late * 0.6, t) if row else 1 - ease(0.20, 0.32, t) + ease(0.80, 0.92, t)
            if row == 3:
                out = min(1.0, 1 - ease(0.02, 0.14, t) + ease(0.90, 1.0, t))
            out = min(1.0, max(0.0, out))
            return {"at": (0, 0, 0.035 * out * (0.35 if row == 3 else 1.0)), "size": (1 + 0.13 * out,) * 3, "turn": (0.9 if row % 2 else -0.9) * out}

        moves(edges.object(f"aegis_edges_{row}", "glow", root), close)
        moves(plates.object(f"aegis_plates_{row}", "veil", root), close)
    foot = Ink()
    foot.ring(0.236, 0.30, 0.008, violet, 0.7, 0.0, 60)
    foot.tube(0.237, 0.237, 0.0, 0.007, white, 1, 1, 60)
    foot.object("aegis_foot", "veil", root)


ALL = {"holo_lance": lance, "holo_stasis": stasis, "holo_surge": surge, "holo_aegis": aegis}
