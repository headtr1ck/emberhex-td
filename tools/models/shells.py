"""What is left of the creatures: a light shell of each, for when they are dead.

Made from the finished models, after all of them: run in Blender like the others. Each shell has a few
hundred triangles, the same bones in the same order, and one colour a corner instead of textures. All
go into one file, `assets/models/shells.glb`, as meshes with the names of the creatures."""

import json
import struct
import sys
import tempfile
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.kdtree import KDTree

ROOT = Path(__file__).resolve().parents[2]
FEW = {"swarmling": 240, "shard": 260, "burrower": 900, "queen": 1000, "titan": 1000, "hulk": 1000, "hollow": 1100}
USUAL = 420
KINDS = {5120: "i1", 5121: "u1", 5122: "<i2", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
WIDE = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


class Model:
    """A glTF file, as far as it is needed here."""

    def __init__(self, path):
        data = path.read_bytes()
        n = struct.unpack("<I", data[12:16])[0]
        self.about, self.data = json.loads(data[20 : 20 + n]), data[28 + n :]

    def view(self, i):
        v = self.about["bufferViews"][i]
        return self.data[v.get("byteOffset", 0) : v.get("byteOffset", 0) + v["byteLength"]]

    def values(self, i):
        a = self.about["accessors"][i]
        got = np.frombuffer(self.view(a["bufferView"]), KINDS[a["componentType"]], a["count"] * WIDE[a["type"]], a.get("byteOffset", 0))
        got = got.reshape(a["count"], -1)
        return got / np.iinfo(got.dtype).max if a.get("normalized") else got

    def picture(self, texture):
        """The picture of a texture, its rows from the top."""
        image = self.about["images"][self.about["textures"][texture]["source"]]
        with tempfile.NamedTemporaryFile(suffix=".jpg") as f:
            f.write(self.view(image["bufferView"]))
            f.flush()
            i = bpy.data.images.load(f.name)
            got = np.empty(len(i.pixels), np.float32)
            i.pixels.foreach_get(got)
            got = got.reshape(i.size[1], i.size[0], -1)[::-1, :, :3]
            bpy.data.images.remove(i)
        return got


def linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def dots(model, part, dice, many=60000):
    """Places all over a part of the model, and the colour of each: its own, darker where it lies deep."""
    where = part["attributes"]
    at, uv = model.values(where["POSITION"]), model.values(where["TEXCOORD_0"])
    faces = model.values(part["indices"]).reshape(-1, 3).astype(int)
    a, b, c = (at[faces[:, i]] for i in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1)
    which = dice.choice(len(faces), many, p=area / area.sum())
    u, v = dice.random((2, many))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    mix = np.stack([1 - u - v, u, v], 1)[:, :, None]
    spot = (uv[faces[which]] * mix).sum(1) % 1
    look = model.about["materials"][part["material"]]
    seen = lambda p: p[(spot[:, 1] * p.shape[0]).astype(int) % p.shape[0], (spot[:, 0] * p.shape[1]).astype(int) % p.shape[1]]
    colour = linear(seen(model.picture(look["pbrMetallicRoughness"]["baseColorTexture"]["index"])))
    if "occlusionTexture" in look:
        colour = colour * seen(model.picture(look["occlusionTexture"]["index"]))[:, :1]
    return (at[faces[which]] * mix).sum(1), colour


def thin(name, at, faces, joints, weights, few):
    """The same outline with few triangles; the weights of the bones go along."""
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(at.tolist(), [], faces.tolist())
    o = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(o)
    bpy.context.view_layer.objects.active = o
    bones = int(joints.max()) + 1
    groups = [o.vertex_groups.new(name=str(i)) for i in range(bones)]
    for i in range(len(at)):
        for j, w in zip(joints[i], weights[i]):
            if w > 0:
                groups[int(j)].add([i], float(w), "ADD")
    for kind, more in (("WELD", {"merge_threshold": 1e-5}), ("DECIMATE", {}), ("TRIANGULATE", {})):
        m = o.modifiers.new(kind, kind)
        for k, v in more.items():
            setattr(m, k, v)
        if kind == "DECIMATE":
            m.ratio = few / sum(len(p.vertices) - 2 for p in o.data.polygons)
        with bpy.context.temp_override(object=o, active_object=o):
            bpy.ops.object.modifier_apply(modifier=m.name)
    mesh = o.data
    at = np.array([v.co[:] for v in mesh.vertices], "<f4")
    normal = np.array([v.normal[:] for v in mesh.vertices], "<f4")
    faces = np.array([p.vertices[:] for p in mesh.polygons], "<u2")
    joints, weights = np.zeros((len(at), 4), "u1"), np.zeros((len(at), 4), "<f4")
    for i, v in enumerate(mesh.vertices):
        best = sorted(((g.weight, g.group) for g in v.groups), reverse=True)[:4]
        total = sum(w for w, _ in best)
        for k, (w, g) in enumerate(best):
            joints[i, k], weights[i, k] = g, w / total
    return at, normal, faces, joints, weights


def shell(name):
    model, dice = Model(ROOT / f"assets/models/{name}.glb"), np.random.default_rng(1)
    parts = [p for m in model.about["meshes"] for p in m["primitives"]]
    at, faces, joints, weights, spots, colours = [], [], [], [], [], []
    for p in parts:
        faces.append(model.values(p["indices"]).reshape(-1, 3).astype(int) + sum(map(len, at)))
        for to, what in ((at, "POSITION"), (joints, "JOINTS_0"), (weights, "WEIGHTS_0")):
            to.append(model.values(p["attributes"][what]))
        s, c = dots(model, p, dice)
        spots.append(s)
        colours.append(c)
    whole = [np.concatenate(x) for x in (at, faces, joints, weights)]
    at, normal, faces, joints, weights = thin(name, *whole, FEW.get(name, USUAL))
    # each corner takes the mean colour of what is nearest to it
    tree = KDTree(len(at))
    for i, p in enumerate(at):
        tree.insert(Vector(p), i)
    tree.balance()
    total = np.zeros((len(at), 4))
    for s, c in zip(np.concatenate(spots)[::4], np.concatenate(colours)[::4]):
        total[tree.find(Vector(s))[1]] += (*c, 1)
    bare = total[:, 3] == 0
    total[bare] = (*total[:, :3].sum(0), total[:, 3].sum())
    colour = np.concatenate([total[:, :3] / total[:, 3:], np.ones((len(at), 1))], 1)
    print(f"{name}: {len(faces)} triangles, {len(at)} corners, from {len(whole[1])}")
    return {
        "POSITION": at,
        "NORMAL": normal,
        "COLOR_0": np.round(colour * 65535).astype("<u2"),
        "JOINTS_0": joints,
        "WEIGHTS_0": weights,
    }, faces


def write(shells, path):
    data, views, values, meshes = b"", [], [], []

    def put(a, **more):
        nonlocal data
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": a.nbytes})
        data += a.tobytes() + bytes(-a.nbytes % 4)
        kind = next(k for k, v in KINDS.items() if np.dtype(v) == a.dtype)
        values.append({"bufferView": len(views) - 1, "componentType": kind, "count": len(a), **more})
        return len(values) - 1

    for name, (corners, faces) in shells.items():
        where = {}
        for what, a in corners.items():
            more = {"min": a.min(0).tolist(), "max": a.max(0).tolist()} if what == "POSITION" else {}
            where[what] = put(a, type=f"VEC{a.shape[1]}", **more, **({"normalized": True} if what == "COLOR_0" else {}))
        meshes.append({"name": name, "primitives": [{"attributes": where, "indices": put(faces.reshape(-1), type="SCALAR")}]})
    # (without bones to hang on, the game's engine would leave out which bone is which; any will do)
    bones = [{"name": f"bone_{i}"} for i in range(40)]
    nodes = bones + [{"name": m["name"], "mesh": i, "skin": 0} for i, m in enumerate(meshes)]
    about = {
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": list(range(len(nodes)))}],
        "nodes": nodes,
        "skins": [{"joints": list(range(len(bones)))}],
        "meshes": meshes,
        "accessors": values,
        "bufferViews": views,
        "buffers": [{"byteLength": len(data)}],
    }
    text = json.dumps(about, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    whole = struct.pack("<II", len(text), 0x4E4F534A) + text + struct.pack("<II", len(data), 0x004E4942) + data
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, 12 + len(whole)) + whole)
    print(f"{path.name}: {path.stat().st_size // 1024} KB")


bpy.ops.wm.read_factory_settings(use_empty=True)
# (the people of the station have bones, too, but nobody kills them)
OTHERS = ("shells", "nwosu", "reyes", "tally", "varga")
CREATURES = sorted(p.stem for p in (ROOT / "assets/models").glob("*.glb") if p.stem not in OTHERS and "skins" in Model(p).about)
write({name: shell(name) for name in CREATURES}, ROOT / "assets/models/shells.glb")
