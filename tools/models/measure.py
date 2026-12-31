"""Measures the creatures' models over a whole step of their walk, for `Enemy::body` in `crates/sim/src/kinds.rs`.

    python3 tools/models/measure.py [crawler ...]

prints, in hexes and as the model was made: how far it reaches to the side near the ground and at all, how
far ahead and back, and how tall it is. Where the legs end and the flank begins one has to see for oneself.
"""
import json
import struct
import sys
from pathlib import Path

import numpy as np

MODELS = Path(__file__).resolve().parents[2] / "assets/models"
KINDS = """crawler skitterer swarmling shellback spore manta mender brood wraith magmite burrower queen titan
husk shard geode warden siphon hulk hollow""".split()
TYPES = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
PARTS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
LOW = 0.26  # the walls of a canyon are so high


def read(path):
    data = path.read_bytes()
    size = struct.unpack("<I", data[12:16])[0]
    about, rest = json.loads(data[20 : 20 + size]), data[28 + size :]

    def values(i):
        a = about["accessors"][i]
        view = about["bufferViews"][a["bufferView"]]
        start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        kind, n = np.dtype(TYPES[a["componentType"]]), PARTS[a["type"]]
        step = view.get("byteStride") or n * kind.itemsize
        rows = np.ndarray((a["count"], n), kind, rest, start, (step, kind.itemsize))
        return rows / np.iinfo(kind).max if a.get("normalized") else rows

    return about, values


def matrix(move, turn, scale):
    x, y, z, w = turn / np.linalg.norm(turn)
    m = np.eye(4)
    m[:3, :3] = np.array(
        [
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
        ]
    ) * np.array(scale)
    m[:3, 3] = move
    return m


def walk(path, pictures=16):
    """All points of a model, in each of so many moments of its walk."""
    about, values = read(path)
    nodes = about["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
    clip = next(a for a in about["animations"] if a["name"] == "walk")
    tracks = [
        (c["target"], values(s["input"])[:, 0], values(s["output"]).astype(float))
        for c in clip["channels"]
        for s in [clip["samplers"][c["sampler"]]]
    ]
    whole = max(t[-1] for _, t, _ in tracks)
    points = []
    for n in range(pictures):
        now = whole * n / pictures
        rest = {"translation": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]}
        pose = [{k: np.array(node.get(k, v), float) for k, v in rest.items()} for node in nodes]
        for target, times, keys in tracks:
            i = int(np.clip(np.searchsorted(times, now) - 1, 0, len(times) - 1))
            j = min(i + 1, len(times) - 1)
            part = np.clip((now - times[i]) / (times[j] - times[i]), 0, 1) if j > i else 0
            other = -keys[j] if target["path"] == "rotation" and keys[i] @ keys[j] < 0 else keys[j]
            pose[target["node"]][target["path"]] = keys[i] * (1 - part) + other * part

        def place(i):
            own = matrix(*pose[i].values())
            return place(parent[i]) @ own if i in parent else own

        for i, node in enumerate(nodes):
            for part in about["meshes"][node["mesh"]]["primitives"] if "mesh" in node else []:
                has = part["attributes"]
                at = np.c_[values(has["POSITION"]), np.ones(about["accessors"][has["POSITION"]]["count"])]
                if "skin" in node:
                    skin = about["skins"][node["skin"]]
                    back = values(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
                    bones = np.stack([place(j) @ b for j, b in zip(skin["joints"], back)])
                    at = np.einsum("vk,vkab,vb->va", values(has["WEIGHTS_0"]), bones[values(has["JOINTS_0"])], at)
                else:
                    at = at @ place(i).T
                points.append(at[:, :3])
    return np.concatenate(points)


for name in sys.argv[1:] or KINDS:
    x, y, z = walk(MODELS / f"{name}.glb").T
    low = np.abs(x[y < LOW]).max(initial=0)
    print(f"{name:10} aside {low:.3f} low, {np.abs(x).max():.3f} at all; ahead {-z.min():.3f}, back {z.max():.3f}; tall {y.max():.2f}")
