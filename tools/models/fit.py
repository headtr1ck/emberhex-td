"""Measures in the finished files whether the people fit together: whether a hand goes into the other, into an arm or into the body, where
Reyes' finger is on his display, and whether a collar stays with the chest and the neck inside the collar.

    flatpak run org.blender.Blender --background --factory-startup --python "$PWD/tools/models/fit.py" -- nwosu

looks at every picture of each animation, and for the hands also at what the game shows between two of them: it goes over from any moment of
one into the beginning of the other within `FADE` seconds, from `glad` only when that is nearly over. All is in millimetres.
With `draft` it takes the file from `target/scratch`.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mathutils import Quaternion
from mathutils.bvhtree import BVHTree
from people import *

FADE = 0.45
CLIPS = ("idle", "talk", "work", "glad")
DEEP = 0.03  # what lies further below a surface is on its other side, not in it
ARM = ("hand", "index", "middle", "ring", "pinky", "thumb")


class Model:
    """Corners, faces and bones of the finished file, and the turns of the bones in each picture of each animation."""

    def __init__(self, name):
        self.arm, meshes = loaded(name)
        bones = self.arm.data.bones
        self.names = [b.name for b in bones]
        self.order = {n: i for i, n in enumerate(self.names)}
        self.up = [self.order[b.parent.name] if b.parent else -1 for b in bones]
        self.rest = np.array([b.matrix_local for b in bones])
        self.back = np.linalg.inv(self.rest)
        self.own = np.array([(b.parent.matrix_local.inverted() if b.parent else Matrix()) @ b.matrix_local for b in bones])
        v, w, f, kind, n = [], [], [], [], 0
        for o in meshes:
            o.data.calc_loop_triangles()
            k = np.zeros((len(o.data.vertices), len(self.names)))
            group = [self.order[g.name] for g in o.vertex_groups]
            for q in o.data.vertices:
                for g in q.groups:
                    k[q.index, group[g.group]] = g.weight
            m = np.array(self.arm.matrix_world.inverted() @ o.matrix_world)
            v.append(points(o) @ m[:3, :3].T + m[:3, 3])
            w.append(k / k.sum(1, keepdims=True))
            f.append(np.array([t.vertices for t in o.data.loop_triangles]) + n)
            kind += [o.material_slots[t.material_index].material.name.split(".")[0].split("_")[-1] for t in o.data.loop_triangles]
            n += len(k)
        self.kind = np.array(kind)  # of each face: cloth, skin, metal, …
        self.v, self.w, self.f = np.concatenate(v), np.concatenate(w), np.concatenate(f)
        self.most = np.array(self.names)[self.w.argmax(1)]
        self.clips = {c: self.clip(c) for c in CLIPS}

    def clip(self, name):
        """Turns and places of all bones, 24 times a second."""
        long = play(self.arm, name, 0)
        out = []
        for i in range(int(round(long * 24)) + 1):
            play(self.arm, name, i / 24)
            out.append([(*b.rotation_quaternion, *b.location) for b in self.arm.pose.bones])
        return np.array(out)

    def at(self, name, second):
        c = self.clips[name]
        i = second * 24
        i = min(i, len(c) - 1) if name == "glad" else i % (len(c) - 1)
        return mixed(c[int(i)], c[min(int(i) + 1, len(c) - 1)], i % 1)

    def posed(self, pose):
        """Where all corners are, and a turn with a place for each bone."""
        m = np.zeros((len(pose), 4, 4))
        for i, (p, up) in enumerate(zip(pose, self.up)):
            own = self.own[i] @ np.array(Matrix.LocRotScale(Vector(p[4:]), Quaternion(p[:4]), None))
            m[i] = m[up] @ own if up >= 0 else own
        k = (self.w @ (m @ self.back).reshape(len(m), 16)).reshape(-1, 4, 4)
        return np.einsum("vij,vj->vi", k[:, :3, :3], self.v) + k[:, :3, 3], m

    def faces(self, *bones):
        """The faces that go with these bones."""
        on = np.isin(self.most, [n for n in self.names if n.startswith(bones)])
        return self.f[on[self.f].all(1)]


def mixed(a, b, k):
    """Between two poses, as the game does it."""
    turn = np.where((a[:, :4] * b[:, :4]).sum(1, keepdims=True) < 0, -1, 1)
    q = a * (1 - k) + np.concatenate([b[:, :4] * turn, b[:, 4:]], 1) * k
    q[:, :4] /= np.linalg.norm(q[:, :4], axis=1, keepdims=True)
    return q


def into(v, a, b):
    """How deep the corners of `a` are in `b`, or how far away as a number below zero; how many faces cut each other; and where it is worst."""
    for _ in range(2):  # only what is near the other counts
        (la, ha), (lb, hb) = ((v[x].min((0, 1)) - DEEP, v[x].max((0, 1)) + DEEP) for x in (a, b))
        a, b = (x[((v[x].max(1) > l) & (v[x].min(1) < h)).all(1)] for x, l, h in ((a, lb, hb), (b, la, ha)))
        if not len(a) or not len(b):
            return -DEEP, 0, None
    tree_a, tree_b = (BVHTree.FromPolygons([Vector(q) for q in v[x].reshape(-1, 3)], np.arange(x.size).reshape(-1, 3).tolist()) for x in (a, b))
    cuts = len(tree_a.overlap(tree_b))
    worst, where = -DEEP if not cuts else 0.0, None
    for q in v[np.unique(a)]:
        at, n, _, d = tree_b.find_nearest(Vector(q))
        k = d if cuts and (Vector(q) - at).dot(n) < 0 and d < DEEP else -d
        if k > worst or where is None and cuts:
            worst, where = max(k, worst), q
    return worst, cuts, where


class Hands:
    """What is looked at in every pose."""

    def __init__(self, m):
        self.m = m
        self.hand = {s: m.faces(*(f"{b}_{s}" if b == "hand" else b for b in ARM)) for s in SIDES}
        for s in SIDES:
            self.hand[s] = self.hand[s][np.char.endswith(m.most[self.hand[s]].astype(str), "_" + s).all(1)]
        self.fore = {s: m.faces(f"lowerarm_{s}", f"twist_{s}") for s in SIDES}
        self.body = m.faces("spine", "pelvis", "neck", "head", "clavicle", "thigh", "coat", "calf")

    def measure(self, pose):
        v, _ = self.m.posed(pose)
        h, f = self.hand, self.fore
        both = [into(v, h["l"], h["r"]), into(v, h["r"], h["l"])]
        arms = [into(v, h["r"], f["l"]), into(v, h["l"], f["r"])]
        trunk = [into(v, h[s], self.body) for s in SIDES]
        return [max(x, key=lambda y: (y[1] > 0, y[0])) for x in (both, arms, trunk)]


WHAT = ("hand in hand", "hand in arm", "hand in body")


def report(title, rows):
    """`rows`: when, and what `measure` found."""
    for k, what in enumerate(WHAT):
        bad = [(t, r[k]) for t, r in rows if r[k][1]]
        t, (deep, n, at) = max(bad or [(t, r[k]) for t, r in rows], key=lambda x: x[1][0])
        say = f"{len(bad)} of {len(rows)} touch, at most {max(0, deep) * 1000:.1f} deep" if bad else f"clear by {-deep * 1000:.1f}{' or more' if at is None else ''}"
        print(f"{title:16}{what:14}{say} at {t}" + (f", near {np.round(at, 3)}; from {bad[0][0]} to {bad[-1][0]}" if bad else ""))


def over_display(m, pose):
    """Of the tip of Reyes' right forefinger: how far to the side and up from the middle of his display, and how high above the glass, which is 66 by 42."""
    from reyes import display

    v, bones = m.posed(pose)
    c, s, u, out = display(*(m.rest[m.order[n]][:3, 3] for n in ("lowerarm_l", "hand_l")))
    b = bones[m.order["twist_l"]] @ m.back[m.order["twist_l"]]
    tip = (v[m.most == "index_03_r"] - b[:3, :3] @ c - b[:3, 3]) @ b[:3, :3] @ np.array([s, u, out]).T * 1000
    return tip[tip[:, 2].argmin()]


class Collar:
    """What is worn round the neck has to stay with the chest, and the neck inside it."""

    def __init__(self, m):
        self.m, self.chest = m, m.order["spine_03"]
        top, x = m.rest[m.order["neck_01"]][:3, 3], m.v[m.f]
        by = (x[..., 2].min(1) > top[2] - 0.03) & (np.hypot(x[..., 0], x[..., 1] - top[1]).max(1) < 0.17)
        worn = np.isin(m.kind, ("cloth", "leather", "metal"))
        self.worn = m.f[by & worn & ~self.goes_with_head(worn)]
        self.ring = np.unique(self.worn[m.v[self.worn][..., 2].min(1) > top[2] + 0.045])  # above the shoulders, which may move
        self.skin = np.unique(m.f[(m.kind == "skin") & (x[..., 2].max(1) < m.rest[m.order["head"]][2, 3] + 0.03) & (np.abs(x[..., 0]).max(1) < 0.12)])

    def goes_with_head(self, worn):
        """Faces of pieces that hang on the head alone, as a headset or goggles do."""
        m = self.m
        at = np.unique(np.round(m.v, 5), axis=0, return_inverse=True)[1].ravel()  # corners are split where the picture is
        piece = np.arange(at.max() + 1)
        f = at[m.f]
        while True:
            low = piece[f].min(1)
            new = piece.copy()
            for k in range(3):
                np.minimum.at(new, f[:, k], low)
            new = new[new]
            if (new == piece).all():
                break
            piece = new
        least = np.ones(len(piece))
        np.minimum.at(least, piece[at], m.w[:, m.order["head"]])
        return least[piece[f[:, 0]]] > 0.98

    def measure(self, pose):
        """How far a corner of it has moved as seen from the chest, how far the skin is in the cloth, and how far outside it, in metres."""
        m = self.m
        v, bones = m.posed(pose)
        b = np.linalg.inv(bones[self.chest] @ m.back[self.chest])
        v = v @ b[:3, :3].T + b[:3, 3]
        moved = np.linalg.norm(v[self.ring] - m.v[self.ring], axis=1).max()
        tree, out = BVHTree.FromPolygons([Vector(q) for q in v], self.worn.tolist()), [0.0, 0.0]
        middle = m.rest[m.order["neck_01"]][:3, 3] + [0, 0.03, 0]
        for q in v[self.skin]:
            way = Vector((middle[0] - q[0], middle[1] - q[1], 0)).normalized()
            hit, n, _, d = tree.ray_cast(Vector(q), way, 0.03)
            if hit:  # its inner side is between the skin and the middle of the neck, or even the outer one
                k = int(n.dot(way) < 0)
                out[k] = max(out[k], d)
        return moved, *out


if __name__ == "__main__":
    for name in [n for n in sys.argv[sys.argv.index("--") + 1 :] if n != "draft"] or ("reyes", "nwosu", "varga"):
        m = Model(name)
        h = Hands(m)
        print(f"--- {name}")
        k = Collar(m)
        for c, poses in (("at rest", [np.tile([1.0, 0, 0, 0, 0, 0, 0], (len(m.names), 1))]), *m.clips.items()):
            (moved, t), (in_, t1), (out, t2) = (max((r[j] * 1000, i / 24) for i, r in enumerate(map(k.measure, poses))) for j in range(3))
            print(f"{c:16}collar        moves {moved:.1f} on the chest at {t:.2f}; skin {in_:.1f} deep in it at {t1:.2f}, {out:.1f} outside it at {t2:.2f}")
        for c in CLIPS:
            report(c, [(round(i / 24, 2), h.measure(p)) for i, p in enumerate(m.clips[c])])
        for a in CLIPS:
            for b in CLIPS:
                if a != b:
                    long = (len(m.clips[a]) - 1) / 24
                    report(f"{a} > {b}", [((round(float(t), 2), k), h.measure(mixed(m.at(a, t + k * FADE), m.at(b, k * FADE), k))) for t in np.arange(2.0 if a == "glad" else 0, long, 0.25 if a != "glad" else 0.05) for k in (0.25, 0.5, 0.75)])
        if name == "reyes":
            tips = [over_display(m, p) for p in m.clips["work"]]
            on = [i for i, q in enumerate(tips) if q[2] < 5 and abs(q[0]) < 40 and abs(q[1]) < 30]
            touches = [[i for i in on if i >= j and set(range(j, i + 1)) <= set(on)] for j in on if j - 1 not in on]
            for t in touches:
                (x, y, z), (x2, y2, _) = tips[t[0]], tips[t[-1]]
                print(f"finger on the display from {t[0] / 24:.2f} to {t[-1] / 24:.2f}, from {x:.0f}, {y:.0f} to {x2:.0f}, {y2:.0f}; {min(tips[i][2] for i in t):.1f} above the glass")
