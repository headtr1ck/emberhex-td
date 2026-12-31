"""What is seen through the great window of the command bridge: the edge of the small moon with its thin glowing air,
hexagon plains with veins of ember, a volcano, our turrets and what they shoot at; a ringed giant, two moons, stars.

It is a real scene, rendered once in all directions the window shows, and then painted onto one large curved surface
(`room_command.py`). Directions are azimuth (to the right) and elevation in degrees, as seen from the commander's seat,
looking along +y. The turrets and creatures are the game's own models.
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bmesh
import bpy
import numpy as np
from kit import ROOT, use_graphics_card
from mathutils import Matrix, Vector, noise

SIZE = 2048
WIDE, DENSE = 50.0, 2.4  # how far to the side it goes, and how much denser the middle is painted than the sides
LOW, HIGH = -25.0, 15.0
CACHE = ROOT / "target/scratch/command"
MOON, WIDTH = (4.0, -42.0), 35.0  # where the middle of the moon is, and half as wide as it looks
ROUND = 27.0  # its radius; a hexagon is 0.8 wide, as large beside the towers as in the game
VOLCANO = (7.9, -8.35)
# who stands where on it: the model, azimuth and elevation, which way it looks (0: away from us, 90: to the right), how
# large, how high in the air, the pose of its walk
HOME = [("reactor", 0.1, -11.3, 180, 1.35, 0, None), ("nest", 9.3, -10.6, 0, 1.75, 0, None), ("cave", -8.6, -11.6, 200, 1.0, 0, None), ("rift", 21.0, -14.0, 160, 1.0, 0, None)]
TURRETS = [
    ("tesla", 2.2, -10.4, 90, 1.25, 0, None), ("railgun", 3.3, -12.5, 75, 1.45, 0, None), ("pulse", 5.0, -12.6, 60, 1.35, 0, None),
    ("mortar", 1.2, -9.9, 90, 1.35, 0, None), ("cryo", 3.5, -9.75, 95, 1.2, 0, None), ("rockets", 5.7, -9.5, 110, 1.35, 0, None),
    ("flak", 7.0, -12.9, 45, 1.3, 0, None), ("pulse", -2.6, -11.6, -80, 1.35, 0, None), ("laser", -4.6, -12.8, -70, 1.4, 0, None), ("tesla", -10.6, -14.4, 60, 1.3, 0, None),
    ("railgun", 13.4, -14.2, 80, 1.4, 0, None), ("rockets", 16.8, -15.8, 60, 1.4, 0, None), ("cryo", -15.0, -17.5, 60, 1.3, 0, None), ("dronepad", 1.6, -12.2, 0, 1.3, 0, None),
]
CREATURES = [
    ("shellback", 8.0, -10.9, -95, 1.15, 0, 6), ("crawler", 7.2, -11.15, -100, 1.2, 0, 5), ("crawler", 6.75, -11.45, -95, 1.2, 0, 14), ("skitterer", 6.25, -11.15, -85, 1.2, 0, 9),
    ("crawler", 5.7, -11.25, -80, 1.2, 0, 2), ("shellback", 5.0, -11.0, -75, 1.15, 0, 12), ("skitterer", 4.35, -10.85, -90, 1.2, 0, 3), ("crawler", 3.8, -11.05, -110, 1.2, 0, 8), ("skitterer", 3.1, -11.35, -110, 1.2, 0, 12),
    ("manta", 6.3, -9.9, -95, 1.25, 1.3, 4), ("manta", 7.5, -9.6, -100, 1.2, 1.9, 12), ("manta", 4.4, -9.4, -90, 1.2, 1.7, 8), ("titan", 4.6, -8.2, -115, 1.9, 0, 10),
    ("crawler", -7.4, -12.2, 100, 1.2, 0, 4), ("skitterer", -6.7, -12.5, 100, 1.2, 0, 7), ("crawler", -6.0, -12.4, 95, 1.2, 0, 11), ("crawler", 18.8, -14.6, -90, 1.2, 0, 4), ("shellback", 17.5, -14.3, -100, 1.2, 0, 4), ("manta", -9.0, -11.0, 100, 1.2, 1.8, 6),
]
# shots: from a turret to a creature, how high above the ground they begin, the colour, how thick
SHOTS = [(0, 6, 0.95, (0.45, 0.80, 1.0), 0.030), (1, 5, 0.62, (0.60, 0.85, 1.0), 0.045), (2, 3, 0.55, (1.0, 0.62, 0.18), 0.030), (5, 9, 0.60, (1.0, 0.50, 0.14), 0.030), (8, 14, 0.62, (0.25, 0.85, 1.0), 0.035)]


def across(azimuth):
    return 0.5 + 0.5 * np.arcsinh(np.asarray(azimuth) / WIDE * math.sinh(DENSE)) / DENSE


def upward(elevation):
    return (np.asarray(elevation) - LOW) / (HIGH - LOW)


def direction(azimuth, elevation):
    a, e = math.radians(azimuth), math.radians(elevation)
    return Vector((math.sin(a) * math.cos(e), math.cos(a) * math.cos(e), math.sin(e)))


def nodes_of(name):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    return m, m.node_tree.nodes, m.node_tree.links


class Shader:
    """Short words for the nodes of a material."""

    def __init__(self, name):
        self.m, self.n, self.l = nodes_of(name)
        self.b = self.n["Principled BSDF"]
        self.out = self.n["Material Output"]

    def put(self, value, socket):
        if hasattr(value, "links") or isinstance(value, bpy.types.NodeSocket):
            self.l.new(value, socket)
        elif isinstance(value, (tuple, list)) and socket.type == "RGBA":
            socket.default_value = (*value[:3], 1)
        else:
            socket.default_value = value

    def at(self, kind="Object"):
        return self.n.new("ShaderNodeTexCoord").outputs[kind]

    def noise(self, scale, detail=5, where=None, rough=0.5, warp=0.0):
        t = self.n.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = scale, detail
        t.inputs["Roughness"].default_value, t.inputs["Distortion"].default_value = rough, warp
        self.l.new(where or self.at(), t.inputs["Vector"])
        return t.outputs["Fac"]

    def cells(self, scale, where=None, feature="DISTANCE_TO_EDGE", out="Distance"):
        t = self.n.new("ShaderNodeTexVoronoi")
        t.feature = feature
        t.inputs["Scale"].default_value = scale
        self.l.new(where or self.at(), t.inputs["Vector"])
        return t.outputs[out]

    def remap(self, value, a, b, c=0.0, d=1.0, smooth=False):
        t = self.n.new("ShaderNodeMapRange")
        if smooth:
            t.interpolation_type = "SMOOTHSTEP"
        for i, x in enumerate((a, b, c, d)):
            t.inputs[i + 1].default_value = x
        self.l.new(value, t.inputs[0])
        return t.outputs[0]

    def mix(self, fac, a, b, how="MIX"):
        t = self.n.new("ShaderNodeMix")
        t.data_type, t.blend_type = "RGBA", how
        self.put(fac, t.inputs[0])
        self.put(a, t.inputs[6])
        self.put(b, t.inputs[7])
        return t.outputs[2]

    def math(self, kind, a, b=0.0):
        t = self.n.new("ShaderNodeMath")
        t.operation = kind
        self.put(a, t.inputs[0])
        self.put(b, t.inputs[1])
        return t.outputs[0]

    def ramp(self, value, stops):
        t = self.n.new("ShaderNodeValToRGB")
        e = t.color_ramp.elements
        while len(e) < len(stops):
            e.new(0.5)
        for each, (at, colour) in zip(e, stops):
            each.position, each.color = at, (*colour, 1)
        self.l.new(value, t.inputs[0])
        return t.outputs[0]

    def bump(self, height, strength=0.4, distance=0.02, normal=None):
        t = self.n.new("ShaderNodeBump")
        t.inputs["Strength"].default_value, t.inputs["Distance"].default_value = strength, distance
        self.l.new(height, t.inputs["Height"])
        if normal:
            self.l.new(normal, t.inputs["Normal"])
        return t.outputs[0]

    def set(self, **values):
        names = {"colour": "Base Color", "rough": "Roughness", "metal": "Metallic", "normal": "Normal", "glow": "Emission Color", "power": "Emission Strength", "alpha": "Alpha"}
        for k, v in values.items():
            self.put(v, self.b.inputs[names[k]])
        return self


def in_haze(s, near, far):
    """Towards the edge of the moon more and more of its thin violet air lies before the ground."""
    edge = s.n.new("ShaderNodeVectorMath")
    edge.operation = "DOT_PRODUCT"
    where = s.n.new("ShaderNodeNewGeometry")
    out = s.n.new("ShaderNodeVectorMath")
    out.operation = "NORMALIZE"
    minus = s.n.new("ShaderNodeVectorMath")
    minus.operation = "SUBTRACT"
    s.l.new(where.outputs["Position"], minus.inputs[0])
    minus.inputs[1].default_value = middle()
    s.l.new(minus.outputs[0], out.inputs[0])
    s.l.new(out.outputs[0], edge.inputs[0])
    s.l.new(where.outputs["Incoming"], edge.inputs[1])
    k = s.math("MULTIPLY", s.math("POWER", s.math("SUBTRACT", 1.0, s.math("ABSOLUTE", edge.outputs["Value"])), 3.0), 0.80)
    air = s.n.new("ShaderNodeEmission")
    s.l.new(s.mix(k, near, far), air.inputs[0])
    both = s.n.new("ShaderNodeMixShader")
    s.l.new(k, both.inputs[0])
    s.l.new(s.b.outputs[0], both.inputs[1])
    s.l.new(air.outputs[0], both.inputs[2])
    s.l.new(both.outputs[0], s.out.inputs[0])


def middle():
    return direction(*MOON) * (ROUND / math.sin(math.radians(WIDTH)))


def standing(azimuth, elevation):
    """The place on the moon one sees in this direction, and what is up there."""
    d, m = direction(azimuth, elevation), middle()
    b = d.dot(m)
    p = d * (b - math.sqrt(max(0, b * b - m.length_squared + ROUND**2)))
    return p, (p - m).normalized()


def plain():
    """The frame of the hexagons: laid out flat from a place in the middle of what one sees, then bent round the moon."""
    _, up = standing(3.0, -12.0)
    right = Vector((0, 0, 1)).cross(up).normalized()
    right = -right if right.x < 0 else right
    return right, up.cross(right) * (1 if up.cross(right).y > 0 else -1), up


def bent(x, y, z):
    right, ahead, up = plain()
    r = math.hypot(x, y)
    a = r / ROUND
    way = (right * x + ahead * y) / max(1e-9, r)
    return middle() + (up * math.cos(a) + way * math.sin(a)) * (ROUND + z)


def flat_at(p):
    """The other way round: where a place on the moon is on the flat plain."""
    right, ahead, up = plain()
    n = (p - middle()).normalized()
    a = math.acos(max(-1, min(1, n.dot(up))))
    way = n - up * n.dot(up)
    way = way.normalized() if way.length > 1e-9 else right
    return a * ROUND * way.dot(right), a * ROUND * way.dot(ahead)


def lie(x, y):
    """How the land lies: how high, and whether ember runs there."""
    p = Vector((x * 0.115 + 1.7, y * 0.115 + 5.2, 0.3))
    w = Vector((noise.noise(p * 1.5), noise.noise(p * 1.5 + Vector((9, 2, 4))), 0)) * 0.8
    river = abs(noise.noise((p + w) * 0.9))
    hill = noise.fractal(p * 1.3, 0.9, 2.1, 4)
    return hill, river


def ground():
    """Hexagon columns all round what one sees of the moon. Where ember runs they are sunk or gone."""
    size = 0.80
    step = size * math.sqrt(3) / 2
    rows = []
    n = int(33 / step)
    for j in range(-n, n + 1):
        for i in range(-n, n + 1):
            x, y = (i + (j % 2) / 2) * size, j * step
            if math.hypot(x, y) < 33:
                rows.append((x, y))
    chance = random.Random(4)
    busy = [flat_at(standing(a, e)[0]) for _, a, e, *_ in HOME + TURRETS + CREATURES]
    vents = flat_at(standing(*VOLCANO)[0])
    verts, faces, tones, places = [], [], [], []
    ember = []
    turn = [math.radians(30 + 60 * k) for k in range(6)]
    for x, y in rows:
        hill, river = lie(x, y)
        quiet = min(math.hypot(x - a, y - b) for a, b in busy)
        near_vent = math.hypot(x - vents[0], y - vents[1])
        h = 0.16 * round(max(-1.0, min(2.5, hill * 3.2)) * 2) / 2 + chance.uniform(-0.025, 0.025)
        if quiet < 1.1:
            h = chance.uniform(-0.012, 0.012)
        if river < 0.036 and quiet > 1.1:
            h = -0.55
        elif river < 0.07 and quiet > 1.0:
            h = min(h, -0.10 + chance.uniform(-0.05, 0.03))
        base = len(verts)
        for r, z in ((0.965, -0.9), (0.965, h - 0.050), (0.88, h)):
            for a in turn:
                px, py = x + size / math.sqrt(3) * r * math.cos(a), y + size / math.sqrt(3) * r * math.sin(a)
                verts.append(bent(px, py, z))
                places.append((px / 3.4, py / 3.4 + (0.05 if z < h - 0.1 else 0)))
        t = chance.random()
        tones += [t] * 18
        hot = 1.0 if (river < 0.075 and quiet > 1.0) or near_vent < 3.0 else 0.0
        ember += [hot] * 18
        for k in range(2):
            for i in range(6):
                q = (i + 1) % 6
                faces.append((base + k * 6 + i, base + k * 6 + q, base + k * 6 + 6 + q, base + k * 6 + 6 + i))
        faces.append(tuple(range(base + 12, base + 18)))
    mesh = bpy.data.meshes.new("ground")
    mesh.from_pydata(verts, [], faces)
    layer = mesh.uv_layers.new(name="ground")
    for l in mesh.loops:
        layer.data[l.index].uv = places[l.vertex_index]
    mesh.update()
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    o = bpy.data.objects.new("ground", mesh)
    bpy.context.collection.objects.link(o)
    mesh.attributes.new("tone", "FLOAT", "POINT").data.foreach_set("value", np.array(tones, np.float32))
    mesh.attributes.new("hot", "FLOAT", "POINT").data.foreach_set("value", np.array(ember, np.float32))
    s = Shader("ground")
    t = s.n.new("ShaderNodeAttribute")
    t.attribute_name = "tone"
    hot = s.n.new("ShaderNodeAttribute")
    hot.attribute_name = "hot"
    # the game's own ground, in the colour of its first sector
    pictures = []
    for name in ("ground", "ground_relief"):
        i = s.n.new("ShaderNodeTexImage")
        i.image = bpy.data.images.load(str(ROOT / "assets/ui" / f"{name}.png"), check_existing=True)
        if name != "ground":
            i.image.colorspace_settings.name = "Non-Color"
        pictures.append(i.outputs[0])
    colour = s.mix(t.outputs["Fac"], (0.150, 0.108, 0.215), (0.235, 0.175, 0.325))
    colour = s.mix(1.0, colour, s.mix(1.0, pictures[0], (1.75, 1.75, 1.75), "MULTIPLY"), "MULTIPLY")
    relief = s.n.new("ShaderNodeNormalMap")
    relief.inputs["Strength"].default_value = 1.2
    s.l.new(pictures[1], relief.inputs["Color"])
    crack = s.remap(s.cells(1.5), 0.0, 0.030, 1, 0)
    crack = s.math("MULTIPLY", s.math("MULTIPLY", crack, hot.outputs["Fac"]), s.remap(s.noise(0.9, 3), 0.46, 0.60))
    s.set(colour=colour, rough=0.8, normal=relief.outputs[0], glow=(1.0, 0.20, 0.02), power=s.math("MULTIPLY", crack, 5.0))
    in_haze(s, (0.16, 0.08, 0.36), (0.50, 0.33, 0.95))
    mesh.materials.append(s.m)

    # the ember below them, crusted over; where none runs it is dark
    bpy.ops.mesh.primitive_uv_sphere_add(segments=256, ring_count=128, radius=ROUND - 0.26, location=middle())
    o = bpy.context.object
    o.name = "ember"
    bpy.ops.object.shade_smooth()
    # (how hot it is lies in the corners of the ball, from the same noise as the rivers)
    heat = o.data.attributes.new("hot", "FLOAT", "POINT")
    values = []
    for v in o.data.vertices:
        p = o.matrix_world @ v.co
        x, y = flat_at(p)
        _, river = lie(x, y)
        near_vent = math.hypot(x - vents[0], y - vents[1])
        values.append(max(1.0 - river / 0.085, 1.2 - near_vent / 2.6, 0.0))
    heat.data.foreach_set("value", np.array(values, np.float32))
    s = Shader("ember")
    hot = s.n.new("ShaderNodeAttribute")
    hot.attribute_name = "hot"
    crust = s.remap(s.cells(2.2), 0.0, 0.16, 1, 0, True)
    flow = s.remap(s.noise(0.9, 6, warp=0.6), 0.36, 0.62)
    lit = s.math("MULTIPLY", s.math("ADD", s.math("MULTIPLY", crust, 0.6), s.math("MULTIPLY", flow, 0.75)), s.remap(hot.outputs["Fac"], 0.05, 0.6))
    s.set(colour=(0.02, 0.01, 0.012), rough=0.9, glow=s.ramp(lit, [(0.10, (0.20, 0.010, 0.0)), (0.50, (1.0, 0.12, 0.006)), (0.95, (1.0, 0.40, 0.06))]), power=s.remap(lit, 0.0, 1.0, 0.0, 7.0))
    in_haze(s, (0.16, 0.08, 0.36), (0.50, 0.33, 0.95))
    o.data.materials.append(s.m)


def on_moon(azimuth, elevation, yaw=0.0, lift=0.0):
    """A frame that stands on the moon there; turned by `yaw`, 0 looks away from us, 90 to the right."""
    p, up = standing(azimuth, elevation)
    ahead = (p.normalized() - up * p.normalized().dot(up)).normalized()
    right = ahead.cross(up)
    m = Matrix((right, ahead, up)).transposed().to_4x4()
    m.translation = p + up * lift
    return m @ Matrix.Rotation(math.radians(-yaw), 4, "Z")


def rocks():
    """The volcano on the horizon, and jagged rocks."""
    s = Shader("rock")
    colour = s.mix(s.remap(s.noise(1.6, 7), 0.35, 0.7), (0.085, 0.055, 0.105), (0.17, 0.115, 0.185))
    s.set(colour=colour, rough=0.85, normal=s.bump(s.noise(4, 8), 0.7, 0.12))
    in_haze(s, (0.16, 0.08, 0.36), (0.50, 0.33, 0.95))
    v = Shader("volcano")
    at = v.n.new("ShaderNodeSeparateXYZ")
    v.l.new(v.at(), at.inputs[0])
    vein = v.remap(v.cells(1.1), 0.0, 0.05, 1, 0)
    flow = v.math("MULTIPLY", vein, v.remap(at.outputs[2], 0.3, 1.5, 0.0, 1.0))
    v.set(colour=v.mix(v.remap(v.noise(1.6, 7), 0.35, 0.7), (0.080, 0.050, 0.095), (0.16, 0.105, 0.165)), rough=0.85, normal=v.bump(v.noise(4, 8), 0.7, 0.12), glow=(1.0, 0.22, 0.02), power=v.math("ADD", v.math("MULTIPLY", flow, 9.0), v.remap(at.outputs[2], 1.88, 2.0, 0, 10)))
    in_haze(v, (0.16, 0.08, 0.36), (0.50, 0.33, 0.95))

    def cone(m, r, high, rough, seed, stuff, top=0.0, sides=40, rows=14):
        bm = bmesh.new()
        made = []
        for j in range(rows + 1):
            k = j / rows
            row = []
            for i in range(sides):
                a = 2 * math.pi * i / sides
                w = r * ((1 - k) ** 1.45 * (1 - top) + top)
                w *= 1 + rough * noise.fractal(Vector((math.cos(a) * 1.6 + seed, math.sin(a) * 1.6, k * 2.2)), 0.8, 2.0, 5)
                row.append(bm.verts.new((w * math.cos(a), w * math.sin(a), high * k * (1 + 0.10 * noise.noise(Vector((math.cos(a) * 2, math.sin(a) * 2, seed))) * k) - 0.15)))
            made.append(row)
        for a, b in zip(made, made[1:]):
            for i in range(sides):
                bm.faces.new((a[i], a[(i + 1) % sides], b[(i + 1) % sides], b[i]))
        bm.faces.new(made[-1])
        mesh = bpy.data.meshes.new("rock")
        bm.to_mesh(mesh)
        o = bpy.data.objects.new("rock", mesh)
        bpy.context.collection.objects.link(o)
        o.matrix_world = m
        mesh.materials.append(stuff.m)

    cone(on_moon(*VOLCANO) @ Matrix.Scale(1.25, 4), 2.3, 2.15, 0.55, 3.0, v, 0.17, 72, 30)
    chance = random.Random(12)
    for azimuth, elevation, count in ((-3.9, -9.3, 6), (11.6, -9.0, 8), (1.6, -7.75, 5), (-6.0, -9.6, 6), (17.0, -10.8, 8), (-13.0, -13.0, 7), (10.6, -12.6, 5), (24.0, -15.0, 8)):
        for _ in range(count):
            m = on_moon(azimuth + chance.uniform(-0.9, 0.9), elevation + chance.uniform(-0.25, 0.25), chance.uniform(0, 360))
            cone(m @ Matrix.Rotation(chance.uniform(-0.25, 0.25), 4, "X"), chance.uniform(0.22, 0.46), chance.uniform(0.5, 1.35), 0.9, chance.uniform(0, 50), s, 0.02, 18, 8)


def fighters():
    """Our turrets, and what comes."""
    made = {}

    def fetch(name, pose):
        """One of the game's own models as it is at first, all in one object with its own materials."""
        if (name, pose) in made:
            return made[name, pose]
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
        graph = bpy.context.evaluated_depsgraph_get()

        def later(o):
            while o:
                if any(w in o.name for w in ("level_", "form_", "path_", "end_")) or o.name.startswith("Icosphere"):
                    return True
                o = o.parent
            return False

        parts = []
        for o in new:
            if o.type == "MESH" and not later(o):
                mesh = bpy.data.meshes.new_from_object(o.evaluated_get(graph))
                mesh.transform(o.matrix_world)
                parts.append(mesh)
        for o in new:
            bpy.data.objects.remove(o)
        for a in list(bpy.data.actions):
            bpy.data.actions.remove(a)
        made[name, pose] = parts
        return parts

    for kind, azimuth, elevation, yaw, scale, lift, pose in HOME + TURRETS + CREATURES:
        for mesh in fetch(kind, pose):
            o = bpy.data.objects.new("fighter", mesh)
            bpy.context.collection.objects.link(o)
            o.matrix_world = on_moon(azimuth, elevation, yaw, lift) @ Matrix.Scale(scale * 0.8, 4)


def shot_line(which):
    """A shot from its turret to what it hits, in the measures of the scene."""
    a, b, high, colour, thick = SHOTS[which]
    p, up = standing(*TURRETS[a][1:3])
    q, up2 = standing(*CREATURES[b][1:3])
    return p + up * high * TURRETS[a][4] * 0.8, q + up2 * (CREATURES[b][5] + (0.75 if CREATURES[b][0] == "manta" else 0.22)), colour, thick


def shots():
    for i in range(len(SHOTS)):
        a, b, colour, thick = shot_line(i)
        s = Shader(f"shot_{i}")
        s.set(colour=(0, 0, 0), glow=colour, power=9.0)
        way = b - a
        start = a + way.normalized() * 0.42
        bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=thick, depth=(b - start).length, location=(start + b) / 2)
        o = bpy.context.object
        o.name = "shot"
        o.rotation_mode = "QUATERNION"
        o.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(way)
        o.data.materials.append(s.m)
        for at, r in ((start, thick * 2.6), (b, thick * 4.2)):
            bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2, radius=r, location=at)
            bpy.context.object.name = "shot"
            bpy.context.object.data.materials.append(s.m)
            l = bpy.data.lights.new("shot", "POINT")
            l.color, l.energy, l.shadow_soft_size = colour, 14, 0.1
            q = bpy.data.objects.new("shot", l)
            q.location = at + standing(0, -11)[1] * 0.3
            bpy.context.collection.objects.link(q)


PLANET = (2.2, -0.2, 4.8)  # azimuth, elevation and radius in degrees


def planet():
    away = 400.0
    at = direction(*PLANET[:2]) * away
    r = away * math.tan(math.radians(PLANET[2]))
    lean = Matrix.Translation(at) @ Matrix.Rotation(math.radians(-23), 4, "Y") @ Matrix.Rotation(math.radians(19), 4, "X")
    bpy.ops.mesh.primitive_uv_sphere_add(segments=160, ring_count=80, radius=1)
    ball = bpy.context.object
    ball.matrix_world = lean @ Matrix.Diagonal((r, r, r * 0.955, 1))
    bpy.ops.object.shade_smooth()
    s = Shader("giant")
    where = s.at()
    split = s.n.new("ShaderNodeSeparateXYZ")
    s.l.new(where, split.inputs[0])
    flat = s.n.new("ShaderNodeMapping")
    flat.inputs["Scale"].default_value = (1.0, 1.0, 4.5)
    s.l.new(where, flat.inputs[0])
    swirl = s.noise(2.6, 7, flat.outputs[0], 0.62, 1.4)
    fine = s.noise(7.0, 6, flat.outputs[0], 0.6, 2.2)
    band = s.math("ADD", s.math("ADD", split.outputs[2], s.math("MULTIPLY", s.math("SUBTRACT", swirl, 0.5), 0.17)), s.math("MULTIPLY", s.math("SUBTRACT", fine, 0.5), 0.06))
    cream, sand, violet, plum, dusk = (0.90, 0.72, 0.50), (0.78, 0.50, 0.30), (0.42, 0.22, 0.50), (0.26, 0.11, 0.30), (0.18, 0.10, 0.26)
    stops = [(0.02, dusk), (0.12, plum), (0.20, violet), (0.28, sand), (0.36, cream), (0.42, sand), (0.47, cream), (0.52, violet), (0.57, plum), (0.62, violet), (0.67, cream), (0.74, sand), (0.80, cream), (0.88, violet), (0.97, dusk)]
    colour = s.ramp(s.remap(band, -1, 1), stops)
    s.set(colour=colour, rough=1.0)
    ball.data.materials.append(s.m)
    # its air, a thin shell that is bright where the sun comes in
    bpy.ops.mesh.primitive_uv_sphere_add(segments=160, ring_count=80, radius=1)
    air = bpy.context.object
    air.matrix_world = lean @ Matrix.Diagonal((r * 1.022, r * 1.022, r * 0.978, 1))
    bpy.ops.object.shade_smooth()
    s = Shader("air")
    edge = s.n.new("ShaderNodeLayerWeight")
    edge.inputs[0].default_value = 0.5
    rim = s.remap(edge.outputs["Facing"], 0.45, 0.9, 0.0, 0.55, True)
    s.set(colour=(0.80, 0.55, 1.0), rough=1.0, alpha=s.math("MULTIPLY", rim, s.remap(edge.outputs["Facing"], 0.90, 1.0, 1.0, 0.0)))
    air.data.materials.append(s.m)
    # the rings
    bm = bmesh.new()
    inner, outer, n = 1.32, 2.25, 256
    a = [bm.verts.new((inner * math.cos(2 * math.pi * i / n), inner * math.sin(2 * math.pi * i / n), 0)) for i in range(n)]
    b = [bm.verts.new((outer * math.cos(2 * math.pi * i / n), outer * math.sin(2 * math.pi * i / n), 0)) for i in range(n)]
    for i in range(n):
        bm.faces.new((a[i], b[i], b[(i + 1) % n], a[(i + 1) % n]))
    mesh = bpy.data.meshes.new("rings")
    bm.to_mesh(mesh)
    o = bpy.data.objects.new("rings", mesh)
    bpy.context.collection.objects.link(o)
    o.matrix_world = lean @ Matrix.Scale(r, 4)
    s = Shader("rings")
    length = s.n.new("ShaderNodeVectorMath")
    length.operation = "LENGTH"
    s.l.new(s.at(), length.inputs[0])
    k = s.remap(length.outputs["Value"], inner, outer)
    line = s.n.new("ShaderNodeCombineXYZ")
    s.l.new(k, line.inputs[0])
    bands = s.noise(9, 8, line.outputs[0], 0.72)
    thick = s.math("MULTIPLY", s.remap(bands, 0.36, 0.6, 0.10, 0.95), s.ramp(k, [(0.0, (0, 0, 0)), (0.04, (0.5,) * 3), (0.30, (0.9,) * 3), (0.575, (1,) * 3), (0.60, (0.04,) * 3), (0.64, (0.04,) * 3), (0.665, (0.85,) * 3), (0.92, (0.6,) * 3), (1.0, (0, 0, 0))]))
    s.set(colour=s.mix(bands, (0.95, 0.72, 0.52), (0.62, 0.44, 0.42)), rough=1.0, alpha=thick, glow=(0.9, 0.62, 0.45), power=0.05)
    mesh.materials.append(s.m)
    # two small moons
    for azimuth, elevation, wide in ((-6.6, -1.6, 0.42), (8.3, 1.9, 0.60)):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=64, ring_count=32, radius=300 * math.tan(math.radians(wide)), location=direction(azimuth, elevation) * 300)
        o = bpy.context.object
        o.name = "small_moon"
        bpy.ops.object.shade_smooth()
        s = Shader("small_moon")
        crater = s.remap(s.cells(1.6, feature="F1"), 0.12, 0.30, 0, 1, True)
        s.set(colour=s.mix(s.remap(s.noise(1.2, 6), 0.4, 0.65), (0.42, 0.33, 0.33), (0.24, 0.17, 0.22)), rough=1.0, normal=s.bump(crater, 0.8, 0.25))
        o.data.materials.append(s.m)


# ── the ship ──


def ship_parts():
    """The Long Patience, along x with its bow at +x, 2 long: (kind, mesh) pieces of few triangles."""
    parts = []

    def put(kind, bm):
        parts.append((kind, bm))

    def box(x, y, z, sx, sy, sz, taper=1.0):
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        for v in bm.verts:
            if v.co.x > 0:
                v.co.y *= taper
                v.co.z *= taper
        bm.transform(Matrix.Translation((x, y, z)) @ Matrix.Diagonal((sx, sy, sz, 1)))
        return bm

    def tube(x0, x1, r0, r1, sides=12, y=0.0, z=0.0, turn=0.0):
        bm = bmesh.new()
        loops = [[bm.verts.new((x, y + r * math.cos(turn + 2 * math.pi * i / sides), z + r * math.sin(turn + 2 * math.pi * i / sides))) for i in range(sides)] for x, r in ((x0, r0), (x1, r1))]
        for i in range(sides):
            bm.faces.new((loops[0][i], loops[0][(i + 1) % sides], loops[1][(i + 1) % sides], loops[1][i]))
        bm.faces.new(loops[0])
        bm.faces.new(loops[1])
        return bm

    # the spine, and on it the sleepers: ten drums of four hundred
    put("hull", box(-0.05, 0, 0, 1.5, 0.035, 0.05))
    put("hull", box(-0.05, 0, 0.075, 1.36, 0.02, 0.016))
    put("hull", box(-0.05, 0, -0.075, 1.36, 0.02, 0.016))
    for k in range(10):
        x = -0.50 + 0.105 * k
        put("drum", tube(x, x + 0.074, 0.112, 0.112, 14))
        put("hull", tube(x + 0.074, x + 0.105, 0.07, 0.07, 10))
        put("lamp", box(x + 0.037, 0, 0.118, 0.018, 0.022, 0.010))
    # the bow: a long hammer with the bridge on it
    put("hull", tube(0.55, 0.64, 0.075, 0.125, 8, turn=math.pi / 8))
    put("deck", tube(0.64, 0.86, 0.125, 0.105, 8, turn=math.pi / 8))
    put("deck", tube(0.86, 0.99, 0.105, 0.045, 8, turn=math.pi / 8))
    put("deck", box(0.74, 0, 0.135, 0.16, 0.09, 0.055, 0.7))
    put("hull", box(0.70, 0, -0.14, 0.20, 0.05, 0.05, 0.5))
    put("hull", box(0.66, 0, 0.19, 0.008, 0.008, 0.12))
    put("hull", box(0.69, 0, 0.18, 0.006, 0.006, 0.09))
    # the engines: a block, four cold nozzles, fins to cool it
    put("hull", tube(-0.62, -0.55, 0.13, 0.09, 8, turn=math.pi / 8))
    put("hull", box(-0.71, 0, 0, 0.20, 0.24, 0.22))
    put("hull", box(-0.71, 0, 0, 0.14, 0.29, 0.13))
    for y in (-0.07, 0.07):
        for z in (-0.06, 0.06):
            put("hull", tube(-0.93, -0.80, 0.062, 0.032, 10, y, z))
    for side in (-1, 1):
        put("fin", box(-0.52, 0, side * 0.24, 0.24, 0.008, 0.24))
        put("hull", box(-0.52, 0, side * 0.115, 0.26, 0.018, 0.02))
        put("hull", box(-0.52, 0, side * 0.365, 0.25, 0.014, 0.014))
    # what was repaired and put on during the years
    put("hull", box(0.10, 0.08, 0.10, 0.12, 0.05, 0.05))
    put("hull", box(-0.22, -0.09, 0.095, 0.08, 0.05, 0.05))
    put("hull", tube(0.22, 0.34, 0.03, 0.03, 8, -0.10, -0.09))
    return parts


# ── painting ──


def shot(name, window, dots, samples):
    """All that is there, seen in a window of directions, as linear colours with alpha, lowest row first."""
    scene = bpy.context.scene
    c = scene.camera.data
    c.longitude_min, c.longitude_max = math.radians(window[0]), math.radians(window[1])
    c.latitude_min, c.latitude_max = math.radians(window[2]), math.radians(window[3])
    scene.render.resolution_x = round((window[1] - window[0]) * dots)
    scene.render.resolution_y = round((window[3] - window[2]) * dots)
    scene.cycles.samples = samples
    path = CACHE / f"{name}.exr"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    i = bpy.data.images.load(str(path), check_existing=False)
    i.colorspace_settings.name = "Non-Color"
    return np.array(i.pixels[:], np.float32).reshape(i.size[1], i.size[0], 4)


def sample(picture, x, y):
    """The picture between its points, x and y from 0 to 1."""
    h, w = picture.shape[:2]
    x, y = np.clip(x * w - 0.5, 0, w - 1.001), np.clip(y * h - 0.5, 0, h - 1.001)
    i, j = x.astype(int), y.astype(int)
    fx, fy = (x - i)[..., None], (y - j)[..., None]
    return (picture[j, i] * (1 - fx) + picture[j, i + 1] * fx) * (1 - fy) + (picture[j + 1, i] * (1 - fx) + picture[j + 1, i + 1] * fx) * fy


def soft_noise(shape, cell, seed):
    chance = np.random.default_rng(seed)
    small = chance.random((shape[0] // cell + 3, shape[1] // cell + 3, 1)).astype(np.float32)
    y, x = np.mgrid[0 : shape[0], 0 : shape[1]] / cell
    i, j = x.astype(int), y.astype(int)
    fx, fy = x - i, y - j
    fx, fy = (fx * fx * (3 - 2 * fx))[..., None], (fy * fy * (3 - 2 * fy))[..., None]
    return ((small[j, i] * (1 - fx) + small[j, i + 1] * fx) * (1 - fy) + (small[j + 1, i] * (1 - fx) + small[j + 1, i + 1] * fx) * fy)[..., 0]


def shown(linear):
    """Light as the screen shows it: bright things roll off instead of being cut."""
    x = np.maximum(linear, 0)
    grey = x.max(axis=-1, keepdims=True)
    knee = 0.55
    rolled = np.where(grey > knee, knee + (1 - knee) * (1 - np.exp(-(grey - knee) / (1 - knee))), grey)
    x = x * rolled / np.maximum(grey, 1e-6)
    # what is far too bright turns pale
    x = x + (1 - x) * np.clip((grey - 1.6) / 9, 0, 0.75)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.maximum(x, 1e-6) ** (1 / 2.4) - 0.055)


def make_view(quick=False):
    """Paints the picture, and keeps it as target/scratch/command/view.npy (and .png to look at)."""
    CACHE.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    print("painting on:", use_graphics_card())
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 4
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "OPEN_EXR"
    scene.view_settings.view_transform = "Standard"
    c = bpy.data.cameras.new("eye")
    c.type, c.panorama_type, c.clip_end = "PANO", "EQUIRECTANGULAR", 2000
    eye = bpy.data.objects.new("eye", c)
    eye.rotation_euler = (math.pi / 2, 0, 0)
    scene.collection.objects.link(eye)
    scene.camera = eye
    world = bpy.data.worlds.new("sky")
    scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.16, 0.15, 0.42, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.30

    def sun(way, colour, power, wide):
        l = bpy.data.lights.new("sun", "SUN")
        l.color, l.energy, l.angle = colour, power, math.radians(wide)
        o = bpy.data.objects.new("sun", l)
        o.rotation_euler = (-Vector(way)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(o)
        return o

    # from the left and rather low: long shadows on the moon, and the giant's right side in the dark
    low = sun((-0.80, -0.50, 0.55), (1.0, 0.86, 0.76), 5.4, 1.0)
    high = sun((-1.0, -0.75, 0.42), (1.0, 0.90, 0.78), 6.4, 1.5)
    sun((0.9, 0.5, 0.35), (0.50, 0.38, 1.0), 1.1, 12)
    ground()
    rocks()
    fighters()
    shots()
    planet()
    # (the giant stands so far away that its sun may stand elsewhere)
    far = [o for o in bpy.data.objects if o.name.split(".")[0] in ("Sphere", "rings", "small_moon")]
    near = [o for o in bpy.data.objects if o.type == "MESH" and o not in far]
    for each, things in ((low, near), (high, far)):
        lit = bpy.data.collections.new("lit")
        for o in things:
            lit.objects.link(o)
        each.light_linking.receiver_collection = lit
    dots = 26 if quick else 60
    land = shot("land", (-WIDE, WIDE, LOW, HIGH), dots, 40 if quick else 160)

    picture = np.zeros((SIZE, SIZE, 3), np.float32)
    y, x = (np.mgrid[0:SIZE, 0:SIZE] + 0.5) / SIZE
    azimuth = WIDE * np.sinh((x * 2 - 1) * DENSE) / math.sinh(DENSE)
    elevation = LOW + y * (HIGH - LOW)
    seen = sample(land, (azimuth + WIDE) / (2 * WIDE), (elevation - LOW) / (HIGH - LOW))
    # how far each place is from the edge of the moon, in degrees
    m = direction(*MOON)
    az, el = np.radians(azimuth), np.radians(elevation)
    off = np.degrees(np.arccos(np.clip(np.sin(az) * np.cos(el) * m.x + np.cos(az) * np.cos(el) * m.y + np.sin(el) * m.z, -1, 1))) - WIDTH
    # the sky behind it: blue-black, two far clouds of dust, stars
    sky = np.zeros((SIZE, SIZE, 3)) + np.array((0.0045, 0.0055, 0.022))
    dust = sum(soft_noise(x.shape, cell, cell) * w for cell, w in ((420, 0.45), (180, 0.28), (70, 0.17), (26, 0.10)))
    for (ax, ex, wx, wy, lean), tint, core in (((7.0, 5.0, 9.0, 4.0, 0.5), (0.030, 0.050, 0.150), (0.16, 0.10, 0.42)), ((9.5, -4.0, 6.0, 2.6, -0.3), (0.060, 0.022, 0.110), (0.42, 0.10, 0.26)), ((-10.0, 1.0, 11.0, 4.5, 0.4), (0.022, 0.030, 0.110), (0.10, 0.12, 0.36))):
        u, w = azimuth - ax, elevation - ex
        u, w = u * math.cos(lean) + w * math.sin(lean), w * math.cos(lean) - u * math.sin(lean)
        k = np.exp(-0.5 * ((u / wx) ** 2 + (w / wy) ** 2))
        cloud = np.clip((dust - 0.40) * 3.0, 0, 1) * k
        sky += cloud[..., None] * np.array(tint) + (np.clip(dust - 0.54, 0, 1) ** 1.2 * k * 2.2)[..., None] * np.array(core)
    chance = np.random.default_rng(12)
    stars = np.zeros((SIZE, SIZE, 3), np.float32)
    for _ in range(3200):
        i, j = chance.integers(3, SIZE - 3), chance.integers(int(SIZE * 0.3), SIZE - 3)
        bright = 0.05 + 1.5 * chance.random() ** 13
        tint = np.array([(1, 0.82, 0.62), (0.75, 0.85, 1), (1, 1, 1)][chance.integers(3)])
        fat = 0.62 + 0.60 * bright
        for dj in range(-3, 4):
            for di in range(-3, 4):
                stars[j + dj, i + di] += tint * bright * math.exp(-(di * di + dj * dj) / (2 * fat * fat))
    sky = sky + stars
    whole = seen[..., :3] + sky * (1 - seen[..., 3:4])
    # the moon's air: a bright thin line, and a glow that goes far up; it is brightest where the sun is
    side = np.clip(0.75 - (azimuth - 2) / 40, 0.35, 1.15)[..., None]
    out = np.maximum(off, 0)[..., None]
    shine = (1.10 * np.exp(-out / 0.16) + 0.42 * np.exp(-out / 0.62)) * np.array((0.50, 0.36, 1.0)) + 0.13 * np.exp(-out / 2.6) * np.array((0.55, 0.26, 0.95))
    picture = whole + shine * side * (off > 0)[..., None]
    inner = np.minimum(off, 0)[..., None]
    picture += (0.62 * np.exp(inner / 0.22) + 0.16 * np.exp(inner / 1.1)) * np.array((0.50, 0.36, 1.0)) * side * (off <= 0)[..., None]
    # smoke over the volcano, lit from below
    p, up = standing(*VOLCANO)
    top = p + up * 2.45
    ax, ex = math.degrees(math.atan2(top.x, top.y)), math.degrees(math.atan2(top.z, math.hypot(top.x, top.y)))
    smoke = np.zeros((SIZE, SIZE))
    for i in range(26):
        k = i / 25
        cx, cy, r = ax + 0.10 + 1.5 * k**1.6 + 0.16 * math.sin(i * 2.1), ex + 0.10 + 2.6 * k, 0.12 + 0.55 * k
        smoke = np.maximum(smoke, np.exp(-0.5 * (((azimuth - cx) / r) ** 2 + ((elevation - cy) / (r * 0.8)) ** 2)) * (1 - k) ** 0.8)
    rough = sum(soft_noise(x.shape, cell, cell + 3) * w for cell, w in ((44, 0.5), (20, 0.3), (9, 0.2)))
    smoke = np.clip(smoke * (0.35 + 1.5 * (rough - 0.25)), 0, 0.9)[..., None]
    lit = np.exp(-np.maximum(elevation - ex, 0) / 0.42)[..., None]
    picture = picture * (1 - smoke) + smoke * (np.array((0.055, 0.035, 0.085)) + lit * np.array((1.3, 0.28, 0.05)))
    fire = np.exp(-0.5 * (((azimuth - ax) / 0.30) ** 2 + ((elevation - ex) / 0.24) ** 2))[..., None]
    picture = picture + fire * np.array((1.4, 0.36, 0.05))
    done = shown(picture)
    np.save(CACHE / "view.npy", done.astype(np.float32))
    i = bpy.data.images.new("view", SIZE, SIZE)
    i.pixels.foreach_set(np.concatenate([done, np.ones((SIZE, SIZE, 1))], axis=2).astype(np.float32).ravel())
    i.filepath_raw, i.file_format = str(CACHE / "view.png"), "PNG"
    i.save()
    return done


if __name__ == "__main__":
    make_view("quick" in sys.argv)
