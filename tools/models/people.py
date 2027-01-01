"""What the people of the station are made from: a body that is shaped, clothes that are sewn, and how they move.

The body is the base mesh of MakeHuman with its targets (CC0, fetched from makehumancommunity.org and its
repository on first use). A person is a mix of those targets, then shaped further by hand. Clothes are grids laid
round the body, which fall and crease in a simulation. As with everything else the light model of the
game has its relief and shade baked from the detailed one.

One unit is a metre, a person stands on z = 0 and faces +y, so their left is at -x.
"""
import gzip
import hashlib
import inspect
import json
import math
import shutil
import sys
import urllib.request
import zipfile
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector, kdtree, noise
from mathutils.bvhtree import BVHTree

sys.stdout.reconfigure(line_buffering=True)
ROOT = Path(__file__).parent.absolute().parents[1]
CACHE = ROOT / "target" / "scratch" / "mh"
PACKS = "https://files.makehumancommunity.org/"
FETCH = {  # folder: where it comes from. All of it is CC0
    "makehuman_system_assets_cc0": PACKS + "asset_packs/makehuman_system_assets/makehuman_system_assets_cc0.zip",
    "faceunits01": PACKS + "functional/faceunits01.zip",
    "mpfb": "https://codeload.github.com/makehumancommunity/mpfb2/zip/refs/heads/master",
}


def fetch():
    """The base mesh, its targets, face units and skins. Only data is unpacked, nothing of it is run."""
    for name, url in FETCH.items():
        folder = CACHE / name
        if folder.exists():
            continue
        folder.mkdir(parents=True)
        packed = folder / "packed.zip"
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "generic-client"})) as r, open(packed, "wb") as f:
            shutil.copyfileobj(r, f)
        with zipfile.ZipFile(packed) as z:
            z.extractall(folder, [n for n in z.namelist() if name != "mpfb" or "/src/mpfb/data/" in n])
        packed.unlink()


DATA = CACHE / "mpfb" / "mpfb2-master" / "src" / "mpfb" / "data"
SYSTEM = CACHE / "makehuman_system_assets_cc0"
UNITS = CACHE / "faceunits01" / "targets" / "faceunits"


def turned_out(v):
    """From MakeHuman's axes (decimetres, y up, facing z) to ours."""
    v = np.asarray(v, float)
    return np.stack((-v[..., 0], v[..., 2], v[..., 1]), -1) * 0.1


def read_target(path):
    rows = [l.split() for l in (gzip.open(path, "rt") if path.suffix == ".gz" else open(path)) if l[:1].isdigit()]
    out = np.zeros((19158, 3))
    if rows:
        a = np.array(rows, float)
        out[a[:, 0].astype(int)] = a[:, 1:4]
    return turned_out(out)


def read_obj(path):
    """Corners, texture corners, and faces as (corners, texture corners, group)."""
    v, vt, faces, group = [], [], [], ""
    for line in open(path):
        p = line.split()
        if not p:
            continue
        if p[0] == "v":
            v.append([float(x) for x in p[1:4]])
        elif p[0] == "vt":
            vt.append([float(x) for x in p[1:3]])
        elif p[0] == "g":
            group = p[1]
        elif p[0] == "f":
            c = [q.split("/") for q in p[1:]]
            faces.append(([int(q[0]) - 1 for q in c], [int(q[1]) - 1 for q in c], group))
    return np.array(v), np.array(vt), faces


class Human:
    """The base mesh with a mix of targets on it."""

    def __init__(self, sex, folk, age, muscle=0.5, weight=0.5, height=0.5, proportions=0.6):
        fetch()
        v, self.vt, self.faces = read_obj(DATA / "3dobjs" / "base.obj")
        self.v = turned_out(v)
        self.applied = []
        macro = DATA / "targets" / "macrodetails"
        old = max(0.0, (age - 25) / 65)
        ages = {"young": 1 - old, "old": old}

        def three(x, name):
            return {f"min{name}": max(0, 1 - 2 * x), f"average{name}": 1 - abs(2 * x - 1), f"max{name}": max(0, 2 * x - 1)}

        for a, wa in ages.items():
            for f, wf in folk.items():
                self.put(macro / f"{f}-{sex}-{a}.target.gz", wa * wf)
            for m, wm in three(muscle, "muscle").items():
                for w, ww in three(weight, "weight").items():
                    k = wa * wm * ww
                    self.put(macro / f"universal-{sex}-{a}-{m}-{w}.target.gz", k)
                    tall = "maxheight" if height > 0.5 else "minheight"
                    self.put(macro / "height" / f"{sex}-{a}-{m}-{w}-{tall}.target.gz", k * abs(2 * height - 1))
                    kind = "idealproportions" if proportions > 0.5 else "uncommonproportions"
                    self.put(macro / "proportions" / f"{sex}-{a}-{m}-{w}-{kind}.target.gz", k * abs(2 * proportions - 1))
        groups = json.load(open(DATA / "mesh_metadata" / "basemesh_vertex_groups.json"))
        self.groups = {n: np.concatenate([np.arange(a, b + 1) for a, b in g]) for n, g in groups.items()}
        self.units = {}

    def put(self, path, k):
        if abs(k) < 1e-4:
            return
        if not path.exists():
            raise FileNotFoundError(path)
        self.v = self.v + read_target(path) * k

    def shape(self, **mix):
        """Targets by name: `nose_hump=0.4` is nose-hump-incr, or -decr if negative. Those of eyes, ears and cheeks go on both sides."""
        index = {p.name[:-10]: p for p in (DATA / "targets").rglob("*.target.gz") if "macrodetails" not in str(p)}
        pairs = (("incr", "decr"), ("up", "down"), ("out", "in"), ("forward", "backward"), ("convex", "concave"), ("uncompress", "compress"))
        for key, k in mix.items():
            name = key.replace("_", "-")
            for side in ("", "l-", "r-"):
                found = index.get(side + name)
                if found is None:
                    for a, b in pairs:
                        found = found or index.get(f"{side}{name}-{a if k > 0 else b}")
                if found is not None:
                    self.put(found, abs(k))
                    if not side:
                        break
                elif side == "r-":
                    raise KeyError(name)

    def middle(self, name):
        """Middle of a joint cube."""
        return self.v[self.groups[name]].mean(0)

    def unit(self, name):
        if name not in self.units:
            self.units[name] = read_target(UNITS / f"{name}.target")
        return self.units[name]

    def ground(self):
        self.v = self.v - [0, 0, self.v[self.groups["body"], 2].min()]

    def push(self, at, radius, by, both=True, only=None):
        """Moves what lies round a point, softly. With `both`, the same on the other side."""
        for side in (1, -1) if both and abs(at[0]) > 1e-6 else (1,):
            c = np.array([at[0] * side, at[1], at[2]])
            r = np.array(radius) if np.ndim(radius) else np.array([radius] * 3)
            k = np.exp(-(((self.v - c) / r) ** 2).sum(1))
            if only is not None:
                k = k * only
            self.v = self.v + k[:, None] * np.array([by[0] * side, by[1], by[2]])

    def swell(self, at, radius, k, both=True):
        """Makes what lies round a point larger (k > 0) or smaller, about that point."""
        for side in (1, -1) if both and abs(at[0]) > 1e-6 else (1,):
            c = np.array([at[0] * side, at[1], at[2]])
            w = np.exp(-(((self.v - c) / np.array(radius)) ** 2).sum(1))
            self.v = self.v + (self.v - c) * (w * k)[:, None]


# --- meshes ---------------------------------------------------------------------------------------


def linked(name, me):
    o = bpy.data.objects.new(name, me)
    bpy.context.collection.objects.link(o)
    return o


def mesh(name, v, faces, uv=None, mat=None, smooth=True):
    """A mesh from corners and faces; `uv` holds one pair for each corner of each face."""
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(map(float, p)) for p in v], [], [list(map(int, f)) for f in faces])
    if uv is not None:
        me.uv_layers.new(name="UVMap").data.foreach_set("uv", np.asarray(uv, np.float32).ravel())
    if smooth:
        me.polygons.foreach_set("use_smooth", np.ones(len(me.polygons), bool))
    if mat is not None:
        me.materials.append(mat)
    return linked(name, me)


def points(o):
    me = o.data if hasattr(o, "data") else o
    v = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("co", v)
    return v.reshape(-1, 3).astype(float)


def evaluated(o):
    """Corners and faces of an object with its modifiers applied."""
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    me = e.to_mesh()
    v, f = points(me), [tuple(p.vertices) for p in me.polygons]
    e.to_mesh_clear()
    return v, f


def subdivided(v, faces, levels=1):
    """The corners after smoothing subdivision, on the surface it tends to: the old ones first."""
    o = mesh("tmp", v, faces)
    m = o.modifiers.new("s", "SUBSURF")
    m.levels = levels
    m.use_limit_surface = True
    out = evaluated(o)
    me = o.data
    bpy.data.objects.remove(o)
    bpy.data.meshes.remove(me)
    return out


class Skin:
    """Carries whatever is given for the corners of a surface over to points near it."""

    def __init__(self, v, faces):
        self.v = np.asarray(v, float)
        self.tris = np.array([(f[0], f[i], f[i + 1]) for f in faces for i in range(1, len(f) - 1)])
        self.tree = BVHTree.FromPolygons([tuple(p) for p in self.v], [tuple(map(int, t)) for t in self.tris])

    def bind(self, pts):
        at, way, tri, w = [], [], [], []
        for p in pts:
            loc, n, i, _ = self.tree.find_nearest(Vector(p))
            a, b, c = (self.v[k] for k in self.tris[i])
            e, f, g = b - a, c - a, np.array(loc) - a
            d00, d01, d11, d20, d21 = e @ e, e @ f, f @ f, g @ e, g @ f
            q = d00 * d11 - d01 * d01 or 1e-12
            y, z = (d11 * d20 - d01 * d21) / q, (d00 * d21 - d01 * d20) / q
            at.append(np.array(loc)), way.append(np.array(n)), tri.append(self.tris[i]), w.append((1 - y - z, y, z))
        return np.array(at), np.array(way), np.array(tri), np.clip(np.array(w), 0, 1)

    @staticmethod
    def carry(bound, values):
        """`values` has one row for each corner of the surface."""
        _, _, tri, w = bound
        w = w / w.sum(1, keepdims=True)
        return (np.asarray(values)[tri] * w.reshape(w.shape + (1,) * (np.ndim(values) - 1))).sum(1)


# --- pictures -------------------------------------------------------------------------------------


def srgb(x):
    x = np.clip(x, 0, 1)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.maximum(x, 1e-6) ** (1 / 2.4) - 0.055)


def linear(x):
    x = np.asarray(x, float)
    return np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4)


def picture(name, a, colour=True):
    """An image from rows of values 0 to 1, the first row at the bottom. Colours are given as they are seen (sRGB)."""
    h, w = a.shape[:2]
    i = bpy.data.images.new(name, w, h, is_data=not colour, alpha=False)
    if a.ndim == 2:
        a = np.repeat(a[..., None], 3, 2)
    i.pixels.foreach_set(np.concatenate([np.clip(a[..., :3], 0, 1), np.ones((h, w, 1))], 2).astype(np.float32).ravel())
    i.pack()
    return i


def pixels(path):
    """An image from a file, as rows from the bottom, colours as they are seen."""
    i = bpy.data.images.load(str(path))
    a = np.empty(i.size[0] * i.size[1] * i.channels, np.float32)
    i.pixels.foreach_get(a)
    a = a.reshape(i.size[1], i.size[0], i.channels)[..., :3].astype(float)
    bpy.data.images.remove(i)
    return a


def soft(a, r):
    """Blurs over r pixels: three running means are close to a bell curve."""
    a = np.asarray(a, float)
    n = max(1, int(r)) * 2 + 1
    for axis in (0, 1):
        for _ in range(3):
            pad = [(n // 2 + 1, n // 2) if k == axis else (0, 0) for k in range(a.ndim)]
            c = np.cumsum(np.pad(a, pad, mode="edge"), axis)
            a = (np.take(c, range(n, c.shape[axis]), axis) - np.take(c, range(c.shape[axis] - n), axis)) / n
    return a


def step(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


EYE = math.radians(80)  # how far round from the front an eye is made
IRIS = math.radians(25.5)


def eye_picture(size, iris, rim, glow, light=1.0, seed=1):
    """An eye seen from the front, unrolled: pupil, fibres, the dark rim, and white that isn't white."""
    chance = np.random.default_rng(seed)
    y, x = (np.mgrid[0:size, 0:size] + 0.5) / size * 2 - 1
    r = np.hypot(x, y) * EYE
    a = np.arctan2(y, x)
    fibres = np.zeros_like(a)
    for n in (23, 41, 67, 97, 131):
        fibres += np.sin(a * n + chance.uniform(0, 7) + 2.0 * np.sin(r * 30 + chance.uniform(0, 7))) / 5
    q = r / IRIS
    iris, rim, glow = (np.array(c, float) for c in (iris, rim, glow))
    c = iris + (glow - iris) * np.clip(0.55 * step(0.95, 0.42, q) + 0.30 * fibres * step(0.3, 0.6, q) + 0.45 * step(0.25, -0.9, y / (np.abs(y) + np.abs(x) + 1e-6)) * step(0.3, 0.7, q), 0, 1)[..., None]
    c = c * (1 - 0.55 * step(-0.1, 0.75, y / (IRIS / EYE)) * step(1.05, 0.9, q))[..., None]  # the lid's shadow falls on it
    c = c + (rim - c) * (step(0.72, 0.98, q) * 0.9)[..., None]
    c = c * (step(0.40, 0.47, q))[..., None] + np.array([0.012, 0.010, 0.012]) * (1 - step(0.40, 0.47, q))[..., None]
    white = np.array([0.72, 0.69, 0.66]) + (np.array([0.62, 0.38, 0.33]) - np.array([0.72, 0.69, 0.66])) * (0.85 * step(0.62, 1.25, r) * (0.6 + 0.4 * np.abs(np.cos(a))))[..., None]
    vein = np.zeros_like(a)
    for _ in range(26):
        at, bend = chance.uniform(-math.pi, math.pi), chance.uniform(-1, 1)
        d = np.angle(np.exp(1j * (a - at - bend * 0.25 * np.sin(r * 9 + at)))) * r
        vein += np.exp(-((d / 0.006) ** 2)) * step(IRIS * 1.5, 1.2, r) * chance.uniform(0.2, 0.6)
    white = white + (np.array([0.66, 0.26, 0.22]) - white) * np.clip(vein * 0.5, 0, 0.5)[..., None]
    white = white * (1 - 0.45 * step(0.02, 0.42, y))[..., None]
    edge = step(0.95, 1.10, q)[..., None]
    c = c * (1 - edge) + white * edge
    # a lamp far off, that is always there
    spot = np.exp(-(((x + 0.115) / (0.040 * light)) ** 2 + ((y - 0.135) / (0.034 * light)) ** 2) ** 1.6)
    c = c + (np.array([1.0, 0.97, 0.92]) - c) * (0.85 * spot)[..., None]
    return np.clip(c, 0, 1)


def eyeball(at, r, sides=18, rows=9):
    """Corners, faces and texture (0 to 1) of the front of an eye that looks along +y."""
    v, uv, faces = [], [], []
    turns = [0.0] + [EYE * ((i + 1) / rows) ** 0.9 for i in range(rows)]
    for i, t in enumerate(turns):
        out = r * (1 + 0.055 * max(0.0, 1 - (t / (IRIS * 1.12)) ** 2) ** 0.8)
        for k in range(sides if i else 1):
            a = 2 * math.pi * k / sides
            v.append((at[0] - math.sin(t) * math.cos(a) * out, at[1] + math.cos(t) * out, at[2] + math.sin(t) * math.sin(a) * out))
            uv.append((0.5 + 0.5 * t / EYE * math.cos(a), 0.5 + 0.5 * t / EYE * math.sin(a)))
    for i in range(rows):
        for k in range(sides):
            n = (k + 1) % sides
            if i == 0:
                faces.append((0, 1 + k, 1 + n))
            else:
                a, b = 1 + (i - 1) * sides, 1 + i * sides
                faces.append((a + k, b + k, b + n, a + n))
    return np.array(v), faces, np.array([uv[c] for f in faces for c in f])


def plain(name, colour, rough=0.5, metal=0.0, image=None, glow=None):
    """A material of one colour (as seen) or one picture."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    s = m.node_tree.nodes["Principled BSDF"]
    s.inputs["Base Color"].default_value = (*linear(colour), 1)
    s.inputs["Roughness"].default_value = rough
    s.inputs["Metallic"].default_value = metal
    if image:
        t = m.node_tree.nodes.new("ShaderNodeTexImage")
        t.image = image
        m.node_tree.links.new(t.outputs[0], s.inputs["Base Color"])
    if glow:
        s.inputs["Emission Color"].default_value = (*linear(glow), 1)
        s.inputs["Emission Strength"].default_value = 1
    return m


# --- to look at it --------------------------------------------------------------------------------


def lamps(at, k=1.0):
    """As the game lights them: a warm lamp from one side, a cooler one from behind, a little light from everywhere."""
    for o in [o for o in bpy.data.objects if o.type == "LIGHT"]:
        bpy.data.objects.remove(o)
    for where, colour, power in (((-1.1, 1.5, 0.75), (1.0, 0.82, 0.62), 62), ((1.25, -0.9, 0.7), (0.45, 0.75, 1.0), 60), ((1.6, 1.5, 0.1), (0.55, 0.8, 0.9), 18)):
        l = bpy.data.lights.new("lamp", "POINT")
        l.energy, l.color, l.shadow_soft_size, l.use_shadow = power * k, colour, 0.05, False
        linked("lamp", l).location = Vector(at) + Vector(where)
    w = bpy.data.worlds.new("w")
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = (0.10, 0.11, 0.13, 1)
    bpy.context.scene.world = w


def shoot(path, target, turn=0.0, up=0.0, away=1.5, size=(412, 412), lens=45, engine="BLENDER_EEVEE"):
    """A picture of `target` from `away`, turned round it by `turn` degrees (0: from the front). `lens` is the field of view upwards."""
    s = bpy.context.scene
    cam = bpy.data.objects.get("lookout") or linked("lookout", bpy.data.cameras.new("lookout"))
    cam.data.sensor_fit, cam.data.angle = "VERTICAL", math.radians(lens)
    cam.data.clip_start = 0.02
    a, u = math.radians(turn), math.radians(up)
    cam.location = Vector(target) + Vector((math.sin(a) * math.cos(u), math.cos(a) * math.cos(u), math.sin(u))) * away
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()
    s.camera = cam
    s.render.engine = engine
    s.render.resolution_x, s.render.resolution_y = size
    s.view_settings.view_transform = "Standard"
    s.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def sheet(path, pictures, across, gap=4):
    """Puts pictures of one size side by side."""
    all_of = [pixels(p) for p in pictures]
    h, w = all_of[0].shape[:2]
    down = -(-len(all_of) // across)
    out = np.full((down * (h + gap), across * (w + gap), 3), 0.07)
    for i, a in enumerate(all_of):
        y, x = (down - 1 - i // across) * (h + gap), i % across * (w + gap)
        out[y : y + h, x : x + w] = a[:h, :w]
    save(path, out)


def save(path, a):
    i = picture("saved", a)
    i.filepath_raw, i.file_format = str(path), "PNG"
    i.save()
    bpy.data.images.remove(i)


# --- clothes --------------------------------------------------------------------------------------


def compact(v, faces, *more):
    """Only the corners that are used; and which they were."""
    used = np.unique([i for f in faces for i in f])
    new = np.full(len(v), -1)
    new[used] = np.arange(len(used))
    return v[used], [tuple(new[list(f)]) for f in faces], used


def normals(o):
    me = o.data
    n = np.empty(len(me.vertices) * 3, np.float32)
    me.vertices.foreach_get("normal", n)
    return n.reshape(-1, 3).astype(float)


def moved(o, v):
    o.data.vertices.foreach_set("co", np.asarray(v, np.float32).ravel())
    o.data.update()


def edges_of(o):
    e = np.empty(len(o.data.edges) * 2, np.int32)
    o.data.edges.foreach_get("vertices", e)
    return e.reshape(-1, 2)


def even(o, times, k=0.5, hold=None):
    """Smooths a mesh: each corner goes towards the middle of its neighbours. The rim only along itself."""
    e, v = edges_of(o), points(o)
    bm = bmesh.new()
    bm.from_mesh(o.data)
    rim = np.zeros(len(v), bool)
    for x in bm.edges:
        if len(x.link_faces) == 1:
            rim[[x.verts[0].index, x.verts[1].index]] = True
    bm.free()
    keep = ~(rim[e[:, 0]] ^ rim[e[:, 1]]) | False
    a = np.concatenate([e[:, 0][keep | ~rim[e[:, 0]]], e[:, 1][keep | ~rim[e[:, 1]]]])
    b = np.concatenate([e[:, 1][keep | ~rim[e[:, 0]]], e[:, 0][keep | ~rim[e[:, 1]]]])
    n = np.maximum(np.bincount(a, minlength=len(v)), 1)[:, None]
    w = k if hold is None else k * (1 - np.asarray(hold))[:, None]
    for _ in range(times):
        s = np.stack([np.bincount(a, v[b, i], len(v)) for i in range(3)], 1) / n
        v = v + (s - v) * w
    moved(o, v)


def tights(h, keep, levels=2, ease=0.004, name="cloth"):
    """Cloth that lies on the body, `ease` away from it (a number, or a function of where). `keep` says which of it, by the middles of its faces."""
    faces = [a for a, _, g in h.faces if g == "helper-tights"]
    c = np.array([h.v[f].mean(0) for f in faces])
    faces = [f for f, k in zip(faces, keep(c)) if k]
    v, faces, _ = compact(h.v, faces)
    v, faces = subdivided(v, faces, levels)
    o = mesh(name, v, faces)
    moved(o, v + normals(o) * (ease(v) if callable(ease) else np.full(len(v), ease))[:, None])
    return o


def cut(o, at, way):
    """Cuts off what lies on the side of a plane that `way` points to."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=at, plane_no=way, clear_outer=True)
    bm.to_mesh(o.data)
    bm.free()


def drop(o, gone):
    """Removes the faces for whose middles `gone` is true."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    c = np.array([f.calc_center_median() for f in bm.faces])
    g = gone(c)
    bmesh.ops.delete(bm, geom=[f for f, k in zip(bm.faces, g) if k], context="FACES")
    bm.to_mesh(o.data)
    bm.free()


def rims(bm):
    """The open edges as chains of corners."""
    left = {e for e in bm.edges if len(e.link_faces) == 1}
    out = []
    while left:
        e = left.pop()
        chain = [e.verts[0], e.verts[1]]
        for end in (1, 0):
            while True:
                tip = chain[-1] if end else chain[0]
                n = next((x for x in tip.link_edges if x in left), None)
                if n is None:
                    break
                left.discard(n)
                o = n.other_vert(tip)
                chain.append(o) if end else chain.insert(0, o)
        out.append(chain)
    return out


def drawn(o, pick, steps):
    """Pulls an open rim out into new rows: `pick(middle of the rim)` says which rim, and each of `steps` is a function
    from where the rim was and its number to where it goes."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    for chain in rims(bm):
        p = np.array([v.co for v in chain])
        if not pick(p.mean(0)):
            continue
        closed = chain[0] == chain[-1]
        row = chain[:-1] if closed else chain
        start = p[:-1] if closed else p
        flip = None
        for i, s in enumerate(steps):
            new = [bm.verts.new(q) for q in s(start)]
            for k in range(len(row) if closed else len(row) - 1):
                n = (k + 1) % len(row)
                if flip is None:
                    e = bm.edges.get((row[k], row[n]))
                    f = e.link_faces[0]
                    order = [v for v in f.verts]
                    flip = order[(order.index(row[k]) + 1) % len(order)] == row[n]
                quad = (row[n], row[k], new[k], new[n]) if flip else (row[k], row[n], new[n], new[k])
                bm.faces.new(quad).smooth = True
            row = new
    bm.to_mesh(o.data)
    bm.free()


def drape(o, bodies, pins, frames=45, grow=0.0, stiff=12, bend=0.6, gap=0.004, mass=0.25, more=None):
    """Lets cloth fall on `bodies`. `pins(v)` is 0 to 1: what is held where it is. `grow` is how much too large the
    cloth is for the body, a number or a function: it has to put that somewhere, and creases."""
    v = points(o)
    pin = o.vertex_groups.new(name="pin")
    for i, k in enumerate(np.clip(pins(v), 0, 1)):
        if k > 0:
            pin.add([i], float(k), "REPLACE")
    s = bpy.context.scene
    hits = []
    for b in bodies:
        c = b.modifiers.new("hit", "COLLISION")
        b.collision.thickness_outer, b.collision.thickness_inner = gap, 0.02
        b.collision.cloth_friction = 12
        hits.append((b, c))
    m = o.modifiers.new("cloth", "CLOTH")
    c, k = m.settings, m.collision_settings
    c.quality, c.mass, c.air_damping = 8, mass, 2
    c.tension_stiffness = c.compression_stiffness = stiff
    c.shear_stiffness, c.bending_stiffness = stiff / 2, bend
    c.tension_damping = c.compression_damping = c.shear_damping = 8
    c.vertex_group_mass = "pin"
    c.pin_stiffness = 1
    if callable(grow):
        g = o.vertex_groups.new(name="grow")
        w = grow(v)
        top = float(w.max())
        for i, x in enumerate(w):
            g.add([i], float(x / top), "REPLACE")
        c.vertex_group_shrink, c.shrink_min, c.shrink_max = "grow", 0.0, -top
    elif grow:
        c.shrink_min = -grow
    k.distance_min, k.collision_quality = gap, 3
    if more:
        more(c, k)
    s.frame_start, s.frame_end = 1, frames
    m.point_cache.frame_start, m.point_cache.frame_end = 1, frames
    for f in range(1, frames + 1):
        s.frame_set(f)
    v, _ = evaluated(o)
    o.modifiers.remove(m)
    for b, c in hits:
        b.modifiers.remove(c)
    o.vertex_groups.clear()
    moved(o, v)
    s.frame_set(1)


def tree(*objects):
    v, f = [], []
    for o in objects:
        n = len(v)
        w = np.array(o.matrix_world)
        v += [tuple(p) for p in points(o) @ w[:3, :3].T + w[:3, 3]]
        f += [tuple(i + n for i in p.vertices) for p in o.data.polygons]
    return BVHTree.FromPolygons(v, f)


def opened(o, half):
    """Opens cloth down the middle of the front, with a clean cut: `half(z)` is how far from the middle its edge is."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    side = lambda p: abs(p.x) - float(half(np.array([p.z]))[0]) if p.y > 0 else 1.0
    value = {v: side(v.co) for v in bm.verts}
    new = set()
    for e in [e for e in bm.edges if value[e.verts[0]] * value[e.verts[1]] < 0]:
        a, b = e.verts
        if a.co.y > 0 and b.co.y > 0:
            new.add(bmesh.utils.edge_split(e, a, value[a] / (value[a] - value[b]))[1])
    for f in list(bm.faces):
        two = [v for v in f.verts if v in new]
        if len(two) == 2:
            try:
                bmesh.utils.face_split(f, *two)
            except ValueError:  # they are neighbours: the cut runs along its rim
                pass
    gone = [f for f in bm.faces if side(f.calc_center_median()) < 0]
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    bmesh.ops.dissolve_degenerate(bm, dist=0.0008, edges=bm.edges[:])
    bm.to_mesh(o.data)
    bm.free()


def front(o, s, zs, wide=0.018):
    """The front edge of opened cloth on one side, at the heights `zs`, as an even line."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    q = np.array([v.co for v in bm.verts if v.is_boundary and v.co.y > 0.02 and v.co.x * s > 0])
    bm.free()
    near = []
    for z in zs:
        d = np.abs(q[:, 2] - z)
        d = np.maximum(d - max(0, d.min() - 0.01), 0)  # beyond its ends it stays where it ends
        near.append(np.exp(-((d / wide) ** 2)) * (np.abs(q[:, 0]) < np.abs(q[d < 0.02, 0]).min() + 0.02))
    near = np.array(near)
    return near @ q / near.sum(1, keepdims=True) * [1, 1, 0] + np.array(zs)[:, None] * [0, 0, 1]


def straight(o, low, top, reach=0.03):
    """Draws the front edges of cloth, ragged from its fall, into an even line."""
    v = points(o)
    zs = np.arange(low, top, 0.006)
    for s in (1, -1):
        k = np.nonzero((v[:, 1] > 0.02) & (v[:, 0] * s > 0) & (v[:, 2] > low) & (v[:, 2] < top))[0]
        want, have = front(o, s, zs, 0.022), front(o, s, zs, 0.004)
        p = v[k]
        shift = np.stack([np.interp(p[:, 2], zs, (want - have)[:, i]) for i in (0, 1)], 1)
        x = np.interp(p[:, 2], zs, have[:, 0])
        near = np.exp(-(((p[:, 0] - x) / reach) ** 2)) * step(low, low + 0.03, p[:, 2]) * step(top, top - 0.02, p[:, 2])
        v[k, :2] += shift * near[:, None]
    moved(o, v)


def grid(name, v, mat=None, closed=False, smooth=True, ends=False):
    """Faces between rows of points: `v` is rows x columns x 3. `ends`: closes the first and the last column too."""
    v = np.asarray(v, float)
    n, m = v.shape[:2]
    faces = [(i * m + k, i * m + (k + 1) % m, (i + 1) * m + (k + 1) % m, (i + 1) * m + k) for i in range(n - 1) for k in range(m if closed else m - 1)]
    if ends:
        faces += [tuple(i * m for i in range(n)), tuple(i * m + m - 1 for i in reversed(range(n)))]
    uv = np.array([(k / m, i / n) for i in range(n) for k in range(m)])
    return mesh(name, v.reshape(-1, 3), faces, np.array([uv[c] for f in faces for c in f]), mat, smooth)


def patch(name, surface, where, rows, columns, lift, mat=None, way=(0, -1, 0), thick=0.003):
    """A piece of cloth on another: `where(u, v)`, both 0 to 1, is a point in front of it, from which it is laid down along `way`.
    `lift` is how high it lies, or a function of u and v. Its rim goes down to what it lies on."""
    way = Vector(way).normalized()
    n, m = rows + 2, columns + 2
    start, far, lean = np.zeros((n, m, 3)), np.full((n, m), np.nan), np.zeros((n, m, 3))
    for i in range(n):
        for k in range(m):
            start[i, k] = where(np.clip((k - 1) / (columns - 1), 0, 1), np.clip((i - 1) / (rows - 1), 0, 1))
            hit = surface.ray_cast(Vector(start[i, k]), way)
            if hit[0]:
                far[i, k], q = hit[3], hit[1] if hit[1].dot(way) < 0 else -hit[1]
                lean[i, k] = q
    # what missed, or fell through a gap, lies as its neighbours do
    far[np.abs(far - np.nanmedian(far)) > 0.09] = np.nan
    while np.isnan(far).any():
        for i, k in zip(*np.nonzero(np.isnan(far))):
            near = [(a, b) for a, b in ((i - 1, k), (i + 1, k), (i, k - 1), (i, k + 1)) if 0 <= a < n and 0 <= b < m and not np.isnan(far[a, b])]
            if near:
                far[i, k] = np.mean([far[q] for q in near])
                lean[i, k] = np.mean([lean[q] for q in near], 0)
    for _ in range(2):
        far[1:-1, 1:-1] = far[1:-1, 1:-1] * 0.5 + (far[:-2, 1:-1] + far[2:, 1:-1] + far[1:-1, :-2] + far[1:-1, 2:]) * 0.125
    out = np.zeros((n, m, 3))
    for i in range(n):
        for k in range(m):
            u, t = np.clip((k - 1) / (columns - 1), 0, 1), np.clip((i - 1) / (rows - 1), 0, 1)
            rim = i in (0, n - 1) or k in (0, m - 1)
            q = lean[i, k] / np.linalg.norm(lean[i, k])
            out[i, k] = start[i, k] + np.array(way) * far[i, k] + q * ((lift(u, t) if callable(lift) else lift) - (thick if rim else 0))
    return grid(name, out, mat)


def round_body(surface, centre, up, angles, start=0.4, inward=True):
    """Points on a body where it is cut by the plane through `centre` across `up`, at angles from the front (positive: to its right), and which way is out."""
    up = Vector(up).normalized()
    front = (Vector((0, 1, 0)) - up * up.y).normalized()
    side = front.cross(up)
    far, way = [], []
    for a in angles:
        d = front * math.cos(a) + side * math.sin(a)
        hit = surface.ray_cast(Vector(centre) + d * start, -d) if inward else surface.ray_cast(Vector(centre), d)
        r = (start - hit[3] if inward else hit[3]) if hit[0] else -1
        far.append(r), way.append(d)
    far, there = np.array(far), np.array(far) > 0  # a ray through an opening finds nothing, or the other side: there it goes on as beside it
    far = np.interp(np.arange(len(far)), np.nonzero(there)[0], far[there]) if there.any() else np.full(len(far), 0.1)
    return np.array(centre) + np.array(way) * far[:, None], np.array(way), np.array(up)


def smooth_row(p, times=6, closed=False):
    p = np.array(p, float)
    for _ in range(times):
        q = (np.roll(p, 1, 0) + np.roll(p, -1, 0)) / 2
        if not closed:
            q[0], q[-1] = p[0], p[-1]
        p = p + (q - p) * 0.5
    return p


def tube(name, path, radius, sides=8, mat=None, flat=1.0, up=(0, 0, 1), caps=True):
    """A rod or hose along points; `radius` is a number or one for each point; `flat` is how thick it is across `up`."""
    path = np.asarray(path, float)
    n = len(path)
    r = np.full(n, radius) if np.ndim(radius) == 0 else np.asarray(radius, float)
    t = np.gradient(path, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True) + 1e-12
    u = np.array(up, float) if np.ndim(up) == 1 else None
    out = np.zeros((n, sides, 3))
    b = None
    for i in range(n):
        want = u if u is not None else np.asarray(up)[i]
        if b is None or u is None:
            b = want
        b = b - t[i] * (b @ t[i])
        if np.linalg.norm(b) < 1e-4:
            b = np.cross(t[i], [1.0, 0.3, 0.2])
        b = b / np.linalg.norm(b)
        s = np.cross(t[i], b)
        a = np.arange(sides) * 2 * math.pi / sides
        out[i] = path[i] + r[i] * (np.cos(a)[:, None] * s + np.sin(a)[:, None] * b * flat)
    if caps:
        out = np.concatenate([np.repeat(path[:1, None], sides, 1) + (out[:1] - path[:1, None]) * 0.02, out, np.repeat(path[-1:, None], sides, 1) + (out[-1:] - path[-1:, None]) * 0.02])
    o = grid(name, out[::-1], mat, closed=True)
    return o


def curve(keys, n):
    """A smooth line through points (Catmull-Rom), n of them, evenly along it."""
    k = np.asarray(keys, float)
    k = np.concatenate([[2 * k[0] - k[1]], k, [2 * k[-1] - k[-2]]])
    fine = []
    for i in range(1, len(k) - 2):
        for t in np.linspace(0, 1, 24, endpoint=False):
            a, b, c, d = k[i - 1 : i + 3]
            fine.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - 3 * c + d - a) * t**3))
    fine.append(k[-2])
    fine = np.array(fine)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(fine, axis=0), axis=1))])
    return np.stack([np.interp(np.linspace(0, s[-1], n), s, fine[:, i]) for i in range(fine.shape[1])], 1)


def sunk(o, at, up, deep=0.006, over=0.012):
    """Lets skin lie lower where cloth is on it: below the plane through `at`, over the length `over`. It may bend otherwise than the cloth."""
    v = points(o)
    d = (v - np.array(at)) @ (np.array(up) / np.linalg.norm(up))
    moved(o, v - normals(o) * (deep * step(0, -over, d))[:, None])


def hem(o, pick=None, width=0.012, inward=0.004):
    """Turns the open edges of cloth in, so that it looks as thick as it is."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.normal_update()
    chains = rims(bm)
    for chain in chains:
        p = np.array([v.co for v in chain])
        if pick is not None and not pick(p.mean(0)):
            continue
        closed = chain[0] == chain[-1]
        row = chain[:-1] if closed else chain
        new = []
        for v in row:
            back = Vector()
            for f in v.link_faces:
                back += f.calc_center_median() - v.co
            new.append(bm.verts.new(v.co - v.normal * inward + back.normalized() * width))
        mid = [bm.verts.new(v.co - v.normal * inward) for v in row]
        for a, b in ((row, mid), (mid, new)):
            for k in range(len(row) if closed else len(row) - 1):
                n = (k + 1) % len(row)
                f = bm.edges.get((row[k], row[n]))
                order = [x for x in f.link_faces[0].verts]
                forward = order[(order.index(row[k]) + 1) % len(order)] == row[n]
                bm.faces.new((a[n], a[k], b[k], b[n]) if forward else (a[k], a[n], b[n], b[k])).smooth = True
    bm.to_mesh(o.data)
    bm.free()


# --- skeleton -------------------------------------------------------------------------------------

SIDES = {"l": -1, "r": 1}
SHAPES = ("open", "wide", "round", "smile", "blink", "brows")


class Bones:
    """The skeleton: where each bone begins and ends, what it hangs on, and what of the base mesh goes with it."""

    def __init__(self, h, more=()):
        rig = json.load(open(DATA / "rigs/standard/rig.game_engine.json"))
        weights = json.load(open(DATA / "rigs/standard/weights.game_engine.json"))["weights"]
        order, left = [], [n for n in rig if not n.startswith("ball")]
        while left:  # parents first
            for n in left[:]:
                if not rig[n]["parent"] or rig[n]["parent"] in order:
                    order.append(n)
                    left.remove(n)
        end = lambda e: h.middle(e["cube_name"]) if e["strategy"] == "CUBE" else h.v[e["vertex_indices"]].mean(0)
        self.head = {n: end(rig[n]["head"]) for n in order}
        self.tail = {n: end(rig[n]["tail"]) for n in order}
        self.parent = {n: rig[n]["parent"] or None for n in order}
        self.head["Root"], self.tail["Root"] = np.zeros(3), np.array([0, 0.2, 0])
        w = {n: np.zeros(len(h.v)) for n in order}
        for n, rows in weights.items():
            for i, k in rows:
                w[n if n in w else n.replace("ball", "foot")][int(i)] += k
        for s in SIDES:
            # the forearm turns along its length
            a, b = self.head[f"lowerarm_{s}"], self.tail[f"lowerarm_{s}"]
            self.add(f"twist_{s}", f"lowerarm_{s}", a + (b - a) * 0.55, b)
            t = step(0.25, 0.85, (h.v - a) @ (b - a) / ((b - a) @ (b - a)))
            w[f"twist_{s}"] = w[f"lowerarm_{s}"] * t
            w[f"lowerarm_{s}"] = w[f"lowerarm_{s}"] * (1 - t)
            e = h.middle(f"joint-{s}-eye")
            self.add(f"eye_{s}", "head", e, e + [0, 0.03, 0])
            w[f"eye_{s}"] = np.zeros(len(h.v))
        for name, parent, a, b in more:
            self.add(name, parent, np.array(a, float), np.array(b, float))
            w[name] = np.zeros(len(h.v))
        self.names = list(self.head)
        self.weights = np.stack([w[n] for n in self.names], 1)
        self.weights /= np.maximum(self.weights.sum(1, keepdims=True), 1e-9)

    def add(self, name, parent, a, b):
        self.head[name], self.tail[name], self.parent[name] = a, b, parent

    def only(self, n, name):
        w = np.zeros((n, len(self.names)))
        w[:, self.names.index(name)] = 1
        return w

    def armature(self, name):
        a = bpy.data.armatures.new(name)
        o = linked(name, a)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.mode_set(mode="EDIT")
        for n in self.names:
            b = a.edit_bones.new(n)
            b.head, b.tail = self.head[n], self.tail[n]
            if self.parent[n]:
                b.parent = a.edit_bones[self.parent[n]]
        bpy.ops.object.mode_set(mode="OBJECT")
        return o


# --- putting it together --------------------------------------------------------------------------


def triangles(o):
    return sum(len(p.vertices) - 2 for p in o.data.polygons)


def fewer(o, count, spare=None):
    """A copy with about `count` triangles. `spare(v)` is 0 where nothing may be taken away, up to 1."""
    c = o.copy()
    c.data = o.data.copy()
    c.name = o.name + "_low"
    bpy.context.collection.objects.link(c)
    now = triangles(c)
    if now > count:
        m = c.modifiers.new("d", "DECIMATE")
        m.ratio = count / now
        if spare is not None:
            g = c.vertex_groups.new(name="spare")
            for i, k in enumerate(spare(points(c))):
                g.add([i], float(k), "REPLACE")
            m.vertex_group = "spare"
        e = c.evaluated_get(bpy.context.evaluated_depsgraph_get())
        me = bpy.data.meshes.new_from_object(e)
        c.modifiers.clear()
        c.data = me
        c.vertex_groups.clear()
    c.data.polygons.foreach_set("use_smooth", np.ones(len(c.data.polygons), bool))
    return c


def alone(o):
    for x in bpy.context.view_layer.objects:
        x.select_set(x == o)
    bpy.context.view_layer.objects.active = o


def unrolled(o, angle=48):
    """Lays the surface out flat."""
    alone(o)
    while o.data.uv_layers:
        o.data.uv_layers.remove(o.data.uv_layers[0])
    o.data.uv_layers.new(name="UVMap")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(angle), island_margin=0.002, area_weight=0.3)
    bpy.ops.object.mode_set(mode="OBJECT")
    return o


def uvs(o):
    d = o.data.uv_layers.active.data
    a = np.empty(len(d) * 2, np.float32)
    d.foreach_get("uv", a)
    return a.reshape(-1, 2).astype(float)


def area(o):
    """Of its surface, and of its picture."""
    a = np.empty(len(o.data.polygons), np.float32)
    o.data.polygons.foreach_get("area", a)
    u, t = uvs(o), 0.0
    for p in o.data.polygons:
        q = u[p.loop_start : p.loop_start + p.loop_total]
        x, y = q[:, 0], q[:, 1]
        t += abs((x * np.roll(y, -1) - y * np.roll(x, -1)).sum()) / 2
    return a.sum(), t


STRIP = 0.125  # of the picture, at its top, is painted and not baked: eyes, strands of hair
KINDS = {  # roughness, metallic. Each is a material in the game, and all share the two pictures
    "skin": (0.55, 0.0),
    "wet": (0.55, 0.0),  # duller than wet: teeth that gleam look like metal
    "eye": (0.07, 0.0),
    "hair": (0.88, 0.0),
    "cloth": (0.82, 0.0),
    "leather": (0.46, 0.0),
    "metal": (0.36, 0.60),
    "glass": (0.06, 0.0),
    "glow": (0.4, 0.0),
}


class Person:
    def __init__(self, name, h, bones, size=2048):
        self.draft = "draft" in sys.argv  # to look at it: half the size, a quarter of the rays
        self.name, self.h, self.bones, self.size = name, h, bones, size // 2 if self.draft else size
        self.parts = []
        used = [a for a, _, g in h.faces if g == "body"]
        self.skin = Skin(h.on, used)
        self.deltas = h.moves
        body = np.unique([i for f in used for i in f])
        for s, k in lid_follow(h, h.on[body]).items():
            bones.weights[body] = bones.weights[body] * (1 - k[:, None]) + bones.only(len(body), "eye_" + s) * k[:, None]

    def worn(self, v, neck=0.0):
        """Weights for what is worn there: as the skin below, but what that gives to head and neck goes to the chest. A collar stands on the
        shoulders, and the head turns in it. `neck`: the share that stays with the neck, for what lies tight on it."""
        w = Skin.carry(self.skin.bind(v), self.bones.weights)
        head, low, chest = (self.bones.names.index(n) for n in ("head", "neck_01", "spine_03"))
        up = w[:, head] + w[:, low]
        w[:, head], w[:, low] = 0, up * neck
        w[:, chest] += up * (1 - neck)
        return w

    def part(self, low, high=None, kind="cloth", density=1.0, layer=None, bone=None, weights=None, face=False, placed=False, deltas=None, reach=0.012, shades=None, ao=0.7):
        """Adds a piece. `high`: what is baked on it (itself if none). `bone`: goes with that one only; otherwise as the skin below it
        (clothes and gear as `worn`), or `weights`. `face`: moves with the face, or by `deltas`. `placed`: its texture corners are already where they should be.
        `shades`: a colour for each corner instead of baked shade."""
        self.parts.append(dict(name=low.name, low=low, high=[high] if hasattr(high, "data") else high, kind=kind, density=density, layer=layer or low.name, bone=bone, weights=weights, face=face, placed=placed, deltas=deltas, reach=reach, shades=shades, ao=ao))
        return low

    # where everything is in the picture
    def pack(self):
        mine = [p for p in self.parts if not p["placed"]]
        copies = []
        for p in mine:
            o = p["low"]
            if not o.data.uv_layers:
                unrolled(o)
            real, drawn_ = area(o)
            k = p["density"] * math.sqrt(real / max(drawn_, 1e-12))
            o.data.uv_layers.active.data.foreach_set("uv", (uvs(o) * k).astype(np.float32).ravel())
            c = o.copy()
            c.data = o.data.copy()
            bpy.context.collection.objects.link(c)
            copies.append(c)
        for x in bpy.context.view_layer.objects:
            x.select_set(x in copies)
        bpy.context.view_layer.objects.active = copies[0]
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.select_all(action="SELECT")
        # a margin in the end's measure would make it try again and again: many minutes with many small pieces
        wide = math.sqrt(sum(area(c)[1] for c in copies) / 0.72)
        bpy.ops.uv.pack_islands(rotate=True, margin_method="ADD", margin=0.0011 * wide, shape_method="CONCAVE")
        bpy.ops.object.mode_set(mode="OBJECT")
        for p, c in zip(mine, copies):
            u = uvs(c) * [1, 1 - STRIP]
            p["low"].data.uv_layers.active.data.foreach_set("uv", u.astype(np.float32).ravel())
            real, drawn_ = area(p["low"])
            p["pixels"] = self.size * math.sqrt(drawn_ / real) / 1000
            me = c.data
            bpy.data.objects.remove(c)
            bpy.data.meshes.remove(me)
        print("pixels for a millimetre:", {p["name"]: round(p["pixels"], 2) for p in mine})

    def bake(self, strip):
        """Colour and relief of all pieces, each from its detailed one. `strip` is the painted part of the colour picture."""
        s = bpy.context.scene
        s.render.engine = "CYCLES"
        print("baking on:", use_graphics_card())
        s.cycles.use_denoising = False
        s.render.bake.use_clear = True
        n = self.size
        colour, relief, done = np.zeros((n, n, 3)), np.zeros((n, n, 3)), np.zeros((n, n), bool)
        relief[:] = (0.5, 0.5, 1.0)
        if s.world is None:
            s.world = bpy.data.worlds.new("w")
        highs = []
        for p in self.parts:
            if p["high"] is None:
                c = p["low"].copy()
                c.data = p["low"].data.copy()
                bpy.context.collection.objects.link(c)
                p["high"] = [c]
            for o in p["high"]:
                if not o.data.color_attributes.get("tint"):
                    tinted(o, np.ones((len(o.data.vertices), 3)))
            highs += p["high"]
            p["low"].hide_render = True
        for o in bpy.data.objects:
            if o.type == "MESH":
                o.hide_render = o not in highs
        blank = bpy.data.materials.new("baking")
        blank.use_nodes = True
        slot = blank.node_tree.nodes.new("ShaderNodeTexImage")
        blank.node_tree.nodes.active = slot
        layers = {}
        for p in self.parts:
            if not p["placed"]:
                layers.setdefault(p["layer"], []).append(p)
        for name, group in layers.items():
            v, f, u = [], [], []
            for p in group:
                o, k = p["low"], sum(map(len, v))
                v.append(points(o))
                f += [tuple(i + k for i in q.vertices) for q in o.data.polygons]
                u.append(uvs(o))
            target = mesh("target", np.concatenate(v), f, np.concatenate(u), blank)
            for ray in ("camera", "diffuse", "glossy", "transmission", "volume_scatter", "shadow"):
                setattr(target, f"visible_{ray}", False)
            near = max(p["reach"] for p in group)
            for x in bpy.context.view_layer.objects:
                x.select_set(False)
            for p in group:
                for o in p["high"]:
                    o.select_set(True)
            target.select_set(True)
            bpy.context.view_layer.objects.active = target

            def one(kind, samples, **more):
                image = bpy.data.images.new("bake", n, n, float_buffer=True, is_data=True, alpha=True)
                image.pixels.foreach_set(np.zeros(n * n * 4, np.float32))
                slot.image = image
                s.cycles.samples = max(4, samples // 4) if self.draft else samples
                bpy.ops.object.bake(type=kind, use_selected_to_active=True, cage_extrusion=near, max_ray_distance=near * 2.5, margin=0, **more)
                a = np.empty(n * n * 4, np.float32)
                image.pixels.foreach_get(a)
                bpy.data.images.remove(image)
                return a.reshape(n, n, 4)

            mine = {o for p in group for o in p["high"]}
            for o in highs:  # quicker: only shade needs to know about the others
                o.hide_render = o not in mine
            c = one("DIFFUSE", 16, pass_filter={"COLOR"})
            r = one("NORMAL", 16, normal_space="TANGENT")
            for o in highs:
                o.hide_render = False
            s.world.light_settings.distance = 0.30
            wide = one("AO", 64)[..., 0]
            s.world.light_settings.distance = 0.018
            fine = one("AO", 48)[..., 0]
            hit = (c[..., 3] > 0.5) & (r[..., :3].sum(-1) > 0.05)
            deep = max(p["ao"] for p in group)
            shade = np.clip(1 - deep * (1 - wide), 0, 1) * np.clip(1 - 0.8 * deep * (1 - fine), 0, 1)
            warm = np.array([0.62, 1.0, 1.12]) if group[0]["kind"] == "skin" else np.array([0.95, 1.0, 1.0])
            light = shade[..., None]
            warm = 1 + (warm - 1) * step(0.40, 0.85, light)  # skin is warm in its creases, but not red in the dark under hair
            colour[hit] = (c[..., :3] * light ** warm)[hit]
            relief[hit] = r[..., :3][hit]
            done |= hit
            bpy.data.objects.remove(target)
            print("baked", name, int(hit.sum()))
        colour = srgb(colour)
        colour, relief = grown_over(colour, done, 10), grown_over(relief, done, 10)
        top = int(n * (1 - STRIP))
        a, b = strip
        colour[top:], relief[top:] = a, b
        self.colour, self.relief = colour, relief

    # what the game gets
    def finish(self):
        me_face, me_body = [], []
        colour, relief = picture(self.name + "_colour", self.colour), picture(self.name + "_relief", self.relief, False)
        kinds = {}
        arm = self.bones.armature(self.name)
        for p in self.parts:
            o = p["low"]
            v = points(o)
            if p["bone"]:
                w = self.bones.only(len(v), p["bone"])
            elif p["weights"] is not None:
                w = p["weights"]
            elif p["kind"] in ("cloth", "leather", "metal", "glow"):
                w = self.worn(v)
            else:
                w = Skin.carry(self.skin.bind(v), self.bones.weights)
            d = p["deltas"]
            if p["face"] and d is None:
                b = self.skin.bind(v)
                d = {k: Skin.carry(b, x) for k, x in self.deltas.items()}
            (me_face if d is not None else me_body).append((p, v, w, d))
        out = []
        for name, pieces in ((self.name + "_face", me_face), (self.name + "_body", me_body)):
            if not pieces:
                continue
            v, f, u, m, w, shade, base = [], [], [], [], [], [], 0
            mats = []
            for p, pv, pw, _ in pieces:
                if p["kind"] not in kinds:
                    kinds[p["kind"]] = self.material(p["kind"], colour, relief)
                if p["kind"] not in mats:
                    mats.append(p["kind"])
                polys = [tuple(q.vertices) for q in p["low"].data.polygons]
                f += [tuple(i + base for i in q) for q in polys]
                m += [mats.index(p["kind"])] * len(polys)
                v.append(pv), u.append(uvs(p["low"])), w.append(pw)
                shade.append(np.ones((len(pv), 3)) if p["shades"] is None else p["shades"])
                base += len(pv)
            v, w, shade = np.concatenate(v), np.concatenate(w), np.concatenate(shade)
            o = mesh(name, v, f, np.concatenate(u))
            for k in mats:
                o.data.materials.append(kinds[k])
            o.data.polygons.foreach_set("material_index", np.array(m, np.int32))
            if (shade < 0.999).any():
                c = o.data.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
                c.data.foreach_set("color", np.hstack([shade, np.ones((len(shade), 1))]).astype(np.float32).ravel())
                o.data.color_attributes.render_color_index = 0
            # four bones at most for each corner
            cutoff = -np.sort(-w, 1)[:, 3:4]
            w = np.where((w >= cutoff) & (w > 0.004), w, 0)
            w /= w.sum(1, keepdims=True)
            for j, n in enumerate(self.bones.names):
                hit = np.nonzero(w[:, j] > 0)[0]
                if len(hit):
                    g = o.vertex_groups.new(name=n)
                    for i in hit:
                        g.add([int(i)], float(w[i, j]), "REPLACE")
            if pieces[0][3] is not None:
                o.shape_key_add(name="Basis")
                for k in SHAPES:
                    d = np.concatenate([x[3][k] for x in pieces])
                    key = o.shape_key_add(name=k)
                    key.data.foreach_set("co", (v + d).astype(np.float32).ravel())
                    key.value = 0
            o.parent = arm
            o.modifiers.new("skeleton", "ARMATURE").object = arm
            out.append(o)
        self.arm, self.meshes = arm, out
        keep = {arm, *out}
        for o in list(bpy.data.objects):
            if o not in keep:
                bpy.data.objects.remove(o)
        print(self.name, "triangles", sum(map(triangles, out)), "bones", len(self.bones.names), "materials", list(kinds))
        return arm, out

    def material(self, kind, colour, relief):
        rough, metal = KINDS[kind]
        m = plain(f"{self.name}_{kind}", (1, 1, 1), rough, metal, colour)
        nodes, links = m.node_tree.nodes, m.node_tree.links
        if kind not in ("eye", "glass", "wet"):
            t, n = nodes.new("ShaderNodeTexImage"), nodes.new("ShaderNodeNormalMap")
            t.image = relief
            links.new(t.outputs[0], n.inputs["Color"])
            links.new(n.outputs[0], nodes["Principled BSDF"].inputs["Normal"])
        if kind == "glow":
            links.new(next(n for n in nodes if n.type == "TEX_IMAGE").outputs[0], nodes["Principled BSDF"].inputs["Emission Color"])
            nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 1.6
        if kind == "glass":
            nodes["Principled BSDF"].inputs["Alpha"].default_value = 0.13
            m.surface_render_method = "BLENDED"
        m.use_backface_culling = kind not in ("cloth", "hair")
        return m


def grown_over(a, done, times):
    """Fills what was not baked from its neighbours, so that no gap is seen where the picture is shown small; the rest gets the middle colour."""
    a, done = a.copy(), done.copy()
    mean = a[done].mean(0)
    for _ in range(times):
        total, count = np.zeros_like(a), np.zeros(done.shape)
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            m = np.roll(done, (dy, dx), (0, 1))
            total += np.roll(a, (dy, dx), (0, 1)) * m[..., None]
            count += m
        new = ~done & (count > 0)
        a[new] = total[new] / count[new][:, None]
        done |= new
    a[~done] = mean
    return a


def use_graphics_card():
    settings = bpy.context.preferences.addons["cycles"].preferences
    for kind in ("OPTIX", "CUDA", "HIP", "ONEAPI"):
        try:
            settings.compute_device_type = kind
        except TypeError:
            continue
        settings.get_devices()
        if any(d.type == kind for d in settings.devices):
            for d in settings.devices:
                d.use = d.type == kind
            bpy.context.scene.cycles.device = "GPU"
            return kind
    return "processor"


# --- a person -------------------------------------------------------------------------------------


def kept(h, make, *more):
    """Cloth takes minutes to fall, so what `make` made is kept until it or the body changes. It returns one object."""
    key = hashlib.sha1(inspect.getsource(make).encode() + repr(more).encode() + h.v.astype(np.float32).tobytes()).hexdigest()[:16]
    path = ROOT / "target" / "scratch" / "cloth" / f"{make.__name__}_{key}.npz"
    if not path.exists():
        o = make(h, *more)
        path.parent.mkdir(parents=True, exist_ok=True)
        f = [tuple(p.vertices) for p in o.data.polygons]
        np.savez_compressed(path, v=points(o), n=[len(x) for x in f], f=np.concatenate(f))
        bpy.data.objects.remove(o)
    d = np.load(path)
    return mesh(make.__name__, d["v"], np.split(d["f"], np.cumsum(d["n"])[:-1]))


def dummy(h):
    """The body without head, hands and feet, for cloth to fall on."""
    z, x = h.middle("joint-head")[2] - 0.02, abs(h.middle("joint-l-hand")[0]) + 0.02
    f = [a for a, _, g in h.faces if g == "body" and h.v[a, 2].max() < z and np.abs(h.v[a, 0]).max() < x and h.v[a, 2].min() > 0.06]
    v, f, _ = compact(h.v, f)
    return mesh("dummy", *subdivided(v, f, 1))


def marks(h):
    """The joints that clothes are cut by."""
    return {n: h.middle(f"joint-{n}") for n in ("neck", "pelvis", "r-elbow", "r-hand", "r-eye", "head", "r-knee", "r-ankle", "mouth", "r-shoulder")}


def along(v, a, b):
    """How far something is from a to b: 0 to 1."""
    return (np.asarray(v) - a) @ (b - a) / ((b - a) @ (b - a))


def folded(v):
    """Both halves on the right one."""
    q = np.array(v)
    q[:, 0] = np.abs(q[:, 0])
    return q


def trousers(h):
    """Work trousers, wide, held at the waist and in the boots."""
    m = marks(h)
    o = tights(h, lambda c: (c[:, 2] < m["pelvis"][2] + 0.14) & (c[:, 2] > 0.20) & (np.abs(c[:, 0]) < 0.26), 2, lambda v: 0.008 + 0.010 * step(0.85, 0.5, v[:, 2]), "trousers")
    even(o, 14)
    cut(o, (0, 0, m["pelvis"][2] + 0.09), (0, 0, 1))
    held = lambda v: np.maximum(step(m["pelvis"][2] + 0.06, m["pelvis"][2] + 0.08, v[:, 2]), step(0.30, 0.26, v[:, 2]))
    drape(o, [dummy(h)], held, 45, 0.075, stiff=18, bend=4, gap=0.004)
    even(o, 2)
    return o


def jacket(h, right=0.62, left=0.20, ease=0.017, neck_open=0.062, full=0.055):
    """Wide enough to move in, held at the waist and at the cuffs, which are so far down the forearms."""
    m = marks(h)
    neck, low, elbow, wrist, arm = m["neck"], m["pelvis"][2] + 0.055, m["r-elbow"], m["r-hand"], m["r-shoulder"]
    o = tights(h, lambda c: c[:, 2] > low - 0.05, 2, lambda v: ease + 0.006 * step(1.2, 1.05, v[:, 2]), "jacket")
    even(o, 25)
    cut(o, neck + [0, 0.04, -0.004], (0, 0.42, 1))
    cut(o, (0, 0, low), (0, 0, -1))
    for s in (1, -1):
        e, w = elbow * [s, 1, 1], wrist * [s, 1, 1]
        cut(o, e + (w - e) * (right if s == 1 else left), w - e)
    opened(o, lambda z: neck_open * step(1.27, 1.42, z))

    def held(v):
        q = folded(v)
        end = np.where(v[:, 0] > 0, right, left)
        t = along(q, elbow, wrist) - 3 * (q[:, 0] < elbow[0] - 0.12)
        return np.maximum.reduce([step(neck[2] - 0.055, neck[2] - 0.03, v[:, 2]) * (q[:, 0] < 0.15), step(end - 0.08, end - 0.03, t), step(low + 0.025, low + 0.01, v[:, 2])])

    def much(v):
        q = folded(v)
        t = along(q, elbow, wrist) - 3 * (q[:, 0] < elbow[0] - 0.12)
        return full + 0.05 * np.exp(-(((t + 0.05) / 0.35) ** 2)) + 0.04 * step(low + 0.16, low + 0.05, v[:, 2])

    drape(o, [dummy(h)], held, 50, much, stiff=22, bend=6, gap=0.006, mass=0.35)
    v = points(o)
    pit = np.exp(-(((np.abs(v) - np.abs(arm + [-0.015, 0.01, -0.09])) * [1, 0.35, 1] / 0.055) ** 2).sum(1))
    even(o, 25, hold=1 - pit)
    even(o, 2)
    straight(o, 1.24, neck[2] - 0.02)
    return o


def tongue_up(h):
    """With an open mouth the tongue lies higher and further forward, or one looks into a dark hole."""
    d = np.zeros_like(h.v)
    g = h.groups["helper-tongue"]
    d[g] = [0, 0.0015, 0.0025]
    return d


def settle(h, lids=0.17, warm=0.10, speech=1.0, shut=0.0, **rest):
    """`lids`: how far they hang over the eyes at rest; `warm`: how much of a smile there always is; `speech`: how much the mouth moves, less
    than 1 for somebody who speaks calmly and shows few teeth; `shut`: how firmly the lips lie on each other; `rest`: what else the face does
    when it does nothing, by the names of the units. Two numbers are for her left and her right: no face is the same on both sides. After shaping: where the corners really are once the surface is smooth, and what each shape key does to them."""
    body = [a for a, _, g in h.faces if g == "body"]
    v0, f0, used = compact(h.v, body)

    def smooth(v):
        out = v.copy()
        out[used] = subdivided(v[used], f0, 1)[0][: len(used)]
        return out

    both = lambda n: h.unit(n + "Left") + h.unit(n + "Right")
    def each(n, k):
        a, b = np.broadcast_to(k, 2)
        return h.unit(n + "Left") * a + h.unit(n + "Right") * b

    squint = np.mean(lids) * 1.2
    h.v = h.v + each("eyeBlink", lids) + each("mouthSmile", warm) + both("eyeSquint") * squint + each("cheekSquint", warm) + both("mouthPress") * shut * 0.5
    for n, k in rest.items():
        h.v = h.v + (h.unit(n) * k if (UNITS / f"{n}.target").exists() else each(n, k))
    h.cage, h.shut = h.v, shut
    h.on = smooth(h.v)
    blink = both("eyeBlink")
    # so far that the lids meet, and a little further: they are not equally far apart everywhere
    up, down = UPPER[0][6], LOWER[0][5]
    need = h.v[up, 2] - h.v[down, 2] - 0.0002
    blink = blink * np.clip(1.18 * need / -blink[up, 2], 0.8, 1.5)
    keys = {
        "open": tongue_up(h) + h.unit("jawOpen") * 0.62 * speech + (both("mouthLowerDown") * 0.18 + both("mouthUpperUp") * 0.12) * speech**2,
        "wide": both("mouthStretch") * 0.42 * speech + (both("mouthSmile") * 0.30 + both("mouthLowerDown") * 0.40 + both("mouthUpperUp") * 0.25) * speech**2.5 + h.unit("jawOpen") * 0.10,
        "round": (h.unit("mouthFunnel") * 0.55 + h.unit("mouthPucker") * 0.55 + h.unit("jawOpen") * 0.14) * speech,
        "smile": both("mouthSmile") * 0.78 + both("cheekSquint") * 0.75 + both("eyeSquint") * squint + both("mouthDimple") * 0.15,
        "blink": blink,
        "brows": h.unit("browInnerUp") * 0.75 + both("browOuterUp") * 0.85 + both("eyeWide") * 0.22,
    }
    h.keys = keys
    return {k: smooth(h.v + d) - h.on for k, d in keys.items()}


# the rows of the lash strips, from the outer to the inner corner of the left eye: at the lid, and at the tips
UPPER = ([14749, 14748, 14747, 14746, 14745, 14744, 14742, 14743, 14760, 14761, 14762, 14766, 14763], [14810, 14811, 14812, 14813, 14814, 14815, 14817, 14816, 14809, 14806, 14807, 14808, 14805])
LOWER = ([14751, 14792, 14752, 14753, 14754, 14755, 14756, 14757, 14758, 14793, 14759, 14765], [14841, 14831, 14840, 14839, 14838, 14837, 14836, 14835, 14834, 14830, 14833, 14832])


def mirrored(h, rows):
    """The same corners at the other eye."""
    v, _, _ = read_obj(DATA / "3dobjs" / "base.obj")
    other = np.concatenate([h.groups["helper-r-eyelashes-1"], h.groups["helper-r-eyelashes-2"]])
    return tuple([int(other[np.argmin(np.linalg.norm(v[other] - v[i] * [-1, 1, 1], axis=1))]) for i in row] for row in rows)


def lid_follow(h, v):
    """How far the skin goes with the eye when that looks up or down, for each eye."""
    out = {}
    for s, pair in (("l", (UPPER[0], LOWER[0])), ("r", (mirrored(h, UPPER)[0], mirrored(h, LOWER)[0]))):
        k = np.zeros(len(v))
        for rows, most in zip(pair, (0.55, 0.22)):
            k = np.maximum(k, most * np.exp(-((distance(v, curve(h.v[rows], 40)) / 0.0055) ** 2)))
        out[s] = k
    return out


def lashes(h, upper=34, lower=14, long=0.85, thick=0.0013, seed=3):
    """Each lash is one or two thin triangles between the lid and where it ends. Returns the piece and how it moves."""
    chance = np.random.default_rng(seed)
    v, f, d = [], [], {k: [] for k in SHAPES}
    up_rows = (UPPER[0][0], mirrored(h, UPPER)[0][0])
    for rows, n, size in ((UPPER, upper, long), (LOWER, lower, long * 0.50)):
        for rows in (rows, mirrored(h, rows)):
            a, b = (np.array(r) for r in rows)
            at = np.linspace(0, len(a) - 1.8, n)
            for t in at:
                t = np.clip(t + chance.uniform(-0.12, 0.12), 0, len(a) - 1.001)
                i, k = int(t), t - int(t)
                j = min(len(b) - 1, i)
                j2 = min(len(b) - 1, i + 1)
                long_ = size * chance.uniform(0.8, 1.1) * (0.55 + 0.45 * math.sin(math.pi * min(1, (1 - t / len(a)) * 1.15)))
                mix = lambda x: (x[a[i]] * (1 - k) + x[a[i + 1]] * k, x[b[j]] * (1 - k) + x[b[j2]] * k)
                root, tip = mix(h.v)
                if rows[0][0] in up_rows:
                    tip = tip + [0, -0.001, 0.0045]
                along = h.v[a[i + 1]] - h.v[a[i]]
                along = along / np.linalg.norm(along) * thick / 2
                lean = along * chance.uniform(-1.5, 1.5)
                p = [root - along, root + along, root + (tip - root) * long_ + lean]
                f.append((len(v), len(v) + 1, len(v) + 2))
                v += p
                for key in SHAPES:
                    r, s = mix(h.keys[key])
                    d[key] += [r, r, r + (s - r) * long_]
    v = np.array(v)
    uv = np.tile(swatch("lash"), (len(f) * 3, 1))
    return mesh("lashes", v, f, uv), {k: np.array(x) for k, x in d.items()}


# the painted strip: x, y, width, height of each picture, in parts of the whole
SWATCHES = {"eye": (0.0, 0.875, 0.125, 0.125), "strands": (0.125, 0.875, 0.375, 0.125), "lash": (0.50, 0.9375, 0.03125, 0.0625), "gum": (0.53125, 0.9375, 0.03125, 0.0625)}


def swatch(name, uv=(0.5, 0.5)):
    x, y, w, t = SWATCHES[name]
    return np.array([x, y]) + np.asarray(uv, float) * [w, t]


def strip(size, eye, hair, lash=(0.045, 0.035, 0.035), seed=5):
    """The painted part of the pictures. `hair`: its dark, middle and light tone."""
    tall = size - int(size * (1 - STRIP))
    a, b = np.zeros((tall, size, 3)), np.zeros((tall, size, 3))
    b[:] = (0.5, 0.5, 1.0)

    def put(name, c, r=None):
        x, y, w, t = SWATCHES[name]
        x0, y0 = int(x * size), int(round((y - (1 - STRIP)) * size))
        a[y0 : y0 + c.shape[0], x0 : x0 + c.shape[1]] = c
        if r is not None:
            b[y0 : y0 + c.shape[0], x0 : x0 + c.shape[1]] = r

    put("eye", eye_picture(tall, *eye))
    # strands run along x; v tells them apart
    w, t = int(SWATCHES["strands"][2] * size), tall
    chance = np.random.default_rng(seed)
    high = np.zeros((t, w))
    for scale, k in ((3, 0.5), (7, 0.35), (17, 0.5)):
        rows = chance.uniform(0, 1, (int(t / scale) + 3, 1 + w // 260))
        line = np.array([np.interp(np.arange(w), np.linspace(0, w, rows.shape[1]), q) if rows.shape[1] > 1 else np.full(w, q[0]) for q in rows])
        wave = np.arange(t)[:, None] / scale + 0.35 * np.sin(np.arange(w) / w * 5 + chance.uniform(0, 6))
        i = np.clip(wave.astype(int), 0, len(line) - 2)
        f = wave - i
        f = f * f * (3 - 2 * f)
        c = np.arange(w)[None].repeat(t, 0)
        high += k * (line[i, c] * (1 - f) + line[i + 1, c] * f)
    high = (high - high.min()) / (high.max() - high.min())
    dark, mid, light = (np.array(x, float) for x in hair)
    q = high[..., None]
    c = np.where(q < 0.5, dark + (mid - dark) * q * 2, mid + (light - mid) * (q * 2 - 1))
    dy, dx = np.gradient(soft(high, 1))
    r = np.stack([-dx * 6, -dy * 6, np.ones_like(dx)], -1)
    put("strands", c, r / np.linalg.norm(r, axis=-1, keepdims=True) * 0.5 + 0.5)
    k = tall // 2
    put("lash", np.tile(np.array(lash, float), (k, k, 1)))
    put("gum", np.tile(np.array([0.32, 0.10, 0.10]), (k, k, 1)))
    return a, b


def tinted(o, colours):
    """Colours for the corners, which `painted` multiplies its own with."""
    c = o.data.color_attributes.get("tint") or o.data.color_attributes.new("tint", "FLOAT_COLOR", "POINT")
    c.data.foreach_set("color", np.hstack([colours, np.ones((len(colours), 1))]).astype(np.float32).ravel())
    return o


def painted(name, colour=(1, 1, 1), image=None, bump=None, relief=0.0004, grain=None, tint=True, stain=None, weave=None):
    """What detailed models are made of. Everything is multiplied: one colour, a picture, the tints of the corners, clouds of `stain` (colour, size, how much).
    `bump` is a picture of heights, `grain` adds noise to the relief: (size, depth)."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    s = nodes["Principled BSDF"]
    rgb = nodes.new("ShaderNodeRGB")
    rgb.outputs[0].default_value = (*linear(colour), 1)
    out = rgb.outputs[0]

    def times(a, b, fac=1.0):
        x = nodes.new("ShaderNodeMix")
        x.data_type, x.blend_type = "RGBA", "MULTIPLY"
        if hasattr(fac, "links") or not isinstance(fac, float):
            links.new(fac, x.inputs[0])
        else:
            x.inputs[0].default_value = fac
        links.new(a, x.inputs[6]), links.new(b, x.inputs[7])
        x.clamp_result = False
        return x.outputs[2]

    where = nodes.new("ShaderNodeTexCoord").outputs["Object"]

    def clouds(size, detail=5):
        t = nodes.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = size, detail
        links.new(where, t.inputs["Vector"])
        return t.outputs[0]

    if image is not None:
        t = nodes.new("ShaderNodeTexImage")
        t.image = image
        out = times(out, t.outputs[0])
    if tint:
        a = nodes.new("ShaderNodeAttribute")
        a.attribute_name = "tint"
        out = times(out, a.outputs[0])
    for c, size, much in stain or ():
        r = nodes.new("ShaderNodeMapRange")
        links.new(clouds(size), r.inputs[0])
        for i, x in enumerate((0.46, 0.68, 0.0, much)):
            r.inputs[i + 1].default_value = x
        k = nodes.new("ShaderNodeRGB")
        k.outputs[0].default_value = (*linear(c), 1)
        out = times(out, k.outputs[0], r.outputs[0])
    links.new(out, s.inputs["Base Color"])
    normal = None
    for kind, value in (("image", bump), ("noise", grain)):
        if value is None:
            continue
        b = nodes.new("ShaderNodeBump")
        if kind == "image":
            t = nodes.new("ShaderNodeTexImage")
            t.image = value
            links.new(t.outputs[0], b.inputs["Height"])
            b.inputs["Distance"].default_value = relief
        else:
            links.new(clouds(value[0], 6), b.inputs["Height"])
            b.inputs["Distance"].default_value = value[1]
        if normal:
            links.new(normal, b.inputs["Normal"])
        normal = b.outputs[0]
    if normal:
        links.new(normal, s.inputs["Normal"])
    s.inputs["Specular IOR Level"].default_value = 0
    return m


def wrinkles(skin, small=4, large=22):
    """Heights from a picture of skin: what is darker than what surrounds it lies deeper."""
    g = skin @ [0.3, 0.5, 0.2]
    a = soft(g, 1) - soft(g, large)
    b = soft(g, small) - soft(g, large * 3)
    return np.clip(0.5 + a * 3.0 + b * 1.2, 0, 1)


def bodypart(h, name, keep, levels):
    """Part of the body: the light one with the corners of the base mesh, and the detailed one."""
    pick = [(a, b) for a, b, g in h.faces if g == "body" and keep(h.v[a].mean(0))]
    f, t = [a for a, _ in pick], [b for _, b in pick]
    v, f2, used = compact(h.on, f)
    low = mesh(name, v, f2, np.array([h.vt[i] for b in t for i in b]))
    # what lies round it belongs to its smoothing, so all is smoothed and then cut
    cage = mesh(name + "_high", h.cage[used], f2, np.array([h.vt[i] for b in t for i in b]))
    m = cage.modifiers.new("s", "SUBSURF")
    m.levels, m.use_limit_surface, m.uv_smooth = levels, True, "PRESERVE_CORNERS"
    me = bpy.data.meshes.new_from_object(cage.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    cage.modifiers.clear()
    cage.data = me
    return low, cage, used


def strokes(name, roots, ways, outs, lengths, width, colours, mat, lift=0.0004, bend=0.0, segments=3):
    """Hairs as thin strips lying on the skin: `ways` is where they go, `outs` which way is out of the skin."""
    v, f, c = [], [], []
    for r, w, n, l, col in zip(roots, ways, outs, lengths, colours):
        n = n / np.linalg.norm(n)
        w = w - n * (w @ n)
        w /= np.linalg.norm(w) + 1e-9
        s = np.cross(w, n)
        base = len(v)
        for i in range(segments + 1):
            t = i / segments
            p = r + w * l * t + n * (lift + bend * l * t * t)
            k = width / 2 * (1 - 0.85 * t)
            v += [p - s * k, p + s * k]
            c += [col, col]
        f += [(base + 2 * i, base + 2 * i + 1, base + 2 * i + 3, base + 2 * i + 2) for i in range(segments)]
    o = mesh(name, v, f, mat=mat, smooth=False)
    return tinted(o, np.array(c))


def brows(h, surface, colour, other, line=((-0.95, 1.46), (-0.2, 1.68), (0.75, 1.80), (1.85, 1.25)), n=150, thick=0.0052, long=0.0085, seed=2, mat=None, width=0.00042, tidy=0.25):
    """Brows of single hairs. `line`: from the nose outwards, in eye sizes from the middle of the eye."""
    chance = np.random.default_rng(seed)
    roots, ways, outs, lengths, colours = [], [], [], [], []
    for side in SIDES.values():
        e = h.middle("joint-r-eye") * [side, 1, 1]
        r = 0.0157
        path = curve([(e[0] + side * a * r, e[2] + b * r) for a, b in line], 60)
        for i in range(n):
            t = chance.beta(1.05, 1.15)
            k = min(58, int(t * 59))
            along = path[k + 1] - path[k]
            along /= np.linalg.norm(along)
            across = np.array([-along[1], along[0]]) * (1 if side > 0 else -1)
            wide = thick * (0.55 + 0.9 * math.sin(math.pi * min(1, t * 0.8 + 0.18))) * (1 - 0.75 * max(0, t - 0.55) / 0.45)
            q = chance.uniform(-1, 1)
            p = path[k] + across * q * wide / 2
            hit = surface.ray_cast(Vector((p[0], e[1] + 0.12, p[1])), Vector((0, -1, 0)))
            if not hit[0]:
                continue
            lean = np.clip((0.9 - 2.2 * t) - q * 0.55, -0.5, 1.1) + chance.normal(0, tidy)
            w = along + across * lean
            roots.append(np.array(hit[0])), outs.append(np.array(hit[1]))
            ways.append(np.array([w[0], 0, w[1]]))
            lengths.append(long * chance.uniform(0.65, 1.1) * (0.75 if t > 0.85 else 1))
            colours.append(np.array(colour) + (np.array(other) - np.array(colour)) * chance.uniform() ** 2)
    return strokes("brow_hairs", roots, ways, outs, lengths, width, linear(np.array(colours)), mat)


def fitted(h, path):
    """A thing made for the base mesh (CC0), as it sits on this body. Returns its corners, faces, texture corners, and what each corner hangs on."""
    v, vt, faces = read_obj(next(path.glob("*.obj")))
    scale, rows, reading = [1, 1, 1], [], False
    lines = next(path.glob("*.mhclo")).read_text().splitlines()
    for l in lines:
        q = l.split()
        if not q or q[0].startswith("#"):
            continue
        if q[0] in ("x_scale", "y_scale", "z_scale"):
            k = "xyz".index(q[0][0])
            a, b = int(q[1]), int(q[2])
            ours = {0: 0, 1: 2, 2: 1}[k]  # their y is our z
            scale[k] = abs(h.cage[a, ours] - h.cage[b, ours]) / float(q[3])
        elif q[0] == "verts":
            reading = True
        elif reading and q[0].lstrip("-").isdigit():
            rows.append([float(x) for x in q] if len(q) == 9 else [float(q[0])] * 3 + [1, 0, 0, 0, 0, 0])
        elif reading:
            reading = False
    r = np.array(rows)
    at, w = r[:, :3].astype(int), r[:, 3:6]
    off = r[:, 6:] * scale
    out = (h.cage[at] * w[..., None]).sum(1) + np.stack((-off[:, 0], off[:, 2], off[:, 1]), -1)
    return out, [f for f, _, _ in faces], np.array([vt[i] for _, t, _ in faces for i in t]), (at, w)


def arch(v, f, moves, name, round_=72):
    """A smooth band laid over one row of teeth, gum to edge and a little inwards; what the teeth look like is baked on it."""
    t = tree(mesh("t", v, f))
    bpy.data.objects.remove(bpy.data.objects["t"])
    up = v[:, 2].mean() if name == "upper" else 0
    c = np.array([0, v[:, 1].max() - 0.026, 0])
    turns = np.radians(np.linspace(-round_, round_, 17))
    q = v - c
    r, a = np.hypot(q[:, 0], q[:, 1]), np.arctan2(q[:, 0], q[:, 1])
    rows = []
    for x in turns:
        near = (np.abs(a - x) < 0.14) & (q[:, 1] > -0.02)
        front = near & (r > r[near].max() - 0.007)
        rows.append((r[front].max(), v[front, 2].min(), v[front, 2].max()))
    far, low, high = smooth_row(np.array(rows), 4).T
    edge, gum = (low, high) if up else (high, low)
    out = []
    for k in (0.05, 0.28, 0.52, 0.76, 0.96):
        z = gum + (edge - gum) * k
        d = np.array([[math.sin(x), math.cos(x), 0] for x in turns])
        hit = []
        for i in range(len(turns)):
            m = t.ray_cast(Vector((*(c + d[i] * 0.06)[:2], z[i])), Vector(-d[i]), 0.06)
            hit.append(0.06 - m[3] if m[0] and abs(0.06 - m[3] - far[i]) < 0.006 else np.nan)
        hit = np.array(hit)
        hit = np.where(np.isnan(hit), far - 0.0005, hit)
        hit = smooth_row(hit, 3)
        out.append(c + d * hit[:, None] + [0, 0, 1] * z[:, None])
    d = np.array([[math.sin(x), math.cos(x), 0] for x in turns])
    out.append(c + d * (hit - 0.0025)[:, None] + [0, 0, 1] * (edge + (gum - edge) * -0.01)[:, None])
    out.append(c + d * (hit - 0.0060)[:, None] + [0, 0, 1] * (edge + (gum - edge) * 0.25)[:, None])
    return facing(grid(name, np.array(out)), (0, 1, 0))


def mouth(h):
    """Teeth with their gums, as far as one sees them, and the tongue; light and detailed, with how they move."""
    out = []
    v, f, uv, (at, w) = fitted(h, SYSTEM / "teeth" / "teeth_base")
    v = v - [0, 0.0025, 0]  # or they show between closed lips
    m = painted("teeth", (1, 1, 1), image=picture("teeth", np.clip(pixels(SYSTEM / "teeth/teeth_base/teeth.png") * [1.45, 1.38, 1.26], 0, 1)))
    high = mesh("teeth_high", v, f, uv, m)
    moves = {k: (d[at] * w[..., None]).sum(1) for k, d in h.keys.items()}
    below = np.linalg.norm(moves["open"], axis=1)
    below = below > (below.min() + below.max()) / 2
    for name, k in (("upper", ~below), ("lower", below)):
        new = np.cumsum(k) - 1
        part = [tuple(new[i] for i in q) for q in f if all(k[i] for i in q)]
        o = arch(v[k], part, moves, name, 72 - 20 * h.shut)  # shorter, or the lamp from behind gleams on its ends in the corners of closed lips
        shift = [0, -0.0008, -0.0020] if name == "upper" else [0, -0.0010, -0.0006]  # the upper ones show a little below the lip
        b = Skin(v[k], part).bind(points(o))
        row = high.copy()
        row.data = high.data.copy()
        bpy.context.collection.objects.link(row)
        narrow, back = [1 - 0.2 * h.shut, 1, 1], [0, 0.006 * h.shut, 0]  # lips that close need teeth that don't stand in their corners
        if h.shut:  # and it is dark at the sides
            c, have = np.ones((len(row.data.vertices), 4), np.float32), row.data.color_attributes.get("tint")
            if have:
                have.data.foreach_get("color", c.ravel())
            tinted(row, c[:, :3] * (1 - 0.85 * step(0.0, 0.009, np.abs(points(row)[:, 0]) - 0.0265 + 0.02 * h.shut))[:, None])
        moved(row, points(row) * narrow - back + shift)
        moved(o, points(o) * narrow - back + shift)
        out.append((o, row, {n: Skin.carry(b, d[k]) for n, d in moves.items()}))
    bpy.data.objects.remove(high)
    # what is dark behind them, or one looks through the head: a bag open to the front, whose floor goes with the jaw
    c = np.array([0, v[:, 1].max() - 0.009, v[:, 2].mean()])
    turns, deep = np.linspace(0, 2 * math.pi, 11)[:-1], np.radians([0, 30, 58, 84])
    bag = np.array([[c + [0.034 * math.cos(a) * math.cos(t), -0.040 * math.sin(a), 0.0135 * math.cos(a) * math.sin(t)] for t in turns] for a in deep])
    o = grid("mouth", bag, painted("mouth", (0.17, 0.055, 0.055), tint=False), closed=True)
    inward = sum(np.array(q.normal) @ (c - [0, 0.012, 0] - np.array(q.center)) for q in o.data.polygons)
    if inward < 0:
        o.data.flip_normals()
    floor = step(0.006, -0.006, points(o)[:, 2] - c[2])[:, None]
    out.append((o, None, {n: d[~below].mean(0) * (1 - floor) + d[below].mean(0) * floor for n, d in moves.items()}))
    f = [a for a, _, g in h.faces if g == "helper-tongue"]
    v, f2, used = compact(h.v, f)
    o = mesh("tongue", v, f2)
    fine = finer(o, 1)
    fine.data.materials.append(painted("tongue", (0.80, 0.38, 0.36), grain=(600, 0.0006)))
    for q in (o, fine):  # as far back as the teeth
        moved(q, points(q) * [1 - 0.2 * h.shut, 1, 1] - [0, 0.006 * h.shut + 0.0015 * (h.shut > 0), 0])
    light = fewer(o, 230)
    b = Skin(v, f2).bind(points(light))
    out.append((light, fine, {k: Skin.carry(b, d[used]) for k, d in h.keys.items()}))
    bpy.data.objects.remove(o)
    return out

def braid(path, out, radius, turn=0.0, each=0.017, sides=6, fine=5):
    """Three strands plaited along a path; `out` says for each point which way is away from the head. Returns rows of points, one tube each."""
    path, out = np.asarray(path, float), np.asarray(out, float)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    n = max(8, int(s[-1] / each * 6 * fine / 2))
    q = np.linspace(0, s[-1], n)
    at = np.stack([np.interp(q, s, path[:, i]) for i in range(3)], 1)
    up = np.stack([np.interp(q, s, out[:, i]) for i in range(3)], 1)
    r = np.interp(q, s, radius) if np.ndim(radius) else np.full(n, radius)
    t = np.gradient(at, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    up = up - t * (up * t).sum(1, keepdims=True)
    up /= np.linalg.norm(up, axis=1, keepdims=True)
    side = np.cross(t, up)
    lines = []
    for k in range(3):
        a = q / (each * 2) * 2 * math.pi + k * 2 * math.pi / 3 + turn
        lines.append((at + side * (np.sin(a) * r * 0.56)[:, None] + up * (np.sin(2 * a) * r * 0.30)[:, None], r * 0.60, up))
    return lines


def half_pipe(path, out, radius, sides=4, base=-0.35, wave=None):
    """The light form of a braid: a strip bent over it, open below."""
    path, out = np.asarray(path, float), np.asarray(out, float)
    t = np.gradient(path, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    up = out - t * (out * t).sum(1, keepdims=True)
    up /= np.linalg.norm(up, axis=1, keepdims=True)
    side = np.cross(t, up)
    r = np.full(len(path), radius) if np.ndim(radius) == 0 else np.asarray(radius)
    rows = []
    for a in np.linspace(math.pi + 0.45, -0.45, sides + 1):
        rows.append(path + side * (np.cos(a) * r * 1.06)[:, None] + up * (np.sin(a) * r * 0.92)[:, None])
    return np.array(rows).transpose(1, 0, 2)


def joined(name, objects, mat=None):
    """One mesh from several, with the texture corners and tints they have."""
    v, f, u, t, m, base = [], [], [], [], [], 0
    mats = []
    for o in objects:
        p = points(o)
        v.append(p)
        for q in o.data.polygons:
            f.append(tuple(i + base for i in q.vertices))
            a = o.data.materials[q.material_index] if len(o.data.materials) else None
            if a not in mats:
                mats.append(a)
            m.append(mats.index(a))
        u.append(uvs(o) if o.data.uv_layers else np.zeros((sum(len(q.vertices) for q in o.data.polygons), 2)))
        c = o.data.color_attributes.get("tint")
        a = np.ones(len(p) * 4, np.float32)
        if c:
            c.data.foreach_get("color", a)
        t.append(a.reshape(-1, 4)[:, :3])
        base += len(p)
        bpy.data.objects.remove(o)
    o = mesh(name, np.concatenate(v), f, np.concatenate(u))
    for a in mats if mat is None else [mat]:
        if a is not None:
            o.data.materials.append(a)
    if mat is None:
        o.data.polygons.foreach_set("material_index", np.array(m, np.int32))
    return tinted(o, np.concatenate(t))


def soft_spots(v, spots):
    """Colours for corners: `spots` are (where, how large, colour it is multiplied with), those off the middle on both sides."""
    c = np.ones((len(v), 3))
    for at, r, col in spots:
        for s in (1, -1) if abs(at[0]) > 1e-4 else (1,):
            k = np.exp(-(((v - np.array(at) * [s, 1, 1]) / np.array(r)) ** 2).sum(1))[:, None]
            c *= 1 + (np.array(col) - 1) * k
    return c


def made(p, colours, moves):
    """All of it: pack, bake, put together, move, export, and look at what was exported. `colours`: of the eyes, and of the hair."""
    p.pack()
    p.bake(strip(p.size, *colours))
    save(ROOT / "target" / "scratch" / f"{p.name}_colour.png", p.colour)
    save(ROOT / "target" / "scratch" / f"{p.name}_relief.png", p.relief)
    p.finish()
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / "target" / "scratch" / f"{p.name}.blend"))
    moving(p.name, moves)


def moving(name, moves):
    """Adds the animations to the finished person, and exports."""
    arm = bpy.data.objects[name]
    moves(arm)
    export(name)
    view(name)


def exported(name):
    return ROOT / ("target/scratch" if "draft" in sys.argv else "assets/models") / f"{name}.glb"


def export(name):
    out = exported(name)
    s = bpy.context.scene
    s.render.fps, s.frame_start = 24, 0
    for b in bpy.data.objects[name].pose.bones:
        b.matrix_basis = Matrix()
    for fine in (84, 78, 72, 66):  # as fine as 3 MB allow
        bpy.ops.export_scene.gltf(
            filepath=str(out), export_format="GLB", export_image_format="JPEG", export_image_quality=fine, export_jpeg_quality=fine, export_animation_mode="NLA_TRACKS",
            export_force_sampling=True, export_frame_step=2, export_morph=True, export_morph_normal=True, export_morph_animation=False, export_vertex_color="ACTIVE", export_extras=False,
            export_lights=False, export_cameras=False,
        )
        smaller(out, np.mean([bpy.data.objects[name].data.bones[f"eye_{s}"].head_local for s in SIDES], 0))
        if out.stat().st_size < 3_000_000:
            break
    data = out.read_bytes()
    about = json.loads(data[20 : 20 + int.from_bytes(data[12:16], "little")])
    acc = about["accessors"]
    moves = {a["name"]: round(max(acc[x["input"]]["max"][0] for x in a["samplers"]), 3) for a in about["animations"]}
    tris = sum(acc[q["indices"]]["count"] // 3 for m in about["meshes"] for q in m["primitives"])
    print(f"{name}: {len(data) // 1024} KB, {tris} triangles, {[len(x['joints']) for x in about['skins']]} bones, {len(about['materials'])} materials, animations {moves}")
    print({m["name"]: m.get("extras", {}).get("targetNames") for m in about["meshes"]}, {i["name"]: about["bufferViews"][i["bufferView"]]["byteLength"] // 1024 for i in about["images"]})


def smaller(path, eyes):
    """Weights in bytes and turns in short numbers instead of floats: a fifth less, and nobody sees it. Also the last touch for mouth and nose;
    `eyes` is the middle between them."""
    data = path.read_bytes()
    n = int.from_bytes(data[12:16], "little")
    about, blob = json.loads(data[20 : 20 + n]), data[28 + n :]
    views = [blob[v.get("byteOffset", 0) : v.get("byteOffset", 0) + v["byteLength"]] for v in about["bufferViews"]]
    done = set()

    def change(i, how, kind):
        a = about["accessors"][i]
        if i in done or a["componentType"] != 5126 or "bufferView" not in a or a.get("byteOffset", 0):
            return
        done.add(i)
        views[a["bufferView"]] = how(np.frombuffer(views[a["bufferView"]], np.float32).reshape(-1, 4)).tobytes()
        a["componentType"], a["normalized"] = kind, True
        a.pop("min", None), a.pop("max", None)

    def eighths(w):
        q = np.round(w * 255).astype(int)
        q[np.arange(len(q)), q.argmax(1)] += 255 - q.sum(1)
        return q.astype(np.uint8)

    for m in about["meshes"]:
        for p in m["primitives"]:
            change(p["attributes"]["WEIGHTS_0"], eighths, 5121)
            if about["materials"][p["material"]]["name"].endswith("_wet"):
                # no lamp throws shadows in the game: one behind the head would shine on the teeth, so all in the mouth looks forward
                i = about["accessors"][p["attributes"]["NORMAL"]]["bufferView"]
                q = np.frombuffer(views[i], np.float32).reshape(-1, 3) * 0.25 + np.array([0, 0, -1], np.float32)
                views[i] = (q / np.linalg.norm(q, axis=1, keepdims=True)).astype(np.float32).tobytes()
            elif about["materials"][p["material"]]["name"].endswith("_skin"):
                # and it would shine through the head on the wings of the nose, the corners of the lips and the forehead at the hair, which therefore look forward too
                i, j = (about["accessors"][p["attributes"][x]]["bufferView"] for x in ("NORMAL", "POSITION"))
                q, at = (np.frombuffer(views[x], np.float32).reshape(-1, 3) for x in (i, j))
                x, y, z = np.abs(at[:, 0]), -at[:, 2] - eyes[1], at[:, 1] - eyes[2]
                nose, lips = step(0.030, 0.017, x) * step(-0.064, -0.054, z) * step(0.014, 0.0, z), step(0.040, 0.030, x) * step(-0.100, -0.090, z) * step(-0.058, -0.066, z)
                brow = step(0.045, 0.070, z) * step(-0.060, -0.030, y)
                k = np.maximum(np.maximum(nose, lips) * step(-0.005, 0.005, y), brow)
                q = np.column_stack([q[:, 0] * (1 - 0.6 * k), q[:, 1] * (1 - 0.6 * brow), q[:, 2] - 0.4 * k])
                views[i] = (q / np.linalg.norm(q, axis=1, keepdims=True)).astype(np.float32).tobytes()
    for a in about["animations"]:
        for c in a["channels"]:
            if c["target"]["path"] == "rotation":
                change(a["samplers"][c["sampler"]]["output"], lambda q: np.round(np.clip(q, -1, 1) * 32767).astype(np.int16), 5122)
    out = b""
    for v, b in zip(about["bufferViews"], views):
        v["byteOffset"], v["byteLength"] = len(out), len(b)
        out += b + bytes(-len(b) % 4)
    about["buffers"][0]["byteLength"] = len(out)
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    path.write_bytes(b"glTF" + (2).to_bytes(4, "little") + (28 + len(text) + len(out)).to_bytes(4, "little") + len(text).to_bytes(4, "little") + b"JSON" + text + len(out).to_bytes(4, "little") + b"BIN\0" + out)


def loaded(name):
    """The exported file, in an empty scene."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(exported(name)))
    arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    return arm, [o for o in bpy.data.objects if o.type == "MESH" and o.parent == arm]


def play(arm, name, second):
    a = next(a for a in bpy.data.actions if a.name.split(".")[0].startswith(name))
    for t in arm.animation_data.nla_tracks:
        t.mute = True
    arm.animation_data.action = a
    if a.slots:
        arm.animation_data.action_slot = a.slots[0]
    f = second * bpy.context.scene.render.fps
    bpy.context.scene.frame_set(int(f), subframe=f % 1)
    return a.frame_range[1] / bpy.context.scene.render.fps


def view(name):
    """Pictures of the exported file: the face from all sides and with each shape key, and moments of each animation."""
    arm, meshes = loaded(name)
    out = ROOT / "target" / "scratch"
    head = arm.matrix_world @ arm.data.bones["head"].head_local
    at = Vector((0, head.y + 0.03, head.z + 0.03))
    lamps(at)
    face = next(o for o in meshes if o.data.shape_keys)
    keys = face.data.shape_keys.key_blocks
    ps = []

    def take(where, *a, **k):
        ps.append(out / f"{name}_{len(ps)}.png")
        shoot(ps[-1], where, *a, **k)

    play(arm, "idle", 0)
    for turn, up in ((0, 0), (35, 4), (90, 0), (-40, -6)):
        take(at + Vector((0, 0, -0.03)), turn, up, 1.05, (412, 480), 28)
    for turn in (0, 40, 90, 180):
        take(Vector((0, 0, 0.86)), turn, 3, 3.6, (412, 480), 32)
    for k in SHAPES:
        keys[k].value = 1
        take(at, 12, 0, 0.75, (412, 480), 26)
        keys[k].value = 0
    take(at, 12, 0, 0.75, (412, 480), 26)
    take(at + Vector((0, 0.02, 0.03)), 15, 0, 0.32, (412, 480), 24)
    sheet(out / f"look_{name}.png", ps, 4)
    ps = []
    for move in ("idle", "talk", "work", "glad"):
        long = play(arm, move, 0)
        for i in range(8):
            play(arm, move, long * i / 8 if move != "glad" else long * i / 7)
            keys["open"].value = 0.5 if move == "talk" and i % 2 else 0
            keys["smile"].value = 0.8 * math.sin(i / 7 * math.pi) if move == "glad" else 0
            take(Vector((0, 0.1, 1.27)), 10, 4, 1.75, (300, 380), 32)
    sheet(out / f"moves_{name}.png", ps, 8)


# --- small things ---------------------------------------------------------------------------------


def frame(way, up=(0, 0, 1)):
    """Two directions across `way`: to the side, and up as far as that goes."""
    w = Vector(way).normalized()
    u = Vector(up)
    if abs(w.dot(u.normalized())) > 0.98:
        u = Vector((0, 1, 0))
    s = w.cross(u).normalized()
    return np.array(s), np.array(s.cross(w)), np.array(w)


def ring(name, at, way, radius, thick, mat, n=18, m=6, flat=1.0, tall=1.0):
    s, u, w = frame(way)
    a, b = np.arange(n) * 2 * math.pi / n, np.arange(m) * 2 * math.pi / m
    v = [[np.array(at) + (s * math.cos(p) + u * math.sin(p) * tall) * (radius + thick * math.cos(q) * flat) + w * thick * math.sin(q) for q in b] for p in a]
    v.append(v[0])
    v = np.array(v)
    faces, k = [], len(b)
    for i in range(n):
        for j in range(k):
            faces.append((i * k + j, i * k + (j + 1) % k, (i + 1) % n * k + (j + 1) % k, (i + 1) % n * k + j))
    return outward(mesh(name, v[:-1].reshape(-1, 3), faces, mat=mat))


def outward(o):
    """Makes all faces of a closed thing look out."""
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    return o


def turned_part(name, at, way, profile, mat, n=14):
    """Turned on a lathe: `profile` is pairs of (along, radius) from `at` along `way`."""
    s, u, w = frame(way)
    a = np.arange(n) * 2 * math.pi / n
    v = np.array([[np.array(at) + w * z + (s * math.cos(q) + u * math.sin(q)) * max(r, 1e-5) for q in a] for z, r in profile])
    o = outward(grid(name, v, mat, closed=True))
    sharp(o)
    return o


def sharp(o, angle=38):
    bm = bmesh.new()
    bm.from_mesh(o.data)
    for e in bm.edges:
        e.smooth = len(e.link_faces) != 2 or e.calc_face_angle(0) < math.radians(angle)
    bm.to_mesh(o.data)
    bm.free()
    return o


def block(name, size, at, mat, way=(0, 1, 0), up=(0, 0, 1), bevel=0.0015, taper=1.0):
    """A box with broken edges: `size` is to the side, along `way`, and up."""
    s, u, w = frame(way, up)
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    for v in bm.verts:
        k = taper if v.co.z > 0 else 1
        v.co = Vector(np.array(at) + s * v.co.x * size[0] * k + w * v.co.y * size[1] * k + u * v.co.z * size[2])
    if bevel:
        bmesh.ops.bevel(bm, geom=bm.edges[:], offset=bevel, segments=1, affect="EDGES", profile=0.5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat)
    return sharp(linked(name, me))


def collar(name, surface, centre, up, angles, profile, mat, down=None, start=0.4, inward=True, loops=8, clear=False):
    """A band laid round the neck (or a wrist, a waist): `profile` is pairs of (out, up) from where the plane meets the body.
    The last `down` rows lie down on `surface`, so far above it. `clear`: the band goes round what stands out, as a belt does."""
    at, way, u = round_body(surface, centre, up, angles, start, inward)
    closed = abs(abs(angles[-1] - angles[0]) - 2 * math.pi) < 1e-3
    if closed:
        at, way = at[:-1], way[:-1]
    at = smooth_row(at, loops, closed)
    if not closed:  # a row close to each end keeps the ends square when the detailed one is rounded
        at, way = (np.concatenate([a[:1], a[:1] * 0.86 + a[1:2] * 0.14, a[1:-1], a[-2:-1] * 0.14 + a[-1:] * 0.86, a[-1:]]) for a in (at, way))
    rows = []
    for out, high in profile:
        far = np.zeros(len(at))
        for j, (q, w) in enumerate(zip(at, way) if clear else ()):
            hit = surface.ray_cast(Vector(q + w * 0.06 + u * high), Vector(-w), 0.12)
            far[j] = 0.06 - hit[3] if hit[0] else 0
        near = [np.roll(far, k) for k in (-1, 0, 1)] if closed else [far]
        far = smooth_row(np.max(near, axis=0), 2, closed)[:, None]
        rows.append(at + way * (out + far) + u * high)
    rows = np.array(rows)
    for k, above in enumerate(down or ()):
        i = len(rows) - len(down) + k
        for j, q in enumerate(rows[i]):
            hit, n, *_ = surface.find_nearest(Vector(q))
            n = n if n.dot(Vector(way[j]) + Vector((0, 0, 0.5))) > 0 else -n
            rows[i, j] = np.array(hit + n * above)
        rows[i] = smooth_row(rows[i], 3, closed)
    return grid(name, rows, mat, closed=closed, ends=not closed and len(rows) > 6)


def facing(o, way):
    """Turns a sheet so that it looks towards `way`, on the whole."""
    n = np.zeros(3)
    for p in o.data.polygons:
        n += np.array(p.normal) * p.area
    if n @ np.array(way, float) < 0:
        o.data.flip_normals()
    return o


def facing_out(o, middle):
    """Turns a band so that it looks away from the line up through `middle`."""
    k = 0
    for p in o.data.polygons:
        d = np.array(p.center) - middle
        k += (p.normal.x * d[0] + p.normal.y * d[1]) * p.area
    if k < 0:
        o.data.flip_normals()
    return o


def boots(h, high, ease, name="boots"):
    """From the feet: smoothed until no toes are seen, flat below, with a sole."""
    o = tights(h, lambda c: c[:, 2] < high + 0.03, 2, lambda v: ease + 0.006 * step(0.12, 0.03, v[:, 2]), name)
    even(o, 25)
    cut(o, (0, 0, high), (0, 0, 1))
    v = points(o)
    v[:, 2] = np.where(v[:, 2] < 0.018, 0.0 + 0.2 * (v[:, 2] - 0.018), v[:, 2])
    v[:, 2] -= v[:, 2].min()
    n = normals(o)
    lip = np.exp(-(((v[:, 2] - 0.012) / 0.010) ** 2))
    v[:, :2] += n[:, :2] * (lip * 0.006)[:, None]
    v[:, 2] = np.where(v[:, 2] < 0.004, 0, v[:, 2])
    # creases where the ankle bends
    ank = np.exp(-(((v[:, 2] - 0.115) / 0.035) ** 2))
    v += n * (ank * 0.0028 * np.sin(v[:, 2] * 330 + 2.5 * np.sin(v[:, 1] * 40)))[:, None]
    v += n * (0.004 * np.exp(-(((v[:, 2] - high + 0.012) / 0.008) ** 2)))[:, None]
    moved(o, v)
    return o


def weights_at(p, o, at):
    """The whole piece moves as the skin at one place does."""
    w = p.worn([at])
    return np.repeat(w, len(o.data.vertices), 0)


def finer(o, levels=2):
    """The detailed form of a piece that was made of few faces."""
    c = o.copy()
    c.data = o.data.copy()
    bpy.context.collection.objects.link(c)
    c.modifiers.new("s", "SUBSURF").levels = levels
    me = bpy.data.meshes.new_from_object(c.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    c.modifiers.clear()
    c.data = me
    return c


# --- hair that lies in locks ----------------------------------------------------------------------


def fuzz(h, surface, middle, line, colour, mat, n=1500, long=0.010, seed=6, spread=5.0, turns=(-120, 120), way=None):
    """The fine hairs along the hairline (`line`: its height for a turn from the front, in degrees), so that it doesn't end like a cap."""
    chance = np.random.default_rng(seed)
    roots, ways, outs, lengths, colours = [], [], [], [], []
    for _ in range(n):
        a = chance.uniform(*turns)
        q = chance.beta(1.2, 2.2)
        u = math.radians(line(a) + 4 - q * spread * 2)
        d = np.array([math.sin(math.radians(a)) * math.cos(u), math.cos(math.radians(a)) * math.cos(u), math.sin(u)])
        hit = surface.ray_cast(Vector(middle + d * 0.4), Vector(-d))
        if not hit[0] or hit[3] > 0.36:
            continue
        roots.append(np.array(hit[0])), outs.append(np.array(hit[1]))
        ways.append(np.array([d[0] * 0.3 + chance.normal(0, 0.5), -0.6, 0.9 + chance.normal(0, 0.4)]) if way is None else way(d) + chance.normal(0, 0.3, 3))
        lengths.append(long * chance.uniform(0.5, 1.2) * (1 - 0.6 * q))
        colours.append(np.array(colour) * chance.uniform(0.8, 1.5))
    return strokes("fuzz", roots, ways, outs, lengths, 0.00040, linear(np.array(colours)), mat, lift=0.0002, segments=2)


def under_hair(v, middle, line, colour):
    """Tints for the skin of the head: `colour` where hair grows, so that none of it shines through."""
    q = v - middle
    up, turn = np.degrees(np.arctan2(q[:, 2], np.hypot(q[:, 0], q[:, 1]))), np.degrees(np.arctan2(q[:, 0], q[:, 1]))
    return 1 + (np.array(colour) - 1) * step(0.5, 7, up - line(turn))[:, None]


def locks(name, skull, middle, roots, flow, long, wide, lift, chance, steps=5, colour=(1, 1, 1), dark=0.42, curl=0.0, hug=0.0012, ridge=0.35, bands=9, clear=None, flat=False):
    """Hair as many pointed strips that lie over one another. `roots` are ways from `middle` to where each begins, `flow(place, way out)` is
    where the hair goes there; `long`, `wide` and `lift` are functions of the root (its way). Returns the piece, its texture corners being on
    the painted strands, and its colours: dark at the root and below, light at the end. `flat`: without a ridge, for half the triangles."""
    v, f, uv, shade = [], [], [], []
    for r in roots:
        r = np.array(r, float)
        r /= np.linalg.norm(r)
        l, w, up = long(r) * chance.uniform(0.8, 1.15), wide(r) * chance.uniform(0.75, 1.25), lift(r) * chance.uniform(0.6, 1.3)
        hit = skull.ray_cast(Vector(middle + r * 0.4), Vector(-r))
        if not hit[0]:
            continue
        p, n = np.array(hit[0]), np.array(hit[1])
        jitter = chance.normal(0, 0.16, 3)
        spine, outs, sides = [], [], []
        d = None
        for i in range(steps + 1):
            t = i / steps
            g = np.array(flow(p, n), float) + jitter
            g = g - n * (g @ n)
            g /= np.linalg.norm(g) + 1e-9
            d = g if d is None else d * 0.35 + g * 0.65
            s = np.cross(d, n)
            s /= np.linalg.norm(s) + 1e-9
            spine.append(p + n * (hug + up * math.sin(math.pi * min(1.0, 0.12 + 0.78 * t)) + curl * t * t)), outs.append(n), sides.append(s)
            q = p + d * l / steps
            a = q - middle
            a /= np.linalg.norm(a)
            hit = skull.ray_cast(Vector(middle + a * 0.4), Vector(-a))
            if hit[0] and np.linalg.norm(np.array(hit[0]) - q) < 0.03:
                p, n = np.array(hit[0]), np.array(hit[1])
            else:
                p = q
        base, band = len(v), chance.integers(0, bands) / bands
        tone = np.array(colour) * chance.uniform(0.80, 1.18)
        for i in range(steps + 1):
            t = i / steps
            k = w / 2 * np.interp(t, [0, 0.25, 0.7, 1], [0.7, 1.0, 0.85, 0.12])
            for c, h in ((-1, 0), (1, 0)) if flat else ((-1, 0), (0, 1), (1, 0)):
                v.append(spine[i] + sides[i] * c * k + outs[i] * (h * k * ridge))
                shade.append(tone * (dark + (1 - dark) * min(1, t * 1.7)) * (1.0 if h else 0.82))
        for i in range(steps):
            for c in (0,) if flat else (0, 1):
                a = base + i * (2 if flat else 3) + c
                f.append((a, a + 1, a + 3, a + 2) if flat else (a, a + 1, a + 4, a + 3))
                for q in ((i, c), (i, c + 1 + flat), (i + 1, c + 1 + flat), (i + 1, c)):
                    uv.append(swatch("strands", (0.02 + 0.96 * q[0] / steps, band + (0.05 + 0.45 * q[1]) / bands)))
    o = mesh(name, v, f, np.array(uv))
    o.data.update()
    k = sum((np.array(q.normal) @ (np.array(q.center) - middle)) > 0 for q in o.data.polygons)
    if k < len(o.data.polygons) / 2:
        o.data.flip_normals()
    return o, np.clip(np.array(shade), 0, 1)


def mass(name, skull, middle, line, thick, chance, flow, strands, mat, tone=(0.3, 0.3, 0.3), long=0.034, wide=0.0019, columns=48, rows=13, back=0.25, edge=0.010, sunk=0.0015):
    """Combed hair as one body: it rises out of the skin along `line` to `thick(way)` above it. What is baked on it are `strands` fine
    ones lying the way of `flow`; `sunk` is how deep it begins under the skin. Returns the light and the detailed piece, and what other hair can lie on."""
    def shell(n, m):
        out = np.zeros((m, n, 3))
        for k, a in enumerate(np.linspace(-180, 180, n + 1)[:-1]):
            low = float(line(a))
            for i, t in enumerate(np.linspace(0, 1, m)):
                u, w = math.radians(low + (89.0 - low) * t**1.15), math.radians(a)
                d = np.array([math.sin(w) * math.cos(u), math.cos(w) * math.cos(u), math.sin(u)])
                d = d + np.array([0, -back, 0]) * t**2  # all comes together at the crown, not on top
                d /= np.linalg.norm(d)
                hit = skull.ray_cast(Vector(middle + d * 0.4), Vector(-d))
                p = np.array(hit[0])
                far = math.radians((89.0 - low) * t**1.15) * 0.1
                out[i, k] = p + d * (thick(d) * (1 - math.exp(-far / edge)) - sunk * math.exp(-far / 0.004))
        o = grid(name, out, closed=True)
        facing_out(o, middle)
        return o

    low, high = shell(columns, rows), shell(columns * 2, rows * 2)
    even(high, 2)
    top = BVHTree.FromPolygons([tuple(q) for q in points(high)], [tuple(q.vertices) for q in high.data.polygons])
    tinted(high, np.tile(np.array(tone) * 0.35, (len(high.data.vertices), 1)))
    high.data.materials.append(mat)
    ways = chance.normal(0, 1, (strands * 3, 3))
    ways /= np.linalg.norm(ways, axis=1, keepdims=True)
    up, turn = np.degrees(np.arcsin(ways[:, 2])), np.degrees(np.arctan2(ways[:, 0], ways[:, 1]))
    ways = ways[up > line(turn) + 0.5][:strands]
    fine, shade = locks(name + "_strands", top, middle, ways, flow, lambda r: long, lambda r: wide, lambda r: 0.0011, chance, steps=4, dark=0.40, ridge=0.5, hug=0.0002)
    shade = shade * np.array(tone) * np.repeat(chance.choice([0.55, 0.85, 1.1, 1.6], len(shade) // 15 + 1, p=[0.2, 0.35, 0.3, 0.15]), 15)[: len(shade), None]
    fine.data.materials.append(mat)
    return low, [high, tinted(fine, shade)], top


def scattered(n, chance, keep):
    """Ways in all directions, evenly spread, those for which `keep(turn from the front, height)` is true: degrees, right is positive."""
    out, k = [], 0
    golden = math.pi * (3 - math.sqrt(5))
    big = 4000
    for i in range(big):
        z = 1 - 2 * (i + 0.5) / big
        a = i * golden
        r = math.sqrt(1 - z * z)
        out.append((r * math.sin(a), r * math.cos(a), z))
    out = [w for w in out if keep(math.degrees(math.atan2(w[0], w[1])), math.degrees(math.asin(w[2])))]
    pick = np.linspace(0, len(out) - 1, min(n, len(out))).round().astype(int)
    out = np.array(out)[pick] + chance.normal(0, 0.03, (len(pick), 3))
    return out[np.argsort(out[:, 2])]


def lined(h, v, wide=0.0014, dark=(0.30, 0.24, 0.24), lower=0.5):
    """Colours for the skin near the rims of the lids: darker where the lashes grow."""
    c = np.ones((len(v), 3))
    for rows, k in ((UPPER, 1.0), (LOWER, lower)):
        for r in (rows[0], mirrored(h, rows)[0]):
            line = curve(h.v[r], 50)
            near = np.min(np.linalg.norm(v[:, None] - line[None], axis=2), axis=1) if len(v) < 5000 else distance(v, line)
            c *= 1 + (np.array(dark) - 1) * (np.exp(-((near / wide) ** 2)) * k)[:, None]
    return c


def distance(v, line):
    """From each corner to the nearest of the points of a line."""
    t = kdtree.KDTree(len(line))
    for i, p in enumerate(line):
        t.insert(p, i)
    t.balance()
    lo, hi = line.min(0) - 0.02, line.max(0) + 0.02
    out = np.full(len(v), 1.0)
    for i in np.nonzero(((v > lo) & (v < hi)).all(1))[0]:
        out[i] = t.find(v[i])[2]
    return out


def face(p, h, flesh, spots, extra=(), count=6900, below=-0.035, density=2.1, lash=None, zone=None, sculpt=None, paint=None, ao=0.7, throat=False):
    """Head and neck, eyes, lashes, teeth and tongue. `extra`: more detailed things to bake on the skin. With `throat` the neck keeps its shape
    when `count` is hardly enough for the face: the back of the mouth, which nobody sees, gives some of its triangles. Returns the light head."""
    neck, e = h.middle("joint-neck"), h.middle("joint-r-eye")
    low, high, used = bodypart(h, "head", lambda c: c[2] > neck[2] + below - 0.25 * (c[1] - neck[1]) and abs(c[0]) < 0.14, 3)
    v = points(high)
    high.data.materials.append(flesh)
    teeth = np.concatenate([h.v[h.groups[f"helper-{n}-teeth"]] for n in ("upper", "lower")])
    inside = np.linalg.norm((v - [0, teeth[:, 1].max() - 0.027, teeth[:, 2].mean()]) / [0.031, 0.0305, 0.018], axis=1)
    dark = 1 + (np.array([0.30, 0.13, 0.12]) - 1) * step(1.06, 0.92, inside)[:, None]
    tinted(high, lined(h, v) * soft_spots(v, spots) * (paint(v) if paint else 1) * dark)
    if sculpt:
        moved(high, v + normals(high) * sculpt(v)[:, None])
    zone = zone or (lambda v: np.clip(step(e[1] - 0.05, e[1] - 0.10, v[:, 1]) + step(e[2] - 0.115, e[2] - 0.135, v[:, 2]) + step(e[2] + 0.065, e[2] + 0.085, v[:, 2]), 0, 1))
    if throat:
        free = zone

        def zone(v):
            q = v - [0, e[1], e[2]]
            mouth_ = step(0.042, 0.038, np.abs(q[:, 0])) * step(0.004, -0.002, q[:, 1]) * step(-0.108, -0.104, q[:, 2]) * step(-0.028, -0.034, q[:, 2])
            low = step(-0.100, -0.125, q[:, 2]) * step(neck[2] - 0.07, neck[2] - 0.05, v[:, 2])
            w = np.maximum(free(v), mouth_)
            return w * (1 - low) + np.minimum(w, 0.1) * low
    light = fewer(low, count, zone)
    surface = tree(low)
    bpy.data.objects.remove(low)
    light.name = "head"
    p.part(light, [high, *[x(surface) for x in extra]], "skin", density, face=True, ao=ao)
    for o, fine, d in mouth(h):
        p.part(o, fine, "wet", 1.6 if o.name in ("upper", "lower") else 0.6, layer=o.name, bone="head", deltas=d, ao=0.15, reach=0.0045)
    ink, moves = lashes(h, **(lash or {}))
    v = points(ink)
    w = p.bones.only(len(v), "head")
    for s, k in lid_follow(h, np.repeat(v[::3], 3, 0)).items():
        w = w * (1 - k[:, None]) + p.bones.only(len(v), "eye_" + s) * k[:, None]
    p.part(ink, None, "hair", placed=True, weights=w, deltas=moves)
    for s in SIDES:
        c = h.middle(f"joint-{s}-eye")
        r = np.linalg.norm(h.v[h.groups[f"helper-{s}-eye"]] - c, axis=1).max()
        v, f, uv = eyeball(c, r)
        p.part(mesh("eye_" + s, v, f, swatch("eye", uv)), None, "eye", placed=True, bone="eye_" + s)
    return light


def scalp(h):
    return BVHTree.FromPolygons([tuple(q) for q in h.on], [a for a, _, g in h.faces if g == "body"])


def webbing(name, surface, keys, wide, mat, thick=0.003, n=16, over=0.001, up=None):
    """A strap laid on what is below it, through points near its surface."""
    path = curve(keys, n)
    at, out = [], []
    for q in path:
        hit, nor, *_ = surface.find_nearest(Vector(q))
        nor = np.array(nor)
        at.append(np.array(hit)), out.append(nor)
    at, out = smooth_row(at, 3), smooth_row(out, 3)
    t = np.gradient(at, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True) + 1e-12
    out = out - t * (out * t).sum(1, keepdims=True)
    out /= np.linalg.norm(out, axis=1, keepdims=True)
    s = np.cross(t, out)
    w = wide / 2
    high = {}
    for a in (-1, 1):  # each edge lies on what is below it there
        row = []
        for q, n_, x in zip(at, out, s):
            hit = surface.ray_cast(Vector(q + x * a * w + n_ * 0.05), Vector(-n_), 0.09)
            row.append(0.05 - hit[3] if hit[0] else 0.0)
        high[a] = smooth_row(np.maximum(np.array(row), smooth_row(np.array(row), 3)), 2)[:, None]
    rows = [at + s * a * w + out * (high[1 if a > 0 else -1] + over + b * thick) for a, b in ((-1, -0.3), (-0.94, 1), (0.94, 1), (1, -0.3))]
    o = grid(name, np.array(rows), mat)
    k = sum(np.array(q.normal) @ out[min(n - 1, i % (n - 1))] for i, q in enumerate(o.data.polygons))
    if k < 0:
        o.data.flip_normals()
    return sharp(o)


def over_shoulder(surface, xs, front, back, middle, ahead=0.02):
    """Points for a strap that goes from the height `front` up the chest, over the shoulder and down the back to `back`.
    `xs`: how far to the side it is in front, on the shoulder, behind. `middle`: the height it turns round."""
    out = []
    for t in np.linspace(0, 1, 15):
        x = np.interp(t, [0, 0.35, 0.5, 1], [xs[0], (xs[0] + xs[1]) / 2, xs[1], xs[2]])
        if t < 0.35 or t > 0.65:
            y = 1 if t < 0.5 else -1
            z = np.interp(t, [0, 0.35], [front, middle]) if y > 0 else np.interp(t, [0.65, 1], [middle, back])
            start, way = (x, ahead + y * 0.35, z), (0, -y, 0)
        else:
            a = (t - 0.35) / 0.30 * math.pi
            way = np.array([0, -math.cos(a), -math.sin(a)])
            start = np.array([x, ahead, middle]) - way * 0.35
        hit = surface.ray_cast(Vector(start), Vector(way))
        if hit[0]:
            out.append(np.array(hit[0]))
    return smooth_row(np.array(out), 2)


def placed_on(surface, start, way):
    """Where a line meets a surface, and which way is out there."""
    hit = surface.ray_cast(Vector(start), Vector(way))
    if not hit[0]:
        hit = surface.find_nearest(Vector(start))
    n = np.array(hit[1])
    return np.array(hit[0]), n if n @ np.array(way, float) < 0 else -n


def pouch(at, out, size, mat, flap, snap, up=(0, 0, 1), sink=0.004):
    """A bag on a belt: `size` is wide, deep, high. Returns body, flap and snap."""
    w, d, t = size
    s, u, o = frame(out, up)
    mid = np.array(at) + o * (d / 2 - sink)
    a = block("bag", (w, d, t), mid, mat, way=out, up=up, bevel=min(w, d, t) * 0.16)
    b = block("flap", (w * 1.06, d * 1.10, t * 0.36), mid + u * t * 0.36, flap, way=out, up=up, bevel=min(w, d, t) * 0.12)
    c = turned_part("snap", mid + u * t * 0.26 + o * d * 0.55, out, [(0, t * 0.055), (0.0015, t * 0.05), (0.0018, 0)], snap, 8)
    return [a, b, c]


def hanging(p, v, top, low):
    """What hangs below `top` goes with the hips, and further down with the bones of the coat."""
    w = p.worn(v)
    k = step(top + 0.04, top - 0.02, v[:, 2])[:, None] * (np.abs(v[:, 0:1]) < 0.30)
    hip = p.bones.only(len(v), "pelvis")
    tail = np.zeros_like(w)
    for s, x in SIDES.items():
        for f, y in (("f", 1), ("b", -1)):
            q = step(-0.06, 0.06, v[:, 0] * x) * step(-0.07, 0.09, v[:, 1] * y - 0.02 * y)
            if f"coat_{f}{s}" in p.bones.names:
                tail[:, p.bones.names.index(f"coat_{f}{s}")] = q
    tail /= np.maximum(tail.sum(1, keepdims=True), 1e-9)
    down = step(top - 0.02, low, v[:, 2])[:, None]
    return w * (1 - k) + (hip * (1 - down) + tail * down) * k


HAIR = ((0.06, 0.05, 0.05), (0.13, 0.105, 0.10), (0.24, 0.20, 0.19))
